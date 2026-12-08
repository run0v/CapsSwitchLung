use crate::com::{com_method, ComObject};
use crate::winapi::com::*;
use crate::winapi::kernel32::{FreeLibrary, GetProcAddress, LoadLibraryW};
use crate::winapi::user32::*;
use crate::winapi::{wide, Handle, Hwnd};
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

static mut COM_INITIALIZED: bool = false;
static mut AUTOMATION: Handle = null_mut();
static mut OLEACC_MODULE: Handle = null_mut();
static mut ACCESSIBLE_OBJECT_FROM_WINDOW: Handle = null_mut();

unsafe fn text_range_bounds(range: Handle) -> Option<(Point, i32)> {
    let get_rectangles: unsafe extern "system" fn(Handle, *mut Handle) -> i32 =
        com_method(range, 10);
    let mut array = null_mut();
    if get_rectangles(range, &mut array) < 0 || array.is_null() {
        return None;
    }
    let mut value_type = 0;
    let mut lower = 0;
    let mut upper = -1;
    if SafeArrayGetDim(array) != 1
        || SafeArrayGetVartype(array, &mut value_type) < 0
        || value_type != VT_R8
        || SafeArrayGetLBound(array, 1, &mut lower) < 0
        || SafeArrayGetUBound(array, 1, &mut upper) < 0
        || upper as i64 - lower as i64 + 1 < 4
    {
        SafeArrayDestroy(array);
        return None;
    }
    let mut data = null_mut();
    if SafeArrayAccessData(array, &mut data) < 0 || data.is_null() {
        SafeArrayDestroy(array);
        return None;
    }
    let values = std::slice::from_raw_parts(data as *const f64, 4);
    let rect =
        if values.iter().all(|value| value.is_finite()) && values[2] >= 0.0 && values[3] >= 0.0 {
            Some((
                Point {
                    x: values[0].round() as i32,
                    y: (values[1] + values[3]).round() as i32,
                },
                values[2].round() as i32,
            ))
        } else {
            None
        };
    SafeArrayUnaccessData(array);
    SafeArrayDestroy(array);
    rect
}

unsafe fn text_range_position(range: Handle) -> Option<Point> {
    let expand: unsafe extern "system" fn(Handle, i32) -> i32 = com_method(range, 6);
    expand(range, 0);
    if let Some((point, _)) = text_range_bounds(range) {
        return Some(point);
    }

    expand(range, 3);
    if let Some((mut point, width)) = text_range_bounds(range) {
        point.x += width;
        return Some(point);
    }
    None
}

unsafe fn text_pattern_selection_position(element: Handle) -> Option<Point> {
    let get_pattern: unsafe extern "system" fn(Handle, i32, *mut Handle) -> i32 =
        com_method(element, 16);
    let mut pattern = null_mut();
    if get_pattern(element, UIA_TEXT_PATTERN_ID, &mut pattern) < 0 || pattern.is_null() {
        return None;
    }
    let pattern = ComObject(pattern);

    let get_selection: unsafe extern "system" fn(Handle, *mut Handle) -> i32 =
        com_method(pattern.0, 5);
    let mut ranges = null_mut();
    if get_selection(pattern.0, &mut ranges) < 0 || ranges.is_null() {
        return None;
    }
    let ranges = ComObject(ranges);
    let get_length: unsafe extern "system" fn(Handle, *mut i32) -> i32 = com_method(ranges.0, 3);
    let mut length = 0;
    if get_length(ranges.0, &mut length) < 0 || length == 0 {
        return None;
    }
    let get_element: unsafe extern "system" fn(Handle, i32, *mut Handle) -> i32 =
        com_method(ranges.0, 4);
    let mut range = null_mut();
    if get_element(ranges.0, 0, &mut range) < 0 || range.is_null() {
        return None;
    }
    let range = ComObject(range);
    let move_endpoint: unsafe extern "system" fn(Handle, i32, Handle, i32) -> i32 =
        com_method(range.0, 15);
    move_endpoint(range.0, 0, range.0, 1);
    text_range_position(range.0)
}

