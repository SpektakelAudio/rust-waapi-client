// Generated bindings for ak.wwise.core.object.getPropertyInfo

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.object.getPropertyInfo`.
///
/// Retrieves information about an object property: its allowed values, the properties it depends on, its default, and its documentation. Identify the property's owner with 'object' (an existing object), 'objectType' (an object type name), or 'classId'. Note that this function does not return the value of a property. To retrieve the value of a property, see `ak.wwise.core.object.get` and the WAAPI query return options documentation.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreObjectGetPropertyInfoArgs {
    /// The ID (GUID), name, or path of an object to read the property definition from. Use this when the object already exists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<ObjectRef>,
    /// The name of the property to retrieve. For more information, refer to the property list of Wwise Objects listed in the Wwise Objects Reference.
    pub property: Property,
    /// The ID (class ID) of the object to retrieve the property from.
    #[serde(rename = "classId", skip_serializing_if = "Option::is_none")]
    pub class_id: Option<u32>,
    /// The language code in which to retrieve the property documentation. Possible values are 'en', 'ja', 'zh', 'ko'. If not specified, 'en' is used.
    #[serde(
        rename = "documentationLanguage",
        skip_serializing_if = "Option::is_none"
    )]
    pub documentation_language: Option<String>,
    /// The name of the object type to retrieve the property from, as returned by `ak.wwise.core.object.getTypes` (for example 'RandomSequenceContainer'). Use this when no object of the type exists yet. This is the same argument as in `ak.wwise.core.object.searchProperties`.
    #[serde(rename = "objectType", skip_serializing_if = "Option::is_none")]
    pub object_type: Option<ObjectType>,
}

impl CoreObjectGetPropertyInfoArgs {
    /// Creates a new [`CoreObjectGetPropertyInfoArgs`] with `object` set.
    pub fn object(object: ObjectRef, property: Property) -> Self {
        Self {
            object: Some(object),
            property,
            class_id: None,
            documentation_language: None,
            object_type: None,
        }
    }

    /// Creates a new [`CoreObjectGetPropertyInfoArgs`] with `objectType` set.
    pub fn object_type(object_type: ObjectType, property: Property) -> Self {
        Self {
            object: None,
            property,
            class_id: None,
            documentation_language: None,
            object_type: Some(object_type),
        }
    }

    /// Creates a new [`CoreObjectGetPropertyInfoArgs`] with `classId` set.
    pub fn class_id(class_id: u32, property: Property) -> Self {
        Self {
            object: None,
            property,
            class_id: Some(class_id),
            documentation_language: None,
            object_type: None,
        }
    }

    /// The language code in which to retrieve the property documentation. Possible values are 'en', 'ja', 'zh', 'ko'. If not specified, 'en' is used.
    pub fn documentation_language(mut self, documentation_language: impl Into<String>) -> Self {
        self.documentation_language = Some(documentation_language.into());
        self
    }
}

/// Options for `ak.wwise.core.object.getPropertyInfo`.
///
/// Retrieves information about an object property: its allowed values, the properties it depends on, its default, and its documentation. Identify the property's owner with 'object' (an existing object), 'objectType' (an object type name), or 'classId'. Note that this function does not return the value of a property. To retrieve the value of a property, see `ak.wwise.core.object.get` and the WAAPI query return options documentation.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CoreObjectGetPropertyInfoOptions {
    /// The fields to return. When omitted, every field except 'documentation' is returned.
    #[serde(rename = "return", skip_serializing_if = "Option::is_none")]
    pub return_fields: Option<Vec<String>>,
}

impl CoreObjectGetPropertyInfoOptions {
    /// Creates a new [`CoreObjectGetPropertyInfoOptions`] with all fields unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// The fields to return. When omitted, every field except 'documentation' is returned.
    pub fn return_fields(mut self, return_fields: impl Into<Vec<String>>) -> Self {
        self.return_fields = Some(return_fields.into());
        self
    }

    /// Alias for [`Self::return_fields`].
    pub fn return_(self, return_fields: impl Into<Vec<String>>) -> Self {
        self.return_fields(return_fields)
    }
}

/// Response from `ak.wwise.core.object.getPropertyInfo`.
///
/// Retrieves information about an object property: its allowed values, the properties it depends on, its default, and its documentation. Identify the property's owner with 'object' (an existing object), 'objectType' (an object type name), or 'classId'. Note that this function does not return the value of a property. To retrieve the value of a property, see `ak.wwise.core.object.get` and the WAAPI query return options documentation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreObjectGetPropertyInfoResponse {
    /// The name of the property.
    #[serde(default)]
    pub name: Option<String>,
    /// The documentation of the property in markdown format. This is the documentation shown in the Wwise Contextual Help. Use the 'documentationLanguage' argument to specify the language of the documentation. Returned only when requested through the 'return' option.
    #[serde(default)]
    pub documentation: Option<String>,
    /// The type of the property. For more information, refer to the property list of Wwise Objects found in the Wwise Objects Reference.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub object_type: Option<String>,
    /// Displays information related to the property.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<PropertyDisplayInfo>,
    /// List of dependencies on other properties with their related action and conditions.
    #[serde(default)]
    pub dependencies: Vec<PropertyDependency>,
    /// List of properties that depend on this property.
    #[serde(default)]
    pub dependents: Vec<String>,
    /// The ID (audio engine ID) of the property.
    #[serde(rename = "audioEngineId", default)]
    pub audio_engine_id: Option<u32>,
    /// Restricts the value of the property.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restriction: Option<PropertyRestriction>,
    /// The default value of the property.
    #[serde(default)]
    pub default: Option<serde_json::Value>,
    /// The features supported by the property.
    #[serde(default)]
    pub supports: Option<PropertyInfoSupports>,
    /// Information related to how the property is displayed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui: Option<PropertyUiInfo>,
}

impl CoreObjectGetPropertyInfoResponse {
    /// Returns the object name (`name`), if present in the response.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}
