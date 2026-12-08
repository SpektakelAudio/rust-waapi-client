// Generated bindings for ak.wwise.core.profiler.getMeters

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.profiler.getMeters`.
///
/// Retrieves the Meter data for all registered busses, aux busses and devices. Only the Main Audio Bus is registered by default. Use `ak.wwise.core.profiler.registerMeter` for other busses, before retrieval of the meter data.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreProfilerGetMetersArgs {
    /// Time in milliseconds or cursor name to query for Meter data.
    pub time: CursorTime,
}

impl CoreProfilerGetMetersArgs {
    /// Creates a new [`CoreProfilerGetMetersArgs`] with the required fields.
    pub fn new(time: CursorTime) -> Self {
        Self { time }
    }
}

/// Options for `ak.wwise.core.profiler.getMeters`.
///
/// Specifies the return options for the meter object field. The defaults are name and ID.
pub type CoreProfilerGetMetersOptions = ObjectReturnOptions;

/// Response from `ak.wwise.core.profiler.getMeters`.
///
/// Retrieves the Meter data for all registered busses, aux busses and devices. Only the Main Audio Bus is registered by default. Use `ak.wwise.core.profiler.registerMeter` for other busses, before retrieval of the meter data.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreProfilerGetMetersResponse {
    /// Array of registered meters.
    #[serde(default)]
    pub meters: Vec<ProfilerMeter>,
}
