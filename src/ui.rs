use std::ffi::c_void;
use std::mem::{size_of, size_of_val, zeroed};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

use crate::hid::{apply_fn_lock, format_apply_status, ApplyResult, ApplyStatus};
use crate::i18n::{
    fmt_periodic_hint, resolve_lang, texts, Lang, LangPref, HOTKEY_CTRL_WIN_ALT_F,
    HOTKEY_WIN_ALT_ESC, HOTKEY_WIN_ALT_F, LANG_EN_LABEL, LANG_ES_LABEL,
};
use crate::osd::OsdWindow;
use crate::settings::{
    is_startup_enabled, set_startup_enabled, AppSettings, HotkeyPreset, MAX_INTERVAL_SECONDS,
    MIN_INTERVAL_SECONDS,
};
use crate::win32::{
    enable_high_dpi, get_window_dpi, hiword, init_common_controls, is_caps_lock_on, loword, rgb,
    to_wide, AdjustWindowRectEx, AppendMenuW, CloseHandle, CreateDIBSection, CreateEventW,
    CreateFontW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DeleteObject, DestroyIcon, DestroyMenu, DestroyWindow, DispatchMessageW, EnableWindow,
    GetCursorPos, GetDC, GetDIBits, GetIconInfo, GetMessageW, GetModuleHandleW, GetObjectW,
    GetRawInputData, GetSysColor, GetSysColorBrush, GetSystemMetrics, GetTextExtentPoint32W,
    GetWindowLongPtrW, GetWindowTextW, HidD_GetHidGuid, InvalidateRect, IsDialogMessageW,
    IsIconic, KillTimer, LoadCursorW, LoadImageW, MoveWindow, PostMessageW, PostQuitMessage,
    RegisterClassExW, RegisterDeviceNotificationW, RegisterHotKey, RegisterRawInputDevices,
    ReleaseDC, SelectObject, SendMessageW, SetBkMode, SetEvent, SetForegroundWindow,
    SetMenuDefaultItem, SetTextColor, SetTimer, SetWindowLongPtrW, SetWindowPos, SetWindowTextW,
    Shell_NotifyIconW, ShowWindow, TrackPopupMenu, TranslateMessage, UnregisterDeviceNotification,
    UnregisterHotKey, UpdateWindow, WTSRegisterSessionNotification,
    WTSUnRegisterSessionNotification, WaitForSingleObject, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, BM_GETCHECK, BM_SETCHECK, BN_CLICKED, BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON,
    BS_DEFPUSHBUTTON, BS_GROUPBOX, BS_PUSHBUTTON, BST_CHECKED, BST_UNCHECKED, CBN_SELCHANGE,
    CBS_DROPDOWNLIST, CBS_HASSTRINGS, CB_ADDSTRING, CB_GETCURSEL, CB_RESETCONTENT, CB_SETCURSEL,
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, COLORREF, COLOR_BTNFACE, COLOR_GRAYTEXT,
    DBT_DEVICEARRIVAL, DBT_DEVNODES_CHANGED, DBT_DEVTYP_DEVICEINTERFACE, DEFAULT_CHARSET,
    DEFAULT_PITCH, DEVICE_NOTIFY_WINDOW_HANDLE, DEV_BROADCAST_DEVICEINTERFACE_W, DIB_RGB_COLORS,
    DWORD, EN_CHANGE, EN_KILLFOCUS, ES_AUTOHSCROLL, ES_NUMBER, ES_RIGHT, FALSE, FW_NORMAL, GUID,
    GWLP_USERDATA, HANDLE, HDEVNOTIFY, HFONT, HICON, HID_USAGE_GENERIC_KEYBOARD,
    HID_USAGE_PAGE_GENERIC, HINSTANCE, HMENU, HRAWINPUT, HWND, HWND_MESSAGE, ICONINFO, IDC_ARROW,
    IMAGE_ICON,
    INFINITE, LPARAM, LRESULT, LR_DEFAULTCOLOR, MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED,
    MSG, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    NOTIFY_FOR_THIS_SESSION, OUT_DEFAULT_PRECIS, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND,
    POINT, RAWINPUTDEVICE, RAWINPUTHEADER, RAWINPUT_KEYBOARD, RECT, RIDEV_INPUTSINK, RIDEV_REMOVE,
    RID_INPUT, RIM_TYPEKEYBOARD, RI_KEY_BREAK, SIZE, SM_CXICON, SM_CXSCREEN, SM_CXSMICON,
    SM_CYICON, SM_CYSCREEN, SM_CYSMICON, SS_LEFT, SWP_NOACTIVATE, SWP_NOZORDER, SW_HIDE,
    SW_RESTORE, SW_SHOWNORMAL, TPM_BOTTOMALIGN, TPM_RIGHTBUTTON, TRANSPARENT, TRUE, UDM_GETPOS32,
    UDM_SETPOS32, UDM_SETRANGE32, UDS_ALIGNRIGHT, UDS_ARROWKEYS, UDS_NOTHOUSANDS, UDS_SETBUDDYINT,
    UINT, VK_CAPITAL, WM_APP, WM_CLOSE, WM_COMMAND, WM_CREATE, WM_CTLCOLORSTATIC, WM_DESTROY,
    WM_DEVICECHANGE, WM_DPICHANGED, WM_HOTKEY, WM_INPUT, WM_LBUTTONDBLCLK, WM_POWERBROADCAST,
    WM_RBUTTONUP, WM_SETFONT, WM_TIMER, WM_WTSSESSION_CHANGE, WNDCLASSEXW, WORD, WPARAM,
    WS_CAPTION, WS_CHILD, WS_EX_CLIENTEDGE, WS_GROUP, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU,
    WS_TABSTOP, WS_VISIBLE, WS_VSCROLL, WTS_SESSION_UNLOCK,
};

const UDM_SETBUDDY: UINT = 0x0400 + 105;

pub const MAIN_WINDOW_CLASS: &str = "K380FnLockR_MainWindow";
const CAPS_SINK_WINDOW_CLASS: &str = "K380FnLockR_CapsInputSink";

// Mensajes privados de la aplicación
const WM_APP_TRAY: UINT = WM_APP + 1;
const WM_APP_SHOW: UINT = WM_APP + 2;
const WM_APP_APPLY_DONE: UINT = WM_APP + 3;
pub const WM_APP_CLI_CMD: UINT = WM_APP + 4;
const WM_APP_CAPS_INPUT: UINT = WM_APP + 5;

// Comandos CLI hacia la instancia residente
pub const CLI_APPLY_ONCE: WPARAM = 1;
pub const CLI_TOGGLE: WPARAM = 2;
pub const CLI_ON: WPARAM = 3;
pub const CLI_OFF: WPARAM = 4;

// IDs de temporizadores y hotkey
const TIMER_PERIODIC: usize = 1;
const TIMER_DEBOUNCE: usize = 2;
const TIMER_RETRY: usize = 3;
const TIMER_CAPS_CHECK: usize = 4;
const TIMER_CAPS_POLL: usize = 5;
const CAPS_CHECK_DELAY_MS: UINT = 20;
const CAPS_POLL_INTERVAL_MS: UINT = 100;
const HOTKEY_ID: i32 = 1;

// IDs de controles
const ID_RADIO_ON: usize = 101;
const ID_RADIO_OFF: usize = 102;
const ID_CHK_RESUME: usize = 103;
const ID_CHK_PERIODIC: usize = 104;
const ID_EDIT_INTERVAL: usize = 105;
const ID_UPDOWN_INTERVAL: usize = 106;
const ID_CHK_STARTUP: usize = 107;
const ID_BTN_APPLY: usize = 108;
const ID_BTN_HIDE: usize = 109;
const ID_BTN_EXIT: usize = 110;
const ID_COMBO_HOTKEY: usize = 111;
const ID_COMBO_LANG: usize = 112;
const ID_CHK_OSD: usize = 113;
const ID_CHK_CAPS_OSD: usize = 114;

// IDs del menú contextual de la bandeja
const ID_TRAY_OPEN: usize = 201;
const ID_TRAY_APPLY: usize = 202;
const ID_TRAY_TOGGLE_FN: usize = 203;
const ID_TRAY_EXIT: usize = 204;

const TRAY_ICON_ID: UINT = 1;

enum StatusDisplay {
    Starting,
    HotkeyRegisterFailed,
    Apply {
        status: ApplyStatus,
        fn_lock_enabled: bool,
        timestamp: String,
    },
}

struct ApplyOutcome {
    status: ApplyStatus,
    ok: bool,
    timestamp: String,
    fn_lock_enabled: bool,
    allow_retry: bool,
}

