use crate::win32::GetUserDefaultUILanguage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LangPref {
    Auto,
    Es,
    En,
}

impl LangPref {
    pub fn as_str(&self) -> &'static str {
        match self {
            LangPref::Auto => "auto",
            LangPref::Es => "es",
            LangPref::En => "en",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(LangPref::Auto),
            "es" | "es-es" | "es-419" | "es-ec" | "spanish" => Some(LangPref::Es),
            "en" | "en-us" | "en-gb" | "english" => Some(LangPref::En),
            _ => None,
        }
    }

    pub fn to_index(&self) -> usize {
        match self {
            LangPref::Auto => 0,
            LangPref::Es => 1,
            LangPref::En => 2,
        }
    }

    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => LangPref::Es,
            2 => LangPref::En,
            _ => LangPref::Auto,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
}

pub fn detect_system_lang() -> Lang {
    let id = unsafe { GetUserDefaultUILanguage() };
    // Primary language ID: bits 0..9. 0x0A == LANG_SPANISH.
    if (id & 0x03FF) == 0x0A {
        Lang::Es
    } else {
        Lang::En
    }
}

pub fn resolve_lang(pref: LangPref) -> Lang {
    match pref {
        LangPref::Auto => detect_system_lang(),
        LangPref::Es => Lang::Es,
        LangPref::En => Lang::En,
    }
}

pub struct Texts {
    pub grp_mode: &'static str,
    pub radio_on: &'static str,
    pub radio_off: &'static str,
    pub grp_auto: &'static str,
    pub chk_resume: &'static str,
    pub chk_periodic: &'static str,
    pub lbl_seconds: &'static str,
    pub hint_timer_off: &'static str,
    pub grp_prefs: &'static str,
    pub lbl_hotkey: &'static str,
    pub lbl_language: &'static str,
    pub chk_osd: &'static str,
    pub chk_caps_osd: &'static str,
    pub osd_caps_on: &'static str,
    pub osd_caps_off: &'static str,
    pub chk_startup: &'static str,
    pub hotkey_none: &'static str,
    pub lang_auto: &'static str,
    pub btn_apply: &'static str,
    pub btn_hide: &'static str,
    pub btn_exit: &'static str,
    pub tray_open: &'static str,
    pub tray_apply: &'static str,
    pub tray_toggle_fn: &'static str,
    pub tray_exit: &'static str,
    pub tip_on: &'static str,
    pub tip_off: &'static str,
    pub tip_disconnected: &'static str,
    pub status_starting: &'static str,
    pub hotkey_register_failed: &'static str,
}

pub const HOTKEY_WIN_ALT_ESC: &str = "Win + Alt + Esc";
pub const HOTKEY_WIN_ALT_F: &str = "Win + Alt + F";
pub const HOTKEY_CTRL_WIN_ALT_F: &str = "Ctrl + Win + Alt + F";
pub const LANG_ES_LABEL: &str = "Español";
pub const LANG_EN_LABEL: &str = "English";

const ES: Texts = Texts {
    grp_mode: "Modo de teclas",
    radio_on: "Fn Lock activado (F1 - F12 directos)",
    radio_off: "Fn Lock desactivado (teclas multimedia)",
    grp_auto: "Reaplicación automática",
    chk_resume: "Reaplicar al reconectar Bluetooth, desbloquear o despertar",
    chk_periodic: "Reaplicar periódicamente cada:",
    lbl_seconds: "segundos",
    hint_timer_off: "Temporizador desactivado: 0 envíos periódicos.",
    grp_prefs: "Preferencias",
    lbl_hotkey: "Atajo rápido:",
    lbl_language: "Idioma:",
    chk_osd: "Mostrar indicador en pantalla (OSD) de Fn Lock",
    chk_caps_osd: "Mostrar indicador en pantalla (OSD) de Bloq Mayús",
    osd_caps_on: "Bloq Mayús On",
    osd_caps_off: "Bloq Mayús Off",
    chk_startup: "Iniciar automáticamente con Windows (en segundo plano)",
    hotkey_none: "Desactivado",
    lang_auto: "Auto (Sistema)",
    btn_apply: "Aplicar ahora",
    btn_hide: "Ocultar a bandeja",
    btn_exit: "Salir",
    tray_open: "Abrir configuración",
    tray_apply: "Aplicar ahora",
    tray_toggle_fn: "Fn Lock activado (F1 - F12)",
    tray_exit: "Salir",
    tip_on: "K380FnLockR: F1-F12",
    tip_off: "K380FnLockR: Multimedia",
    tip_disconnected: "K380FnLockR: Teclado no detectado",
    status_starting: "Estado: iniciando...",
    hotkey_register_failed: "No se pudo registrar el atajo (en uso por otra app).",
};

