// Generated bindings for ak.wwise.core.profiler.startCapture

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.profiler.startCapture`.
///
/// Starts the profiler capture and returns the time at the beginning of the capture, in milliseconds.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CoreProfilerStartCaptureArgs {
    /// Size of the capture session in megabytes. This is the space allocated by the memory-mapped file, representing the maximum space the profiler session can use. Defaults to the value defined in the Profiler Settings.
    #[serde(rename = "sessionSizeMB", skip_serializing_if = "Option::is_none")]
    pub session_size_mb: Option<u64>,
}

impl CoreProfilerStartCaptureArgs {
    /// Creates a new [`CoreProfilerStartCaptureArgs`] with all fields unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Size of the capture session in megabytes. This is the space allocated by the memory-mapped file, representing the maximum space the profiler session can use. Defaults to the value defined in the Profiler Settings.
    pub fn session_size_mb(mut self, session_size_mb: u64) -> Self {
        self.session_size_mb = Some(session_size_mb);
        self
    }
}

/// Response from `ak.wwise.core.profiler.startCapture`.
///
/// Starts the profiler capture and returns the time at the beginning of the capture, in milliseconds.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreProfilerStartCaptureResponse {
    /// The value of the Capture Time Cursor in ms.
    #[serde(rename = "return")]
    pub time: i64,
}