struct AppState {
    hwnd: HWND,
    hinstance: HINSTANCE,
    settings: AppSettings,
    lang: Lang,
    dpi: u32,
    font: HFONT,
    icon_big: HICON,
    icon_small_on: HICON,
    icon_small_off: HICON,
    osd: OsdWindow,
    allow_close: bool,
    loading_ui: bool,
    retry_pending: bool,
    pending_reapply: bool,
    last_connected: Option<bool>,
    last_status: StatusDisplay,
    status_color: COLORREF,
    hid_notify: HDEVNOTIFY,
    wts_registered: bool,
    caps_sink_hwnd: HWND,
    raw_input_registered: bool,
    caps_key_down: bool,
    last_caps_lock_on: bool,
    apply_in_progress: Arc<AtomicBool>,
    show_event: HANDLE,
    exiting: Arc<AtomicBool>,

    // Controles
    grp_mode: HWND,
    radio_on: HWND,
    radio_off: HWND,
    grp_auto: HWND,
    chk_resume: HWND,
    chk_periodic: HWND,
    edit_interval: HWND,
    updown_interval: HWND,
    lbl_seconds: HWND,
    lbl_hint: HWND,
    grp_prefs: HWND,
    lbl_hotkey: HWND,
    combo_hotkey: HWND,
    lbl_lang: HWND,
    combo_lang: HWND,
    chk_osd: HWND,
    chk_caps_osd: HWND,
    chk_startup: HWND,
    lbl_status: HWND,
    btn_apply: HWND,
    btn_hide: HWND,
    btn_exit: HWND,
}

impl AppState {
    fn scale(&self, px: i32) -> i32 {
        ((px as f32) * (self.dpi as f32) / 96.0).round() as i32
    }

    fn current_tray_icon(&self) -> HICON {
        if self.settings.fn_lock_enabled || self.icon_small_off.is_null() {
            self.icon_small_on
        } else {
            self.icon_small_off
        }
    }

