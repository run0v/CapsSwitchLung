#![windows_subsystem = "windows"]

mod app;
mod caret;
mod com;
mod flags;
mod keyboard;
mod layout;
mod popup;
mod settings;
mod settings_window;
mod tray;
mod winapi;

fn main() {
    unsafe { app::run() }
}
