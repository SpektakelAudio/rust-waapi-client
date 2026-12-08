// Generated bindings for topic ak.wwise.core.profiler.captureLog.itemAdded

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Payload for `ak.wwise.core.profiler.captureLog.itemAdded`.
///
/// A capture log item.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreProfilerCaptureLogItemAddedPayload {
    /// The entry type text shown in the Capture Log UI. Equivalent to the displayed Type column in the Capture Log.
    #[serde(rename = "type")]
    pub object_type: String,
    /// The non-localized WAAPI type identifier for the entry.
    #[serde(rename = "typeId", default)]
    pub type_id: Option<String>,
    /// The time at which the event occurred. This is the elapsed time in milliseconds since the initialization of the sound engine.
    pub time: i32,
    /// The ID (GUID) of the object for the entry.
    #[serde(rename = "objectId", default)]
    pub object_id: Option<String>,
    /// The name of the object for the entry.
    #[serde(rename = "objectName", default)]
    pub object_name: Option<String>,
    /// The short ID (32-bit) of the object for the entry.
    #[serde(rename = "objectShortId", default)]
    pub object_short_id: Option<u32>,
    /// The game object ID for the entry.
    #[serde(rename = "gameObjectId", default)]
    pub game_object_id: Option<GameObjectRef>,
    /// The game object name for the entry.
    #[serde(rename = "gameObjectName", default)]
    pub game_object_name: Option<String>,
    /// The playing ID for the entry.
    #[serde(rename = "playingId", default)]
    pub playing_id: Option<u32>,
    /// The description for the entry. Equivalent to the Description column in the Capture Log.
    pub description: String,
    /// The severity level of the log entry.
    pub severity: CaptureLogSeverity,
    /// The error code name for the entry.
    #[serde(rename = "errorCodeName", default)]
    pub error_code_name: Option<String>,
}

/// Subscription options for `ak.wwise.core.profiler.captureLog.itemAdded`.
///
/// Sent when a new entry is added to the capture log. When no `types` option is specified, all entries are sent. The published `type` field matches the localized text shown in the Capture Log UI. Use `typeId` for a stable, non-localized WAAPI type identifier.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CoreProfilerCaptureLogItemAddedOptions {
    /// Defines which types of capture log items to receive. This filter can help to reduce the amount of data serialized. When no types are specified, all types are being sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<CaptureLogType>>,
}

impl CoreProfilerCaptureLogItemAddedOptions {
    /// Creates a new [`CoreProfilerCaptureLogItemAddedOptions`] with all fields unset.
    pub fn new() -> Self {
        Self::default()
    }

    /// Defines which types of capture log items to receive. This filter can help to reduce the amount of data serialized. When no types are specified, all types are being sent.
    pub fn types(mut self, types: impl Into<Vec<CaptureLogType>>) -> Self {
        self.types = Some(types.into());
        self
    }
}
