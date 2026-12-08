// Generated bindings for ak.wwise.ui.loadTheme

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.ui.loadTheme`.
///
/// Loads the specified theme, changing the active theme in Wwise.
#[derive(Debug, Clone, serde::Serialize)]
pub struct UiLoadThemeArgs {
    /// The name of the theme to load.
    pub theme: String,
}

impl UiLoadThemeArgs {
    /// Creates a new [`UiLoadThemeArgs`] with the required fields.
    pub fn new(theme: impl Into<String>) -> Self {
        Self {
            theme: theme.into(),
        }
    }
}