    fn current_tooltip(&self) -> &'static str {
        let t = texts(self.lang);
        match self.last_connected {
            Some(false) => t.tip_disconnected,
            _ => {
                if self.settings.fn_lock_enabled {
                    t.tip_on
                } else {
                    t.tip_off
                }
            }
        }
    }

    fn create_ui_font(&self) -> HFONT {
        let height = -((9.5 * (self.dpi as f32) / 72.0).round() as i32);
        let face = to_wide("Segoe UI");
        unsafe {
            CreateFontW(
                height,
                0,
                0,
                0,
                FW_NORMAL,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                DEFAULT_PITCH,
                face.as_ptr(),
            )
        }
    }

    fn all_controls(&self) -> [HWND; 22] {
        [
            self.grp_mode,
            self.radio_on,
            self.radio_off,
            self.grp_auto,
            self.chk_resume,
            self.chk_periodic,
            self.edit_interval,
            self.updown_interval,
            self.lbl_seconds,
            self.lbl_hint,
            self.grp_prefs,
            self.lbl_hotkey,
            self.combo_hotkey,
            self.lbl_lang,
            self.combo_lang,
            self.chk_osd,
            self.chk_caps_osd,
            self.chk_startup,
            self.lbl_status,
            self.btn_apply,
            self.btn_hide,
            self.btn_exit,
        ]
    }

    fn apply_font_to_controls(&self) {
        for &ctrl in &self.all_controls() {
            if !ctrl.is_null() {
                unsafe {
                    SendMessageW(ctrl, WM_SETFONT, self.font as WPARAM, TRUE as LPARAM);
                }
            }
        }
    }

    fn create_controls(&mut self) {
        let t = texts(self.lang);
        let btn_cls = to_wide("BUTTON");
        let static_cls = to_wide("STATIC");
        let edit_cls = to_wide("EDIT");
        let combo_cls = to_wide("COMBOBOX");
        let updown_cls = to_wide("msctls_updown32");

        unsafe {
            self.grp_mode = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.grp_mode).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_GROUPBOX,
                0, 0, 10, 10,
                self.hwnd,
                ptr::null_mut(),
                self.hinstance,
                ptr::null_mut(),
            );

            self.radio_on = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.radio_on).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_GROUP | BS_AUTORADIOBUTTON,
                0, 0, 10, 10,
                self.hwnd,
                ID_RADIO_ON as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            self.radio_off = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.radio_off).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTORADIOBUTTON,
                0, 0, 10, 10,
                self.hwnd,
                ID_RADIO_OFF as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            self.grp_auto = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.grp_auto).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_GROUPBOX,
                0, 0, 10, 10,
                self.hwnd,
                ptr::null_mut(),
                self.hinstance,
                ptr::null_mut(),
            );

            self.chk_resume = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.chk_resume).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_GROUP | BS_AUTOCHECKBOX,
                0, 0, 10, 10,
                self.hwnd,
                ID_CHK_RESUME as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            self.chk_periodic = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.chk_periodic).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                0, 0, 10, 10,
                self.hwnd,
                ID_CHK_PERIODIC as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            self.edit_interval = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                to_wide("300").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_NUMBER | ES_RIGHT | ES_AUTOHSCROLL,
                0, 0, 10, 10,
                self.hwnd,
                ID_EDIT_INTERVAL as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            self.updown_interval = CreateWindowExW(
                0,
                updown_cls.as_ptr(),
                ptr::null(),
                WS_CHILD
                    | WS_VISIBLE
                    | UDS_SETBUDDYINT
                    | UDS_ALIGNRIGHT
                    | UDS_ARROWKEYS
                    | UDS_NOTHOUSANDS,
                0, 0, 10, 10,
                self.hwnd,
                ID_UPDOWN_INTERVAL as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            SendMessageW(
                self.updown_interval,
                UDM_SETRANGE32,
                MIN_INTERVAL_SECONDS as WPARAM,
                MAX_INTERVAL_SECONDS as LPARAM,
            );

            self.lbl_seconds = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide(t.lbl_seconds).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                0, 0, 10, 10,
                self.hwnd,
                ptr::null_mut(),
                self.hinstance,
                ptr::null_mut(),
            );

            self.lbl_hint = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide(t.hint_timer_off).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                0, 0, 10, 10,
                self.hwnd,
                ptr::null_mut(),
                self.hinstance,
                ptr::null_mut(),
            );

            self.grp_prefs = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.grp_prefs).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_GROUPBOX,
                0, 0, 10, 10,
                self.hwnd,
                ptr::null_mut(),
                self.hinstance,
                ptr::null_mut(),
            );

            self.lbl_hotkey = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide(t.lbl_hotkey).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                0, 0, 10, 10,
                self.hwnd,
                ptr::null_mut(),
                self.hinstance,
                ptr::null_mut(),
            );

            self.combo_hotkey = CreateWindowExW(
                0,
                combo_cls.as_ptr(),
                ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST | CBS_HASSTRINGS,
                0, 0, 10, 10,
                self.hwnd,
                ID_COMBO_HOTKEY as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            self.lbl_lang = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide(t.lbl_language).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                0, 0, 10, 10,
                self.hwnd,
                ptr::null_mut(),
                self.hinstance,
                ptr::null_mut(),
            );

            self.combo_lang = CreateWindowExW(
                0,
                combo_cls.as_ptr(),
                ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST | CBS_HASSTRINGS,
                0, 0, 10, 10,
                self.hwnd,
                ID_COMBO_LANG as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            self.chk_osd = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.chk_osd).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                0, 0, 10, 10,
                self.hwnd,
                ID_CHK_OSD as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            self.chk_caps_osd = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.chk_caps_osd).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                0, 0, 10, 10,
                self.hwnd,
                ID_CHK_CAPS_OSD as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            self.chk_startup = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.chk_startup).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                0, 0, 10, 10,
                self.hwnd,
                ID_CHK_STARTUP as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            self.lbl_status = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide(t.status_starting).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                0, 0, 10, 10,
                self.hwnd,
                ptr::null_mut(),
                self.hinstance,
                ptr::null_mut(),
            );

            self.btn_apply = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.btn_apply).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON,
                0, 0, 10, 10,
                self.hwnd,
                ID_BTN_APPLY as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            self.btn_hide = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.btn_hide).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                0, 0, 10, 10,
                self.hwnd,
                ID_BTN_HIDE as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );

            self.btn_exit = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(t.btn_exit).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                0, 0, 10, 10,
                self.hwnd,
                ID_BTN_EXIT as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );
        }

        self.apply_font_to_controls();
        self.populate_combos();
    }

    fn populate_combos(&self) {
        let t = texts(self.lang);
        unsafe {
            SendMessageW(self.combo_hotkey, CB_RESETCONTENT, 0, 0);
            for item in [
                t.hotkey_none,
                HOTKEY_WIN_ALT_ESC,
                HOTKEY_WIN_ALT_F,
                HOTKEY_CTRL_WIN_ALT_F,
            ] {
                let wide = to_wide(item);
                SendMessageW(self.combo_hotkey, CB_ADDSTRING, 0, wide.as_ptr() as LPARAM);
            }
            SendMessageW(
                self.combo_hotkey,
                CB_SETCURSEL,
                self.settings.hotkey_preset.to_index(),
                0,
            );

            SendMessageW(self.combo_lang, CB_RESETCONTENT, 0, 0);
            for item in [t.lang_auto, LANG_ES_LABEL, LANG_EN_LABEL] {
                let wide = to_wide(item);
                SendMessageW(self.combo_lang, CB_ADDSTRING, 0, wide.as_ptr() as LPARAM);
            }
            SendMessageW(
                self.combo_lang,
                CB_SETCURSEL,
                self.settings.language.to_index(),
                0,
            );
        }
    }

    fn apply_language(&mut self) {
        self.lang = resolve_lang(self.settings.language);
        let t = texts(self.lang);

        self.loading_ui = true;
        unsafe {
            SetWindowTextW(self.grp_mode, to_wide(t.grp_mode).as_ptr());
            SetWindowTextW(self.radio_on, to_wide(t.radio_on).as_ptr());
            SetWindowTextW(self.radio_off, to_wide(t.radio_off).as_ptr());
            SetWindowTextW(self.grp_auto, to_wide(t.grp_auto).as_ptr());
            SetWindowTextW(self.chk_resume, to_wide(t.chk_resume).as_ptr());
            SetWindowTextW(self.chk_periodic, to_wide(t.chk_periodic).as_ptr());
            SetWindowTextW(self.lbl_seconds, to_wide(t.lbl_seconds).as_ptr());
            SetWindowTextW(self.grp_prefs, to_wide(t.grp_prefs).as_ptr());
            SetWindowTextW(self.lbl_hotkey, to_wide(t.lbl_hotkey).as_ptr());
            SetWindowTextW(self.lbl_lang, to_wide(t.lbl_language).as_ptr());
            SetWindowTextW(self.chk_osd, to_wide(t.chk_osd).as_ptr());
            SetWindowTextW(self.chk_caps_osd, to_wide(t.chk_caps_osd).as_ptr());
            SetWindowTextW(self.chk_startup, to_wide(t.chk_startup).as_ptr());
            SetWindowTextW(self.btn_apply, to_wide(t.btn_apply).as_ptr());
            SetWindowTextW(self.btn_hide, to_wide(t.btn_hide).as_ptr());
            SetWindowTextW(self.btn_exit, to_wide(t.btn_exit).as_ptr());
        }
        self.populate_combos();
        self.loading_ui = false;

        self.update_timer_and_hints();
        self.render_status();
        self.layout_controls(false);
        self.update_tray_icon_and_tip(self.current_tooltip());
        unsafe {
            InvalidateRect(self.hwnd, ptr::null(), TRUE);
        }
    }

    fn render_status(&self) {
        let text = match &self.last_status {
            StatusDisplay::Starting => texts(self.lang).status_starting.to_string(),
            StatusDisplay::HotkeyRegisterFailed => {
                texts(self.lang).hotkey_register_failed.to_string()
            }
            StatusDisplay::Apply {
                status,
                fn_lock_enabled,
                timestamp,
            } => format_apply_status(*status, *fn_lock_enabled, timestamp, self.lang),
        };
        let wide = to_wide(&text);
        unsafe {
            SetWindowTextW(self.lbl_status, wide.as_ptr());
            InvalidateRect(self.lbl_status, ptr::null(), TRUE);
        }
    }

    fn measure_text(&self, text: &str) -> (i32, i32) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            let hdc = GetDC(self.hwnd);
            if hdc.is_null() {
                return (self.scale(text.len() as i32 * 8), self.scale(18));
            }
            let old = SelectObject(hdc, self.font);
            let mut sz = SIZE::default();
            let _ = GetTextExtentPoint32W(hdc, wide.as_ptr(), wide.len() as i32, &mut sz);
            SelectObject(hdc, old);
            ReleaseDC(self.hwnd, hdc);
            (sz.cx, sz.cy)
        }
    }

    fn layout_controls(&mut self, center_on_screen: bool) {
        let t = texts(self.lang);
        let margin = self.scale(14);
        let pad_x = self.scale(12);
        let grp_top_pad = self.scale(22);
        let grp_bottom_pad = self.scale(12);
        let row_gap = self.scale(8);
        let section_gap = self.scale(10);
        let check_extra = self.scale(26);
        let inline_gap = self.scale(8);

        let (w_r1, h_txt) = self.measure_text(t.radio_on);
        let (w_r2, _) = self.measure_text(t.radio_off);
        let (w_resume, _) = self.measure_text(t.chk_resume);
        let (w_periodic_lbl, _) = self.measure_text(t.chk_periodic);
        let (w_seconds, _) = self.measure_text(t.lbl_seconds);
        let (w_hint, _) = self.measure_text(t.hint_timer_off);
        let (w_lbl_hotkey, _) = self.measure_text(t.lbl_hotkey);
        let (w_lbl_lang, _) = self.measure_text(t.lbl_language);
        let (w_osd, _) = self.measure_text(t.chk_osd);
        let (w_caps_osd, _) = self.measure_text(t.chk_caps_osd);
        let (w_startup, _) = self.measure_text(t.chk_startup);
        let (w_btn_apply_t, _) = self.measure_text(t.btn_apply);
        let (w_btn_hide_t, _) = self.measure_text(t.btn_hide);
        let (w_btn_exit_t, _) = self.measure_text(t.btn_exit);

        let max_hk_item_w = [
            t.hotkey_none,
            HOTKEY_WIN_ALT_ESC,
            HOTKEY_WIN_ALT_F,
            HOTKEY_CTRL_WIN_ALT_F,
        ]
        .into_iter()
        .map(|s| self.measure_text(s).0)
        .max()
        .unwrap_or(self.scale(120));

        let max_lang_item_w = [t.lang_auto, LANG_ES_LABEL, LANG_EN_LABEL]
            .into_iter()
            .map(|s| self.measure_text(s).0)
            .max()
            .unwrap_or(self.scale(120));

        let line_h = h_txt.max(self.scale(18));
        let check_h = line_h + self.scale(4);
        let edit_h = line_h + self.scale(8);
        let combo_drop_h = self.scale(160);
        let btn_h = line_h + self.scale(12);

        let edit_w = self.scale(90);
        let w_periodic_row =
            (w_periodic_lbl + check_extra) + inline_gap + edit_w + inline_gap + w_seconds;

        let prefs_lbl_w = w_lbl_hotkey.max(w_lbl_lang) + self.scale(6);
        let combo_w = max_hk_item_w.max(max_lang_item_w) + self.scale(34);
        let w_prefs_row = prefs_lbl_w + inline_gap + combo_w;

        let btn_apply_w = w_btn_apply_t + self.scale(26);
        let btn_hide_w = w_btn_hide_t + self.scale(26);
        let btn_exit_w = (w_btn_exit_t + self.scale(28)).max(self.scale(78));
        let buttons_min_w = btn_apply_w + btn_hide_w + btn_exit_w + self.scale(32);

        let inner_w = [
            w_r1 + check_extra,
            w_r2 + check_extra,
            w_resume + check_extra,
            w_periodic_row,
            w_hint,
            w_prefs_row,
            w_osd + check_extra,
            w_caps_osd + check_extra,
            w_startup + check_extra,
            buttons_min_w,
        ]
        .into_iter()
        .max()
        .unwrap_or(self.scale(400))
            + self.scale(8);

        let grp_w = inner_w + pad_x * 2;
        let client_w = grp_w + margin * 2;

        let mut y = margin;

        // Grupo 1: Modo de teclas
        let grp_mode_h = grp_top_pad + check_h + row_gap / 2 + check_h + grp_bottom_pad;
        unsafe {
            MoveWindow(self.grp_mode, margin, y, grp_w, grp_mode_h, TRUE);
            MoveWindow(
                self.radio_on,
                margin + pad_x,
                y + grp_top_pad,
                inner_w,
                check_h,
                TRUE,
            );
            MoveWindow(
                self.radio_off,
                margin + pad_x,
                y + grp_top_pad + check_h + row_gap / 2,
                inner_w,
                check_h,
                TRUE,
            );
        }
        y += grp_mode_h + section_gap;

        // Grupo 2: Reaplicación automática
        let grp_auto_h =
            grp_top_pad + check_h + row_gap + edit_h + row_gap + line_h + grp_bottom_pad;
        let row2_y = y + grp_top_pad + check_h + row_gap;
        let chk_periodic_w = w_periodic_lbl + check_extra;
        let edit_x = margin + pad_x + chk_periodic_w + inline_gap;
        let lbl_sec_x = edit_x + edit_w + inline_gap;
        let hint_y = row2_y + edit_h + row_gap;

        unsafe {
            MoveWindow(self.grp_auto, margin, y, grp_w, grp_auto_h, TRUE);
            MoveWindow(
                self.chk_resume,
                margin + pad_x,
                y + grp_top_pad,
                inner_w,
                check_h,
                TRUE,
            );
            MoveWindow(
                self.chk_periodic,
                margin + pad_x,
                row2_y + (edit_h - check_h) / 2,
                chk_periodic_w,
                check_h,
                TRUE,
            );
            MoveWindow(self.edit_interval, edit_x, row2_y, edit_w, edit_h, TRUE);
            // Reasociar el control up-down al EDIT ya dimensionado para que se ajuste a su borde derecho
            SendMessageW(
                self.updown_interval,
                UDM_SETBUDDY,
                self.edit_interval as WPARAM,
                0,
            );
            MoveWindow(
                self.lbl_seconds,
                lbl_sec_x,
                row2_y + (edit_h - line_h) / 2,
                w_seconds + self.scale(6),
                line_h,
                TRUE,
            );
            MoveWindow(self.lbl_hint, margin + pad_x, hint_y, inner_w, line_h, TRUE);
        }
        y += grp_auto_h + section_gap;

        // Grupo 3: Preferencias (atajo global, idioma y OSDs)
        let grp_prefs_h = grp_top_pad
            + edit_h
            + row_gap
            + edit_h
            + row_gap
            + check_h
            + row_gap / 2
            + check_h
            + grp_bottom_pad;
        let pref_r1_y = y + grp_top_pad;
        let pref_r2_y = pref_r1_y + edit_h + row_gap;
        let pref_r3_y = pref_r2_y + edit_h + row_gap;
        let pref_r4_y = pref_r3_y + check_h + row_gap / 2;
        let combo_x = margin + pad_x + prefs_lbl_w + inline_gap;
        let combo_actual_w = combo_w.max(inner_w - prefs_lbl_w - inline_gap);

        unsafe {
            MoveWindow(self.grp_prefs, margin, y, grp_w, grp_prefs_h, TRUE);
            MoveWindow(
                self.lbl_hotkey,
                margin + pad_x,
                pref_r1_y + (edit_h - line_h) / 2,
                prefs_lbl_w,
                line_h,
                TRUE,
            );
            MoveWindow(
                self.combo_hotkey,
                combo_x,
                pref_r1_y,
                combo_actual_w,
                combo_drop_h,
                TRUE,
            );
            MoveWindow(
                self.lbl_lang,
                margin + pad_x,
                pref_r2_y + (edit_h - line_h) / 2,
                prefs_lbl_w,
                line_h,
                TRUE,
            );
            MoveWindow(
                self.combo_lang,
                combo_x,
                pref_r2_y,
                combo_actual_w,
                combo_drop_h,
                TRUE,
            );
            MoveWindow(self.chk_osd, margin + pad_x, pref_r3_y, inner_w, check_h, TRUE);
            MoveWindow(self.chk_caps_osd, margin + pad_x, pref_r4_y, inner_w, check_h, TRUE);
        }
        y += grp_prefs_h + section_gap;

        // Inicio con Windows
        unsafe {
            MoveWindow(self.chk_startup, margin, y, grp_w, check_h, TRUE);
        }
        y += check_h + row_gap;

        // Estado (espacio suficiente incluso para mensajes de advertencia largos)
        let status_h = line_h * 2;
        unsafe {
            MoveWindow(self.lbl_status, margin, y, grp_w, status_h, TRUE);
        }
        y += status_h + row_gap;

        // Barra de botones
        let btn_exit_x = margin + grp_w - btn_exit_w;
        let btn_hide_x = btn_exit_x - inline_gap - btn_hide_w;
        unsafe {
            MoveWindow(self.btn_apply, margin, y, btn_apply_w, btn_h, TRUE);
            MoveWindow(self.btn_hide, btn_hide_x, y, btn_hide_w, btn_h, TRUE);
            MoveWindow(self.btn_exit, btn_exit_x, y, btn_exit_w, btn_h, TRUE);
        }
        y += btn_h + margin;

        // Ajustar tamaño total de la ventana al rectángulo cliente calculado
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: client_w,
            bottom: y,
        };
        unsafe {
            AdjustWindowRectEx(&mut rect, style, FALSE, 0);
            let win_w = rect.right - rect.left;
            let win_h = rect.bottom - rect.top;

            if center_on_screen {
                let scr_w = GetSystemMetrics(SM_CXSCREEN);
                let scr_h = GetSystemMetrics(SM_CYSCREEN);
                let x = ((scr_w - win_w) / 2).max(0);
                let top = ((scr_h - win_h) / 2).max(0);
                SetWindowPos(
                    self.hwnd,
                    ptr::null_mut(),
                    x,
                    top,
                    win_w,
                    win_h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            } else {
                SetWindowPos(
                    self.hwnd,
                    ptr::null_mut(),
                    0,
                    0,
                    win_w,
                    win_h,
                    SWP_NOZORDER | SWP_NOACTIVATE | 0x0002, // SWP_NOMOVE
                );
            }
        }
    }

    fn sync_mode_radios(&mut self) {
        self.loading_ui = true;
        unsafe {
            SendMessageW(
                self.radio_on,
                BM_SETCHECK,
                if self.settings.fn_lock_enabled {
                    BST_CHECKED
                } else {
                    BST_UNCHECKED
                },
                0,
            );
            SendMessageW(
                self.radio_off,
                BM_SETCHECK,
                if self.settings.fn_lock_enabled {
                    BST_UNCHECKED
                } else {
                    BST_CHECKED
                },
                0,
            );
        }
        self.loading_ui = false;
    }

    fn load_settings_into_ui(&mut self) {
        self.loading_ui = true;
        unsafe {
            SendMessageW(
                self.radio_on,
                BM_SETCHECK,
                if self.settings.fn_lock_enabled {
                    BST_CHECKED
                } else {
                    BST_UNCHECKED
                },
                0,
            );
            SendMessageW(
                self.radio_off,
                BM_SETCHECK,
                if self.settings.fn_lock_enabled {
                    BST_UNCHECKED
                } else {
                    BST_CHECKED
                },
                0,
            );
            SendMessageW(
                self.chk_resume,
                BM_SETCHECK,
                if self.settings.reapply_on_resume_and_reconnect {
                    BST_CHECKED
                } else {
                    BST_UNCHECKED
                },
                0,
            );
            SendMessageW(
                self.chk_periodic,
                BM_SETCHECK,
                if self.settings.periodic_enabled {
                    BST_CHECKED
                } else {
                    BST_UNCHECKED
                },
                0,
            );
            SendMessageW(
                self.updown_interval,
                UDM_SETPOS32,
                0,
                self.settings.interval_seconds as LPARAM,
            );
            let interval_text = to_wide(&self.settings.interval_seconds.to_string());
            SetWindowTextW(self.edit_interval, interval_text.as_ptr());

            SendMessageW(
                self.combo_hotkey,
                CB_SETCURSEL,
                self.settings.hotkey_preset.to_index(),
                0,
            );
            SendMessageW(
                self.combo_lang,
                CB_SETCURSEL,
                self.settings.language.to_index(),
                0,
            );
            SendMessageW(
                self.chk_osd,
                BM_SETCHECK,
                if self.settings.show_osd {
                    BST_CHECKED
                } else {
                    BST_UNCHECKED
                },
                0,
            );
            SendMessageW(
                self.chk_caps_osd,
                BM_SETCHECK,
                if self.settings.show_caps_lock_osd {
                    BST_CHECKED
                } else {
                    BST_UNCHECKED
                },
                0,
            );

            let startup = is_startup_enabled();
            SendMessageW(
                self.chk_startup,
                BM_SETCHECK,
                if startup { BST_CHECKED } else { BST_UNCHECKED },
                0,
            );
        }
        self.loading_ui = false;
        self.update_timer_and_hints();
    }

    fn read_interval_from_edit(&self) -> Option<u32> {
        let mut buf = [0u16; 32];
        let len = unsafe { GetWindowTextW(self.edit_interval, buf.as_mut_ptr(), buf.len() as i32) };
        if len <= 0 {
            return None;
        }
        let text = String::from_utf16_lossy(&buf[..len as usize]);
        text.trim().parse::<u32>().ok()
    }

    fn commit_interval(&mut self, normalize_edit: bool) {
        if self.loading_ui {
            return;
        }
        let parsed = self.read_interval_from_edit().unwrap_or_else(|| unsafe {
            SendMessageW(self.updown_interval, UDM_GETPOS32, 0, 0) as u32
        });
        let clamped = parsed.clamp(MIN_INTERVAL_SECONDS, MAX_INTERVAL_SECONDS);

        if normalize_edit && parsed != clamped {
            self.loading_ui = true;
            unsafe {
                SendMessageW(self.updown_interval, UDM_SETPOS32, 0, clamped as LPARAM);
                let txt = to_wide(&clamped.to_string());
                SetWindowTextW(self.edit_interval, txt.as_ptr());
            }
            self.loading_ui = false;
        }

        if self.settings.interval_seconds != clamped {
            self.settings.interval_seconds = clamped;
            self.settings.save();
            self.update_timer_and_hints();
        }
    }

    fn update_timer_and_hints(&self) {
        let periodic = self.settings.periodic_enabled;
        unsafe {
            EnableWindow(self.edit_interval, if periodic { TRUE } else { FALSE });
            EnableWindow(self.updown_interval, if periodic { TRUE } else { FALSE });
        }

        let hint = if periodic {
            let secs = self.settings.interval_seconds;
            unsafe {
                SetTimer(self.hwnd, TIMER_PERIODIC, secs * 1000, ptr::null());
            }
            fmt_periodic_hint(self.lang, secs)
        } else {
            unsafe {
                KillTimer(self.hwnd, TIMER_PERIODIC);
            }
            texts(self.lang).hint_timer_off.to_string()
        };

        let wide = to_wide(&hint);
        unsafe {
            SetWindowTextW(self.lbl_hint, wide.as_ptr());
            InvalidateRect(self.lbl_hint, ptr::null(), TRUE);
        }
    }

    fn register_hotkey(&mut self) {
        unsafe {
            UnregisterHotKey(self.hwnd, HOTKEY_ID);
            if let Some((mods, vk)) = self.settings.hotkey_preset.hotkey_spec() {
                if RegisterHotKey(self.hwnd, HOTKEY_ID, mods, vk) == 0 {
                    self.status_color = rgb(180, 90, 20);
                    self.last_status = StatusDisplay::HotkeyRegisterFailed;
                    self.render_status();
                }
            }
        }
    }

    fn set_fn_lock_state(&mut self, enabled: bool, show_osd: bool) {
        self.settings.fn_lock_enabled = enabled;
        self.settings.save();
        self.sync_mode_radios();
        self.update_tray_icon_and_tip(self.current_tooltip());
        if show_osd && self.settings.show_osd {
            let label = if enabled { "FnLock On" } else { "FnLock Off" };
            self.osd.show(label, enabled);
        }
        self.apply_now_async(false);
    }

    fn sync_caps_lock_monitor(&mut self) {
        let want = self.settings.show_caps_lock_osd;
        self.caps_key_down = false;
        self.last_caps_lock_on = is_caps_lock_on();

        if want {
            if !self.raw_input_registered {
                let target = if !self.caps_sink_hwnd.is_null() {
                    self.caps_sink_hwnd
                } else {
                    self.hwnd
                };
                let rid = RAWINPUTDEVICE {
                    usUsagePage: HID_USAGE_PAGE_GENERIC,
                    usUsage: HID_USAGE_GENERIC_KEYBOARD,
                    dwFlags: RIDEV_INPUTSINK,
                    hwndTarget: target,
                };
                let ok = unsafe {
                    RegisterRawInputDevices(&rid, 1, size_of::<RAWINPUTDEVICE>() as UINT) != 0
                };
                self.raw_input_registered = ok;
            }
            // Respaldo ligero (100 ms) inmune a UIPI cuando una ventana elevada tiene el foco
            unsafe {
                SetTimer(self.hwnd, TIMER_CAPS_POLL, CAPS_POLL_INTERVAL_MS, ptr::null());
            }
        } else {
            self.unregister_caps_lock_monitor();
        }
    }

    fn unregister_caps_lock_monitor(&mut self) {
        if self.raw_input_registered {
            let rid = RAWINPUTDEVICE {
                usUsagePage: HID_USAGE_PAGE_GENERIC,
                usUsage: HID_USAGE_GENERIC_KEYBOARD,
                dwFlags: RIDEV_REMOVE,
                hwndTarget: ptr::null_mut(),
            };
            unsafe {
                let _ = RegisterRawInputDevices(&rid, 1, size_of::<RAWINPUTDEVICE>() as UINT);
            }
            self.raw_input_registered = false;
        }
        self.caps_key_down = false;
        unsafe {
            KillTimer(self.hwnd, TIMER_CAPS_CHECK);
            KillTimer(self.hwnd, TIMER_CAPS_POLL);
        }
    }

    fn handle_caps_input_event(&mut self, is_break: bool) {
        if !self.settings.show_caps_lock_osd {
            return;
        }
        if is_break {
            self.caps_key_down = false;
        } else if !self.caps_key_down || is_caps_lock_on() != self.last_caps_lock_on {
            self.caps_key_down = true;
            unsafe {
                SetTimer(self.hwnd, TIMER_CAPS_CHECK, CAPS_CHECK_DELAY_MS, ptr::null());
            }
        }
    }

    fn check_and_show_caps_lock_osd(&mut self) {
        let caps_on = is_caps_lock_on();
        let changed = caps_on != self.last_caps_lock_on;
        self.last_caps_lock_on = caps_on;
        if self.settings.show_caps_lock_osd && changed {
            let t = texts(self.lang);
            let label = if caps_on {
                t.osd_caps_on
            } else {
                t.osd_caps_off
            };
            self.osd.show(label, caps_on);
        }
    }

    fn apply_now_async(&mut self, allow_retry: bool) {
        if self
            .apply_in_progress
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            self.pending_reapply = true;
            return;
        }

        let flag = Arc::clone(&self.apply_in_progress);
        let target_fn_lock = self.settings.fn_lock_enabled;
        let hwnd_raw = self.hwnd as usize;

        thread::spawn(move || {
            let ApplyResult {
                status,
                ok,
                timestamp,
            } = apply_fn_lock(target_fn_lock);
            flag.store(false, Ordering::SeqCst);

            let outcome = Box::new(ApplyOutcome {
                status,
                ok,
                timestamp,
                fn_lock_enabled: target_fn_lock,
                allow_retry,
            });
            let ptr = Box::into_raw(outcome);
            let posted =
                unsafe { PostMessageW(hwnd_raw as HWND, WM_APP_APPLY_DONE, 0, ptr as LPARAM) };
            if posted == 0 {
                unsafe {
                    drop(Box::from_raw(ptr));
                }
            }
        });
    }

    fn schedule_debounced_apply(&self) {
        unsafe {
            KillTimer(self.hwnd, TIMER_DEBOUNCE);
            SetTimer(self.hwnd, TIMER_DEBOUNCE, 1500, ptr::null());
        }
    }

    fn register_notifications(&mut self) {
        unsafe {
            let mut hid_guid = GUID::default();
            HidD_GetHidGuid(&mut hid_guid);

            let filter = DEV_BROADCAST_DEVICEINTERFACE_W {
                dbcc_size: size_of::<DEV_BROADCAST_DEVICEINTERFACE_W>() as DWORD,
                dbcc_devicetype: DBT_DEVTYP_DEVICEINTERFACE,
                dbcc_reserved: 0,
                dbcc_classguid: hid_guid,
                dbcc_name: [0],
            };
            self.hid_notify = RegisterDeviceNotificationW(
                self.hwnd,
                &filter as *const _ as *const c_void,
                DEVICE_NOTIFY_WINDOW_HANDLE,
            );

            self.wts_registered =
                WTSRegisterSessionNotification(self.hwnd, NOTIFY_FOR_THIS_SESSION) != 0;
        }
    }

    fn add_tray_icon(&self) {
        let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as DWORD;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_ICON_ID;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_APP_TRAY;
        nid.hIcon = self.current_tray_icon();
        write_wide_buf(&mut nid.szTip, self.current_tooltip());

        unsafe {
            Shell_NotifyIconW(NIM_ADD, &nid);
        }
    }

    fn update_tray_icon_and_tip(&self, tip: &str) {
        let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as DWORD;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_ICON_ID;
        nid.uFlags = NIF_ICON | NIF_TIP;
        nid.hIcon = self.current_tray_icon();
        write_wide_buf(&mut nid.szTip, tip);

        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    fn remove_tray_icon(&self) {
        let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as DWORD;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_ICON_ID;
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }

    fn show_tray_menu(&self) {
        let t = texts(self.lang);
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            AppendMenuW(menu, MF_STRING, ID_TRAY_OPEN, to_wide(t.tray_open).as_ptr());
            SetMenuDefaultItem(menu, ID_TRAY_OPEN as UINT, FALSE as UINT);
            AppendMenuW(
                menu,
                MF_STRING,
                ID_TRAY_APPLY,
                to_wide(t.tray_apply).as_ptr(),
            );
            let fn_flags = MF_STRING
                | if self.settings.fn_lock_enabled {
                    MF_CHECKED
                } else {
                    MF_UNCHECKED
                };
            AppendMenuW(
                menu,
                fn_flags,
                ID_TRAY_TOGGLE_FN,
                to_wide(t.tray_toggle_fn).as_ptr(),
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
            AppendMenuW(menu, MF_STRING, ID_TRAY_EXIT, to_wide(t.tray_exit).as_ptr());

            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            SetForegroundWindow(self.hwnd);
            TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
                pt.x,
                pt.y,
                0,
                self.hwnd,
                ptr::null(),
            );
            DestroyMenu(menu);
        }
    }

    fn show_window(&self) {
        unsafe {
            if IsIconic(self.hwnd) != 0 {
                ShowWindow(self.hwnd, SW_RESTORE);
            } else {
                ShowWindow(self.hwnd, SW_SHOWNORMAL);
            }
            SetForegroundWindow(self.hwnd);
            UpdateWindow(self.hwnd);
        }
    }

    fn hide_to_tray(&mut self) {
        self.commit_interval(true);
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    fn exit_app(&mut self) {
        self.commit_interval(true);
        self.allow_close = true;
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}

fn write_wide_buf(dst: &mut [u16], text: &str) {
    dst.fill(0);
    for (i, ch) in text
        .encode_utf16()
        .take(dst.len().saturating_sub(1))
        .enumerate()
    {
        dst[i] = ch;
    }
}

/// Carga el ícono embebido en los recursos del ejecutable (ID 1).
fn load_app_icon(hinstance: HINSTANCE, small: bool) -> HICON {
    unsafe {
        let (cx, cy) = if small {
            (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON))
        } else {
            (GetSystemMetrics(SM_CXICON), GetSystemMetrics(SM_CYICON))
        };
        LoadImageW(
            hinstance,
            1usize as *const u16,
            IMAGE_ICON,
            cx,
            cy,
            LR_DEFAULTCOLOR,
        ) as HICON
    }
}

