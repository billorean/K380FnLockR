use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;
use std::time::{Duration, Instant};

use crate::i18n::{
    fmt_apply_confirmed, fmt_apply_enum_error, fmt_apply_not_found, fmt_apply_rejected,
    fmt_apply_suspended, fmt_apply_unconfirmed, Lang,
};
use crate::win32::{
    local_time_hms, CancelIo, CloseHandle, CreateEventW, CreateFileW, GetLastError,
    GetOverlappedResult, HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetHidGuid,
    HidD_GetPreparsedData, HidD_SetOutputReport, HidP_GetCaps, ReadFile, ResetEvent,
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
    SetupDiGetDeviceInterfaceDetailW, WaitForSingleObject, WriteFile, DIGCF_DEVICEINTERFACE,
    DIGCF_PRESENT, DWORD, ERROR_IO_PENDING, FALSE, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ,
    FILE_SHARE_WRITE, GENERIC_READ, GENERIC_WRITE, GUID, HANDLE, HDEVINFO, HIDD_ATTRIBUTES,
    HIDP_CAPS, INVALID_HANDLE_VALUE, OPEN_EXISTING, OVERLAPPED, SP_DEVICE_INTERFACE_DATA, TRUE,
    WAIT_OBJECT_0,
};

const LOGITECH_VID: u16 = 0x046D;
const K380_PID: u16 = 0xB342;
const K380S_PID: u16 = 0xB376;

const WRITE_TIMEOUT_MS: u32 = 500;
const ACK_TIMEOUT_MS: u64 = 700;
const SHORT_ACK_FALLBACK_TIMEOUT_MS: u64 = 150;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApplyStatus {
    Confirmed,
    Unconfirmed,
    Rejected(u8),
    SuspendedOrFailed,
    NotFound,
    EnumError,
}

pub struct ApplyResult {
    pub status: ApplyStatus,
    pub ok: bool,
    pub timestamp: String,
}

pub fn format_apply_status(
    status: ApplyStatus,
    enable_fn_lock: bool,
    timestamp: &str,
    lang: Lang,
) -> String {
    match status {
        ApplyStatus::Confirmed => fmt_apply_confirmed(lang, enable_fn_lock, timestamp),
        ApplyStatus::Unconfirmed => fmt_apply_unconfirmed(lang, enable_fn_lock, timestamp),
        ApplyStatus::Rejected(code) => fmt_apply_rejected(lang, code),
        ApplyStatus::SuspendedOrFailed => fmt_apply_suspended(lang),
        ApplyStatus::NotFound => fmt_apply_not_found(lang),
        ApplyStatus::EnumError => fmt_apply_enum_error(lang),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HidAck {
    Confirmed,
    Rejected(u8),
}

pub(crate) fn classify_hid_response(buf: &[u8]) -> Option<HidAck> {
    if buf.len() < 7 || (buf[0] != 0x10 && buf[0] != 0x11) {
        return None;
    }
    if buf[2] == 0x0B && buf[3] == 0x1E {
        return Some(HidAck::Confirmed);
    }
    if (buf[2] == 0xFF || buf[2] == 0x8F) && buf[3] == 0x0B && buf[4] == 0x1E {
        return Some(HidAck::Rejected(buf[5]));
    }
    None
}

fn copy_wide_z(mut cur: *const u16) -> Vec<u16> {
    let mut path_vec = Vec::new();
    unsafe {
        loop {
            let ch = *cur;
            path_vec.push(ch);
            if ch == 0 {
                break;
            }
            cur = cur.add(1);
        }
    }
    path_vec
}

struct DevInfoGuard(HDEVINFO);
impl Drop for DevInfoGuard {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
            unsafe {
                SetupDiDestroyDeviceInfoList(self.0);
            }
        }
    }
}

struct HandleGuard(HANDLE);
impl Drop for HandleGuard {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

struct PreparsedGuard(*mut c_void);
impl Drop for PreparsedGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                HidD_FreePreparsedData(self.0);
            }
        }
    }
}

