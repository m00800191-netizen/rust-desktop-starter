//! The commands the window may call.
//!
//! Each one is a thin wrapper: unwrap the arguments, lock the state, call
//! `app-core`, and turn a `CoreError` into a string the UI can show.

use app_core::{AppSettings, Greeting, Theme};
use tauri::State;

use crate::AppState;

/// Locked-state failures are bugs, not user errors, so they surface as text.
const STATE_ERROR: &str = "internal state is unavailable, restart the app";

/// Greets `name` and remembers it.
#[tauri::command]
pub fn greet(name: String, state: State<'_, AppState>) -> Result<Greeting, String> {
    let mut service = state.service.lock().map_err(|_| STATE_ERROR.to_owned())?;
    service.greet(&name).map_err(|error| error.to_string())
}

/// Returns the settings the window should render.
#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let service = state.service.lock().map_err(|_| STATE_ERROR.to_owned())?;
    Ok(service.settings().clone())
}

/// Switches the colour scheme and returns the new settings.
#[tauri::command]
pub fn set_theme(theme: Theme, state: State<'_, AppState>) -> Result<AppSettings, String> {
    let mut service = state.service.lock().map_err(|_| STATE_ERROR.to_owned())?;
    Ok(service.set_theme(theme))
}
