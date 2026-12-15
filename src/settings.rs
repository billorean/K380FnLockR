use std::fs;
use std::path::PathBuf;
use std::ptr;

use crate::win32::{
    to_wide, RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, DWORD,
    ERROR_SUCCESS, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ,
};

pub const MIN_INTERVAL_SECONDS: u32 = 5;
pub const MAX_INTERVAL_SECONDS: u32 = 86_400;

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE_NAME: &str = "K380FnLockR";

#[derive(Clone, Debug)]
pub struct AppSettings {
    pub fn_lock_enabled: bool,
    pub periodic_enabled: bool,
    pub interval_seconds: u32,
    pub reapply_on_resume_and_reconnect: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            fn_lock_enabled: true,
            periodic_enabled: false,
            interval_seconds: 300,
            reapply_on_resume_and_reconnect: true,
        }
    }
}

impl AppSettings {
    fn settings_path() -> PathBuf {
        let mut dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));
        dir.push("K380FnLockR.ini");
        dir
    }

    pub fn load() -> Self {
        let mut s = Self::default();
        let path = Self::settings_path();
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => return s,
        };

        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if let Some(idx) = line.find('=') {
                let key = line[..idx].trim();
                let val = line[idx + 1..].trim();
                if key.eq_ignore_ascii_case("FnLockEnabled") {
                    if let Ok(b) = val.to_ascii_lowercase().parse::<bool>() {
                        s.fn_lock_enabled = b;
                    }
                } else if key.eq_ignore_ascii_case("PeriodicEnabled") {
                    if let Ok(b) = val.to_ascii_lowercase().parse::<bool>() {
                        s.periodic_enabled = b;
                    }
                } else if key.eq_ignore_ascii_case("IntervalSeconds") {
                    if let Ok(v) = val.parse::<u32>() {
                        if (MIN_INTERVAL_SECONDS..=MAX_INTERVAL_SECONDS).contains(&v) {
                            s.interval_seconds = v;
                        }
                    }
                } else if key.eq_ignore_ascii_case("ReapplyOnResumeAndReconnect") {
                    if let Ok(b) = val.to_ascii_lowercase().parse::<bool>() {
                        s.reapply_on_resume_and_reconnect = b;
                    }
                }
            }
        }
        s
    }

    pub fn save(&self) {
        let path = Self::settings_path();
        let text = format!(
            "FnLockEnabled={}\r\nPeriodicEnabled={}\r\nIntervalSeconds={}\r\nReapplyOnResumeAndReconnect={}\r\n",
            self.fn_lock_enabled,
            self.periodic_enabled,
            self.interval_seconds,
            self.reapply_on_resume_and_reconnect
        );
        let _ = fs::write(path, text);
    }
}

pub fn is_startup_enabled() -> bool {
    let subkey = to_wide(RUN_SUBKEY);
    let value_name = to_wide(RUN_VALUE_NAME);
    let mut hkey: HKEY = ptr::null_mut();

    unsafe {
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        ) != ERROR_SUCCESS
        {
            return false;
        }

        let mut reg_type: DWORD = 0;
        let mut data_len: DWORD = 0;
        let res = RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            ptr::null_mut(),
            &mut reg_type,
            ptr::null_mut(),
            &mut data_len,
        );
        RegCloseKey(hkey);
        res == ERROR_SUCCESS && reg_type == REG_SZ && data_len > 2
    }
}

pub fn set_startup_enabled(enabled: bool) {
    let subkey = to_wide(RUN_SUBKEY);
    let value_name = to_wide(RUN_VALUE_NAME);
    let mut hkey: HKEY = ptr::null_mut();

    unsafe {
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        ) != ERROR_SUCCESS
        {
            return;
        }

        if enabled {
            if let Ok(exe_path) = std::env::current_exe() {
                let cmd = format!("\"{}\" --minimized", exe_path.display());
                let wide = to_wide(&cmd);
                let byte_len = (wide.len() * std::mem::size_of::<u16>()) as DWORD;
                let _ = RegSetValueExW(
                    hkey,
                    value_name.as_ptr(),
                    0,
                    REG_SZ,
                    wide.as_ptr() as *const u8,
                    byte_len,
                );
            }
        } else {
            let _ = RegDeleteValueW(hkey, value_name.as_ptr());
        }

        RegCloseKey(hkey);
    }
}
