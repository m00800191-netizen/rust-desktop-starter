//! The state the app keeps between calls, plus its rules.

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::greeting::MAX_NAME_LEN;

/// Which colour scheme the window uses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// Light background.
    #[default]
    Light,
    /// Dark background.
    Dark,
}

/// Everything the app remembers while it runs.
///
/// Persisting this to disk is deliberately not wired up yet: see the README's
/// "Where to add features" for where that hook belongs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    /// Current colour scheme.
    pub theme: Theme,
    /// The last name the user greeted, empty until the first greeting.
    pub last_name: String,
}

impl AppSettings {
    /// Checks the values and normalises the whitespace.
    pub fn validate(mut self) -> Result<Self, CoreError> {
        self.last_name = self.last_name.trim().to_owned();

        if self.last_name.chars().count() > MAX_NAME_LEN {
            return Err(CoreError::NameTooLong { max: MAX_NAME_LEN });
        }

        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_light_with_no_name() {
        let settings = AppSettings::default();
        assert_eq!(settings.theme, Theme::Light);
        assert!(settings.last_name.is_empty());
    }

    #[test]
    fn validate_trims_the_name() {
        let settings = AppSettings {
            theme: Theme::Dark,
            last_name: "  Mohammed  ".to_owned(),
        }
        .validate()
        .expect("a short name is valid");

        assert_eq!(settings.last_name, "Mohammed");
        assert_eq!(settings.theme, Theme::Dark);
    }

    #[test]
    fn round_trips_through_json() {
        let settings = AppSettings {
            theme: Theme::Dark,
            last_name: "Mohammed".to_owned(),
        };

        let json = serde_json::to_string(&settings).expect("settings serialise");
        let back: AppSettings = serde_json::from_str(&json).expect("settings parse");
        assert_eq!(back, settings);
        assert!(json.contains("\"dark\""), "theme is lower-case in JSON");
    }
}
