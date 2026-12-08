// Generated bindings for ak.wwise.core.object.getPropertyAndReferenceNames

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.object.getPropertyAndReferenceNames`.
///
/// Retrieves the list of property and reference names for an object or object type. Identify the owner with exactly one of 'object' (an existing object), 'objectType' (a type name), or 'classId'.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CoreObjectGetPropertyAndReferenceNamesArgs {
    /// The ID (GUID), name, or path of an existing object to retrieve property and reference names from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<ObjectRef>,
    /// The ID (class ID) of the object to retrieve the property and reference names from.
    #[serde(rename = "classId", skip_serializing_if = "Option::is_none")]
    pub class_id: Option<u32>,
    /// The object type name returned by `ak.wwise.core.object.getTypes`, for example 'Sound' or 'RandomSequenceContainer'. Case-insensitive. Use this when no object of the type exists yet, without looking up a class ID.
    #[serde(rename = "objectType", skip_serializing_if = "Option::is_none")]
    pub object_type: Option<ObjectType>,
}

impl CoreObjectGetPropertyAndReferenceNamesArgs {
    /// Creates a new [`CoreObjectGetPropertyAndReferenceNamesArgs`] with `object` set.
    pub fn object(object: ObjectRef) -> Self {
        Self {
            object: Some(object),
            class_id: None,
            object_type: None,
        }
    }

    /// Creates a new [`CoreObjectGetPropertyAndReferenceNamesArgs`] with `objectType` set.
    pub fn object_type(object_type: ObjectType) -> Self {
        Self {
            object: None,
            class_id: None,
            object_type: Some(object_type),
        }
    }

    /// Creates a new [`CoreObjectGetPropertyAndReferenceNamesArgs`] with `classId` set.
    pub fn class_id(class_id: u32) -> Self {
        Self {
            object: None,
            class_id: Some(class_id),
            object_type: None,
        }
    }
}

/// Response from `ak.wwise.core.object.getPropertyAndReferenceNames`.
///
/// Retrieves the list of property and reference names for an object or object type. Identify the owner with exactly one of 'object' (an existing object), 'objectType' (a type name), or 'classId'.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreObjectGetPropertyAndReferenceNamesResponse {
    /// An array of all properties and references for the specified object.
    #[serde(rename = "return", default)]
    pub names: Vec<String>,
}
