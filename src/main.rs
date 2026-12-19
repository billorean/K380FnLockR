#![cfg_attr(not(test), windows_subsystem = "windows")]

mod hid;
mod i18n;
mod osd;
mod settings;
mod ui;
mod win32;

use std::ptr;

use win32::{
    to_wide, CloseHandle, CreateMutexW, FindWindowW, GetLastError, OpenEventW, SendMessageTimeoutW,
    SetEvent, ERROR_ALREADY_EXISTS, EVENT_MODIFY_STATE, FALSE, SMTO_ABORTIFHUNG, TRUE, WPARAM,
};

const MUTEX_NAME: &str = "Local\\K380FnLockR_SingleInstance_Mutex";
const SHOW_EVENT_NAME: &str = "Local\\K380FnLockR_ShowWindow_Event";

fn main() {
    let mut start_minimized = false;
    let mut cli_cmd: Option<WPARAM> = None;

    for arg in std::env::args().skip(1) {
        if arg.eq_ignore_ascii_case("--minimized") || arg.eq_ignore_ascii_case("-m") {
            start_minimized = true;
        } else if arg.eq_ignore_ascii_case("--apply-once") {
            cli_cmd = Some(ui::CLI_APPLY_ONCE);
        } else if arg.eq_ignore_ascii_case("--toggle") {
            cli_cmd = Some(ui::CLI_TOGGLE);
        } else if arg.eq_ignore_ascii_case("--on") {
            cli_cmd = Some(ui::CLI_ON);
        } else if arg.eq_ignore_ascii_case("--off") {
            cli_cmd = Some(ui::CLI_OFF);
        }
    }

    let mutex_name = to_wide(MUTEX_NAME);
    let mutex = unsafe { CreateMutexW(ptr::null_mut(), TRUE, mutex_name.as_ptr()) };
    let already_exists = unsafe { GetLastError() == ERROR_ALREADY_EXISTS };

    if let Some(cmd) = cli_cmd {
        if already_exists {
            unsafe {
                if !mutex.is_null() {
                    CloseHandle(mutex);
                }
                let class_name = to_wide(ui::MAIN_WINDOW_CLASS);
                let hwnd = FindWindowW(class_name.as_ptr(), ptr::null());
                if hwnd.is_null() {
                    std::process::exit(1);
                }
                let mut result: usize = 0;
                let sent = SendMessageTimeoutW(
                    hwnd,
                    ui::WM_APP_CLI_CMD,
                    cmd,
                    0,
                    SMTO_ABORTIFHUNG,
                    5000,
                    &mut result,
                );
                std::process::exit(if sent != 0 && result == 1 { 0 } else { 1 });
            }
        } else {
            let mut s = settings::AppSettings::load();
            match cmd {
                ui::CLI_TOGGLE => {
                    s.fn_lock_enabled = !s.fn_lock_enabled;
                    s.save();
                }
                ui::CLI_ON => {
                    s.fn_lock_enabled = true;
                    s.save();
                }
                ui::CLI_OFF => {
                    s.fn_lock_enabled = false;
                    s.save();
                }
                _ => {}
            }
            let res = hid::apply_fn_lock(s.fn_lock_enabled);
            if !mutex.is_null() {
                unsafe {
                    CloseHandle(mutex);
                }
            }
            std::process::exit(if res.ok { 0 } else { 1 });
        }
    }

    if already_exists {
        let ev_name = to_wide(SHOW_EVENT_NAME);
        unsafe {
            let ev = OpenEventW(EVENT_MODIFY_STATE, FALSE, ev_name.as_ptr());
            if !ev.is_null() {
                SetEvent(ev);
                CloseHandle(ev);
            }
            if !mutex.is_null() {
                CloseHandle(mutex);
            }
        }
        return;
    }

    ui::run_app(start_minimized, SHOW_EVENT_NAME);

    if !mutex.is_null() {
        unsafe {
            CloseHandle(mutex);
        }
    }
}
