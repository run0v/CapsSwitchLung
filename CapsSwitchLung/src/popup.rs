use crate::flags::draw_flag;
use crate::settings;
use crate::winapi::kernel32::GetModuleHandleW;
use crate::winapi::user32::*;
use crate::winapi::{wide, Hwnd, Lparam, Lresult, Wparam};
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

pub(crate) const POPUP_TIMER: usize = 2;
const FLAG_WIDTH: i32 = 24;
const FLAG_HEIGHT: i32 = 18;
const POPUP_GAP: i32 = 8;

static mut POPUP_HWND: Hwnd = null_mut();
static mut POPUP_LOCALE: u32 = 0;
static mut POPUP_PERSISTENT: bool = false;
static mut LAST_POPUP_ANCHOR: Option<Point> = None;

fn scale_for_settings(value: i32, size_percent: u32) -> i32 {
    value * size_percent as i32 / 100
}

pub(crate) fn flag_dimensions(size_percent: u32, dpi: u32) -> (i32, i32) {
    (
        scale_for_dpi(scale_for_settings(FLAG_WIDTH, size_percent), dpi),
        scale_for_dpi(scale_for_settings(FLAG_HEIGHT, size_percent), dpi),
    )
}

pub(crate) unsafe fn show(owner: Hwnd, locale: u32, anchor: Point, persistent: bool) {
    if POPUP_HWND.is_null() {
        return;
    }

    POPUP_LOCALE = locale;
    POPUP_PERSISTENT = persistent;
    LAST_POPUP_ANCHOR = Some(anchor);
    InvalidateRect(POPUP_HWND, null(), 1);

    let monitor = MonitorFromPoint(anchor, MONITOR_DEFAULTTONEAREST);
    SetWindowPos(
        POPUP_HWND,
        null_mut(),
        anchor.x,
        anchor.y,
        0,
        0,
        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
    );
    let dpi = GetDpiForWindow(POPUP_HWND);
    let (width, height) = flag_dimensions(settings::get().size_percent, dpi);
    let offset_x = scale_for_dpi(POPUP_GAP, dpi);
    let offset_y = scale_for_dpi(POPUP_GAP, dpi);
    let mut x = anchor.x + offset_x;
    let mut y = anchor.y + offset_y;

    let mut info: MonitorInfo = zeroed();
    info.size = size_of::<MonitorInfo>() as u32;
    if GetMonitorInfoW(monitor, &mut info) != 0 {
        if x + width > info.work.right {
            x = anchor.x - width - offset_x;
        } else if x < info.work.left {
            x = anchor.x - offset_x;
        }
        if y + height > info.work.bottom {
            y = anchor.y - height - offset_y;
        } else if y < info.work.top {
            y = anchor.y - offset_y;
        }
        x = x.clamp(
            info.work.left,
            (info.work.right - width).max(info.work.left),
        );
        y = y.clamp(
            info.work.top,
            (info.work.bottom - height).max(info.work.top),
        );
    }

    SetWindowPos(
        POPUP_HWND,
        HWND_TOPMOST,
        x,
        y,
        width,
        height,
        SWP_NOACTIVATE | SWP_SHOWWINDOW,
    );
    KillTimer(owner, POPUP_TIMER);
    if !persistent {
        SetTimer(
            owner,
            POPUP_TIMER,
            settings::get().display_duration_ms,
            null(),
        );
    }
}

pub(crate) unsafe fn hide(owner: Hwnd) {
    KillTimer(owner, POPUP_TIMER);
    POPUP_PERSISTENT = false;
    ShowWindow(POPUP_HWND, SW_HIDE);
}

pub(crate) unsafe fn handle_timeout(owner: Hwnd) {
    KillTimer(owner, POPUP_TIMER);
    if !POPUP_PERSISTENT {
        ShowWindow(POPUP_HWND, SW_HIDE);
    }
}

pub(crate) fn hwnd() -> Hwnd {
    unsafe { POPUP_HWND }
}

pub(crate) fn is_persistent() -> bool {
    unsafe { POPUP_PERSISTENT }
}

pub(crate) unsafe fn is_visible() -> bool {
    IsWindowVisible(POPUP_HWND) != 0
}

pub(crate) fn last_anchor() -> Option<Point> {
    unsafe { LAST_POPUP_ANCHOR }
}

unsafe extern "system" fn popup_proc(
    hwnd: Hwnd,
    message: u32,
    w_param: Wparam,
    l_param: Lparam,
) -> Lresult {
    if message == WM_DPICHANGED {
        let rect = &*(l_param as *const Rect);
        SetWindowPos(
            hwnd,
            null_mut(),
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        InvalidateRect(hwnd, null(), 1);
        return 0;
    }

    if message == WM_PAINT {
        let mut client: Rect = zeroed();
        GetClientRect(hwnd, &mut client);
        let mut paint: PaintStruct = zeroed();
        let dc = BeginPaint(hwnd, &mut paint);
        draw_flag(dc, 0, 0, client.right, client.bottom, POPUP_LOCALE, 0);
        EndPaint(hwnd, &paint);
        return 0;
    }

    if message == WM_DESTROY {
        POPUP_HWND = null_mut();
        return 0;
    }

    DefWindowProcW(hwnd, message, w_param, l_param)
}

pub(crate) unsafe fn create() -> Hwnd {
    let class_name = wide("CapsSwitchLungPopup");
    let class = WndClassW {
        style: 0,
        wnd_proc: Some(popup_proc),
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

    let title = wide("Layout flag");
    POPUP_HWND = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        class_name.as_ptr(),
        title.as_ptr(),
        WS_POPUP,
        0,
        0,
        FLAG_WIDTH,
        FLAG_HEIGHT,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null_mut(),
    );
    POPUP_HWND
}

pub(crate) unsafe fn destroy() {
    if !POPUP_HWND.is_null() {
        DestroyWindow(POPUP_HWND);
    }
}
