use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

use crate::hid::{apply_fn_lock, ApplyResult};
use crate::settings::{
    is_startup_enabled, set_startup_enabled, AppSettings, MAX_INTERVAL_SECONDS,
    MIN_INTERVAL_SECONDS,
};
use crate::win32::{
    enable_high_dpi, get_window_dpi, hiword, init_common_controls, loword, rgb, to_wide,
    AdjustWindowRectEx, AppendMenuW, CloseHandle, CreateEventW, CreateFontW, CreatePopupMenu,
    CreateWindowExW, DefWindowProcW, DeleteObject, DestroyIcon, DestroyMenu, DestroyWindow,
    DispatchMessageW, EnableWindow, GetCursorPos, GetDC, GetMessageW, GetModuleHandleW,
    GetSysColor, GetSysColorBrush, GetSystemMetrics, GetTextExtentPoint32W, GetWindowLongPtrW,
    GetWindowTextW, HidD_GetHidGuid, InvalidateRect, IsDialogMessageW, IsIconic, KillTimer,
    LoadCursorW, LoadImageW, MoveWindow, PostMessageW, PostQuitMessage, RegisterClassExW,
    RegisterDeviceNotificationW, ReleaseDC, SelectObject, SendMessageW, SetBkMode, SetEvent,
    SetForegroundWindow, SetMenuDefaultItem, SetTextColor, SetTimer, SetWindowLongPtrW,
    SetWindowPos, SetWindowTextW, Shell_NotifyIconW, ShowWindow, TrackPopupMenu, TranslateMessage,
    UnregisterDeviceNotification, UpdateWindow, WTSRegisterSessionNotification,
    WTSUnRegisterSessionNotification, WaitForSingleObject, BM_GETCHECK, BM_SETCHECK, BN_CLICKED,
    BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON, BS_DEFPUSHBUTTON, BS_GROUPBOX, BS_PUSHBUTTON,
    BST_CHECKED, BST_UNCHECKED, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, COLORREF, COLOR_BTNFACE,
    COLOR_GRAYTEXT, DBT_DEVICEARRIVAL, DBT_DEVNODES_CHANGED, DBT_DEVTYP_DEVICEINTERFACE,
    DEFAULT_CHARSET, DEFAULT_PITCH, DEVICE_NOTIFY_WINDOW_HANDLE, DEV_BROADCAST_DEVICEINTERFACE_W,
    DWORD, EN_CHANGE, EN_KILLFOCUS, ES_AUTOHSCROLL, ES_NUMBER, ES_RIGHT, FALSE, FW_NORMAL, GUID,
    GWLP_USERDATA, HANDLE, HDEVNOTIFY, HFONT, HICON, HINSTANCE, HMENU, HWND, IDC_ARROW, IMAGE_ICON,
    INFINITE, LPARAM, LRESULT, LR_DEFAULTCOLOR, MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED,
    MSG, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    NOTIFY_FOR_THIS_SESSION, OUT_DEFAULT_PRECIS, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND,
    POINT, RECT, SIZE, SM_CXICON, SM_CXSCREEN, SM_CXSMICON, SM_CYICON, SM_CYSCREEN, SM_CYSMICON,
    SS_LEFT, SWP_NOACTIVATE, SWP_NOZORDER, SW_HIDE, SW_RESTORE, SW_SHOWNORMAL, TPM_BOTTOMALIGN,
    TPM_RIGHTBUTTON, TRANSPARENT, TRUE, UDM_GETPOS32, UDM_SETPOS32, UDM_SETRANGE32, UDS_ALIGNRIGHT,
    UDS_ARROWKEYS, UDS_NOTHOUSANDS, UDS_SETBUDDYINT, UINT, WM_APP, WM_CLOSE, WM_COMMAND, WM_CREATE,
    WM_CTLCOLORSTATIC, WM_DESTROY, WM_DEVICECHANGE, WM_DPICHANGED, WM_LBUTTONDBLCLK,
    WM_POWERBROADCAST, WM_RBUTTONUP, WM_SETFONT, WM_TIMER, WM_WTSSESSION_CHANGE, WNDCLASSEXW,
    WPARAM, WS_CAPTION, WS_CHILD, WS_EX_CLIENTEDGE, WS_GROUP, WS_MINIMIZEBOX, WS_OVERLAPPED,
    WS_SYSMENU, WS_TABSTOP, WS_VISIBLE, WTS_SESSION_UNLOCK,
};

