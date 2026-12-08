use crate::flags::draw_flag;
use crate::layout::LOCALE_RU;
use crate::popup;
use crate::settings::{self, Settings, MAX_DURATION, MAX_SIZE, MIN_DURATION, MIN_SIZE, SIZE_STEP};
use crate::winapi::comctl32::InitCommonControls;
use crate::winapi::gdi32::*;
use crate::winapi::kernel32::{GetLastError, GetModuleHandleW};
use crate::winapi::user32::*;
use crate::winapi::{
    wide, Dword, Handle, Hbrush, Hdc, HgdiObject, Hmenu, Hwnd, Lparam, Lresult, Wparam,
};
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

const SETTINGS_SIZE: usize = 100;
const SETTINGS_ALWAYS_VISIBLE: usize = 104;
const SETTINGS_DURATION: usize = 105;
const PREVIEW_X: i32 = 348;
const PREVIEW_Y: i32 = 8;
const PREVIEW_WIDTH: i32 = 82;
const PREVIEW_HEIGHT: i32 = 62;

static mut SETTINGS_HWND: Hwnd = null_mut();
static mut OWNER_HWND: Hwnd = null_mut();
static mut SETTINGS_FONT: HgdiObject = null_mut();
static mut SETTINGS_EDIT_BRUSH: Hbrush = null_mut();
static mut SETTINGS_SIZE_CONTROL: Hwnd = null_mut();
static mut SETTINGS_SIZE_VALUE_CONTROL: Hwnd = null_mut();
static mut SETTINGS_ALWAYS_VISIBLE_CONTROL: Hwnd = null_mut();
static mut SETTINGS_DURATION_CONTROL: Hwnd = null_mut();

unsafe fn create_settings_control(
    parent: Hwnd,
    class_name: &str,
    text: &str,
    style: Dword,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    id: usize,
    dpi: u32,
) -> Hwnd {
    let class_name = wide(class_name);
    let text = wide(text);
    let control = CreateWindowExW(
        0,
        class_name.as_ptr(),
        text.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        scale_for_dpi(x, dpi),
        scale_for_dpi(y, dpi),
        scale_for_dpi(width, dpi),
        scale_for_dpi(height, dpi),
        parent,
        id as Hmenu,
        GetModuleHandleW(null()),
        null_mut(),
    );
    if !control.is_null() && !SETTINGS_FONT.is_null() {
        SendMessageW(control, WM_SETFONT, SETTINGS_FONT as usize, 1);
    }
    control
}

unsafe fn selected_size() -> Option<u32> {
    let position = SendMessageW(SETTINGS_SIZE_CONTROL, TBM_GETPOS, 0, 0);
    if position < 0 {
        return None;
    }
    let size = MIN_SIZE + position as u32 * SIZE_STEP;
    (size <= MAX_SIZE).then_some(size)
}

unsafe fn update_settings_size_value() {
    if let Some(size) = selected_size() {
        let text = wide(&format!("{size}%"));
        SetWindowTextW(SETTINGS_SIZE_VALUE_CONTROL, text.as_ptr());
    }
}

fn preview_rect(dpi: u32) -> Rect {
    Rect {
        left: scale_for_dpi(PREVIEW_X, dpi),
        top: scale_for_dpi(PREVIEW_Y, dpi),
        right: scale_for_dpi(PREVIEW_X + PREVIEW_WIDTH, dpi),
        bottom: scale_for_dpi(PREVIEW_Y + PREVIEW_HEIGHT, dpi),
    }
}

unsafe fn invalidate_size_preview(hwnd: Hwnd) {
    let rect = preview_rect(GetDpiForWindow(hwnd));
    InvalidateRect(hwnd, &rect, 1);
}

