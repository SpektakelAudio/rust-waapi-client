// Generated bindings for ak.wwise.core.profiler.getRTPCs

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.profiler.getRTPCs`.
///
/// Retrieves active RTPCs at a specific profiler capture time.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreProfilerGetRtpCsArgs {
    /// Time in milliseconds or cursor name to query for RTPC data.
    pub time: CursorTime,
}

impl CoreProfilerGetRtpCsArgs {
    /// Creates a new [`CoreProfilerGetRtpCsArgs`] with the required fields.
    pub fn new(time: CursorTime) -> Self {
        Self { time }
    }
}

/// Response from `ak.wwise.core.profiler.getRTPCs`.
///
/// Retrieves active RTPCs at a specific profiler capture time.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreProfilerGetRtpCsResponse {
    /// Array of RTPCs.
    #[serde(rename = "return", default)]
    pub rtpcs: Vec<ProfilerRtpc>,
}
