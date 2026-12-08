pub(crate) mod com;
pub(crate) mod comctl32;
pub(crate) mod gdi32;
pub(crate) mod kernel32;
pub(crate) mod registry;
pub(crate) mod shell32;
pub(crate) mod user32;

use std::ffi::c_void;

pub(crate) type Bool = i32;
pub(crate) type Dword = u32;
pub(crate) type Handle = *mut c_void;
pub(crate) type Hwnd = Handle;
pub(crate) type Hhook = Handle;
pub(crate) type Hicon = Handle;
pub(crate) type Hinstance = Handle;
pub(crate) type Hmenu = Handle;
pub(crate) type Hdc = Handle;
pub(crate) type Hbitmap = Handle;
pub(crate) type Hbrush = Handle;
pub(crate) type HgdiObject = Handle;
pub(crate) type Hkey = Handle;
pub(crate) type Wparam = usize;
pub(crate) type Lparam = isize;
pub(crate) type Lresult = isize;

pub(crate) fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(Some(0)).collect()
}
