// Generated bindings for ak.wwise.core.profiler.getStreamedMedia

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.profiler.getStreamedMedia`.
///
/// Retrieves the streaming media at a specific profiler capture time. This data can also be found in the Advanced Profiler, under the Streams tab. To ensure the Streams data is received, see `ak.wwise.core.profiler.enableProfilerData`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreProfilerGetStreamedMediaArgs {
    /// Time in milliseconds or cursor name to query for streamed media data.
    pub time: CursorTime,
}

impl CoreProfilerGetStreamedMediaArgs {
    /// Creates a new [`CoreProfilerGetStreamedMediaArgs`] with the required fields.
    pub fn new(time: CursorTime) -> Self {
        Self { time }
    }
}

/// Response from `ak.wwise.core.profiler.getStreamedMedia`.
///
/// Retrieves the streaming media at a specific profiler capture time. This data can also be found in the Advanced Profiler, under the Streams tab. To ensure the Streams data is received, see `ak.wwise.core.profiler.enableProfilerData`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreProfilerGetStreamedMediaResponse {
    /// Array of Streams.
    #[serde(rename = "return", default)]
    pub streams: Vec<ProfilerStreamedMedia>,
}
