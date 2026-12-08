// Generated bindings for ak.wwise.ui.getObjectColorPalette

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.ui.getObjectColorPalette`.
///
/// Retrieves the object color palette as an array of hex RGB color strings for the current theme. This can be used to determine the actual colors that will be applied to objects based on their palette index (0-27) and the current theme. The palette includes both normal and saturated variants of each color. Use the Color property on Wwise objects to obtain the palette index. Use the ColorRGB accessor on Wwise objects to get the actual color applied to an object based on its palette index and the current theme. This function is not available when using the Wwise Console.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct UiGetObjectColorPaletteArgs {
    /// The color palette to retrieve. Defaults to 'normal' if not specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub palette: Option<String>,
}

impl UiGetObjectColorPaletteArgs {
    /// Creates a new [`UiGetObjectColorPaletteArgs`] with all fields unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// The color palette to retrieve. Defaults to 'normal' if not specified.
    pub fn palette(mut self, palette: impl Into<String>) -> Self {
        self.palette = Some(palette.into());
        self
    }
}

/// Response from `ak.wwise.ui.getObjectColorPalette`.
///
/// Retrieves the object color palette as an array of hex RGB color strings for the current theme. This can be used to determine the actual colors that will be applied to objects based on their palette index (0-27) and the current theme. The palette includes both normal and saturated variants of each color. Use the Color property on Wwise objects to obtain the palette index. Use the ColorRGB accessor on Wwise objects to get the actual color applied to an object based on its palette index and the current theme. This function is not available when using the Wwise Console.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UiGetObjectColorPaletteResponse {
    /// Array of hex RGB color strings (\#RRGGBB) for each palette index (0-27).
    #[serde(default)]
    pub colors: Vec<String>,
}
