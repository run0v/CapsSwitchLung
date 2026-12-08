use super::{
    Bool, Dword, Handle, Hbrush, Hdc, Hhook, Hicon, Hinstance, Hmenu, Hwnd, Lparam, Lresult, Wparam,
};
use std::ffi::c_void;
use std::ptr::null_mut;

pub(crate) const WH_KEYBOARD_LL: i32 = 13;
pub(crate) const OBJID_CARET: Dword = 0xFFFFFFF8;
pub(crate) const WM_CREATE: u32 = 0x0001;
pub(crate) const WM_KEYDOWN: u32 = 0x0100;
pub(crate) const WM_KEYUP: u32 = 0x0101;
pub(crate) const WM_SYSKEYDOWN: u32 = 0x0104;
pub(crate) const WM_SYSKEYUP: u32 = 0x0105;
pub(crate) const WM_INPUTLANGCHANGEREQUEST: u32 = 0x0050;
pub(crate) const WM_DESTROY: u32 = 0x0002;
pub(crate) const WM_CLOSE: u32 = 0x0010;
pub(crate) const WM_PAINT: u32 = 0x000F;
pub(crate) const WM_COMMAND: u32 = 0x0111;
pub(crate) const WM_TIMER: u32 = 0x0113;
pub(crate) const WM_HSCROLL: u32 = 0x0114;
pub(crate) const WM_CTLCOLOREDIT: u32 = 0x0133;
pub(crate) const WM_CTLCOLORBTN: u32 = 0x0135;
pub(crate) const WM_CTLCOLORSTATIC: u32 = 0x0138;
pub(crate) const WM_RBUTTONUP: u32 = 0x0205;
pub(crate) const WM_DPICHANGED: u32 = 0x02E0;
pub(crate) const WM_SETFONT: u32 = 0x0030;
pub(crate) const WM_APP: u32 = 0x8000;
pub(crate) const VK_CAPITAL: u32 = 0x14;
pub(crate) const VK_F13: u32 = 0x7C;
pub(crate) const ERROR_CLASS_ALREADY_EXISTS: Dword = 1410;
pub(crate) const MF_STRING: u32 = 0;
pub(crate) const TPM_RETURNCMD: u32 = 0x0100;
pub(crate) const TPM_NONOTIFY: u32 = 0x0080;
pub(crate) const TPM_RIGHTBUTTON: u32 = 0x0002;
pub(crate) const HWND_MESSAGE: Hwnd = -3isize as Hwnd;
pub(crate) const HWND_TOPMOST: Hwnd = -1isize as Hwnd;
pub(crate) const WS_POPUP: Dword = 0x80000000;
pub(crate) const WS_CHILD: Dword = 0x40000000;
pub(crate) const WS_VISIBLE: Dword = 0x10000000;
pub(crate) const WS_TABSTOP: Dword = 0x00010000;
pub(crate) const WS_BORDER: Dword = 0x00800000;
pub(crate) const WS_CAPTION: Dword = 0x00C00000;
pub(crate) const WS_SYSMENU: Dword = 0x00080000;
pub(crate) const WS_EX_TOPMOST: Dword = 0x00000008;
pub(crate) const WS_EX_TOOLWINDOW: Dword = 0x00000080;
pub(crate) const WS_EX_NOACTIVATE: Dword = 0x08000000;
pub(crate) const TBS_AUTOTICKS: Dword = 0x0001;
pub(crate) const TBM_GETPOS: u32 = 0x0400;
pub(crate) const TBM_SETPOS: u32 = 0x0405;
pub(crate) const TBM_SETRANGE: u32 = 0x0406;
pub(crate) const TBM_SETTICFREQ: u32 = 0x0414;
pub(crate) const ES_AUTOHSCROLL: Dword = 0x0080;
pub(crate) const BS_PUSHBUTTON: Dword = 0;
pub(crate) const BS_DEFPUSHBUTTON: Dword = 1;
pub(crate) const BS_AUTOCHECKBOX: Dword = 3;
pub(crate) const BM_GETCHECK: u32 = 0x00F0;
pub(crate) const BM_SETCHECK: u32 = 0x00F1;
pub(crate) const BST_CHECKED: usize = 1;
pub(crate) const EM_SETLIMITTEXT: u32 = 0x00C5;
pub(crate) const IDOK: usize = 1;
pub(crate) const IDCANCEL: usize = 2;
pub(crate) const COLOR_WINDOW: i32 = 5;
pub(crate) const IDC_ARROW: *const u16 = 32512usize as *const u16;
pub(crate) const SW_HIDE: i32 = 0;
pub(crate) const SW_SHOW: i32 = 1;
pub(crate) const SWP_NOSIZE: u32 = 0x0001;
pub(crate) const SWP_NOZORDER: u32 = 0x0004;
pub(crate) const SWP_NOACTIVATE: u32 = 0x0010;
pub(crate) const SWP_SHOWWINDOW: u32 = 0x0040;
pub(crate) const MONITOR_DEFAULTTONEAREST: Dword = 2;
pub(crate) const DEFAULT_DPI: u32 = 96;
pub(crate) const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: Handle = -4isize as Handle;

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Point {
    pub(crate) x: i32,
    pub(crate) y: i32,
}

