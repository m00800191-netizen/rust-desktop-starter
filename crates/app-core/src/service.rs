//! The one entry point the UI layer talks to.

use crate::error::CoreError;
use crate::greeting::{greet, Greeting};
use crate::settings::{AppSettings, Theme};

/// Holds the app's in-memory state and the operations the window can call.
///
/// The Tauri commands are thin wrappers around these methods, which keeps the
/// rules testable without a window.
#[derive(Debug, Default)]
pub struct AppService {
    settings: AppSettings,
}

impl AppService {
    /// Creates a service with default settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// The current settings, for the UI to render.
    pub fn settings(&self) -> &AppSettings {
        &self.settings
    }

    /// Greets `name` and remembers it as the last name used.
    pub fn greet(&mut self, name: &str) -> Result<Greeting, CoreError> {
        let greeting = greet(name)?;
        self.settings.last_name = greeting.name.clone();
        Ok(greeting)
    }

    /// Switches the theme and returns the new settings.
    pub fn set_theme(&mut self, theme: Theme) -> AppSettings {
        self.settings.theme = theme;
        self.settings.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_remembers_the_name() {
        let mut service = AppService::new();
        assert!(service.settings().last_name.is_empty());

        service.greet("  Mohammed ").expect("valid name");

        assert_eq!(service.settings().last_name, "Mohammed");
    }

    #[test]
    fn a_rejected_name_leaves_state_alone() {
        let mut service = AppService::new();
        service.greet("Mohammed").expect("valid name");

        assert!(service.greet("   ").is_err());
        assert_eq!(service.settings().last_name, "Mohammed");
    }

    #[test]
    fn set_theme_switches_and_returns_settings() {
        let mut service = AppService::new();
        let settings = service.set_theme(Theme::Dark);

        assert_eq!(settings.theme, Theme::Dark);
        assert_eq!(service.settings().theme, Theme::Dark);
    }
}
