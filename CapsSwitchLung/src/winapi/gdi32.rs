use super::user32::Rect;
use super::{Bool, Dword, Hbitmap, Hbrush, Hdc, HgdiObject};
use std::ffi::c_void;

pub(crate) const DEFAULT_CHARSET: Dword = 1;
pub(crate) const CLEARTYPE_QUALITY: Dword = 5;
pub(crate) const FW_NORMAL: i32 = 400;
pub(crate) const NULL_BRUSH: i32 = 5;
pub(crate) const HALFTONE: i32 = 4;
pub(crate) const SRCCOPY: Dword = 0x00CC0020;
pub(crate) const PS_SOLID: i32 = 0;

#[repr(C)]
pub(crate) struct BitmapInfoHeader {
    pub(crate) size: Dword,
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) planes: u16,
    pub(crate) bit_count: u16,
    pub(crate) compression: Dword,
    pub(crate) size_image: Dword,
    pub(crate) x_pels_per_meter: i32,
    pub(crate) y_pels_per_meter: i32,
    pub(crate) colors_used: Dword,
    pub(crate) important_colors: Dword,
}

#[repr(C)]
pub(crate) struct BitmapInfo {
    pub(crate) header: BitmapInfoHeader,
    pub(crate) colors: [u32; 0],
}

#[repr(C)]
pub(crate) struct IconInfo {
    pub(crate) is_icon: Bool,
    pub(crate) x_hotspot: Dword,
    pub(crate) y_hotspot: Dword,
    pub(crate) mask: Hbitmap,
    pub(crate) color: Hbitmap,
}

#[link(name = "gdi32")]
extern "system" {
    pub(crate) fn CreateSolidBrush(color: Dword) -> Hbrush;
    pub(crate) fn CreatePen(style: i32, width: i32, color: Dword) -> HgdiObject;
    pub(crate) fn GetStockObject(object: i32) -> HgdiObject;
    pub(crate) fn SelectObject(dc: Hdc, object: HgdiObject) -> HgdiObject;
    pub(crate) fn DeleteObject(object: HgdiObject) -> Bool;
    pub(crate) fn Rectangle(dc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> Bool;
    pub(crate) fn SetStretchBltMode(dc: Hdc, mode: i32) -> i32;
    pub(crate) fn StretchDIBits(
        dc: Hdc,
        x_dest: i32,
        y_dest: i32,
        dest_width: i32,
        dest_height: i32,
        x_src: i32,
        y_src: i32,
        src_width: i32,
        src_height: i32,
        bits: *const c_void,
        info: *const BitmapInfo,
        usage: Dword,
        raster_operation: Dword,
    ) -> i32;
    pub(crate) fn CreateCompatibleDC(dc: Hdc) -> Hdc;
    pub(crate) fn DeleteDC(dc: Hdc) -> Bool;
    pub(crate) fn CreateCompatibleBitmap(dc: Hdc, width: i32, height: i32) -> Hbitmap;
    pub(crate) fn CreateBitmap(
        width: i32,
        height: i32,
        planes: u32,
        bits_per_pixel: u32,
        bits: *const c_void,
    ) -> Hbitmap;
    pub(crate) fn SetTextColor(dc: Hdc, color: Dword) -> Dword;
    pub(crate) fn SetBkColor(dc: Hdc, color: Dword) -> Dword;
    pub(crate) fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: Dword,
        underline: Dword,
        strike_out: Dword,
        char_set: Dword,
        output_precision: Dword,
        clip_precision: Dword,
        quality: Dword,
        pitch_and_family: Dword,
        face_name: *const u16,
    ) -> HgdiObject;
}

pub(crate) fn color(red: u8, green: u8, blue: u8) -> Dword {
    red as u32 | ((green as u32) << 8) | ((blue as u32) << 16)
}

pub(crate) unsafe fn fill_rect(dc: Hdc, left: i32, top: i32, right: i32, bottom: i32, fill: Dword) {
    if right <= left || bottom <= top {
        return;
    }
    let brush = CreateSolidBrush(fill);
    let rect = Rect {
        left,
        top,
        right,
        bottom,
    };
    super::user32::FillRect(dc, &rect, brush);
    DeleteObject(brush);
}