const UDM_SETBUDDY: UINT = 0x0400 + 105;

// Mensajes privados de la aplicación
const WM_APP_TRAY: UINT = WM_APP + 1;
const WM_APP_SHOW: UINT = WM_APP + 2;
const WM_APP_APPLY_DONE: UINT = WM_APP + 3;

// IDs de temporizadores
const TIMER_PERIODIC: usize = 1;
const TIMER_DEBOUNCE: usize = 2;
const TIMER_RETRY: usize = 3;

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

// IDs del menú contextual de la bandeja
const ID_TRAY_OPEN: usize = 201;
const ID_TRAY_APPLY: usize = 202;
const ID_TRAY_TOGGLE_FN: usize = 203;
const ID_TRAY_EXIT: usize = 204;

const TRAY_ICON_ID: UINT = 1;

struct ApplyOutcome {
    ok: bool,
    message: String,
    fn_lock_enabled: bool,
    allow_retry: bool,
}

struct AppState {
    hwnd: HWND,
    hinstance: HINSTANCE,
    settings: AppSettings,
    dpi: u32,
    font: HFONT,
    icon_big: HICON,
    icon_small: HICON,
    allow_close: bool,
    loading_ui: bool,
    retry_pending: bool,
    status_color: COLORREF,
    hid_notify: HDEVNOTIFY,
    wts_registered: bool,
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

