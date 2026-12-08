// Generated bindings for ak.wwise.core.object.getPropertyAndReferenceNames

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.object.getPropertyAndReferenceNames`.
///
/// Retrieves the list of property and reference names for an object.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CoreObjectGetPropertyAndReferenceNamesArgs {
    /// The ID (class ID) of the object to retrieve the property and reference names from.
    #[serde(rename = "classId", skip_serializing_if = "Option::is_none")]
    pub class_id: Option<u32>,
    /// The ID (GUID), name, or path of the object to watch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<ObjectRef>,
}

impl CoreObjectGetPropertyAndReferenceNamesArgs {
    /// Creates a new [`CoreObjectGetPropertyAndReferenceNamesArgs`] with `object` set.
    pub fn object(object: ObjectRef) -> Self {
        Self {
            class_id: None,
            object: Some(object),
        }
    }

    /// Creates a new [`CoreObjectGetPropertyAndReferenceNamesArgs`] with `classId` set.
    pub fn class_id(class_id: u32) -> Self {
        Self {
            class_id: Some(class_id),
            object: None,
        }
    }
}

/// Response from `ak.wwise.core.object.getPropertyAndReferenceNames`.
///
/// Retrieves the list of property and reference names for an object.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreObjectGetPropertyAndReferenceNamesResponse {
    /// An array of all properties and references for the specified object.
    #[serde(rename = "return", default)]
    pub names: Vec<String>,
}
