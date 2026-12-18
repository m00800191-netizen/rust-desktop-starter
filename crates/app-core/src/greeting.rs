//! A tiny feature: greet a person by name.
//!
//! Copy this module's shape for real features: a pure function or small type
//! that takes plain data, returns `Result`, and has tests next to it.

use serde::Serialize;

use crate::error::CoreError;

/// The longest name the app accepts, counted in characters, not bytes.
pub const MAX_NAME_LEN: usize = 64;

/// A greeting ready to show in the window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Greeting {
    /// The sentence to display.
    pub message: String,
    /// The cleaned-up name that was greeted.
    pub name: String,
}

/// Builds a greeting for `name`.
///
/// Surrounding whitespace is dropped. Returns [`CoreError::EmptyName`] when
/// nothing is left, and [`CoreError::NameTooLong`] past [`MAX_NAME_LEN`].
pub fn greet(name: &str) -> Result<Greeting, CoreError> {
    let trimmed = name.trim();

    if trimmed.is_empty() {
        return Err(CoreError::EmptyName);
    }

    if trimmed.chars().count() > MAX_NAME_LEN {
        return Err(CoreError::NameTooLong { max: MAX_NAME_LEN });
    }

    Ok(Greeting {
        message: format!("Hello, {trimmed}! Rust and Tauri are both running."),
        name: trimmed.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_a_plain_name() {
        let greeting = greet("Mohammed").expect("a plain name is valid");
        assert_eq!(greeting.name, "Mohammed");
        assert!(greeting.message.contains("Mohammed"));
    }

    #[test]
    fn trims_surrounding_whitespace() {
        let greeting = greet("  Mohammed \t\n").expect("trimmed name is valid");
        assert_eq!(greeting.name, "Mohammed");
    }

    #[test]
    fn rejects_empty_and_whitespace_only_names() {
        assert_eq!(greet(""), Err(CoreError::EmptyName));
        assert_eq!(greet("   \t "), Err(CoreError::EmptyName));
    }

    #[test]
    fn counts_characters_not_bytes() {
        let name = "م".repeat(MAX_NAME_LEN);
        assert!(greet(&name).is_ok(), "exactly at the limit is allowed");

        let too_long = "م".repeat(MAX_NAME_LEN + 1);
        assert_eq!(
            greet(&too_long),
            Err(CoreError::NameTooLong { max: MAX_NAME_LEN })
        );
    }
}
