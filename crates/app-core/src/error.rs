//! Errors returned by the application core.

use thiserror::Error;

/// Everything the core can refuse to do.
///
/// The variants carry no UI text beyond a short, human-readable message so the
/// Tauri layer can show them as-is.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CoreError {
    /// The caller passed an empty or whitespace-only name.
    #[error("enter a name first")]
    EmptyName,

    /// The name is longer than [`crate::greeting::MAX_NAME_LEN`] characters.
    #[error("name is longer than {max} characters")]
    NameTooLong {
        /// The limit that was exceeded.
        max: usize,
    },
}
