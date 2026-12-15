use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;

use crate::win32::{
    local_time_hms, CloseHandle, CreateFileW, HidD_FreePreparsedData, HidD_GetAttributes,
    HidD_GetHidGuid, HidD_GetPreparsedData, HidD_SetOutputReport, HidP_GetCaps,
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
    SetupDiGetDeviceInterfaceDetailW, WriteFile, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, DWORD,
    FILE_SHARE_READ, FILE_SHARE_WRITE, GENERIC_READ, GENERIC_WRITE, GUID, HANDLE, HDEVINFO,
    HIDD_ATTRIBUTES, HIDP_CAPS, INVALID_HANDLE_VALUE, OPEN_EXISTING, SP_DEVICE_INTERFACE_DATA,
};

const LOGITECH_VID: u16 = 0x046D;
const K380_PID: u16 = 0xB342;
const K380S_PID: u16 = 0xB376;

pub struct ApplyResult {
    pub ok: bool,
    pub message: String,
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

fn open_hid_handle(device_path_wide: *const u16) -> HANDLE {
    unsafe {
        let mut h = CreateFileW(
            device_path_wide,
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            ptr::null_mut(),
            OPEN_EXISTING,
            0,
            ptr::null_mut(),
        );
        if h == INVALID_HANDLE_VALUE {
            h = CreateFileW(
                device_path_wide,
                GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                ptr::null_mut(),
                OPEN_EXISTING,
                0,
                ptr::null_mut(),
            );
        }
        h
    }
}

fn try_send_report(handle: HANDLE, output_len: u16, enable_fn_lock: bool) -> bool {
    let len = output_len as usize;
    if len < 7 {
        return false;
    }

    let mut report = vec![0u8; len];
    report[0] = 0x10;
    report[1] = 0xFF;
    report[2] = 0x0B;
    report[3] = 0x1E;
    report[4] = if enable_fn_lock { 0x00 } else { 0x01 };
    report[5] = 0x00;
    report[6] = 0x00;

    unsafe {
        let mut written: DWORD = 0;
        if WriteFile(
            handle,
            report.as_ptr(),
            report.len() as DWORD,
            &mut written,
            ptr::null_mut(),
        ) != 0
        {
            return true;
        }
        HidD_SetOutputReport(handle, report.as_ptr(), report.len() as DWORD) != 0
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
        return ApplyResult {
            ok: false,
            message: "No se pudo enumerar los dispositivos HID.".to_string(),
        };
    }
    let _dev_guard = DevInfoGuard(dev_info);

    let mut found_k380 = false;
    let mut sent_success = false;
    let mut fallback_path: Option<(Vec<u16>, u16)> = None;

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
        let handle = open_hid_handle(path_ptr);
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

        if caps.UsagePage >= 0xFF00 && caps.OutputReportByteLength == 7 {
            if try_send_report(handle, caps.OutputReportByteLength, enable_fn_lock) {
                sent_success = true;
                break;
            }
        } else if caps.UsagePage >= 0xFF00
            && caps.OutputReportByteLength > 7
            && fallback_path.is_none()
        {
            // Copiar la ruta UTF-16 terminada en nulo por si hace falta como respaldo
            let mut path_vec = Vec::new();
            let mut cur = path_ptr;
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
            fallback_path = Some((path_vec, caps.OutputReportByteLength));
        }
    }

    if !sent_success {
        if let Some((path_vec, out_len)) = fallback_path {
            let handle = open_hid_handle(path_vec.as_ptr());
            if !handle.is_null() && handle != INVALID_HANDLE_VALUE {
                let _guard = HandleGuard(handle);
                sent_success = try_send_report(handle, out_len, enable_fn_lock);
            }
        }
    }

    if sent_success {
        let now = local_time_hms();
        let message = if enable_fn_lock {
            format!("Fn Lock activado (F1-F12 directos) a las {}", now)
        } else {
            format!("Fn Lock desactivado (multimedia) a las {}", now)
        };
        ApplyResult { ok: true, message }
    } else if found_k380 {
        ApplyResult {
            ok: false,
            message: "Se detectó el K380, pero no aceptó el comando (puede estar suspendido)."
                .to_string(),
        }
    } else {
        ApplyResult {
            ok: false,
            message: "Teclado Logitech K380 no detectado o desconectado.".to_string(),
        }
    }
}
