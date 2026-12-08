// Generated bindings for ak.wwise.core.object.searchProperties

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.object.searchProperties`.
///
/// Searches for properties and references of a specific Wwise object type using keywords in english. Searches within the property name, display name, short name, and documentation. Returns a focused list of properties with requested fields.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CoreObjectSearchPropertiesArgs {
    /// The ID (GUID), name, or path of a specific object in the project to retrieve properties for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<ObjectRef>,
    /// The class ID of the object to retrieve the properties from.
    #[serde(rename = "classId", skip_serializing_if = "Option::is_none")]
    pub class_id: Option<u32>,
    /// The object or plugin type name returned by `ak.wwise.core.object.getTypes`, for example 'Sound' or 'Wwise Flanger'. Case-insensitive. Unknown names return suggestions.
    #[serde(rename = "objectType", skip_serializing_if = "Option::is_none")]
    pub object_type: Option<ObjectType>,
    /// Optional space-separated keywords in english. A property is returned if any of the words appears (case-insensitive) in its name, displayName, shortName, or documentation. If omitted, all properties are returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<String>,
    /// The maximum number of properties to return. Defaults to 30.
    #[serde(rename = "maxResults", skip_serializing_if = "Option::is_none")]
    pub max_results: Option<i64>,
}

impl CoreObjectSearchPropertiesArgs {
    /// Creates a new [`CoreObjectSearchPropertiesArgs`] with `classId` set.
    pub fn class_id(class_id: u32) -> Self {
        Self {
            object: None,
            class_id: Some(class_id),
            object_type: None,
            keywords: None,
            max_results: None,
        }
    }

    /// Creates a new [`CoreObjectSearchPropertiesArgs`] with `objectType` set.
    pub fn object_type(object_type: ObjectType) -> Self {
        Self {
            object: None,
            class_id: None,
            object_type: Some(object_type),
            keywords: None,
            max_results: None,
        }
    }

    /// Creates a new [`CoreObjectSearchPropertiesArgs`] with `object` set.
    pub fn object(object: ObjectRef) -> Self {
        Self {
            object: Some(object),
            class_id: None,
            object_type: None,
            keywords: None,
            max_results: None,
        }
    }

    /// Optional space-separated keywords in english. A property is returned if any of the words appears (case-insensitive) in its name, displayName, shortName, or documentation. If omitted, all properties are returned.
    pub fn keywords(mut self, keywords: impl Into<String>) -> Self {
        self.keywords = Some(keywords.into());
        self
    }

    /// The maximum number of properties to return. Defaults to 30.
    pub fn max_results(mut self, max_results: i64) -> Self {
        self.max_results = Some(max_results);
        self
    }
}

/// Options for `ak.wwise.core.object.searchProperties`.
///
/// Searches for properties and references of a specific Wwise object type using keywords in english. Searches within the property name, display name, short name, and documentation. Returns a focused list of properties with requested fields.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CoreObjectSearchPropertiesOptions {
    /// List of fields to return for each matched property. Defaults to `['name', 'type']`.
    #[serde(rename = "return", skip_serializing_if = "Option::is_none")]
    pub return_fields: Option<Vec<String>>,
}

impl CoreObjectSearchPropertiesOptions {
    /// Creates a new [`CoreObjectSearchPropertiesOptions`] with all fields unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// List of fields to return for each matched property. Defaults to `['name', 'type']`.
    pub fn return_fields(mut self, return_fields: impl Into<Vec<String>>) -> Self {
        self.return_fields = Some(return_fields.into());
        self
    }

    /// Alias for [`Self::return_fields`].
    pub fn return_(self, return_fields: impl Into<Vec<String>>) -> Self {
        self.return_fields(return_fields)
    }
}

/// Response from `ak.wwise.core.object.searchProperties`.
///
/// Searches for properties and references of a specific Wwise object type using keywords in english. Searches within the property name, display name, short name, and documentation. Returns a focused list of properties with requested fields.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreObjectSearchPropertiesResponse {
    /// The list of properties matching the search criteria.
    #[serde(rename = "return", default)]
    pub return_: Vec<serde_json::Value>,
}