unsafe fn uia_active_caret_position(element: Handle) -> Option<Option<Point>> {
    let get_pattern: unsafe extern "system" fn(Handle, i32, *mut Handle) -> i32 =
        com_method(element, 16);
    let mut pattern = null_mut();
    if get_pattern(element, UIA_TEXT_PATTERN_2_ID, &mut pattern) < 0 || pattern.is_null() {
        return None;
    }
    let pattern = ComObject(pattern);
    let get_caret: unsafe extern "system" fn(Handle, *mut i32, *mut Handle) -> i32 =
        com_method(pattern.0, 10);
    let mut is_active = 0;
    let mut range = null_mut();
    if get_caret(pattern.0, &mut is_active, &mut range) < 0 || range.is_null() {
        return None;
    }
    let range = ComObject(range);
    if is_active == 0 {
        return Some(None);
    }
    Some(text_range_position(range.0))
}

unsafe fn uia_control_type(element: Handle) -> Option<i32> {
    let get_property: unsafe extern "system" fn(Handle, i32, *mut Variant) -> i32 =
        com_method(element, 10);
    let mut value: Variant = zeroed();
    if get_property(element, UIA_CONTROL_TYPE_PROPERTY_ID, &mut value) < 0
        || value.value_type != VT_I4
    {
        None
    } else {
        Some(value.value as i32)
    }
}

unsafe fn uia_element_caret_position(element: Handle) -> Option<Point> {
    if let Some(point) = uia_active_caret_position(element) {
        return point;
    }
    match uia_control_type(element) {
        Some(UIA_CONTROL_TYPE_EDIT | UIA_CONTROL_TYPE_TEXT) => {
            text_pattern_selection_position(element)
        }
        _ => None,
    }
}

unsafe fn uia_document_caret_position(automation: Handle) -> Option<Point> {
    let foreground = GetForegroundWindow();
    if foreground.is_null() {
        return None;
    }
    let element_from_handle: unsafe extern "system" fn(Handle, Hwnd, *mut Handle) -> i32 =
        com_method(automation, 6);
    let mut window_element = null_mut();
    if element_from_handle(automation, foreground, &mut window_element) < 0
        || window_element.is_null()
    {
        return None;
    }
    let window_element = ComObject(window_element);

    let mut property_value: Variant = zeroed();
    property_value.value_type = VT_I4;
    property_value.value = UIA_CONTROL_TYPE_DOCUMENT as isize;
    let create_condition: unsafe extern "system" fn(Handle, i32, Variant, *mut Handle) -> i32 =
        com_method(automation, 23);
    let mut condition = null_mut();
    if create_condition(
        automation,
        UIA_CONTROL_TYPE_PROPERTY_ID,
        property_value,
        &mut condition,
    ) < 0
        || condition.is_null()
    {
        return None;
    }
    let condition = ComObject(condition);

    let find_first: unsafe extern "system" fn(Handle, i32, Handle, *mut Handle) -> i32 =
        com_method(window_element.0, 5);
    let mut document = null_mut();
    if find_first(
        window_element.0,
        TREE_SCOPE_DESCENDANTS,
        condition.0,
        &mut document,
    ) < 0
        || document.is_null()
    {
        return None;
    }
    let document = ComObject(document);
    uia_active_caret_position(document.0).flatten()
}

unsafe fn uia_text_caret_position_inner() -> Option<Point> {
    if AUTOMATION.is_null() {
        if CoCreateInstance(
            &CLSID_UI_AUTOMATION,
            null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_UI_AUTOMATION,
            &raw mut AUTOMATION,
        ) < 0
            || AUTOMATION.is_null()
        {
            return None;
        }
    }

    let get_focused: unsafe extern "system" fn(Handle, *mut Handle) -> i32 =
        com_method(AUTOMATION, 8);
    let mut element = null_mut();
    if get_focused(AUTOMATION, &mut element) >= 0 && !element.is_null() {
        let element = ComObject(element);
        if let Some(point) = uia_element_caret_position(element.0) {
            return Some(point);
        }
    }

    uia_document_caret_position(AUTOMATION)
}