const EN: Texts = Texts {
    grp_mode: "Key mode",
    radio_on: "Fn Lock enabled (direct F1 - F12)",
    radio_off: "Fn Lock disabled (media keys)",
    grp_auto: "Automatic reapply",
    chk_resume: "Reapply on Bluetooth reconnect, unlock, or wake",
    chk_periodic: "Reapply periodically every:",
    lbl_seconds: "seconds",
    hint_timer_off: "Timer disabled: 0 periodic sends.",
    grp_prefs: "Preferences",
    lbl_hotkey: "Quick shortcut:",
    lbl_language: "Language:",
    chk_osd: "Show on-screen indicator (OSD) for Fn Lock",
    chk_caps_osd: "Show on-screen indicator (OSD) for Caps Lock",
    osd_caps_on: "Caps Lock On",
    osd_caps_off: "Caps Lock Off",
    chk_startup: "Start automatically with Windows (in background)",
    hotkey_none: "Disabled",
    lang_auto: "Auto (System)",
    btn_apply: "Apply now",
    btn_hide: "Hide to tray",
    btn_exit: "Exit",
    tray_open: "Open settings",
    tray_apply: "Apply now",
    tray_toggle_fn: "Fn Lock enabled (F1 - F12)",
    tray_exit: "Exit",
    tip_on: "K380FnLockR: F1-F12",
    tip_off: "K380FnLockR: Media keys",
    tip_disconnected: "K380FnLockR: Keyboard not detected",
    status_starting: "Status: starting...",
    hotkey_register_failed: "Could not register shortcut (already in use).",
};

pub fn texts(lang: Lang) -> &'static Texts {
    match lang {
        Lang::Es => &ES,
        Lang::En => &EN,
    }
}

pub fn fmt_periodic_hint(lang: Lang, secs: u32) -> String {
    match lang {
        Lang::Es => {
            if secs >= 60 {
                let mins = (secs as f64 / 60.0 * 10.0).round() / 10.0;
                format!("Se reaplicará cada {} s (~{:.1} min).", secs, mins)
            } else {
                format!("Se reaplicará cada {} segundos.", secs)
            }
        }
        Lang::En => {
            if secs >= 60 {
                let mins = (secs as f64 / 60.0 * 10.0).round() / 10.0;
                format!("Will reapply every {} s (~{:.1} min).", secs, mins)
            } else {
                format!("Will reapply every {} seconds.", secs)
            }
        }
    }
}

pub fn fmt_apply_confirmed(lang: Lang, enabled: bool, now: &str) -> String {
    match (lang, enabled) {
        (Lang::Es, true) => format!("Fn Lock activado (F1-F12) confirmado a las {}", now),
        (Lang::Es, false) => format!("Fn Lock desactivado (multimedia) confirmado a las {}", now),
        (Lang::En, true) => format!("Fn Lock enabled (F1-F12) confirmed at {}", now),
        (Lang::En, false) => format!("Fn Lock disabled (media keys) confirmed at {}", now),
    }
}

pub fn fmt_apply_unconfirmed(lang: Lang, enabled: bool, now: &str) -> String {
    match (lang, enabled) {
        (Lang::Es, true) => format!(
            "Fn Lock activado (enviado sin confirmación) a las {}",
            now
        ),
        (Lang::Es, false) => format!(
            "Fn Lock desactivado (enviado sin confirmación) a las {}",
            now
        ),
        (Lang::En, true) => format!("Fn Lock enabled (sent without ACK) at {}", now),
        (Lang::En, false) => format!("Fn Lock disabled (sent without ACK) at {}", now),
    }
}

pub fn fmt_apply_rejected(lang: Lang, err_code: u8) -> String {
    match lang {
        Lang::Es => format!(
            "El teclado rechazó el comando HID++ (error 0x{:02X}).",
            err_code
        ),
        Lang::En => format!("Keyboard rejected HID++ command (error 0x{:02X}).", err_code),
    }
}

pub fn fmt_apply_suspended(lang: Lang) -> String {
    match lang {
        Lang::Es => {
            "Se detectó el K380, pero no aceptó el comando (puede estar suspendido).".to_string()
        }
        Lang::En => {
            "K380 detected, but it did not accept the command (it may be asleep).".to_string()
        }
    }
}

pub fn fmt_apply_not_found(lang: Lang) -> String {
    match lang {
        Lang::Es => "Teclado Logitech K380 no detectado o desconectado.".to_string(),
        Lang::En => "Logitech K380 keyboard not detected or disconnected.".to_string(),
    }
}

pub fn fmt_apply_enum_error(lang: Lang) -> String {
    match lang {
        Lang::Es => "No se pudo enumerar los dispositivos HID.".to_string(),
        Lang::En => "Could not enumerate HID devices.".to_string(),
    }
}
