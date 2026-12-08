// Generated bindings for ak.wwise.core.blendContainer.getAssignments

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.blendContainer.getAssignments`.
///
/// Returns the list of assignments of a Blend Track. A Blend Track is a separate object from the Blend Container and is not included among its children. To retrieve blend track IDs, call ak.wwise.core.object.get on the container with 'blendTracks' in the return options.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreBlendContainerGetAssignmentsArgs {
    /// The ID (GUID) of the Blend Track. This is the track, not the Blend Container that owns it.
    pub object: String,
}

impl CoreBlendContainerGetAssignmentsArgs {
    /// Creates a new [`CoreBlendContainerGetAssignmentsArgs`] with the required fields.
    pub fn new(object: impl Into<String>) -> Self {
        Self {
            object: object.into(),
        }
    }
}

/// Response from `ak.wwise.core.blendContainer.getAssignments`.
///
/// Returns the list of assignments of a Blend Track. A Blend Track is a separate object from the Blend Container and is not included among its children. To retrieve blend track IDs, call ak.wwise.core.object.get on the container with 'blendTracks' in the return options.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreBlendContainerGetAssignmentsResponse {
    /// Array of Blend Track assignments.
    #[serde(rename = "return", default)]
    pub assignments: Vec<BlendTrackAssignment>,
}
