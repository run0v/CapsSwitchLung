use super::{Dword, Handle, Hwnd};
use std::ffi::c_void;

pub(crate) const COINIT_APARTMENTTHREADED: Dword = 2;
pub(crate) const CLSCTX_INPROC_SERVER: Dword = 1;
pub(crate) const UIA_TEXT_PATTERN_ID: i32 = 10014;
pub(crate) const UIA_TEXT_PATTERN_2_ID: i32 = 10024;
pub(crate) const VT_I4: u16 = 3;
pub(crate) const VT_R8: u16 = 5;
pub(crate) const UIA_CONTROL_TYPE_PROPERTY_ID: i32 = 30003;
pub(crate) const UIA_CONTROL_TYPE_EDIT: i32 = 50004;
pub(crate) const UIA_CONTROL_TYPE_TEXT: i32 = 50020;
pub(crate) const UIA_CONTROL_TYPE_DOCUMENT: i32 = 50030;
pub(crate) const TREE_SCOPE_DESCENDANTS: i32 = 4;

#[repr(C)]
pub(crate) struct Guid {
    pub(crate) data1: u32,
    pub(crate) data2: u16,
    pub(crate) data3: u16,
    pub(crate) data4: [u8; 8],
}

#[repr(C)]
pub(crate) struct Variant {
    pub(crate) value_type: u16,
    pub(crate) reserved1: u16,
    pub(crate) reserved2: u16,
    pub(crate) reserved3: u16,
    pub(crate) value: isize,
}

pub(crate) const CLSID_UI_AUTOMATION: Guid = Guid {
    data1: 0xFF48DBA4,
    data2: 0x60EF,
    data3: 0x4201,
    data4: [0xAA, 0x87, 0x54, 0x10, 0x3E, 0xEF, 0x59, 0x4E],
};
pub(crate) const IID_UI_AUTOMATION: Guid = Guid {
    data1: 0x30CBE57D,
    data2: 0xD9D0,
    data3: 0x452A,
    data4: [0xAB, 0x13, 0x7A, 0xC5, 0xAC, 0x48, 0x25, 0xEE],
};
pub(crate) const IID_I_ACCESSIBLE: Guid = Guid {
    data1: 0x618736E0,
    data2: 0x3C3D,
    data3: 0x11CF,
    data4: [0x81, 0x0C, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71],
};

pub(crate) type AccessibleObjectFromWindowFn =
    unsafe extern "system" fn(Hwnd, Dword, *const Guid, *mut Handle) -> i32;

#[link(name = "ole32")]
extern "system" {
    pub(crate) fn CoInitializeEx(reserved: *const c_void, model: Dword) -> i32;
    pub(crate) fn CoUninitialize();
    pub(crate) fn CoCreateInstance(
        class_id: *const Guid,
        outer: *mut c_void,
        context: Dword,
        interface_id: *const Guid,
        result: *mut *mut c_void,
    ) -> i32;
}

#[link(name = "oleaut32")]
extern "system" {
    pub(crate) fn SafeArrayGetDim(array: *mut c_void) -> u32;
    pub(crate) fn SafeArrayGetVartype(array: *mut c_void, value_type: *mut u16) -> i32;
    pub(crate) fn SafeArrayGetLBound(
        array: *mut c_void,
        dimension: u32,
        lower_bound: *mut i32,
    ) -> i32;
    pub(crate) fn SafeArrayGetUBound(
        array: *mut c_void,
        dimension: u32,
        upper_bound: *mut i32,
    ) -> i32;
    pub(crate) fn SafeArrayAccessData(array: *mut c_void, data: *mut *mut c_void) -> i32;
    pub(crate) fn SafeArrayUnaccessData(array: *mut c_void) -> i32;
    pub(crate) fn SafeArrayDestroy(array: *mut c_void) -> i32;
}
