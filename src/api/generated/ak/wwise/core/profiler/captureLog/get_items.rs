// Generated bindings for ak.wwise.core.profiler.captureLog.getItems

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.profiler.captureLog.getItems`.
///
/// Retrieves the capture log items at a specific profiler capture time. The returned `type` field matches the localized text shown in the Capture Log UI. Use `typeId` for a stable, non-localized WAAPI type identifier.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreProfilerCaptureLogGetItemsArgs {
    /// Time in milliseconds or cursor name to query for Capture Log data.
    pub time: CursorTime,
}

impl CoreProfilerCaptureLogGetItemsArgs {
    /// Creates a new [`CoreProfilerCaptureLogGetItemsArgs`] with the required fields.
    pub fn new(time: CursorTime) -> Self {
        Self { time }
    }
}

/// Options for `ak.wwise.core.profiler.captureLog.getItems`.
///
/// Retrieves the capture log items at a specific profiler capture time. The returned `type` field matches the localized text shown in the Capture Log UI. Use `typeId` for a stable, non-localized WAAPI type identifier.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CoreProfilerCaptureLogGetItemsOptions {
    /// Defines which types of capture log items to receive. When no types are specified, all types are returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<String>>,
}

impl CoreProfilerCaptureLogGetItemsOptions {
    /// Creates a new [`CoreProfilerCaptureLogGetItemsOptions`] with all fields unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Defines which types of capture log items to receive. When no types are specified, all types are returned.
    pub fn types(mut self, types: impl Into<Vec<String>>) -> Self {
        self.types = Some(types.into());
        self
    }
}

/// Response from `ak.wwise.core.profiler.captureLog.getItems`.
///
/// Retrieves the capture log items at a specific profiler capture time. The returned `type` field matches the localized text shown in the Capture Log UI. Use `typeId` for a stable, non-localized WAAPI type identifier.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreProfilerCaptureLogGetItemsResponse {
    /// An array of capture log items.
    #[serde(rename = "return", default)]
    pub return_: Vec<serde_json::Value>,
}
