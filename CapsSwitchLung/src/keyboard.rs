use crate::layout::request_next_layout;
use crate::winapi::kernel32::{GetModuleHandleW, GetTickCount64};
use crate::winapi::user32::*;
use crate::winapi::{Hhook, Lparam, Lresult, Wparam};
use std::ptr::{null, null_mut};

const HOLD_MILLISECONDS: u64 = 300;
const DUPLICATE_WINDOW_MILLISECONDS: u64 = 500;

static mut HOOK: Hhook = null_mut();
static mut PRESSED: bool = false;
static mut IGNORE_PRESS: bool = false;
static mut HAS_COMPLETED_PRESS: bool = false;
static mut PRESS_STARTED_AT: u64 = 0;
static mut LAST_COMPLETED_AT: u64 = 0;

unsafe fn handle_caps_lock(is_down: bool) {
    if is_down {
        if PRESSED {
            return;
        }

        let now = GetTickCount64();
        PRESSED = true;
        PRESS_STARTED_AT = now;
        IGNORE_PRESS =
            HAS_COMPLETED_PRESS && now - LAST_COMPLETED_AT <= DUPLICATE_WINDOW_MILLISECONDS;
        return;
    }

    if !PRESSED {
        return;
    }

    let completed_at = GetTickCount64();
    let held_for = completed_at - PRESS_STARTED_AT;
    let should_switch = !IGNORE_PRESS && held_for < HOLD_MILLISECONDS;
    PRESSED = false;
    HAS_COMPLETED_PRESS = true;
    LAST_COMPLETED_AT = completed_at;

    if should_switch {
        request_next_layout();
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, w_param: Wparam, l_param: Lparam) -> Lresult {
    if code < 0 {
        return CallNextHookEx(HOOK, code, w_param, l_param);
    }

    let message = w_param as u32;
    let is_down = message == WM_KEYDOWN || message == WM_SYSKEYDOWN;
    let is_up = message == WM_KEYUP || message == WM_SYSKEYUP;
    let data = &*(l_param as *const KeyboardHookData);

    if (is_down || is_up) && data.virtual_key == VK_CAPITAL {
        handle_caps_lock(is_down);
        return 1;
    }

    if (is_down || is_up) && data.virtual_key == VK_F13 {
        if is_up {
            request_next_layout();
        }
        return 1;
    }

    CallNextHookEx(HOOK, code, w_param, l_param)
}

pub(crate) unsafe fn install() -> bool {
    HOOK = SetWindowsHookExW(
        WH_KEYBOARD_LL,
        Some(keyboard_proc),
        GetModuleHandleW(null()),
        0,
    );
    !HOOK.is_null()
}

pub(crate) unsafe fn uninstall() {
    if !HOOK.is_null() {
        UnhookWindowsHookEx(HOOK);
        HOOK = null_mut();
    }
}
