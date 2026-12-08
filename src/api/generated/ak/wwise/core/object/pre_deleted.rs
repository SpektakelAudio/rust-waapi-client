// Generated bindings for topic ak.wwise.core.object.preDeleted

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Payload for `ak.wwise.core.object.preDeleted`.
///
/// Sent prior to an object's deletion. See `ak.wwise.core.object.structureChanged` to receive changes in batch.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreObjectPreDeletedPayload {
    /// The object to be deleted.
    pub object: WwiseObject,
}

/// Subscription options for `ak.wwise.core.object.preDeleted`.
///
/// Sent prior to an object's deletion. See `ak.wwise.core.object.structureChanged` to receive changes in batch.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CoreObjectPreDeletedOptions {
    /// The ID (GUID) of the platform.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    /// Data to be returned for every object prior to its deletion.
    #[serde(rename = "return", skip_serializing_if = "Option::is_none")]
    pub return_fields: Option<Vec<ObjectReturnField>>,
}

impl CoreObjectPreDeletedOptions {
    /// Creates a new [`CoreObjectPreDeletedOptions`] with all fields unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// The ID (GUID) of the platform.
    pub fn platform(mut self, platform: impl Into<String>) -> Self {
        self.platform = Some(platform.into());
        self
    }

    /// Data to be returned for every object prior to its deletion.
    pub fn return_fields(mut self, return_fields: impl Into<Vec<ObjectReturnField>>) -> Self {
        self.return_fields = Some(return_fields.into());
        self
    }

    /// Alias for [`Self::return_fields`].
    pub fn return_(self, return_fields: impl Into<Vec<ObjectReturnField>>) -> Self {
        self.return_fields(return_fields)
    }
}