#[repr(C)]
pub(crate) struct Msg {
    pub(crate) hwnd: Hwnd,
    pub(crate) message: u32,
    pub(crate) w_param: Wparam,
    pub(crate) l_param: Lparam,
    pub(crate) time: Dword,
    pub(crate) pt: Point,
    pub(crate) private: Dword,
}

#[repr(C)]
pub(crate) struct WndClassW {
    pub(crate) style: u32,
    pub(crate) wnd_proc: Option<unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult>,
    pub(crate) class_extra: i32,
    pub(crate) window_extra: i32,
    pub(crate) instance: Hinstance,
    pub(crate) icon: Hicon,
    pub(crate) cursor: Handle,
    pub(crate) background: Handle,
    pub(crate) menu_name: *const u16,
    pub(crate) class_name: *const u16,
}

#[repr(C)]
pub(crate) struct KeyboardHookData {
    pub(crate) virtual_key: u32,
    pub(crate) scan_code: u32,
    pub(crate) flags: u32,
    pub(crate) time: Dword,
    pub(crate) extra_info: usize,
}

#[repr(C)]
pub(crate) struct Rect {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) right: i32,
    pub(crate) bottom: i32,
}

#[repr(C)]
pub(crate) struct GuiThreadInfo {
    pub(crate) size: Dword,
    pub(crate) flags: Dword,
    pub(crate) active_window: Hwnd,
    pub(crate) focus_window: Hwnd,
    pub(crate) capture_window: Hwnd,
    pub(crate) menu_owner_window: Hwnd,
    pub(crate) move_size_window: Hwnd,
    pub(crate) caret_window: Hwnd,
    pub(crate) caret_rect: Rect,
}

#[repr(C)]
pub(crate) struct MonitorInfo {
    pub(crate) size: Dword,
    pub(crate) monitor: Rect,
    pub(crate) work: Rect,
    pub(crate) flags: Dword,
}

#[repr(C)]
pub(crate) struct PaintStruct {
    pub(crate) dc: Hdc,
    pub(crate) erase: Bool,
    pub(crate) paint: Rect,
    pub(crate) restore: Bool,
    pub(crate) incremental_update: Bool,
    pub(crate) reserved: [u8; 32],
}

