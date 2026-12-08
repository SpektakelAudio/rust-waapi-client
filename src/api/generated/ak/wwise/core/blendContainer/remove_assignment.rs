// Generated bindings for ak.wwise.core.blendContainer.removeAssignment

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.blendContainer.removeAssignment`.
///
/// Removes an assignment from a Blend Track. Equivalent to deleting an entry in the Blend Tracks Editor. A Blend Track is a separate object from the Blend Container and is not included among its children. To retrieve blend track IDs, call ak.wwise.core.object.get on the container with 'blendTracks' in the return options.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreBlendContainerRemoveAssignmentArgs {
    /// The ID (GUID), name, or path of the object to unassign.
    pub child: ObjectRef,
    /// The ID (GUID) of the Blend Track.
    pub object: String,
}

impl CoreBlendContainerRemoveAssignmentArgs {
    /// Creates a new [`CoreBlendContainerRemoveAssignmentArgs`] with the required fields.
    pub fn new(object: impl Into<String>, child: ObjectRef) -> Self {
        Self {
            object: object.into(),
            child,
        }
    }
}