    fn all_controls(&self) -> [HWND; 15] {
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
        let btn_cls = to_wide("BUTTON");
        let static_cls = to_wide("STATIC");
        let edit_cls = to_wide("EDIT");
        let updown_cls = to_wide("msctls_updown32");

        unsafe {
            self.grp_mode = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("Modo de teclas").as_ptr(),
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
                to_wide("Fn Lock activado (F1 - F12 directos)").as_ptr(),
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
                to_wide("Fn Lock desactivado (teclas multimedia)").as_ptr(),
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
                to_wide("Reaplicación automática").as_ptr(),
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
                to_wide("Reaplicar al reconectar Bluetooth, desbloquear o despertar").as_ptr(),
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
                to_wide("Reaplicar periódicamente cada:").as_ptr(),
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
                to_wide("segundos").as_ptr(),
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
                to_wide("Temporizador desactivado: 0 envíos periódicos.").as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                0, 0, 10, 10,
                self.hwnd,
                ptr::null_mut(),
                self.hinstance,
                ptr::null_mut(),
            );

            self.chk_startup = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("Iniciar automáticamente con Windows (en segundo plano)").as_ptr(),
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
                to_wide("Estado: iniciando...").as_ptr(),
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
                to_wide("Aplicar ahora").as_ptr(),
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
                to_wide("Ocultar a bandeja").as_ptr(),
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
                to_wide("Salir").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                0, 0, 10, 10,
                self.hwnd,
                ID_BTN_EXIT as HMENU,
                self.hinstance,
                ptr::null_mut(),
            );
        }

        self.apply_font_to_controls();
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
        let margin = self.scale(14);
        let pad_x = self.scale(12);
        let grp_top_pad = self.scale(22);
        let grp_bottom_pad = self.scale(12);
        let row_gap = self.scale(8);
        let section_gap = self.scale(10);
        let check_extra = self.scale(26);

        let (w_r1, h_txt) = self.measure_text("Fn Lock activado (F1 - F12 directos)");
        let (w_r2, _) = self.measure_text("Fn Lock desactivado (teclas multimedia)");
        let (w_resume, _) =
            self.measure_text("Reaplicar al reconectar Bluetooth, desbloquear o despertar");
        let (w_periodic_lbl, _) = self.measure_text("Reaplicar periódicamente cada:");
        let (w_seconds, _) = self.measure_text("segundos");
        let (w_hint, _) = self.measure_text("Temporizador desactivado: 0 envíos periódicos.");
        let (w_startup, _) =
            self.measure_text("Iniciar automáticamente con Windows (en segundo plano)");
        let (w_btn_apply_t, _) = self.measure_text("Aplicar ahora");
        let (w_btn_hide_t, _) = self.measure_text("Ocultar a bandeja");
        let (w_btn_exit_t, _) = self.measure_text("Salir");

        let line_h = h_txt.max(self.scale(18));
        let check_h = line_h + self.scale(4);
        let edit_h = line_h + self.scale(8);
        let btn_h = line_h + self.scale(12);

        let edit_w = self.scale(90);
        let inline_gap = self.scale(8);
        let w_periodic_row = (w_periodic_lbl + check_extra) + inline_gap + edit_w + inline_gap + w_seconds;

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
            SendMessageW(self.updown_interval, UDM_SETBUDDY, self.edit_interval as WPARAM, 0);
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
            if secs >= 60 {
                let mins = (secs as f64 / 60.0 * 10.0).round() / 10.0;
                format!("Se reaplicará cada {} s (~{:.1} min).", secs, mins)
            } else {
                format!("Se reaplicará cada {} segundos.", secs)
            }
        } else {
            unsafe {
                KillTimer(self.hwnd, TIMER_PERIODIC);
            }
            "Temporizador desactivado: 0 envíos periódicos.".to_string()
        };

        let wide = to_wide(&hint);
        unsafe {
            SetWindowTextW(self.lbl_hint, wide.as_ptr());
            InvalidateRect(self.lbl_hint, ptr::null(), TRUE);
        }
    }

    fn apply_now_async(&self, allow_retry: bool) {
        if self
            .apply_in_progress
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return;
        }

        let flag = Arc::clone(&self.apply_in_progress);
        let target_fn_lock = self.settings.fn_lock_enabled;
        let hwnd_raw = self.hwnd as usize;

        thread::spawn(move || {
            let ApplyResult { ok, message } = apply_fn_lock(target_fn_lock);
            flag.store(false, Ordering::SeqCst);

            let outcome = Box::new(ApplyOutcome {
                ok,
                message,
                fn_lock_enabled: target_fn_lock,
                allow_retry,
            });
            let ptr = Box::into_raw(outcome);
            let posted = unsafe { PostMessageW(hwnd_raw as HWND, WM_APP_APPLY_DONE, 0, ptr as LPARAM) };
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
        nid.hIcon = self.icon_small;
        write_wide_buf(&mut nid.szTip, "K380FnLockR");

        unsafe {
            Shell_NotifyIconW(NIM_ADD, &nid);
        }
    }

    fn update_tray_tooltip(&self, tip: &str) {
        let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as DWORD;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_ICON_ID;
        nid.uFlags = NIF_TIP;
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
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            AppendMenuW(
                menu,
                MF_STRING,
                ID_TRAY_OPEN,
                to_wide("Abrir configuración").as_ptr(),
            );
            SetMenuDefaultItem(menu, ID_TRAY_OPEN as UINT, FALSE as UINT);
            AppendMenuW(
                menu,
                MF_STRING,
                ID_TRAY_APPLY,
                to_wide("Aplicar ahora").as_ptr(),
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
                to_wide("Fn Lock activado (F1 - F12)").as_ptr(),
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
            AppendMenuW(menu, MF_STRING, ID_TRAY_EXIT, to_wide("Salir").as_ptr());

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
    for (i, ch) in text.encode_utf16().take(dst.len().saturating_sub(1)).enumerate() {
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
                        state.settings.fn_lock_enabled = true;
                        state.settings.save();
                        state.apply_now_async(false);
                    }
                    return 0;
                }
                (ID_RADIO_OFF, BN_CLICKED) => {
                    if state.settings.fn_lock_enabled {
                        state.settings.fn_lock_enabled = false;
                        state.settings.save();
                        state.apply_now_async(false);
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
                    state.settings.fn_lock_enabled = !state.settings.fn_lock_enabled;
                    state.settings.save();
                    state.loading_ui = true;
                    SendMessageW(
                        state.radio_on,
                        BM_SETCHECK,
                        if state.settings.fn_lock_enabled {
                            BST_CHECKED
                        } else {
                            BST_UNCHECKED
                        },
                        0,
                    );
                    SendMessageW(
                        state.radio_off,
                        BM_SETCHECK,
                        if state.settings.fn_lock_enabled {
                            BST_UNCHECKED
                        } else {
                            BST_CHECKED
                        },
                        0,
                    );
                    state.loading_ui = false;
                    state.apply_now_async(false);
                    return 0;
                }
                (ID_TRAY_EXIT, _) => {
                    state.exit_app();
                    return 0;
                }
                _ => {}
            }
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
            if state.settings.reapply_on_resume_and_reconnect && wparam == WTS_SESSION_UNLOCK {
                state.schedule_debounced_apply();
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
        WM_APP_APPLY_DONE => {
            let outcome = Box::from_raw(lparam as *mut ApplyOutcome);
            state.status_color = if outcome.ok {
                rgb(24, 120, 56)
            } else {
                rgb(180, 90, 20)
            };
            let wide_msg = to_wide(&outcome.message);
            SetWindowTextW(state.lbl_status, wide_msg.as_ptr());
            InvalidateRect(state.lbl_status, ptr::null(), TRUE);

            let tip = if outcome.ok {
                if outcome.fn_lock_enabled {
                    "K380FnLockR: F1-F12"
                } else {
                    "K380FnLockR: Multimedia"
                }
            } else {
                "K380FnLockR: Teclado no detectado"
            };
            state.update_tray_tooltip(tip);

            if outcome.ok {
                KillTimer(hwnd, TIMER_RETRY);
                state.retry_pending = false;
            } else if outcome.allow_retry && !state.retry_pending {
                state.retry_pending = true;
                KillTimer(hwnd, TIMER_RETRY);
                SetTimer(hwnd, TIMER_RETRY, 3500, ptr::null());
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

            KillTimer(hwnd, TIMER_PERIODIC);
            KillTimer(hwnd, TIMER_DEBOUNCE);
            KillTimer(hwnd, TIMER_RETRY);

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
            if !state.icon_small.is_null() {
                DestroyIcon(state.icon_small);
                state.icon_small = ptr::null_mut();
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
    let class_name = to_wide("K380FnLockR_MainWindow");
    let icon_big = load_app_icon(hinstance, false);
    let icon_small = load_app_icon(hinstance, true);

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
        hIconSm: icon_small,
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
            340,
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
        if !icon_small.is_null() {
            unsafe { DestroyIcon(icon_small) };
        }
        return;
    }

    let dpi = get_window_dpi(hwnd);
    let show_event_wide = to_wide(show_event_name);
    let show_event = unsafe { CreateEventW(ptr::null_mut(), FALSE, FALSE, show_event_wide.as_ptr()) };
    let exiting = Arc::new(AtomicBool::new(false));

    let mut state = Box::new(AppState {
        hwnd,
        hinstance,
        settings: AppSettings::load(),
        dpi,
        font: ptr::null_mut(),
        icon_big,
        icon_small,
        allow_close: false,
        loading_ui: false,
        retry_pending: false,
        status_color: rgb(40, 90, 160),
        hid_notify: ptr::null_mut(),
        wts_registered: false,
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