unsafe fn msaa_text_caret_position() -> Option<Point> {
    if ACCESSIBLE_OBJECT_FROM_WINDOW.is_null() {
        let library_name = wide("oleacc.dll");
        OLEACC_MODULE = LoadLibraryW(library_name.as_ptr());
        if OLEACC_MODULE.is_null() {
            return None;
        }
        ACCESSIBLE_OBJECT_FROM_WINDOW =
            GetProcAddress(OLEACC_MODULE, b"AccessibleObjectFromWindow\0".as_ptr());
        if ACCESSIBLE_OBJECT_FROM_WINDOW.is_null() {
            FreeLibrary(OLEACC_MODULE);
            OLEACC_MODULE = null_mut();
            return None;
        }
    }
    msaa_text_caret_position_inner(std::mem::transmute(ACCESSIBLE_OBJECT_FROM_WINDOW))
}

unsafe fn msaa_text_caret_position_inner(
    accessible_object_from_window: AccessibleObjectFromWindowFn,
) -> Option<Point> {
    let foreground = GetForegroundWindow();
    if foreground.is_null() {
        return None;
    }
    let thread = GetWindowThreadProcessId(foreground, null_mut());
    let mut info: GuiThreadInfo = zeroed();
    info.size = size_of::<GuiThreadInfo>() as u32;
    if GetGUIThreadInfo(thread, &mut info) == 0 || info.focus_window.is_null() {
        return None;
    }

    let mut accessible = null_mut();
    if accessible_object_from_window(
        info.focus_window,
        OBJID_CARET,
        &IID_I_ACCESSIBLE,
        &mut accessible,
    ) < 0
        || accessible.is_null()
    {
        return None;
    }
    let accessible = ComObject(accessible);
    let acc_location: unsafe extern "system" fn(
        Handle,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut i32,
        Variant,
    ) -> i32 = com_method(accessible.0, 21);
    let mut x = 0;
    let mut y = 0;
    let mut width = 0;
    let mut height = 0;
    let mut child: Variant = zeroed();
    child.value_type = VT_I4;
    if acc_location(accessible.0, &mut x, &mut y, &mut width, &mut height, child) != 0
        || width < 0
        || height <= 0
    {
        None
    } else {
        Some(Point { x, y: y + height })
    }
}

unsafe fn com_text_caret_position() -> Option<Point> {
    if !COM_INITIALIZED {
        if CoInitializeEx(null(), COINIT_APARTMENTTHREADED) < 0 {
            return None;
        }
        COM_INITIALIZED = true;
    }
    uia_text_caret_position_inner().or_else(|| msaa_text_caret_position())
}

pub(crate) unsafe fn shutdown() {
    if !AUTOMATION.is_null() {
        let automation = ComObject(AUTOMATION);
        AUTOMATION = null_mut();
        drop(automation);
    }
    ACCESSIBLE_OBJECT_FROM_WINDOW = null_mut();
    if !OLEACC_MODULE.is_null() {
        FreeLibrary(OLEACC_MODULE);
        OLEACC_MODULE = null_mut();
    }
    if COM_INITIALIZED {
        CoUninitialize();
        COM_INITIALIZED = false;
    }
}

pub(crate) unsafe fn text_caret_position() -> Option<Point> {
    if let Some(point) = com_text_caret_position() {
        return Some(point);
    }
    win32_text_caret_position()
}

unsafe fn win32_text_caret_position() -> Option<Point> {
    let foreground = GetForegroundWindow();
    if foreground.is_null() {
        return None;
    }

    let thread = GetWindowThreadProcessId(foreground, null_mut());
    let mut info: GuiThreadInfo = zeroed();
    info.size = size_of::<GuiThreadInfo>() as u32;
    if GetGUIThreadInfo(thread, &mut info) == 0 || info.caret_window.is_null() {
        return None;
    }

    let mut point = Point {
        x: info.caret_rect.left,
        y: info.caret_rect.bottom,
    };
    if ClientToScreen(info.caret_window, &mut point) == 0 {
        None
    } else {
        Some(point)
    }
}

pub(crate) unsafe fn mouse_anchor() -> Option<Point> {
    let mut cursor: Point = zeroed();
    if GetCursorPos(&mut cursor) == 0 {
        None
    } else {
        Some(cursor)
    }
}
