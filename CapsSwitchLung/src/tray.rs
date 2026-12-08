use crate::flags::create_flag_icon;
use crate::layout::locale_name;
use crate::winapi::shell32::*;
use crate::winapi::user32::*;
use crate::winapi::{wide, Hicon, Hwnd};
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

pub(crate) const TRAY_MESSAGE: u32 = WM_APP + 1;

static mut ICON_DATA: Option<NotifyIconDataW> = None;
static mut TRAY_ICON: Hicon = null_mut();

pub(crate) enum TrayCommand {
    OpenSettings,
    Exit,
}

pub(crate) unsafe fn update_tray_icon(locale: u32) {
    let icon_data = &raw mut ICON_DATA;
    let Some(data) = &mut *icon_data else {
        return;
    };
    let icon = create_flag_icon(locale);
    if icon.is_null() {
        return;
    }

    data.flags = NIF_ICON | NIF_TIP;
    data.icon = icon;
    data.tip = [0; 128];
    let tip = wide(locale_name(locale));
    let count = tip.len().min(data.tip.len());
    data.tip[..count].copy_from_slice(&tip[..count]);

    if Shell_NotifyIconW(NIM_MODIFY, data) != 0 {
        if !TRAY_ICON.is_null() {
            DestroyIcon(TRAY_ICON);
        }
        TRAY_ICON = icon;
    } else {
        DestroyIcon(icon);
    }
}

pub(crate) unsafe fn show_tray_menu(hwnd: Hwnd) -> Option<TrayCommand> {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return None;
    }

    let settings = wide("Настройки");
    let exit = wide("Выход");
    AppendMenuW(menu, MF_STRING, 2, settings.as_ptr());
    AppendMenuW(menu, MF_STRING, 1, exit.as_ptr());
    let mut point: Point = zeroed();
    GetCursorPos(&mut point);
    SetForegroundWindow(hwnd);
    let command = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
        point.x,
        point.y,
        0,
        hwnd,
        null(),
    );
    DestroyMenu(menu);

    match command {
        1 => Some(TrayCommand::Exit),
        2 => Some(TrayCommand::OpenSettings),
        _ => None,
    }
}

pub(crate) unsafe fn add_tray_icon(hwnd: Hwnd, locale: u32) -> bool {
    let icon = create_flag_icon(locale);
    if icon.is_null() {
        return false;
    }

    let mut data: NotifyIconDataW = zeroed();
    data.size = size_of::<NotifyIconDataW>() as u32;
    data.hwnd = hwnd;
    data.id = 1;
    data.flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.callback_message = TRAY_MESSAGE;
    data.icon = icon;

    let tip = wide(locale_name(locale));
    let count = tip.len().min(data.tip.len());
    data.tip[..count].copy_from_slice(&tip[..count]);

    if Shell_NotifyIconW(NIM_ADD, &mut data) == 0 {
        DestroyIcon(icon);
        return false;
    }

    TRAY_ICON = icon;
    ICON_DATA = Some(data);
    true
}

pub(crate) unsafe fn remove_tray_icon() {
    let icon_data = &raw mut ICON_DATA;
    if let Some(icon) = &mut *icon_data {
        Shell_NotifyIconW(NIM_DELETE, icon);
    }
    ICON_DATA = None;
    if !TRAY_ICON.is_null() {
        DestroyIcon(TRAY_ICON);
        TRAY_ICON = null_mut();
    }
}
