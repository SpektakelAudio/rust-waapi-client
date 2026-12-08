// Generated bindings for ak.wwise.core.object.setRandomizer

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.object.setRandomizer`.
///
/// Sets the randomizer values of a property of an object for a specific platform. See the Wwise Objects Reference for more information on the properties available on each object type.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreObjectSetRandomizerArgs {
    /// The ID (GUID), name, or path of the object owning the property.
    pub object: ObjectRef,
    /// The name of the property. For more information, refer to the property list of Wwise Objects listed in the Wwise Objects Reference.
    pub property: Property,
    /// The ID (GUID) or unique name of the platform.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<PlatformRef>,
    /// Enabled state of the randomizer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Minimum value that the randomizer can offset by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    /// Maximum value that the randomizer can offset by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
}

impl CoreObjectSetRandomizerArgs {
    /// Creates a new [`CoreObjectSetRandomizerArgs`] with the required fields.
    pub fn new(object: ObjectRef, property: Property) -> Self {
        Self {
            object,
            property,
            platform: None,
            enabled: None,
            min: None,
            max: None,
        }
    }

    /// The ID (GUID) or unique name of the platform.
    pub fn platform(mut self, platform: PlatformRef) -> Self {
        self.platform = Some(platform);
        self
    }

    /// Enabled state of the randomizer.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    /// Minimum value that the randomizer can offset by.
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    /// Maximum value that the randomizer can offset by.
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }
}
