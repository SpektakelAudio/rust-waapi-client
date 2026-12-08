// Generated bindings for ak.wwise.core.profiler.getVoiceContributions

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.profiler.getVoiceContributions`.
///
/// Retrieves all parameters affecting voice volume, highpass and lowpass for a voice path, resolved from pipeline IDs.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreProfilerGetVoiceContributionsArgs {
    /// Time in milliseconds or cursor name to query for voice contributions.
    pub time: CursorTime,
    /// The pipeline ID of the voice to get contributions from.
    #[serde(rename = "voicePipelineID")]
    pub voice_pipeline_id: u32,
    /// An array of bus pipeline IDs.
    #[serde(rename = "bussesPipelineID", skip_serializing_if = "Option::is_none")]
    pub busses_pipeline_id: Option<Vec<u32>>,
}

impl CoreProfilerGetVoiceContributionsArgs {
    /// Creates a new [`CoreProfilerGetVoiceContributionsArgs`] with the required fields.
    pub fn new(voice_pipeline_id: u32, time: CursorTime) -> Self {
        Self {
            voice_pipeline_id,
            time,
            busses_pipeline_id: None,
        }
    }

    /// An array of bus pipeline IDs.
    pub fn busses_pipeline_id(mut self, busses_pipeline_id: impl Into<Vec<u32>>) -> Self {
        self.busses_pipeline_id = Some(busses_pipeline_id.into());
        self
    }
}

/// Response from `ak.wwise.core.profiler.getVoiceContributions`.
///
/// Retrieves all parameters affecting voice volume, highpass and lowpass for a voice path, resolved from pipeline IDs.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreProfilerGetVoiceContributionsResponse {
    /// The hierarchy of objects with parameters contributing to the voice, ordered from top-level parent to the voice object.
    #[serde(rename = "return")]
    pub contributions: VoiceContributions,
}