/// Genera una versión en escala de grises de un `HICON` conservando el canal alfa exacto.
fn make_grayscale_icon(src: HICON) -> HICON {
    if src.is_null() {
        return ptr::null_mut();
    }

    unsafe {
        let mut info = ICONINFO {
            fIcon: FALSE,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: ptr::null_mut(),
            hbmColor: ptr::null_mut(),
        };
        if GetIconInfo(src, &mut info) == 0 {
            return ptr::null_mut();
        }
        if info.hbmColor.is_null() {
            if !info.hbmMask.is_null() {
                DeleteObject(info.hbmMask);
            }
            return ptr::null_mut();
        }

        let mut bmp = BITMAP::default();
        if GetObjectW(
            info.hbmColor,
            size_of::<BITMAP>() as i32,
            &mut bmp as *mut BITMAP as *mut c_void,
        ) == 0
            || bmp.bmWidth <= 0
            || bmp.bmHeight == 0
        {
            DeleteObject(info.hbmColor);
            if !info.hbmMask.is_null() {
                DeleteObject(info.hbmMask);
            }
            return ptr::null_mut();
        }

        let w = bmp.bmWidth;
        let h = bmp.bmHeight.abs();
        let byte_len = (w * h * 4) as usize;
        let mut pixels = vec![0u8; byte_len];

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as DWORD,
                biWidth: w,
                biHeight: -h, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: byte_len as DWORD,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [0],
        };

        let hdc = GetDC(ptr::null_mut());
        if hdc.is_null() {
            DeleteObject(info.hbmColor);
            if !info.hbmMask.is_null() {
                DeleteObject(info.hbmMask);
            }
            return ptr::null_mut();
        }

        let lines = GetDIBits(
            hdc,
            info.hbmColor,
            0,
            h as UINT,
            pixels.as_mut_ptr() as *mut c_void,
            &mut bmi,
            DIB_RGB_COLORS,
        );

        let mut result: HICON = ptr::null_mut();
        if lines > 0 {
            for px in pixels.chunks_exact_mut(4) {
                let b = px[0] as u32;
                let g = px[1] as u32;
                let r = px[2] as u32;
                let a = px[3];
                if a > 0 {
                    let luma = ((299 * r + 587 * g + 114 * b) / 1000) as u8;
                    px[0] = luma;
                    px[1] = luma;
                    px[2] = luma;
                }
            }

            let mut dst_bits: *mut c_void = ptr::null_mut();
            let gray_bmp =
                CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut dst_bits, ptr::null_mut(), 0);
            if !gray_bmp.is_null() && !dst_bits.is_null() {
                ptr::copy_nonoverlapping(pixels.as_ptr(), dst_bits as *mut u8, byte_len);
                let mut new_info = ICONINFO {
                    fIcon: TRUE,
                    xHotspot: 0,
                    yHotspot: 0,
                    hbmMask: info.hbmMask,
                    hbmColor: gray_bmp,
                };
                result = CreateIconIndirect(&mut new_info);
                DeleteObject(gray_bmp);
            }
        }

        ReleaseDC(ptr::null_mut(), hdc);
        DeleteObject(info.hbmColor);
        if !info.hbmMask.is_null() {
            DeleteObject(info.hbmMask);
        }
        result
    }
}

