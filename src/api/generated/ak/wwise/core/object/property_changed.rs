// Generated bindings for topic ak.wwise.core.object.propertyChanged

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Payload for `ak.wwise.core.object.propertyChanged`.
///
/// Sent when the watched property of an object changes.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreObjectPropertyChangedPayload {
    /// The watched object.
    pub object: WwiseObject,
    /// The watched property of the watched object.
    pub property: Property,
    /// The ID (GUID) of the platform for which the change occurred.
    pub platform: String,
    /// The previous value.
    pub old: serde_json::Value,
    /// The new value.
    pub new: serde_json::Value,
}

/// Subscription options for `ak.wwise.core.object.propertyChanged`.
///
/// Sent when the watched property of an object changes.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreObjectPropertyChangedOptions {
    /// The ID (GUID), name, or path of the object to watch.
    pub object: ObjectRef,
    /// The property of the watched object to watch.
    pub property: Property,
    /// The ID (GUID) of the platform.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    /// Data to be returned for every change on "property" of "object". See the Wwise Objects Reference for more information on the properties available.
    #[serde(rename = "return", skip_serializing_if = "Option::is_none")]
    pub return_fields: Option<Vec<ObjectReturnField>>,
}

impl CoreObjectPropertyChangedOptions {
    /// Creates a new [`CoreObjectPropertyChangedOptions`] with the required fields.
    pub fn new(object: ObjectRef, property: Property) -> Self {
        Self {
            object,
            property,
            platform: None,
            return_fields: None,
        }
    }

    /// The ID (GUID) of the platform.
    pub fn platform(mut self, platform: impl Into<String>) -> Self {
        self.platform = Some(platform.into());
        self
    }

    /// Data to be returned for every change on "property" of "object". See the Wwise Objects Reference for more information on the properties available.
    pub fn return_fields(mut self, return_fields: impl Into<Vec<ObjectReturnField>>) -> Self {
        self.return_fields = Some(return_fields.into());
        self
    }

    /// Alias for [`Self::return_fields`].
    pub fn return_(self, return_fields: impl Into<Vec<ObjectReturnField>>) -> Self {
        self.return_fields(return_fields)
    }
}