fn open_hid_handle(device_path_wide: *const u16) -> (HANDLE, bool) {
    unsafe {
        let h = CreateFileW(
            device_path_wide,
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            ptr::null_mut(),
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED,
            ptr::null_mut(),
        );
        if h != INVALID_HANDLE_VALUE && !h.is_null() {
            return (h, true);
        }

        let h_sync = CreateFileW(
            device_path_wide,
            GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            ptr::null_mut(),
            OPEN_EXISTING,
            0,
            ptr::null_mut(),
        );
        (h_sync, false)
    }
}

fn write_overlapped(handle: HANDLE, report: &[u8], timeout_ms: u32) -> bool {
    unsafe {
        let ev = CreateEventW(ptr::null_mut(), TRUE, FALSE, ptr::null());
        if ev.is_null() {
            return false;
        }
        let _ev_guard = HandleGuard(ev);

        let mut ov = OVERLAPPED {
            hEvent: ev,
            ..OVERLAPPED::default()
        };
        let mut written: DWORD = 0;
        let ok = WriteFile(
            handle,
            report.as_ptr(),
            report.len() as DWORD,
            &mut written,
            &mut ov as *mut OVERLAPPED as *mut c_void,
        );
        if ok != 0 {
            return true;
        }
        if GetLastError() != ERROR_IO_PENDING {
            return false;
        }

        match WaitForSingleObject(ev, timeout_ms) {
            WAIT_OBJECT_0 => GetOverlappedResult(handle, &ov, &mut written, FALSE) != 0,
            _ => {
                // Cancelar y esperar finalización antes de liberar `ov` y `report`.
                let _ = CancelIo(handle);
                let _ = GetOverlappedResult(handle, &ov, &mut written, TRUE);
                false
            }
        }
    }
}

fn read_ack_overlapped(handle: HANDLE, input_len: u16, total_timeout_ms: u64) -> Option<HidAck> {
    if input_len < 7 {
        return None;
    }

    unsafe {
        let ev = CreateEventW(ptr::null_mut(), TRUE, FALSE, ptr::null());
        if ev.is_null() {
            return None;
        }
        let _ev_guard = HandleGuard(ev);

        let mut buf = vec![0u8; input_len as usize];
        let deadline = Instant::now() + Duration::from_millis(total_timeout_ms);

        loop {
            let now = Instant::now();
            if now >= deadline {
                break;
            }

            let _ = ResetEvent(ev);
            let mut ov = OVERLAPPED {
                hEvent: ev,
                ..OVERLAPPED::default()
            };
            let mut read_bytes: DWORD = 0;
            let ok = ReadFile(
                handle,
                buf.as_mut_ptr(),
                buf.len() as DWORD,
                &mut read_bytes,
                &mut ov,
            );

            if ok == 0 {
                if GetLastError() != ERROR_IO_PENDING {
                    break;
                }
                let rem_ms = deadline
                    .saturating_duration_since(Instant::now())
                    .as_millis()
                    .min(u32::MAX as u128) as u32;
                if rem_ms == 0 || WaitForSingleObject(ev, rem_ms) != WAIT_OBJECT_0 {
                    // Cancelar y esperar finalización antes de liberar `ov` y `buf`.
                    let _ = CancelIo(handle);
                    let _ = GetOverlappedResult(handle, &ov, &mut read_bytes, TRUE);
                    break;
                }
                if GetOverlappedResult(handle, &ov, &mut read_bytes, FALSE) == 0 {
                    break;
                }
            }

            if read_bytes >= 7 {
                if let Some(ack) = classify_hid_response(&buf[..read_bytes as usize]) {
                    return Some(ack);
                }
            }
        }
    }

    None
}

fn build_fn_lock_report(len: usize, enable_fn_lock: bool) -> Vec<u8> {
    let mut report = vec![0u8; len];
    report[0] = 0x10;
    report[1] = 0xFF;
    report[2] = 0x0B;
    report[3] = 0x1E;
    report[4] = if enable_fn_lock { 0x00 } else { 0x01 };
    report[5] = 0x00;
    report[6] = 0x00;
    report
}

