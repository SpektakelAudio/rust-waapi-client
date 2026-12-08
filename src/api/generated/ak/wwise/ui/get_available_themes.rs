// Generated bindings for ak.wwise.ui.getAvailableThemes

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Response from `ak.wwise.ui.getAvailableThemes`.
///
/// Retrieves the list of themes available in Wwise.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UiGetAvailableThemesResponse {
    /// Array of available theme names.
    #[serde(default)]
    pub themes: Vec<String>,
}
