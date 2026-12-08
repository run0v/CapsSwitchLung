use crate::layout::{LOCALE_EN_US, LOCALE_RU};
use crate::winapi::gdi32::*;
use crate::winapi::user32::*;
use crate::winapi::Hicon;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

const RU_FLAG_RLE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ru.rle"));
const US_FLAG_RLE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/us.rle"));
const FLAG_RENDER_WIDTH: u32 = 192;
const FLAG_RENDER_HEIGHT: u32 = 144;
const FLAG_IMAGE_BYTES: usize = (FLAG_RENDER_WIDTH * FLAG_RENDER_HEIGHT * 4) as usize;

static mut RU_FLAG_IMAGE: Option<FlagImage> = None;
static mut US_FLAG_IMAGE: Option<FlagImage> = None;

struct FlagImage {
    width: i32,
    height: i32,
    pixels: Vec<u8>,
}

pub(crate) unsafe fn draw_flag(
    dc: crate::winapi::Hdc,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    locale: u32,
    border_width: i32,
) {
    let image = match locale {
        LOCALE_RU => &raw const RU_FLAG_IMAGE,
        LOCALE_EN_US => &raw const US_FLAG_IMAGE,
        _ => null(),
    };
    let image = if image.is_null() {
        None
    } else {
        (*image).as_ref()
    };
    if let Some(image) = image {
        let mut info: BitmapInfo = zeroed();
        info.header.size = size_of::<BitmapInfoHeader>() as u32;
        info.header.width = image.width;
        info.header.height = -image.height;
        info.header.planes = 1;
        info.header.bit_count = 32;
        SetStretchBltMode(dc, HALFTONE);
        StretchDIBits(
            dc,
            x,
            y,
            width,
            height,
            0,
            0,
            image.width,
            image.height,
            image.pixels.as_ptr() as *const c_void,
            &info,
            0,
            SRCCOPY,
        );
    } else {
        fill_rect(dc, x, y, x + width, y + height, color(90, 90, 90));
    }

    if border_width > 0 {
        let null_brush = GetStockObject(NULL_BRUSH);
        let pen = CreatePen(PS_SOLID, border_width, color(90, 90, 90));
        let old_brush = SelectObject(dc, null_brush);
        let old_pen = SelectObject(dc, pen);
        Rectangle(dc, x, y, x + width + 1, y + height + 1);
        SelectObject(dc, old_pen);
        SelectObject(dc, old_brush);
        DeleteObject(pen);
    }
}

pub(crate) unsafe fn create_flag_icon(locale: u32) -> Hicon {
    let screen = GetDC(null_mut());
    let dc = CreateCompatibleDC(screen);
    let mask_dc = CreateCompatibleDC(screen);
    let color_bitmap = CreateCompatibleBitmap(screen, 24, 18);
    let mask_bitmap = CreateBitmap(24, 18, 1, 1, null());

    if dc.is_null() || mask_dc.is_null() || color_bitmap.is_null() || mask_bitmap.is_null() {
        if !color_bitmap.is_null() {
            DeleteObject(color_bitmap);
        }
        if !mask_bitmap.is_null() {
            DeleteObject(mask_bitmap);
        }
        if !dc.is_null() {
            DeleteDC(dc);
        }
        if !mask_dc.is_null() {
            DeleteDC(mask_dc);
        }
        ReleaseDC(null_mut(), screen);
        return null_mut();
    }

    SelectObject(dc, color_bitmap);
    SelectObject(mask_dc, mask_bitmap);
    fill_rect(mask_dc, 0, 0, 24, 18, color(0, 0, 0));
    draw_flag(dc, 0, 0, 24, 18, locale, 1);

    let info = IconInfo {
        is_icon: 1,
        x_hotspot: 0,
        y_hotspot: 0,
        mask: mask_bitmap,
        color: color_bitmap,
    };
    let icon = CreateIconIndirect(&info);

    DeleteObject(color_bitmap);
    DeleteObject(mask_bitmap);
    DeleteDC(dc);
    DeleteDC(mask_dc);
    ReleaseDC(null_mut(), screen);
    icon
}

fn decode_flag(bytes: &[u8]) -> Option<FlagImage> {
    if bytes.len() % 8 != 0 {
        return None;
    }
    let mut pixels = Vec::with_capacity(FLAG_IMAGE_BYTES);
    for run in bytes.chunks_exact(8) {
        let count = u32::from_le_bytes(run[..4].try_into().ok()?) as usize;
        if count == 0 {
            return None;
        }
        let run_bytes = count.checked_mul(4)?;
        if pixels.len().checked_add(run_bytes)? > FLAG_IMAGE_BYTES {
            return None;
        }
        for _ in 0..count {
            pixels.extend_from_slice(&run[4..]);
        }
    }
    if pixels.len() != FLAG_IMAGE_BYTES {
        return None;
    }
    Some(FlagImage {
        width: FLAG_RENDER_WIDTH as i32,
        height: FLAG_RENDER_HEIGHT as i32,
        pixels,
    })
}

pub(crate) unsafe fn load_flag_images() {
    RU_FLAG_IMAGE = decode_flag(RU_FLAG_RLE);
    US_FLAG_IMAGE = decode_flag(US_FLAG_RLE);
}