fn ack_to_status(ack: Option<HidAck>) -> ApplyStatus {
    match ack {
        Some(HidAck::Confirmed) => ApplyStatus::Confirmed,
        Some(HidAck::Rejected(code)) => ApplyStatus::Rejected(code),
        None => ApplyStatus::Unconfirmed,
    }
}

fn try_send_and_confirm(
    handle: HANDLE,
    overlapped: bool,
    output_len: u16,
    input_len: u16,
    enable_fn_lock: bool,
    ack_channel: Option<(HANDLE, bool, u16)>,
) -> Option<ApplyStatus> {
    let len = output_len as usize;
    if len < 7 {
        return None;
    }

    let report = build_fn_lock_report(len, enable_fn_lock);

    let sent = if overlapped {
        if write_overlapped(handle, &report, WRITE_TIMEOUT_MS) {
            true
        } else {
            unsafe { HidD_SetOutputReport(handle, report.as_ptr(), report.len() as DWORD) != 0 }
        }
    } else {
        unsafe {
            let mut written: DWORD = 0;
            WriteFile(
                handle,
                report.as_ptr(),
                report.len() as DWORD,
                &mut written,
                ptr::null_mut(),
            ) != 0
                || HidD_SetOutputReport(handle, report.as_ptr(), report.len() as DWORD) != 0
        }
    };

    if !sent {
        return None;
    }

    let mut ack: Option<HidAck> = None;
    let has_long_ack = if let Some((ack_h, ack_ov, ack_in_len)) = ack_channel {
        if ack_ov && ack_in_len >= 7 {
            ack = read_ack_overlapped(ack_h, ack_in_len, ACK_TIMEOUT_MS);
            true
        } else {
            false
        }
    } else {
        false
    };

    if ack.is_none() && overlapped && input_len >= 7 {
        let fallback_ms = if has_long_ack {
            SHORT_ACK_FALLBACK_TIMEOUT_MS
        } else {
            ACK_TIMEOUT_MS
        };
        ack = read_ack_overlapped(handle, input_len, fallback_ms);
    }

    Some(ack_to_status(ack))
}

fn status_to_result(status: ApplyStatus) -> ApplyResult {
    let ok = matches!(status, ApplyStatus::Confirmed | ApplyStatus::Unconfirmed);
    ApplyResult {
        status,
        ok,
        timestamp: local_time_hms(),
    }
}

