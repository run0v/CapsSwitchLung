use super::{Dword, Hkey};
use std::ffi::c_void;

pub(crate) const HKEY_CURRENT_USER: Hkey = 0x80000001usize as Hkey;
pub(crate) const KEY_QUERY_VALUE: Dword = 0x0001;
pub(crate) const KEY_SET_VALUE: Dword = 0x0002;
pub(crate) const REG_DWORD: Dword = 4;

#[link(name = "advapi32")]
extern "system" {
    pub(crate) fn RegCreateKeyExW(
        key: Hkey,
        subkey: *const u16,
        reserved: Dword,
        class: *mut u16,
        options: Dword,
        desired_access: Dword,
        security_attributes: *mut c_void,
        result: *mut Hkey,
        disposition: *mut Dword,
    ) -> i32;
    pub(crate) fn RegQueryValueExW(
        key: Hkey,
        value_name: *const u16,
        reserved: *mut Dword,
        value_type: *mut Dword,
        data: *mut u8,
        data_size: *mut Dword,
    ) -> i32;
    pub(crate) fn RegSetValueExW(
        key: Hkey,
        value_name: *const u16,
        reserved: Dword,
        value_type: Dword,
        data: *const u8,
        data_size: Dword,
    ) -> i32;
    pub(crate) fn RegCloseKey(key: Hkey) -> i32;
}
