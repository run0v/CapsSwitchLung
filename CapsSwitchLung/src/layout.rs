use crate::winapi::user32::*;
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;

pub(crate) const LOCALE_RU: u32 = 0x0419;
pub(crate) const LOCALE_EN_US: u32 = 0x0409;

pub(crate) fn locale_name(locale: u32) -> &'static str {
    match locale {
        LOCALE_RU => "RU — русский",
        LOCALE_EN_US => "EN — English (US)",
        _ => "Текущая раскладка",
    }
}

pub(crate) unsafe fn active_locale(fallback: u32) -> u32 {
    let foreground = GetForegroundWindow();
    if foreground.is_null() {
        return fallback;
    }

    let mut thread = GetWindowThreadProcessId(foreground, null_mut());
    let mut info: GuiThreadInfo = zeroed();
    info.size = size_of::<GuiThreadInfo>() as u32;

    if GetGUIThreadInfo(thread, &mut info) != 0 && !info.focus_window.is_null() {
        thread = GetWindowThreadProcessId(info.focus_window, null_mut());
    }

    GetKeyboardLayout(thread) as usize as u32 & 0xFFFF
}

pub(crate) unsafe fn request_next_layout() {
    let foreground = GetForegroundWindow();
    if foreground.is_null() {
        return;
    }

    let thread = GetWindowThreadProcessId(foreground, null_mut());
    let mut info: GuiThreadInfo = zeroed();
    info.size = size_of::<GuiThreadInfo>() as u32;
    let mut input_window = foreground;

    if GetGUIThreadInfo(thread, &mut info) != 0 {
        if !info.focus_window.is_null() {
            input_window = info.focus_window;
        } else if !info.active_window.is_null() {
            input_window = info.active_window;
        }
    }

    if PostMessageW(input_window, WM_INPUTLANGCHANGEREQUEST, 2, 1) == 0 {
        PostMessageW(foreground, WM_INPUTLANGCHANGEREQUEST, 2, 1);
    }
}