unsafe fn draw_size_preview(dc: Hdc, dpi: u32) {
    let rect = preview_rect(dpi);
    fill_rect(
        dc,
        rect.left,
        rect.top,
        rect.right,
        rect.bottom,
        color(255, 255, 255),
    );

    let null_brush = GetStockObject(NULL_BRUSH);
    let pen = CreatePen(PS_SOLID, scale_for_dpi(1, dpi).max(1), color(190, 190, 190));
    let old_brush = SelectObject(dc, null_brush);
    let old_pen = SelectObject(dc, pen);
    Rectangle(dc, rect.left, rect.top, rect.right, rect.bottom);
    SelectObject(dc, old_pen);
    SelectObject(dc, old_brush);
    DeleteObject(pen);

    let size = selected_size().unwrap_or_else(|| settings::get().size_percent);
    let (width, height) = popup::flag_dimensions(size, dpi);
    draw_flag(
        dc,
        (rect.left + rect.right - width) / 2,
        (rect.top + rect.bottom - height) / 2,
        width,
        height,
        LOCALE_RU,
        0,
    );
}

unsafe fn create_settings_controls(hwnd: Hwnd) -> bool {
    InitCommonControls();
    let dpi = GetDpiForWindow(hwnd);
    let settings = settings::get();
    let face_name = wide("Segoe UI");
    SETTINGS_FONT = CreateFontW(
        -scale_for_dpi(12, dpi),
        0,
        0,
        0,
        FW_NORMAL,
        0,
        0,
        0,
        DEFAULT_CHARSET,
        0,
        0,
        CLEARTYPE_QUALITY,
        0,
        face_name.as_ptr(),
    );
    SETTINGS_EDIT_BRUSH = CreateSolidBrush(color(255, 255, 255));

    create_settings_control(hwnd, "STATIC", "Размер флага:", 0, 16, 20, 135, 20, 0, dpi);
    SETTINGS_SIZE_VALUE_CONTROL =
        create_settings_control(hwnd, "STATIC", "100%", 0, 160, 20, 45, 20, 0, dpi);
    SETTINGS_SIZE_CONTROL = create_settings_control(
        hwnd,
        "msctls_trackbar32",
        "",
        WS_TABSTOP | TBS_AUTOTICKS,
        210,
        16,
        128,
        30,
        SETTINGS_SIZE,
        dpi,
    );

    SETTINGS_ALWAYS_VISIBLE_CONTROL = create_settings_control(
        hwnd,
        "BUTTON",
        "Постоянно при вводе текста",
        WS_TABSTOP | BS_AUTOCHECKBOX,
        16,
        80,
        300,
        20,
        SETTINGS_ALWAYS_VISIBLE,
        dpi,
    );
    create_settings_control(
        hwnd,
        "STATIC",
        "Время показа (мс):",
        0,
        16,
        120,
        135,
        20,
        0,
        dpi,
    );
    SETTINGS_DURATION_CONTROL = create_settings_control(
        hwnd,
        "EDIT",
        &settings.display_duration_ms.to_string(),
        WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL,
        160,
        116,
        90,
        24,
        SETTINGS_DURATION,
        dpi,
    );

    create_settings_control(
        hwnd,
        "STATIC",
        "В поле ввода флаг следует за текстовым курсором.\nВне поля — временно у мыши после смены раскладки.",
        0,
        16,
        160,
        410,
        60,
        0,
        dpi,
    );
    let save = create_settings_control(
        hwnd,
        "BUTTON",
        "Сохранить",
        WS_TABSTOP | BS_DEFPUSHBUTTON,
        230,
        248,
        90,
        26,
        IDOK,
        dpi,
    );
    let cancel = create_settings_control(
        hwnd,
        "BUTTON",
        "Отмена",
        WS_TABSTOP | BS_PUSHBUTTON,
        330,
        248,
        90,
        26,
        IDCANCEL,
        dpi,
    );

    if SETTINGS_EDIT_BRUSH.is_null()
        || SETTINGS_SIZE_CONTROL.is_null()
        || SETTINGS_SIZE_VALUE_CONTROL.is_null()
        || SETTINGS_ALWAYS_VISIBLE_CONTROL.is_null()
        || SETTINGS_DURATION_CONTROL.is_null()
        || save.is_null()
        || cancel.is_null()
    {
        return false;
    }

    let size_position = (settings.size_percent - MIN_SIZE) / SIZE_STEP;
    let max_position = (MAX_SIZE - MIN_SIZE) / SIZE_STEP;
    SendMessageW(
        SETTINGS_SIZE_CONTROL,
        TBM_SETRANGE,
        1,
        (max_position << 16) as Lparam,
    );
    SendMessageW(SETTINGS_SIZE_CONTROL, TBM_SETTICFREQ, 1, 0);
    SendMessageW(
        SETTINGS_SIZE_CONTROL,
        TBM_SETPOS,
        1,
        size_position as Lparam,
    );
    update_settings_size_value();
    SendMessageW(
        SETTINGS_ALWAYS_VISIBLE_CONTROL,
        BM_SETCHECK,
        settings.persistent_while_typing as usize,
        0,
    );
    SendMessageW(SETTINGS_DURATION_CONTROL, EM_SETLIMITTEXT, 5, 0);
    true
}

