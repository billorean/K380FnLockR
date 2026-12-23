use std::fs;
use std::path::PathBuf;
use std::ptr;

use crate::i18n::LangPref;
use crate::win32::{
    to_wide, RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, DWORD,
    ERROR_SUCCESS, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, MOD_ALT, MOD_CONTROL,
    MOD_NOREPEAT, MOD_WIN, REG_SZ, VK_ESCAPE, VK_F,
};

pub const MIN_INTERVAL_SECONDS: u32 = 5;
pub const MAX_INTERVAL_SECONDS: u32 = 86_400;

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE_NAME: &str = "K380FnLockR";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HotkeyPreset {
    None,
    WinAltEsc,
    WinAltF,
    CtrlWinAltF,
}

impl HotkeyPreset {
    pub fn as_str(&self) -> &'static str {
        match self {
            HotkeyPreset::None => "none",
            HotkeyPreset::WinAltEsc => "win_alt_esc",
            HotkeyPreset::WinAltF => "win_alt_f",
            HotkeyPreset::CtrlWinAltF => "ctrl_win_alt_f",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "none" | "disabled" | "off" => Some(HotkeyPreset::None),
            "win_alt_esc" | "win+alt+esc" => Some(HotkeyPreset::WinAltEsc),
            "win_alt_f" | "win+alt+f" => Some(HotkeyPreset::WinAltF),
            "ctrl_win_alt_f" | "ctrl+win+alt+f" => Some(HotkeyPreset::CtrlWinAltF),
            _ => None,
        }
    }

    pub fn to_index(&self) -> usize {
        match self {
            HotkeyPreset::None => 0,
            HotkeyPreset::WinAltEsc => 1,
            HotkeyPreset::WinAltF => 2,
            HotkeyPreset::CtrlWinAltF => 3,
        }
    }

    pub fn from_index(idx: usize) -> Self {
        match idx {
            0 => HotkeyPreset::None,
            1 => HotkeyPreset::WinAltEsc,
            2 => HotkeyPreset::WinAltF,
            3 => HotkeyPreset::CtrlWinAltF,
            _ => HotkeyPreset::WinAltEsc,
        }
    }

    pub fn hotkey_spec(&self) -> Option<(u32, u32)> {
        match self {
            HotkeyPreset::None => None,
            HotkeyPreset::WinAltEsc => Some((MOD_WIN | MOD_ALT | MOD_NOREPEAT, VK_ESCAPE)),
            HotkeyPreset::WinAltF => Some((MOD_WIN | MOD_ALT | MOD_NOREPEAT, VK_F)),
            HotkeyPreset::CtrlWinAltF => {
                Some((MOD_CONTROL | MOD_WIN | MOD_ALT | MOD_NOREPEAT, VK_F))
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppSettings {
    pub fn_lock_enabled: bool,
    pub periodic_enabled: bool,
    pub interval_seconds: u32,
    pub reapply_on_resume_and_reconnect: bool,
    pub language: LangPref,
    pub hotkey_preset: HotkeyPreset,
    pub show_osd: bool,
    pub show_caps_lock_osd: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            fn_lock_enabled: true,
            periodic_enabled: false,
            interval_seconds: 300,
            reapply_on_resume_and_reconnect: true,
            language: LangPref::Auto,
            hotkey_preset: HotkeyPreset::WinAltEsc,
            show_osd: true,
            show_caps_lock_osd: true,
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

    pub fn parse_ini(content: &str) -> Self {
        let mut s = Self::default();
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
                } else if key.eq_ignore_ascii_case("Language") {
                    if let Some(lang) = LangPref::parse(val) {
                        s.language = lang;
                    }
                } else if key.eq_ignore_ascii_case("HotkeyPreset") {
                    if let Some(preset) = HotkeyPreset::parse(val) {
                        s.hotkey_preset = preset;
                    }
                } else if key.eq_ignore_ascii_case("ShowOsd") {
                    if let Ok(b) = val.to_ascii_lowercase().parse::<bool>() {
                        s.show_osd = b;
                    }
                } else if key.eq_ignore_ascii_case("ShowCapsLockOsd") {
                    if let Ok(b) = val.to_ascii_lowercase().parse::<bool>() {
                        s.show_caps_lock_osd = b;
                    }
                }
            }
        }
        s
    }

    pub fn serialize_ini(&self) -> String {
        format!(
            "FnLockEnabled={}\r\nPeriodicEnabled={}\r\nIntervalSeconds={}\r\nReapplyOnResumeAndReconnect={}\r\nLanguage={}\r\nHotkeyPreset={}\r\nShowOsd={}\r\nShowCapsLockOsd={}\r\n",
            self.fn_lock_enabled,
            self.periodic_enabled,
            self.interval_seconds,
            self.reapply_on_resume_and_reconnect,
            self.language.as_str(),
            self.hotkey_preset.as_str(),
            self.show_osd,
            self.show_caps_lock_osd,
        )
    }

    pub fn load() -> Self {
        let path = Self::settings_path();
        match fs::read_to_string(path) {
            Ok(c) => Self::parse_ini(&c),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let path = Self::settings_path();
        let _ = fs::write(path, self.serialize_ini());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v1_ini_compatibility_uses_defaults_for_new_fields() {
        let v1_ini = "\
FnLockEnabled=false\r\n\
PeriodicEnabled=true\r\n\
IntervalSeconds=120\r\n\
ReapplyOnResumeAndReconnect=false\r\n";

        let s = AppSettings::parse_ini(v1_ini);
        assert!(!s.fn_lock_enabled);
        assert!(s.periodic_enabled);
        assert_eq!(s.interval_seconds, 120);
        assert!(!s.reapply_on_resume_and_reconnect);
        assert_eq!(s.language, LangPref::Auto);
        assert_eq!(s.hotkey_preset, HotkeyPreset::WinAltEsc);
        assert!(s.show_osd);
        assert!(s.show_caps_lock_osd);
    }

    #[test]
    fn ini_round_trip_all_variants() {
        let presets = [
            HotkeyPreset::None,
            HotkeyPreset::WinAltEsc,
            HotkeyPreset::WinAltF,
            HotkeyPreset::CtrlWinAltF,
        ];
        let langs = [LangPref::Auto, LangPref::Es, LangPref::En];

        for preset in presets {
            for lang in langs {
                for caps_osd in [false, true] {
                    let original = AppSettings {
                        fn_lock_enabled: false,
                        periodic_enabled: true,
                        interval_seconds: 600,
                        reapply_on_resume_and_reconnect: false,
                        language: lang,
                        hotkey_preset: preset,
                        show_osd: false,
                        show_caps_lock_osd: caps_osd,
                    };
                    let parsed = AppSettings::parse_ini(&original.serialize_ini());
                    assert_eq!(parsed, original);
                }
            }
        }
    }

    #[test]
    fn invalid_values_fall_back_to_defaults() {
        let bad_ini = "\
# comentario\n\
; otro comentario\n\
IntervalSeconds=1\n\
Language=klingon\n\
HotkeyPreset=hyper+space\n\
ShowOsd=maybe\n\
ShowCapsLockOsd=unknown\n";
        let s = AppSettings::parse_ini(bad_ini);
        assert_eq!(s, AppSettings::default());
    }

    #[test]
    fn hotkey_specs_match_presets() {
        assert_eq!(HotkeyPreset::None.hotkey_spec(), None);
        assert_eq!(
            HotkeyPreset::WinAltEsc.hotkey_spec(),
            Some((MOD_WIN | MOD_ALT | MOD_NOREPEAT, VK_ESCAPE))
        );
        assert_eq!(
            HotkeyPreset::WinAltF.hotkey_spec(),
            Some((MOD_WIN | MOD_ALT | MOD_NOREPEAT, VK_F))
        );
        assert_eq!(
            HotkeyPreset::CtrlWinAltF.hotkey_spec(),
            Some((MOD_CONTROL | MOD_WIN | MOD_ALT | MOD_NOREPEAT, VK_F))
        );
    }
}
