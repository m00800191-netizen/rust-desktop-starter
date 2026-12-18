// Keeps the console window from appearing next to the app in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    rust_desktop_starter_lib::run();
}