unsafe fn settings_error(hwnd: Hwnd, text: &str) {
    let text = wide(text);
    let caption = wide("Настройки CapsSwitchLung");
    MessageBoxW(hwnd, text.as_ptr(), caption.as_ptr(), 0x10);
}

unsafe fn control_text(hwnd: Hwnd) -> Option<String> {
    let length = GetWindowTextLengthW(hwnd);
    if length < 0 {
        return None;
    }
    let mut buffer = vec![0u16; length as usize + 1];
    let copied = GetWindowTextW(hwnd, buffer.as_mut_ptr(), length + 1);
    if copied < 0 {
        None
    } else {
        String::from_utf16(&buffer[..copied as usize]).ok()
    }
}

unsafe fn read_duration(hwnd: Hwnd) -> Option<u32> {
    let value =
        control_text(SETTINGS_DURATION_CONTROL).and_then(|text| text.trim().parse::<u32>().ok());
    match value {
        Some(value) if (MIN_DURATION..=MAX_DURATION).contains(&value) => Some(value),
        _ => {
            settings_error(
                hwnd,
                &format!("Время показа должно быть от {MIN_DURATION} до {MAX_DURATION} мс."),
            );
            SetFocus(SETTINGS_DURATION_CONTROL);
            None
        }
    }
}

unsafe fn save_settings_form(hwnd: Hwnd) {
    let Some(size_percent) = selected_size() else {
        settings_error(hwnd, "Выберите размер флага.");
        return;
    };
    let Some(display_duration_ms) = read_duration(hwnd) else {
        return;
    };

    let new_settings = Settings {
        size_percent,
        persistent_while_typing: SendMessageW(SETTINGS_ALWAYS_VISIBLE_CONTROL, BM_GETCHECK, 0, 0)
            == BST_CHECKED as Lresult,
        display_duration_ms,
    };
    if !settings::save_settings(new_settings) {
        settings_error(hwnd, "Не удалось сохранить настройки в реестре.");
        return;
    }

    settings::set(new_settings);
    popup::hide(OWNER_HWND);
    DestroyWindow(hwnd);
}

