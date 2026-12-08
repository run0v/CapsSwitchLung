use super::com::Guid;
use super::{Bool, Dword, Hicon, Hwnd};

pub(crate) const NIM_ADD: Dword = 0;
pub(crate) const NIM_MODIFY: Dword = 1;
pub(crate) const NIM_DELETE: Dword = 2;
pub(crate) const NIF_MESSAGE: Dword = 0x0001;
pub(crate) const NIF_ICON: Dword = 0x0002;
pub(crate) const NIF_TIP: Dword = 0x0004;

#[repr(C)]
pub(crate) struct NotifyIconDataW {
    pub(crate) size: Dword,
    pub(crate) hwnd: Hwnd,
    pub(crate) id: u32,
    pub(crate) flags: Dword,
    pub(crate) callback_message: Dword,
    pub(crate) icon: Hicon,
    pub(crate) tip: [u16; 128],
    pub(crate) state: Dword,
    pub(crate) state_mask: Dword,
    pub(crate) info: [u16; 256],
    pub(crate) timeout_or_version: Dword,
    pub(crate) info_title: [u16; 64],
    pub(crate) info_flags: Dword,
    pub(crate) guid: Guid,
    pub(crate) balloon_icon: Hicon,
}

#[link(name = "shell32")]
extern "system" {
    pub(crate) fn Shell_NotifyIconW(message: Dword, data: *mut NotifyIconDataW) -> Bool;
}
