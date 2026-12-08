use crate::winapi::registry::*;
use crate::winapi::{wide, Dword, Hkey};
use std::mem::size_of;
use std::ptr::null_mut;

pub(crate) const MIN_SIZE: u32 = 50;
pub(crate) const MAX_SIZE: u32 = 200;
pub(crate) const SIZE_STEP: u32 = 10;
pub(crate) const MIN_DURATION: u32 = 100;
pub(crate) const MAX_DURATION: u32 = 60000;
const POPUP_DURATION: u32 = 700;

#[derive(Clone, Copy)]
pub(crate) struct Settings {
    pub(crate) size_percent: u32,
    pub(crate) persistent_while_typing: bool,
    pub(crate) display_duration_ms: u32,
}

const DEFAULT_SETTINGS: Settings = Settings {
    size_percent: 100,
    persistent_while_typing: false,
    display_duration_ms: POPUP_DURATION,
};

static mut SETTINGS: Settings = DEFAULT_SETTINGS;

pub(crate) fn get() -> Settings {
    unsafe { SETTINGS }
}

pub(crate) unsafe fn set(settings: Settings) {
    SETTINGS = settings;
}

unsafe fn open_settings_key(desired_access: Dword) -> Hkey {
    let subkey = wide(r"Software\CapsSwitchLung");
    let mut key = null_mut();
    if RegCreateKeyExW(
        HKEY_CURRENT_USER,
        subkey.as_ptr(),
        0,
        null_mut(),
        0,
        desired_access,
        null_mut(),
        &mut key,
        null_mut(),
    ) != 0
    {
        return null_mut();
    }
    key
}

unsafe fn read_registry_dword(key: Hkey, name: &str) -> Option<u32> {
    let name = wide(name);
    let mut value_type = 0;
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    let result = RegQueryValueExW(
        key,
        name.as_ptr(),
        null_mut(),
        &mut value_type,
        &mut value as *mut u32 as *mut u8,
        &mut size,
    );
    if result == 0 && value_type == REG_DWORD && size == size_of::<u32>() as u32 {
        Some(value)
    } else {
        None
    }
}

unsafe fn write_registry_dword(key: Hkey, name: &str, value: u32) -> bool {
    let name = wide(name);
    RegSetValueExW(
        key,
        name.as_ptr(),
        0,
        REG_DWORD,
        &value as *const u32 as *const u8,
        size_of::<u32>() as u32,
    ) == 0
}

pub(crate) unsafe fn load_settings() {
    let key = open_settings_key(KEY_QUERY_VALUE);
    if key.is_null() {
        return;
    }

    let size_percent =
        read_registry_dword(key, "FlagSizePercent").unwrap_or(DEFAULT_SETTINGS.size_percent);
    let persistent_while_typing = read_registry_dword(key, "AlwaysVisible")
        .map(|value| value != 0)
        .unwrap_or(DEFAULT_SETTINGS.persistent_while_typing);
    let display_duration_ms = read_registry_dword(key, "DisplayDurationMs")
        .unwrap_or(DEFAULT_SETTINGS.display_duration_ms);
    RegCloseKey(key);

    SETTINGS = Settings {
        size_percent: if (MIN_SIZE..=MAX_SIZE).contains(&size_percent)
            && (size_percent - MIN_SIZE) % SIZE_STEP == 0
        {
            size_percent
        } else {
            DEFAULT_SETTINGS.size_percent
        },
        persistent_while_typing,
        display_duration_ms: display_duration_ms.clamp(MIN_DURATION, MAX_DURATION),
    };
}

pub(crate) unsafe fn save_settings(settings: Settings) -> bool {
    let key = open_settings_key(KEY_SET_VALUE);
    if key.is_null() {
        return false;
    }

    let mut succeeded = write_registry_dword(key, "FlagSizePercent", settings.size_percent);
    succeeded = write_registry_dword(
        key,
        "AlwaysVisible",
        settings.persistent_while_typing as u32,
    ) && succeeded;
    succeeded =
        write_registry_dword(key, "DisplayDurationMs", settings.display_duration_ms) && succeeded;
    RegCloseKey(key);
    succeeded
}
