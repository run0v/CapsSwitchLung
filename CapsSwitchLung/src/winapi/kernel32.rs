use super::{Bool, Dword, Handle, Hinstance};
use std::ffi::c_void;

pub(crate) const ERROR_ALREADY_EXISTS: Dword = 183;

#[link(name = "kernel32")]
extern "system" {
    pub(crate) fn GetModuleHandleW(module_name: *const u16) -> Hinstance;
    pub(crate) fn GetTickCount64() -> u64;
    pub(crate) fn CreateMutexW(
        attributes: *mut c_void,
        initial_owner: Bool,
        name: *const u16,
    ) -> Handle;
    pub(crate) fn GetLastError() -> Dword;
    pub(crate) fn LoadLibraryW(name: *const u16) -> Handle;
    pub(crate) fn GetProcAddress(module: Handle, name: *const u8) -> Handle;
    pub(crate) fn FreeLibrary(module: Handle) -> Bool;
    pub(crate) fn CloseHandle(handle: Handle) -> Bool;
}
