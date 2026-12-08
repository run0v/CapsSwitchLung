use crate::caret::{mouse_anchor, shutdown, text_caret_position};
use crate::flags::load_flag_images;
use crate::keyboard;
use crate::layout::active_locale;
use crate::popup;
use crate::settings::{self, load_settings};
use crate::settings_window;
use crate::tray;
use crate::winapi::kernel32::*;
use crate::winapi::user32::*;
use crate::winapi::{wide, Hwnd, Lparam, Lresult, Wparam};
use std::mem::zeroed;
use std::ptr::{null, null_mut};

const LAYOUT_TIMER: usize = 1;

static mut MAIN_HWND: Hwnd = null_mut();
static mut CURRENT_LOCALE: u32 = 0;

unsafe fn check_layout() {
    let locale = active_locale(CURRENT_LOCALE);
    let changed = locale != CURRENT_LOCALE;
    if changed {
        CURRENT_LOCALE = locale;
        tray::update_tray_icon(locale);
    }

    let current_settings = settings::get();
    let caret = if current_settings.persistent_while_typing || changed {
        text_caret_position()
    } else {
        None
    };
    if current_settings.persistent_while_typing {
        if let Some(anchor) = caret {
            if changed
                || !popup::is_persistent()
                || !popup::is_visible()
                || popup::last_anchor() != Some(anchor)
            {
                popup::show(MAIN_HWND, locale, anchor, true);
            }
            return;
        }

        if popup::is_persistent() && popup::is_visible() {
            popup::hide(MAIN_HWND);
        }
        if changed {
            if let Some(anchor) = mouse_anchor() {
                popup::show(MAIN_HWND, locale, anchor, false);
            }
        }
        return;
    }

    if changed {
        if let Some(anchor) = caret.or_else(|| mouse_anchor()) {
            popup::show(MAIN_HWND, locale, anchor, false);
        }
    }
}

unsafe extern "system" fn window_proc(
    hwnd: Hwnd,
    message: u32,
    w_param: Wparam,
    l_param: Lparam,
) -> Lresult {
    if message == tray::TRAY_MESSAGE && l_param as u32 == WM_RBUTTONUP {
        match tray::show_tray_menu(hwnd) {
            Some(tray::TrayCommand::Exit) => {
                DestroyWindow(hwnd);
            }
            Some(tray::TrayCommand::OpenSettings) => {
                settings_window::show_settings_window(hwnd, popup::hwnd());
            }
            None => {}
        }
        return 0;
    }

    if message == WM_COMMAND && w_param & 0xFFFF == 2 {
        settings_window::show_settings_window(hwnd, popup::hwnd());
        return 0;
    }

    if message == WM_TIMER {
        if w_param == LAYOUT_TIMER {
            check_layout();
        } else if w_param == popup::POPUP_TIMER {
            popup::handle_timeout(hwnd);
        }
        return 0;
    }

    if message == WM_DESTROY {
        KillTimer(hwnd, LAYOUT_TIMER);
        KillTimer(hwnd, popup::POPUP_TIMER);
        settings_window::destroy_settings_window();
        popup::destroy();
        tray::remove_tray_icon();
        keyboard::uninstall();
        PostQuitMessage(0);
        return 0;
    }

    DefWindowProcW(hwnd, message, w_param, l_param)
}

unsafe fn create_main_window() -> Hwnd {
    let class_name = wide("CapsSwitchLungWindow");
    let class = WndClassW {
        style: 0,
        wnd_proc: Some(window_proc),
        class_extra: 0,
        window_extra: 0,
        instance: GetModuleHandleW(null()),
        icon: null_mut(),
        cursor: null_mut(),
        background: null_mut(),
        menu_name: null(),
        class_name: class_name.as_ptr(),
    };
    if RegisterClassW(&class) == 0 {
        return null_mut();
    }

    let title = wide("CapsSwitchLung");
    CreateWindowExW(
        0,
        class_name.as_ptr(),
        title.as_ptr(),
        0,
        0,
        0,
        0,
        0,
        HWND_MESSAGE,
        null_mut(),
        GetModuleHandleW(null()),
        null_mut(),
    )
}

pub(crate) unsafe fn run() {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

    let mutex_name = wide(r"Local\CapsSwitchLung");
    let mutex = CreateMutexW(null_mut(), 1, mutex_name.as_ptr());
    if mutex.is_null() {
        return;
    }
    if GetLastError() == ERROR_ALREADY_EXISTS {
        CloseHandle(mutex);
        return;
    }

    load_settings();
    load_flag_images();
    CURRENT_LOCALE = active_locale(CURRENT_LOCALE);
    MAIN_HWND = create_main_window();
    if MAIN_HWND.is_null() {
        show_error("Не удалось создать окно сообщений.");
        CloseHandle(mutex);
        return;
    }

    if popup::create().is_null() {
        show_error("Не удалось создать окно флага.");
        DestroyWindow(MAIN_HWND);
        CloseHandle(mutex);
        return;
    }

    if !tray::add_tray_icon(MAIN_HWND, CURRENT_LOCALE) {
        show_error("Не удалось создать значок в трее.");
        DestroyWindow(MAIN_HWND);
        CloseHandle(mutex);
        return;
    }

    if !keyboard::install() {
        show_error("Windows не разрешила установить перехват CapsLock.");
        DestroyWindow(MAIN_HWND);
        CloseHandle(mutex);
        return;
    }

    SetTimer(MAIN_HWND, LAYOUT_TIMER, 100, null());

    let mut message: Msg = zeroed();
    loop {
        let result = GetMessageW(&mut message, null_mut(), 0, 0);
        if result <= 0 {
            break;
        }
        if settings_window::settings_hwnd().is_null()
            || IsDialogMessageW(settings_window::settings_hwnd(), &mut message) == 0
        {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }

    shutdown();
    CloseHandle(mutex);
}
