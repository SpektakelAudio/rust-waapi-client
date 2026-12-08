// Generated bindings for ak.wwise.core.getBackgroundTaskCount

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Response from `ak.wwise.core.getBackgroundTaskCount`.
///
/// Get a summary of tasks queued in the background task manager. The result includes the total number of tasks and running, pending, and idle task buckets. Each bucket includes its task count and a map of task names to the number of tasks with that name.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreGetBackgroundTaskCountResponse {
    /// Total number of running, pending, and idle background tasks.
    #[serde(rename = "totalTaskCount")]
    pub total_task_count: u32,
    /// Background tasks currently running.
    pub running: serde_json::Value,
    /// Background tasks waiting to run.
    pub pending: serde_json::Value,
    /// Idle background tasks waiting to run on the main thread.
    pub idle: serde_json::Value,
}