pub fn apply_fn_lock(enable_fn_lock: bool) -> ApplyResult {
    let mut hid_guid = GUID::default();
    unsafe {
        HidD_GetHidGuid(&mut hid_guid);
    }

    let dev_info = unsafe {
        SetupDiGetClassDevsW(
            &hid_guid,
            ptr::null(),
            ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        )
    };
    if dev_info.is_null() || dev_info == INVALID_HANDLE_VALUE {
        return status_to_result(ApplyStatus::EnumError);
    }
    let _dev_guard = DevInfoGuard(dev_info);

    let mut found_k380 = false;
    let mut result_status: Option<ApplyStatus> = None;
    let mut short_iface: Option<(Vec<u16>, u16, u16)> = None;
    let mut long_iface: Option<(Vec<u16>, u16, u16)> = None;
    let mut fallback_iface: Option<(Vec<u16>, u16, u16)> = None;

    let mut interface_data = SP_DEVICE_INTERFACE_DATA {
        cbSize: size_of::<SP_DEVICE_INTERFACE_DATA>() as DWORD,
        InterfaceClassGuid: GUID::default(),
        Flags: 0,
        Reserved: 0,
    };

    let mut index: DWORD = 0;
    loop {
        let enum_ok = unsafe {
            SetupDiEnumDeviceInterfaces(
                dev_info,
                ptr::null_mut(),
                &hid_guid,
                index,
                &mut interface_data,
            )
        };
        if enum_ok == 0 {
            break;
        }
        index += 1;

        let mut required_size: DWORD = 0;
        unsafe {
            SetupDiGetDeviceInterfaceDetailW(
                dev_info,
                &mut interface_data,
                ptr::null_mut(),
                0,
                &mut required_size,
                ptr::null_mut(),
            );
        }
        if required_size < 8 {
            continue;
        }

        // Buffer alineado a 4 bytes para SP_DEVICE_INTERFACE_DETAIL_DATA_W
        let u32_len = (required_size as usize + 3) / 4;
        let mut detail_buf = vec![0u32; u32_len];
        detail_buf[0] = if size_of::<usize>() == 8 { 8 } else { 6 };

        let detail_ok = unsafe {
            SetupDiGetDeviceInterfaceDetailW(
                dev_info,
                &mut interface_data,
                detail_buf.as_mut_ptr() as *mut c_void,
                required_size,
                &mut required_size,
                ptr::null_mut(),
            )
        };
        if detail_ok == 0 {
            continue;
        }

        let path_ptr = unsafe { (detail_buf.as_ptr() as *const u8).add(4) as *const u16 };
        let (handle, _overlapped) = open_hid_handle(path_ptr);
        if handle.is_null() || handle == INVALID_HANDLE_VALUE {
            continue;
        }
        let _handle_guard = HandleGuard(handle);

        let mut attrs = HIDD_ATTRIBUTES {
            Size: size_of::<HIDD_ATTRIBUTES>() as DWORD,
            VendorID: 0,
            ProductID: 0,
            VersionNumber: 0,
        };
        let got_attrs = unsafe { HidD_GetAttributes(handle, &mut attrs) };
        if got_attrs == 0 {
            continue;
        }

        if attrs.VendorID != LOGITECH_VID
            || (attrs.ProductID != K380_PID && attrs.ProductID != K380S_PID)
        {
            continue;
        }

        found_k380 = true;

        let mut preparsed: *mut c_void = ptr::null_mut();
        if unsafe { HidD_GetPreparsedData(handle, &mut preparsed) } == 0 || preparsed.is_null() {
            continue;
        }
        let _preparsed_guard = PreparsedGuard(preparsed);

        let mut caps = HIDP_CAPS::default();
        unsafe {
            HidP_GetCaps(preparsed, &mut caps);
        }

        if caps.UsagePage >= 0xFF00 {
            if caps.OutputReportByteLength == 7 && short_iface.is_none() {
                short_iface = Some((
                    copy_wide_z(path_ptr),
                    caps.OutputReportByteLength,
                    caps.InputReportByteLength,
                ));
            }
            if caps.InputReportByteLength >= 20 && long_iface.is_none() {
                long_iface = Some((
                    copy_wide_z(path_ptr),
                    caps.OutputReportByteLength,
                    caps.InputReportByteLength,
                ));
            }
            if caps.OutputReportByteLength > 7 && fallback_iface.is_none() {
                fallback_iface = Some((
                    copy_wide_z(path_ptr),
                    caps.OutputReportByteLength,
                    caps.InputReportByteLength,
                ));
            }
        }
    }

    if let Some((short_path, short_out, short_in)) = short_iface {
        // Abrir primero el canal vendor de 20 bytes (si existe) para que Windows
        // encole el ACK largo (0x11) antes de escribir el comando corto (0x10).
        let long_guard_and_meta = long_iface.as_ref().and_then(|(long_path, _, long_in)| {
            let (h, ov) = open_hid_handle(long_path.as_ptr());
            if !h.is_null() && h != INVALID_HANDLE_VALUE {
                Some((HandleGuard(h), ov, *long_in))
            } else {
                None
            }
        });
        let ack_channel = long_guard_and_meta
            .as_ref()
            .map(|(guard, ov, long_in)| (guard.0, *ov, *long_in));

        let (short_h, short_ov) = open_hid_handle(short_path.as_ptr());
        if !short_h.is_null() && short_h != INVALID_HANDLE_VALUE {
            let _short_guard = HandleGuard(short_h);
            result_status = try_send_and_confirm(
                short_h,
                short_ov,
                short_out,
                short_in,
                enable_fn_lock,
                ack_channel,
            );
        }
    }

    if result_status.is_none() {
        if let Some((path_vec, out_len, in_len)) = fallback_iface {
            let (handle, overlapped) = open_hid_handle(path_vec.as_ptr());
            if !handle.is_null() && handle != INVALID_HANDLE_VALUE {
                let _guard = HandleGuard(handle);
                result_status = try_send_and_confirm(
                    handle,
                    overlapped,
                    out_len,
                    in_len,
                    enable_fn_lock,
                    None,
                );
            }
        }
    }

    let final_status = match result_status {
        Some(st) => st,
        None if found_k380 => ApplyStatus::SuspendedOrFailed,
        None => ApplyStatus::NotFound,
    };

    status_to_result(final_status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_apply_status_translates_preserving_timestamp() {
        let ts = "00:25:12";

        let es_conf_on = format_apply_status(ApplyStatus::Confirmed, true, ts, Lang::Es);
        let en_conf_on = format_apply_status(ApplyStatus::Confirmed, true, ts, Lang::En);
        assert!(es_conf_on.contains(ts) && es_conf_on.contains("confirmado"));
        assert!(en_conf_on.contains(ts) && en_conf_on.contains("confirmed"));

        let es_unconf_off = format_apply_status(ApplyStatus::Unconfirmed, false, ts, Lang::Es);
        let en_unconf_off = format_apply_status(ApplyStatus::Unconfirmed, false, ts, Lang::En);
        assert!(es_unconf_off.contains(ts) && es_unconf_off.contains("sin confirmación"));
        assert!(en_unconf_off.contains(ts) && en_unconf_off.contains("without ACK"));
    }

    #[test]
    fn classify_valid_ack() {
        let ack = [0x10, 0xFF, 0x0B, 0x1E, 0x00, 0x00, 0x00];
        assert_eq!(classify_hid_response(&ack), Some(HidAck::Confirmed));
    }

    #[test]
    fn classify_valid_long_ack_20_bytes() {
        let mut ack = [0u8; 20];
        ack[0] = 0x11;
        ack[1] = 0xFF;
        ack[2] = 0x0B;
        ack[3] = 0x1E;
        ack[4] = 0x00;
        ack[5] = 0x01;
        assert_eq!(classify_hid_response(&ack), Some(HidAck::Confirmed));
    }

    #[test]
    fn classify_long_hidpp20_error() {
        let mut err = [0u8; 20];
        err[0] = 0x11;
        err[1] = 0xFF;
        err[2] = 0xFF;
        err[3] = 0x0B;
        err[4] = 0x1E;
        err[5] = 0x05;
        assert_eq!(classify_hid_response(&err), Some(HidAck::Rejected(0x05)));
    }

    #[test]
    fn classify_hidpp20_error() {
        let err = [0x10, 0xFF, 0xFF, 0x0B, 0x1E, 0x05, 0x00];
        assert_eq!(classify_hid_response(&err), Some(HidAck::Rejected(0x05)));
    }

    #[test]
    fn classify_hidpp10_error() {
        let err = [0x10, 0xFF, 0x8F, 0x0B, 0x1E, 0x09, 0x00];
        assert_eq!(classify_hid_response(&err), Some(HidAck::Rejected(0x09)));
    }

    #[test]
    fn classify_ignores_unrelated_and_short_reports() {
        let unrelated = [0x10, 0xFF, 0x05, 0x00, 0x01, 0x02, 0x03];
        let short = [0x10, 0xFF, 0x0B, 0x1E];
        let wrong_report_id = [0x12, 0xFF, 0x0B, 0x1E, 0x00, 0x00, 0x00];
        let unrelated_err = [0x10, 0xFF, 0xFF, 0x05, 0x10, 0x02, 0x00];

        assert_eq!(classify_hid_response(&unrelated), None);
        assert_eq!(classify_hid_response(&short), None);
        assert_eq!(classify_hid_response(&wrong_report_id), None);
        assert_eq!(classify_hid_response(&unrelated_err), None);
    }
}