unsafe extern "system" fn settings_proc(
    hwnd: Hwnd,
    message: u32,
    w_param: Wparam,
    l_param: Lparam,
) -> Lresult {
    if message == WM_CREATE {
        if create_settings_controls(hwnd) {
            return 0;
        }
        settings_error(null_mut(), "Не удалось создать элементы окна настроек.");
        return -1;
    }

    if message == WM_CTLCOLOREDIT || message == WM_CTLCOLORBTN || message == WM_CTLCOLORSTATIC {
        let dc = w_param as Hdc;
        SetTextColor(dc, color(0, 0, 0));
        SetBkColor(dc, color(255, 255, 255));
        return SETTINGS_EDIT_BRUSH as Lresult;
    }

    if message == WM_PAINT {
        let dpi = GetDpiForWindow(hwnd);
        let mut paint: PaintStruct = zeroed();
        let dc = BeginPaint(hwnd, &mut paint);
        draw_size_preview(dc, dpi);
        EndPaint(hwnd, &paint);
        return 0;
    }

    if message == WM_COMMAND {
        match w_param & 0xFFFF {
            IDOK => save_settings_form(hwnd),
            IDCANCEL => {
                DestroyWindow(hwnd);
            }
            _ => {}
        }
        return 0;
    }

    if message == WM_HSCROLL {
        if l_param == SETTINGS_SIZE_CONTROL as Lparam {
            update_settings_size_value();
            invalidate_size_preview(hwnd);
        }
        return 0;
    }

    if message == WM_CLOSE {
        DestroyWindow(hwnd);
        return 0;
    }

    if message == WM_DESTROY {
        SETTINGS_HWND = null_mut();
        OWNER_HWND = null_mut();
        SETTINGS_SIZE_CONTROL = null_mut();
        SETTINGS_SIZE_VALUE_CONTROL = null_mut();
        SETTINGS_ALWAYS_VISIBLE_CONTROL = null_mut();
        SETTINGS_DURATION_CONTROL = null_mut();
        if !SETTINGS_FONT.is_null() {
            DeleteObject(SETTINGS_FONT);
            SETTINGS_FONT = null_mut();
        }
        if !SETTINGS_EDIT_BRUSH.is_null() {
            DeleteObject(SETTINGS_EDIT_BRUSH);
            SETTINGS_EDIT_BRUSH = null_mut();
        }
        return 0;
    }

    DefWindowProcW(hwnd, message, w_param, l_param)
}

pub(crate) unsafe fn show_settings_window(owner: Hwnd, dpi_source: Hwnd) {
    if !SETTINGS_HWND.is_null() {
        SetForegroundWindow(SETTINGS_HWND);
        return;
    }

    OWNER_HWND = owner;
    let class_name = wide("CapsSwitchLungSettings");
    let class = WndClassW {
        style: 0,
        wnd_proc: Some(settings_proc),
        class_extra: 0,
        window_extra: 0,
        instance: GetModuleHandleW(null()),
        icon: null_mut(),
        cursor: LoadCursorW(null_mut(), IDC_ARROW),
        background: (COLOR_WINDOW + 1) as Handle,
        menu_name: null(),
        class_name: class_name.as_ptr(),
    };
    if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
        show_error("Не удалось зарегистрировать окно настроек.");
        return;
    }

    let dpi = GetDpiForWindow(dpi_source);
    let width = scale_for_dpi(450, dpi);
    let height = scale_for_dpi(320, dpi);
    let mut cursor: Point = zeroed();
    GetCursorPos(&mut cursor);
    let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);
    let mut info: MonitorInfo = zeroed();
    info.size = size_of::<MonitorInfo>() as u32;
    let mut x = cursor.x - width / 2;
    let mut y = cursor.y - height / 2;
    if GetMonitorInfoW(monitor, &mut info) != 0 {
        x = info.work.left + (info.work.right - info.work.left - width) / 2;
        y = info.work.top + (info.work.bottom - info.work.top - height) / 2;
    }

    let title = wide("Настройки CapsSwitchLung");
    SETTINGS_HWND = CreateWindowExW(
        0,
        class_name.as_ptr(),
        title.as_ptr(),
        WS_CAPTION | WS_SYSMENU,
        x,
        y,
        width,
        height,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null_mut(),
    );
    if SETTINGS_HWND.is_null() {
        show_error("Не удалось создать окно настроек.");
        return;
    }
    ShowWindow(SETTINGS_HWND, SW_SHOW);
    SetForegroundWindow(SETTINGS_HWND);
}

pub(crate) fn settings_hwnd() -> Hwnd {
    unsafe { SETTINGS_HWND }
}

pub(crate) unsafe fn destroy_settings_window() {
    if !SETTINGS_HWND.is_null() {
        DestroyWindow(SETTINGS_HWND);
    }
}
