// Generated bindings for ak.wwise.core.object.setName

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.object.setName`.
///
/// Renames an object. Work Units are an exception: because they are backed by.wwu files, renaming them requires moving the corresponding file with ak.wwise.core.sourceControl.move. This preserves the source control history.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreObjectSetNameArgs {
    /// The ID (GUID), name, or path of the object to rename.
    pub object: ObjectRef,
    /// The new name of the object.
    pub value: String,
}

impl CoreObjectSetNameArgs {
    /// Creates a new [`CoreObjectSetNameArgs`] with the required fields.
    pub fn new(object: ObjectRef, value: impl Into<String>) -> Self {
        Self {
            object,
            value: value.into(),
        }
    }
}
