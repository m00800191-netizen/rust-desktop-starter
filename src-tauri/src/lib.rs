//! Tauri wiring: builder, shared state and command registration.
//!
//! Real logic lives in the `app-core` crate; the modules here only translate
//! between the window and that crate.

mod commands;

use std::sync::Mutex;

use app_core::AppService;

/// State shared by every command. One lock is enough for a scaffold; swap it
/// for something finer-grained if a feature needs it.
pub struct AppState {
    /// The application service guarded by a mutex.
    pub service: Mutex<AppService>,
}

impl AppState {
    /// Creates the state the app starts with.
    pub fn new() -> Self {
        Self {
            service: Mutex::new(AppService::new()),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// Builds and runs the desktop application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::greet,
            commands::get_settings,
            commands::set_theme,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run the desktop application");
}
