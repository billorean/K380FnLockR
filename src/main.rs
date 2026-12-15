#![windows_subsystem = "windows"]

mod hid;
mod settings;
mod ui;
mod win32;

use std::ptr;

use win32::{
    to_wide, CloseHandle, CreateMutexW, GetLastError, OpenEventW, SetEvent, ERROR_ALREADY_EXISTS,
    EVENT_MODIFY_STATE, FALSE, TRUE,
};

const MUTEX_NAME: &str = "Local\\K380FnLockR_SingleInstance_Mutex";
const SHOW_EVENT_NAME: &str = "Local\\K380FnLockR_ShowWindow_Event";

fn main() {
    let mut start_minimized = false;
    let mut apply_once = false;

    for arg in std::env::args().skip(1) {
        if arg.eq_ignore_ascii_case("--minimized") || arg.eq_ignore_ascii_case("-m") {
            start_minimized = true;
        } else if arg.eq_ignore_ascii_case("--apply-once") {
            apply_once = true;
        }
    }

    if apply_once {
        let s = settings::AppSettings::load();
        let res = hid::apply_fn_lock(s.fn_lock_enabled);
        std::process::exit(if res.ok { 0 } else { 1 });
    }

    let mutex_name = to_wide(MUTEX_NAME);
    let mutex = unsafe { CreateMutexW(ptr::null_mut(), TRUE, mutex_name.as_ptr()) };
    let already_exists = unsafe { GetLastError() == ERROR_ALREADY_EXISTS };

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
