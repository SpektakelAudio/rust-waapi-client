// Generated bindings for ak.wwise.core.object.setStateProperties

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.object.setStateProperties`.
///
/// Set the state properties of an object. Note, this will remove any previous state property, including the default ones.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreObjectSetStatePropertiesArgs {
    /// The ID (GUID), name, or path of the object to which to set the state properties.
    pub object: ObjectRef,
    /// An array of state properties to set.
    #[serde(rename = "stateProperties")]
    pub state_properties: Vec<String>,
}

impl CoreObjectSetStatePropertiesArgs {
    /// Creates a new [`CoreObjectSetStatePropertiesArgs`] with the required fields.
    pub fn new(object: ObjectRef, state_properties: impl Into<Vec<String>>) -> Self {
        Self {
            object,
            state_properties: state_properties.into(),
        }
    }
}
