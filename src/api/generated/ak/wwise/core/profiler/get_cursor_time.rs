// Generated bindings for ak.wwise.core.profiler.getCursorTime

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.profiler.getCursorTime`.
///
/// Returns the current time of the specified profiler cursor, in milliseconds.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreProfilerGetCursorTimeArgs {
    /// Time Cursor from which to acquire the time.
    pub cursor: ProfilerCursor,
}

impl CoreProfilerGetCursorTimeArgs {
    /// Creates a new [`CoreProfilerGetCursorTimeArgs`] with the required fields.
    pub fn new(cursor: ProfilerCursor) -> Self {
        Self { cursor }
    }
}

/// Response from `ak.wwise.core.profiler.getCursorTime`.
///
/// Returns the current time of the specified profiler cursor, in milliseconds.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreProfilerGetCursorTimeResponse {
    /// The current position of the specified Time Cursor, in milliseconds.
    #[serde(rename = "return")]
    pub time: i64,
}
