//! Platform-independent logic for the desktop app.
//!
//! Nothing in this crate knows about Tauri, windows or threads, so every rule
//! here runs under plain `cargo test` on any OS.
//!
//! Module layout:
//!
//! - [`error`] — the error type shared by everything below.
//! - [`greeting`] — one small feature, end to end, as a model to copy.
//! - [`settings`] — the state the app keeps, with validation.
//! - [`service`] — the single entry point the UI layer calls.

pub mod error;
pub mod greeting;
pub mod service;
pub mod settings;

pub use error::CoreError;
pub use greeting::{greet, Greeting, MAX_NAME_LEN};
pub use service::AppService;
pub use settings::{AppSettings, Theme};
