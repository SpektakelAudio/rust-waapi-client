// Generated bindings for ak.wwise.core.object.getPropertyInfo

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.object.getPropertyInfo`.
///
/// Retrieves information about an object property. Note that this function does not return the value of a property. To retrieve the value of a property, see `ak.wwise.core.object.get` and the WAAPI query return options documentation.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreObjectGetPropertyInfoArgs {
    /// The ID (class ID) of the object to retrieve the property from.
    #[serde(rename = "classId", skip_serializing_if = "Option::is_none")]
    pub class_id: Option<u32>,
    /// The ID (GUID), name, or path of the object to watch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<ObjectRef>,
    /// The name of the property to retrieve. For more information, refer to the property list of Wwise Objects listed in the Wwise Objects Reference.
    pub property: Property,
}

impl CoreObjectGetPropertyInfoArgs {
    /// Creates a new [`CoreObjectGetPropertyInfoArgs`] with `object` set.
    pub fn object(object: ObjectRef, property: Property) -> Self {
        Self {
            class_id: None,
            object: Some(object),
            property,
        }
    }

    /// Creates a new [`CoreObjectGetPropertyInfoArgs`] with `classId` set.
    pub fn class_id(class_id: u32, property: Property) -> Self {
        Self {
            class_id: Some(class_id),
            object: None,
            property,
        }
    }
}

/// Response from `ak.wwise.core.object.getPropertyInfo`.
///
/// Retrieves information about an object property. Note that this function does not return the value of a property. To retrieve the value of a property, see `ak.wwise.core.object.get` and the WAAPI query return options documentation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreObjectGetPropertyInfoResponse {
    /// The name of the property.
    #[serde(default)]
    pub name: Option<String>,
    /// The type of the property. For more information, refer to the property list of Wwise Objects found in the Wwise Objects Reference.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub object_type: Option<String>,
    /// The default value of the property.
    #[serde(default)]
    pub default: Option<serde_json::Value>,
    /// The ID (audio engine ID) of the property.
    #[serde(rename = "audioEngineId", default)]
    pub audio_engine_id: Option<u32>,
    /// The features supported by the property.
    #[serde(default)]
    pub supports: Option<PropertyInfoSupports>,
    /// Displays information related to the property.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<PropertyDisplayInfo>,
    /// List of dependencies on other properties with their related action and conditions.
    #[serde(default)]
    pub dependencies: Vec<PropertyDependency>,
    /// Restricts the value of the property.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restriction: Option<PropertyRestriction>,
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
