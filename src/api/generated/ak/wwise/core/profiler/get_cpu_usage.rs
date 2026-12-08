// Generated bindings for ak.wwise.core.profiler.getCpuUsage

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.profiler.getCpuUsage`.
///
/// Retrieves CPU usage statistics at a specific profiler capture time. This data can also be found in the Advanced Profiler, under the CPU tab. To ensure the CPU data is received, see `ak.wwise.core.profiler.enableProfilerData`. The returned data includes "Inclusive" and "Exclusive" values, where "Inclusive" refers to the time spent in the element plus the time spent in any called elements, and "Exclusive" values pertain to execution only within the element itself.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreProfilerGetCpuUsageArgs {
    /// Time in milliseconds or cursor name to query for cpu data.
    pub time: CursorTime,
}

impl CoreProfilerGetCpuUsageArgs {
    /// Creates a new [`CoreProfilerGetCpuUsageArgs`] with the required fields.
    pub fn new(time: CursorTime) -> Self {
        Self { time }
    }
}

/// Response from `ak.wwise.core.profiler.getCpuUsage`.
///
/// Retrieves CPU usage statistics at a specific profiler capture time. This data can also be found in the Advanced Profiler, under the CPU tab. To ensure the CPU data is received, see `ak.wwise.core.profiler.enableProfilerData`. The returned data includes "Inclusive" and "Exclusive" values, where "Inclusive" refers to the time spent in the element plus the time spent in any called elements, and "Exclusive" values pertain to execution only within the element itself.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreProfilerGetCpuUsageResponse {
    /// Array of CPU statistics for each element.
    #[serde(rename = "return", default)]
    pub items: Vec<ProfilerCpuUsageItem>,
}