#[link(name = "user32")]
extern "system" {
    pub(crate) fn SetWindowsHookExW(
        id_hook: i32,
        callback: Option<unsafe extern "system" fn(i32, Wparam, Lparam) -> Lresult>,
        module: Hinstance,
        thread_id: Dword,
    ) -> Hhook;
    pub(crate) fn UnhookWindowsHookEx(hook: Hhook) -> Bool;
    pub(crate) fn CallNextHookEx(
        hook: Hhook,
        code: i32,
        w_param: Wparam,
        l_param: Lparam,
    ) -> Lresult;
    pub(crate) fn GetForegroundWindow() -> Hwnd;
    pub(crate) fn SetForegroundWindow(hwnd: Hwnd) -> Bool;
    pub(crate) fn GetWindowThreadProcessId(hwnd: Hwnd, process_id: *mut Dword) -> Dword;
    pub(crate) fn GetGUIThreadInfo(thread_id: Dword, info: *mut GuiThreadInfo) -> Bool;
    pub(crate) fn GetKeyboardLayout(thread_id: Dword) -> Handle;
    pub(crate) fn PostMessageW(hwnd: Hwnd, message: u32, w_param: Wparam, l_param: Lparam) -> Bool;
    pub(crate) fn RegisterClassW(class: *const WndClassW) -> u16;
    pub(crate) fn CreateWindowExW(
        extended_style: Dword,
        class_name: *const u16,
        window_name: *const u16,
        style: Dword,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: Hmenu,
        instance: Hinstance,
        parameter: *mut c_void,
    ) -> Hwnd;
    pub(crate) fn DefWindowProcW(
        hwnd: Hwnd,
        message: u32,
        w_param: Wparam,
        l_param: Lparam,
    ) -> Lresult;
    pub(crate) fn SendMessageW(
        hwnd: Hwnd,
        message: u32,
        w_param: Wparam,
        l_param: Lparam,
    ) -> Lresult;
    pub(crate) fn IsDialogMessageW(dialog: Hwnd, message: *mut Msg) -> Bool;
    pub(crate) fn DestroyWindow(hwnd: Hwnd) -> Bool;
    pub(crate) fn PostQuitMessage(exit_code: i32);
    pub(crate) fn GetMessageW(message: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> Bool;
    pub(crate) fn TranslateMessage(message: *const Msg) -> Bool;
    pub(crate) fn DispatchMessageW(message: *const Msg) -> Lresult;
    pub(crate) fn CreatePopupMenu() -> Hmenu;
    pub(crate) fn AppendMenuW(menu: Hmenu, flags: u32, item: usize, text: *const u16) -> Bool;
    pub(crate) fn TrackPopupMenu(
        menu: Hmenu,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        hwnd: Hwnd,
        rect: *const Rect,
    ) -> i32;
    pub(crate) fn DestroyMenu(menu: Hmenu) -> Bool;
    pub(crate) fn GetCursorPos(point: *mut Point) -> Bool;
    pub(crate) fn ClientToScreen(hwnd: Hwnd, point: *mut Point) -> Bool;
    pub(crate) fn SetProcessDpiAwarenessContext(context: Handle) -> Bool;
    pub(crate) fn GetDpiForWindow(hwnd: Hwnd) -> u32;
    pub(crate) fn LoadCursorW(instance: Hinstance, cursor_name: *const u16) -> Handle;
    pub(crate) fn SetFocus(hwnd: Hwnd) -> Hwnd;
    pub(crate) fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> Bool;
    pub(crate) fn GetWindowTextLengthW(hwnd: Hwnd) -> i32;
    pub(crate) fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max_count: i32) -> i32;
    pub(crate) fn IsWindowVisible(hwnd: Hwnd) -> Bool;
    pub(crate) fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> Bool;
    pub(crate) fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, kind: u32) -> i32;
    pub(crate) fn SetTimer(hwnd: Hwnd, id: usize, elapsed: u32, callback: *const c_void) -> usize;
    pub(crate) fn KillTimer(hwnd: Hwnd, id: usize) -> Bool;
    pub(crate) fn SetWindowPos(
        hwnd: Hwnd,
        insert_after: Hwnd,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: Dword,
    ) -> Bool;
    pub(crate) fn ShowWindow(hwnd: Hwnd, command: i32) -> Bool;
    pub(crate) fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: Bool) -> Bool;
    pub(crate) fn BeginPaint(hwnd: Hwnd, paint: *mut PaintStruct) -> Hdc;
    pub(crate) fn EndPaint(hwnd: Hwnd, paint: *const PaintStruct) -> Bool;
    pub(crate) fn MonitorFromPoint(point: Point, flags: Dword) -> Handle;
    pub(crate) fn GetMonitorInfoW(monitor: Handle, info: *mut MonitorInfo) -> Bool;
    pub(crate) fn GetDC(hwnd: Hwnd) -> Hdc;
    pub(crate) fn ReleaseDC(hwnd: Hwnd, dc: Hdc) -> i32;
    pub(crate) fn FillRect(dc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
    pub(crate) fn CreateIconIndirect(info: *const super::gdi32::IconInfo) -> Hicon;
    pub(crate) fn DestroyIcon(icon: Hicon) -> Bool;
}

pub(crate) fn scale_for_dpi(value: i32, dpi: u32) -> i32 {
    let dpi = if dpi == 0 { DEFAULT_DPI } else { dpi };
    (value * dpi as i32 + DEFAULT_DPI as i32 / 2) / DEFAULT_DPI as i32
}

pub(crate) unsafe fn show_error(text: &str) {
    let text = super::wide(text);
    let caption = super::wide("CapsSwitchLung");
    MessageBoxW(null_mut(), text.as_ptr(), caption.as_ptr(), 0x10);
}