/// Extrae si un evento `WM_INPUT` corresponde a `VK_CAPITAL` y devuelve `Some(is_break)`.
unsafe fn parse_raw_caps_lock(lparam: LPARAM) -> Option<bool> {
    let mut buf = [0u64; 16];
    let mut size = size_of_val(&buf) as UINT;
    let copied = GetRawInputData(
        lparam as HRAWINPUT,
        RID_INPUT,
        buf.as_mut_ptr() as *mut c_void,
        &mut size,
        size_of::<RAWINPUTHEADER>() as UINT,
    );
    if copied != u32::MAX && (copied as usize) >= size_of::<RAWINPUT_KEYBOARD>() {
        let raw = &*(buf.as_ptr() as *const RAWINPUT_KEYBOARD);
        if raw.header.dwType == RIM_TYPEKEYBOARD && raw.keyboard.VKey == VK_CAPITAL as WORD {
            return Some((raw.keyboard.Flags & RI_KEY_BREAK) != 0);
        }
    }
    None
}

unsafe extern "system" fn caps_sink_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_INPUT {
        if let Some(is_break) = parse_raw_caps_lock(lparam) {
            let main_hwnd = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as HWND;
            if !main_hwnd.is_null() {
                PostMessageW(main_hwnd, WM_APP_CAPS_INPUT, is_break as WPARAM, 0);
            }
        }
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn create_caps_sink_window(hinstance: HINSTANCE, main_hwnd: HWND) -> HWND {
    let class_name = to_wide(CAPS_SINK_WINDOW_CLASS);
    let wc = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as UINT,
        style: 0,
        lpfnWndProc: Some(caps_sink_wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinstance,
        hIcon: ptr::null_mut(),
        hCursor: ptr::null_mut(),
        hbrBackground: ptr::null_mut(),
        lpszMenuName: ptr::null(),
        lpszClassName: class_name.as_ptr(),
        hIconSm: ptr::null_mut(),
    };

    unsafe {
        RegisterClassExW(&wc);
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            ptr::null(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            ptr::null_mut(),
            hinstance,
            ptr::null_mut(),
        );
        if !hwnd.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, main_hwnd as isize);
        }
        hwnd
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CREATE {
        return 0;
    }

    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if state_ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *state_ptr;

    match msg {
        WM_COMMAND => {
            let id = loword(wparam) as usize;
            let code = hiword(wparam);

            if state.loading_ui {
                return 0;
            }

            match (id, code) {
                (ID_RADIO_ON, BN_CLICKED) => {
                    if !state.settings.fn_lock_enabled {
                        state.set_fn_lock_state(true, false);
                    }
                    return 0;
                }
                (ID_RADIO_OFF, BN_CLICKED) => {
                    if state.settings.fn_lock_enabled {
                        state.set_fn_lock_state(false, false);
                    }
                    return 0;
                }
                (ID_CHK_RESUME, BN_CLICKED) => {
                    let checked = SendMessageW(state.chk_resume, BM_GETCHECK, 0, 0) as WPARAM
                        == BST_CHECKED;
                    state.settings.reapply_on_resume_and_reconnect = checked;
                    state.settings.save();
                    return 0;
                }
                (ID_CHK_PERIODIC, BN_CLICKED) => {
                    let checked = SendMessageW(state.chk_periodic, BM_GETCHECK, 0, 0) as WPARAM
                        == BST_CHECKED;
                    state.settings.periodic_enabled = checked;
                    state.settings.save();
                    state.update_timer_and_hints();
                    return 0;
                }
                (ID_EDIT_INTERVAL, EN_CHANGE) => {
                    if let Some(val) = state.read_interval_from_edit() {
                        if (MIN_INTERVAL_SECONDS..=MAX_INTERVAL_SECONDS).contains(&val)
                            && state.settings.interval_seconds != val
                        {
                            state.settings.interval_seconds = val;
                            state.settings.save();
                            state.update_timer_and_hints();
                        }
                    }
                    return 0;
                }
                (ID_EDIT_INTERVAL, EN_KILLFOCUS) => {
                    state.commit_interval(true);
                    return 0;
                }
                (ID_COMBO_HOTKEY, CBN_SELCHANGE) => {
                    let idx = SendMessageW(state.combo_hotkey, CB_GETCURSEL, 0, 0);
                    if idx >= 0 {
                        let preset = HotkeyPreset::from_index(idx as usize);
                        if state.settings.hotkey_preset != preset {
                            state.settings.hotkey_preset = preset;
                            state.settings.save();
                            state.register_hotkey();
                        }
                    }
                    return 0;
                }
                (ID_COMBO_LANG, CBN_SELCHANGE) => {
                    let idx = SendMessageW(state.combo_lang, CB_GETCURSEL, 0, 0);
                    if idx >= 0 {
                        let pref = LangPref::from_index(idx as usize);
                        if state.settings.language != pref {
                            state.settings.language = pref;
                            state.settings.save();
                            state.apply_language();
                        }
                    }
                    return 0;
                }
                (ID_CHK_OSD, BN_CLICKED) => {
                    let checked =
                        SendMessageW(state.chk_osd, BM_GETCHECK, 0, 0) as WPARAM == BST_CHECKED;
                    state.settings.show_osd = checked;
                    state.settings.save();
                    return 0;
                }
                (ID_CHK_CAPS_OSD, BN_CLICKED) => {
                    let checked = SendMessageW(state.chk_caps_osd, BM_GETCHECK, 0, 0) as WPARAM
                        == BST_CHECKED;
                    state.settings.show_caps_lock_osd = checked;
                    state.settings.save();
                    state.sync_caps_lock_monitor();
                    return 0;
                }
                (ID_CHK_STARTUP, BN_CLICKED) => {
                    let checked = SendMessageW(state.chk_startup, BM_GETCHECK, 0, 0) as WPARAM
                        == BST_CHECKED;
                    set_startup_enabled(checked);
                    return 0;
                }
                (ID_BTN_APPLY, BN_CLICKED) | (1, BN_CLICKED) => {
                    state.commit_interval(true);
                    state.apply_now_async(false);
                    return 0;
                }
                (ID_BTN_HIDE, BN_CLICKED) | (2, BN_CLICKED) => {
                    state.hide_to_tray();
                    return 0;
                }
                (ID_BTN_EXIT, BN_CLICKED) => {
                    state.exit_app();
                    return 0;
                }
                (ID_TRAY_OPEN, _) => {
                    state.show_window();
                    return 0;
                }
                (ID_TRAY_APPLY, _) => {
                    state.apply_now_async(false);
                    return 0;
                }
                (ID_TRAY_TOGGLE_FN, _) => {
                    let next = !state.settings.fn_lock_enabled;
                    state.set_fn_lock_state(next, true);
                    return 0;
                }
                (ID_TRAY_EXIT, _) => {
                    state.exit_app();
                    return 0;
                }
                _ => {}
            }
        }
        WM_INPUT => {
            if let Some(is_break) = parse_raw_caps_lock(lparam) {
                state.handle_caps_input_event(is_break);
            }
            // DefWindowProcW realiza la limpieza obligatoria de HRAWINPUT
        }
        WM_APP_CAPS_INPUT => {
            state.handle_caps_input_event(wparam != 0);
            return 0;
        }
        WM_HOTKEY => {
            if wparam == HOTKEY_ID as WPARAM {
                let next = !state.settings.fn_lock_enabled;
                state.set_fn_lock_state(next, true);
            }
            return 0;
        }
        WM_TIMER => {
            match wparam {
                TIMER_PERIODIC => {
                    state.apply_now_async(false);
                }
                TIMER_DEBOUNCE => {
                    KillTimer(hwnd, TIMER_DEBOUNCE);
                    state.apply_now_async(true);
                }
                TIMER_RETRY => {
                    KillTimer(hwnd, TIMER_RETRY);
                    state.retry_pending = false;
                    state.apply_now_async(false);
                }
                TIMER_CAPS_CHECK => {
                    KillTimer(hwnd, TIMER_CAPS_CHECK);
                    state.check_and_show_caps_lock_osd();
                }
                TIMER_CAPS_POLL => {
                    state.check_and_show_caps_lock_osd();
                }
                _ => {}
            }
            return 0;
        }
        WM_DEVICECHANGE => {
            if state.settings.reapply_on_resume_and_reconnect
                && (wparam == DBT_DEVICEARRIVAL || wparam == DBT_DEVNODES_CHANGED)
            {
                state.schedule_debounced_apply();
            }
            return 0;
        }
        WM_POWERBROADCAST => {
            if state.settings.reapply_on_resume_and_reconnect
                && (wparam == PBT_APMRESUMEAUTOMATIC || wparam == PBT_APMRESUMESUSPEND)
            {
                state.schedule_debounced_apply();
            }
            return 0;
        }
        WM_WTSSESSION_CHANGE => {
            if wparam == WTS_SESSION_UNLOCK {
                state.last_caps_lock_on = is_caps_lock_on();
                if state.settings.reapply_on_resume_and_reconnect {
                    state.schedule_debounced_apply();
                }
            }
            return 0;
        }
        WM_DPICHANGED => {
            let new_dpi = hiword(wparam) as u32;
            if new_dpi >= 96 && new_dpi != state.dpi {
                state.dpi = new_dpi;
                let old_font = state.font;
                state.font = state.create_ui_font();
                state.apply_font_to_controls();
                if !old_font.is_null() {
                    DeleteObject(old_font);
                }
                state.layout_controls(false);
            }
            return 0;
        }
        WM_CTLCOLORSTATIC => {
            let hdc = wparam as crate::win32::HDC;
            let ctrl = lparam as HWND;
            if ctrl == state.lbl_status {
                SetTextColor(hdc, state.status_color);
                SetBkMode(hdc, TRANSPARENT);
                return GetSysColorBrush(COLOR_BTNFACE) as LRESULT;
            } else if ctrl == state.lbl_hint {
                SetTextColor(hdc, GetSysColor(COLOR_GRAYTEXT));
                SetBkMode(hdc, TRANSPARENT);
                return GetSysColorBrush(COLOR_BTNFACE) as LRESULT;
            }
        }
        WM_APP_TRAY => {
            let ev = loword(lparam as usize) as UINT;
            if ev == WM_LBUTTONDBLCLK {
                state.show_window();
            } else if ev == WM_RBUTTONUP || ev == crate::win32::WM_CONTEXTMENU {
                state.show_tray_menu();
            }
            return 0;
        }
        WM_APP_SHOW => {
            state.show_window();
            return 0;
        }
        WM_APP_CLI_CMD => {
            match wparam {
                CLI_APPLY_ONCE => {
                    state.apply_now_async(false);
                    return 1;
                }
                CLI_TOGGLE => {
                    let next = !state.settings.fn_lock_enabled;
                    state.set_fn_lock_state(next, true);
                    return 1;
                }
                CLI_ON => {
                    state.set_fn_lock_state(true, true);
                    return 1;
                }
                CLI_OFF => {
                    state.set_fn_lock_state(false, true);
                    return 1;
                }
                _ => return 0,
            }
        }
        WM_APP_APPLY_DONE => {
            let outcome = Box::from_raw(lparam as *mut ApplyOutcome);
            state.status_color = match outcome.status {
                ApplyStatus::Confirmed => rgb(24, 120, 56),
                ApplyStatus::Unconfirmed => rgb(155, 105, 20),
                _ => rgb(180, 90, 20),
            };
            state.last_status = StatusDisplay::Apply {
                status: outcome.status,
                fn_lock_enabled: outcome.fn_lock_enabled,
                timestamp: outcome.timestamp,
            };
            state.render_status();

            state.last_connected = Some(outcome.ok);
            let t = texts(state.lang);
            let tip = if outcome.ok {
                if outcome.fn_lock_enabled {
                    t.tip_on
                } else {
                    t.tip_off
                }
            } else {
                t.tip_disconnected
            };
            state.update_tray_icon_and_tip(tip);

            if outcome.status == ApplyStatus::Confirmed {
                KillTimer(hwnd, TIMER_RETRY);
                state.retry_pending = false;
            } else if outcome.allow_retry && !state.retry_pending {
                state.retry_pending = true;
                KillTimer(hwnd, TIMER_RETRY);
                SetTimer(hwnd, TIMER_RETRY, 3500, ptr::null());
            }

            if state.pending_reapply {
                state.pending_reapply = false;
                state.apply_now_async(false);
            }
            return 0;
        }
        WM_CLOSE => {
            if !state.allow_close {
                state.hide_to_tray();
                return 0;
            }
            DestroyWindow(hwnd);
            return 0;
        }
        WM_DESTROY => {
            state.exiting.store(true, Ordering::SeqCst);
            if !state.show_event.is_null() {
                SetEvent(state.show_event);
            }

            UnregisterHotKey(hwnd, HOTKEY_ID);
            state.unregister_caps_lock_monitor();
            if !state.caps_sink_hwnd.is_null() {
                DestroyWindow(state.caps_sink_hwnd);
                state.caps_sink_hwnd = ptr::null_mut();
            }
            KillTimer(hwnd, TIMER_PERIODIC);
            KillTimer(hwnd, TIMER_DEBOUNCE);
            KillTimer(hwnd, TIMER_RETRY);

            state.osd.destroy();
            state.remove_tray_icon();

            if !state.hid_notify.is_null() {
                UnregisterDeviceNotification(state.hid_notify);
                state.hid_notify = ptr::null_mut();
            }
            if state.wts_registered {
                WTSUnRegisterSessionNotification(hwnd);
                state.wts_registered = false;
            }
            if !state.font.is_null() {
                DeleteObject(state.font);
                state.font = ptr::null_mut();
            }
            if !state.icon_big.is_null() {
                DestroyIcon(state.icon_big);
                state.icon_big = ptr::null_mut();
            }
            if !state.icon_small_on.is_null() {
                DestroyIcon(state.icon_small_on);
                state.icon_small_on = ptr::null_mut();
            }
            if !state.icon_small_off.is_null() {
                DestroyIcon(state.icon_small_off);
                state.icon_small_off = ptr::null_mut();
            }

            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(state_ptr));
            PostQuitMessage(0);
            return 0;
        }
        _ => {}
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

pub fn run_app(start_minimized: bool, show_event_name: &str) {
    enable_high_dpi();
    init_common_controls();

    let hinstance = unsafe { GetModuleHandleW(ptr::null()) };
    let class_name = to_wide(MAIN_WINDOW_CLASS);
    let icon_big = load_app_icon(hinstance, false);
    let icon_small_on = load_app_icon(hinstance, true);
    let icon_small_off = make_grayscale_icon(icon_small_on);

    let wc = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as UINT,
        style: 0,
        lpfnWndProc: Some(wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinstance,
        hIcon: icon_big,
        hCursor: unsafe { LoadCursorW(ptr::null_mut(), IDC_ARROW as *const u16) },
        hbrBackground: (COLOR_BTNFACE + 1) as usize as crate::win32::HBRUSH,
        lpszMenuName: ptr::null(),
        lpszClassName: class_name.as_ptr(),
        hIconSm: icon_small_on,
    };

    unsafe {
        RegisterClassExW(&wc);
    }

    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            to_wide("K380FnLockR").as_ptr(),
            style,
            100,
            100,
            480,
            420,
            ptr::null_mut(),
            ptr::null_mut(),
            hinstance,
            ptr::null_mut(),
        )
    };

    if hwnd.is_null() {
        if !icon_big.is_null() {
            unsafe { DestroyIcon(icon_big) };
        }
        if !icon_small_on.is_null() {
            unsafe { DestroyIcon(icon_small_on) };
        }
        if !icon_small_off.is_null() {
            unsafe { DestroyIcon(icon_small_off) };
        }
        return;
    }

    let settings = AppSettings::load();
    let lang = resolve_lang(settings.language);
    let dpi = get_window_dpi(hwnd);
    let osd = OsdWindow::new(hinstance);
    let caps_sink_hwnd = create_caps_sink_window(hinstance, hwnd);
    let show_event_wide = to_wide(show_event_name);
    let show_event =
        unsafe { CreateEventW(ptr::null_mut(), FALSE, FALSE, show_event_wide.as_ptr()) };
    let exiting = Arc::new(AtomicBool::new(false));

    let mut state = Box::new(AppState {
        hwnd,
        hinstance,
        settings,
        lang,
        dpi,
        font: ptr::null_mut(),
        icon_big,
        icon_small_on,
        icon_small_off,
        osd,
        allow_close: false,
        loading_ui: false,
        retry_pending: false,
        pending_reapply: false,
        last_connected: None,
        last_status: StatusDisplay::Starting,
        status_color: rgb(40, 90, 160),
        hid_notify: ptr::null_mut(),
        wts_registered: false,
        caps_sink_hwnd,
        raw_input_registered: false,
        caps_key_down: false,
        last_caps_lock_on: is_caps_lock_on(),
        apply_in_progress: Arc::new(AtomicBool::new(false)),
        show_event,
        exiting: Arc::clone(&exiting),
        grp_mode: ptr::null_mut(),
        radio_on: ptr::null_mut(),
        radio_off: ptr::null_mut(),
        grp_auto: ptr::null_mut(),
        chk_resume: ptr::null_mut(),
        chk_periodic: ptr::null_mut(),
        edit_interval: ptr::null_mut(),
        updown_interval: ptr::null_mut(),
        lbl_seconds: ptr::null_mut(),
        lbl_hint: ptr::null_mut(),
        grp_prefs: ptr::null_mut(),
        lbl_hotkey: ptr::null_mut(),
        combo_hotkey: ptr::null_mut(),
        lbl_lang: ptr::null_mut(),
        combo_lang: ptr::null_mut(),
        chk_osd: ptr::null_mut(),
        chk_caps_osd: ptr::null_mut(),
        chk_startup: ptr::null_mut(),
        lbl_status: ptr::null_mut(),
        btn_apply: ptr::null_mut(),
        btn_hide: ptr::null_mut(),
        btn_exit: ptr::null_mut(),
    });

    state.font = state.create_ui_font();
    state.create_controls();
    state.layout_controls(true);
    state.load_settings_into_ui();
    state.register_notifications();
    state.register_hotkey();
    state.sync_caps_lock_monitor();
    state.add_tray_icon();

    // Hilo ligero para traer la ventana al frente si se abre una segunda instancia
    let listener_handle = if !show_event.is_null() {
        let ev_raw = show_event as usize;
        let hwnd_raw = hwnd as usize;
        let exit_flag = Arc::clone(&exiting);
        Some(thread::spawn(move || loop {
            unsafe {
                WaitForSingleObject(ev_raw as HANDLE, INFINITE);
            }
            if exit_flag.load(Ordering::SeqCst) {
                break;
            }
            unsafe {
                PostMessageW(hwnd_raw as HWND, WM_APP_SHOW, 0, 0);
            }
        }))
    } else {
        None
    };

    let state_ptr = Box::into_raw(state);
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
        (*state_ptr).apply_now_async(false);

        if !start_minimized {
            ShowWindow(hwnd, SW_SHOWNORMAL);
            UpdateWindow(hwnd);
        }

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            if IsDialogMessageW(hwnd, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        if let Some(h) = listener_handle {
            let _ = h.join();
        }
        if !show_event.is_null() {
            CloseHandle(show_event);
        }
    }
}
