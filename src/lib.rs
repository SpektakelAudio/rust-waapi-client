//! Rust client library for the Wwise Authoring API (WAAPI) over WAMP/WebSocket.
//!
//! `wwise-waapi` provides a compile-time typed, schema-driven Rust API for
//! Audiokinetic Wwise's Authoring API (supporting Wwise 2024 and Wwise 2025+
//! via multi-version union generation), along with a raw JSON escape hatch.
//!
//! # Installation
//!
//! Add `wwise-waapi` to your `Cargo.toml`. The default API is **blocking** — no
//! `#[tokio::main]` runtime is needed on your side:
//!
//! ```toml
//! [dependencies]
//! wwise-waapi = "0.1"
//! ```
//!
//! An async client is also available as [`WaapiClientAsync`] for use inside a
//! `tokio` runtime (requires the `tokio` `rt-multi-thread` + `macros` features,
//! or `features = ["full"]`).
//!
//! # Quick Start (Chained Typed API)
//!
//! The chained API on [`WaapiClient`] mirrors WAAPI URI dot-notation
//! (e.g., `ak.wwise.core.object.get` -> `client.object().get(...)` or
//! `client.wwise().core().object().get(...)`).
//! Intermediate namespace clients borrow `&self` and implement `Copy`, so they
//! can be stored, copied, and reused across multiple calls:
//!
//! ```no_run
//! use wwise_waapi::api::ak::wwise::core::object::{
//!     CoreObjectCreateArgs, CoreObjectGetArgs, CoreObjectGetOptions,
//! };
//! use wwise_waapi::prelude::*;
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = WaapiClient::connect()?;
//!
//!     // Top-level shortcuts (`client.core()`, `client.object()`, `client.ui()`, `client.soundengine()`):
//!     let info = client.core().get_info()?;
//!     println!("Connected to {} {}", info.display_name, info.version.display_name);
//!
//!     // Query objects with an explicit CoreObjectGetArgs (`CoreObjectGetArgs::new(ObjectQuery)` or `CoreObjectGetArgs::from_waql(...)`):
//!     let response = client
//!         .object()
//!         .get(
//!             CoreObjectGetArgs::new(ObjectQuery::path(r"\Containers\Default Work Unit")),
//!             CoreObjectGetOptions::new().return_fields([
//!                 ObjectReturnField::Id,
//!                 ObjectReturnField::Name,
//!                 ObjectReturnField::Type,
//!                 ObjectReturnField::Property(Property::Volume),
//!             ]),
//!         )?;
//!
//!     for obj in &response.objects {
//!         println!("{:?} ({:?}): {:?}", obj.name(), obj.object_type(), obj.id());
//!     }
//!
//!     // Create a Sound object with an explicit parent ObjectRef:
//!     let created = client
//!         .object()
//!         .create(
//!             CoreObjectCreateArgs::new(
//!                 ObjectRef::path(r"\Containers\Default Work Unit"),
//!                 ObjectType::Sound,
//!                 "MyNewSound",
//!             )
//!             .on_name_conflict(OnNameConflict::Replace)
//!             .property(Property::Volume, -6.0),
//!         )?;
//!     println!("Created sound id: {:?}", created.id());
//!
//!     client.shutdown()?;
//!     Ok(())
//! }
//! ```
//!
//! # Typed Topic Subscriptions
//!
//! Every WAAPI subscription topic has a generated `<Base>Payload` struct and a
//! `subscribe_*` method on its namespace client. Blocking subscriptions return a
//! [`BlockingReceiver`] read via `recv()`:
//!
//! ```no_run
//! use wwise_waapi::api::ak::wwise::core::object::CoreObjectCreatedOptions;
//! use wwise_waapi::prelude::*;
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = WaapiClient::connect()?;
//!
//!     let (sub_id, mut rx) = client
//!         .object()
//!         .subscribe_created(Some(
//!             CoreObjectCreatedOptions::new()
//!                 .return_fields([ObjectReturnField::Id, ObjectReturnField::Name]),
//!         ))?;
//!
//!     if let Some(payload) = rx.recv() {
//!         println!("Created object: {:?}", payload.object.name());
//!     }
//!
//!     client.unsubscribe(sub_id)?;
//!     client.shutdown()?;
//!     Ok(())
//! }
//! ```
//!
//! # Raw JSON Escape Hatch
//!
//! For dynamic queries or custom payloads, use [`WaapiClient::call`] with
//! [`WaapiFunction`] and [`json!`]:
//!
//! ```no_run
//! use wwise_waapi::prelude::*;
//! use wwise_waapi::json;
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = WaapiClient::connect()?;
//!     let res = client
//!         .call(
//!             WaapiFunction::ak_wwise_core_object_get,
//!             Some(json!({ "from": { "ofType": ["Sound"] } })),
//!             Some(json!({ "return": ["id", "name"] })),
//!         )?;
//!     println!("Raw result: {res}");
//!     client.shutdown()?;
//!     Ok(())
//! }
//! ```
//!
//! # WAAPI API Namespaces
//!
//! All 180 WAAPI functions and 35 subscription topics are organized by their WAAPI URI hierarchy
//! under [`api::ak`] (request/response/payload types), [`api::blocking_clients`] (synchronous client methods on [`WaapiClient`]),
//! and [`api::clients`] (asynchronous client methods on [`WaapiClientAsync`]).
//! Click any namespace below to view its full URI table, client methods, and types:
//!
//! ## `ak.soundengine`
//!
//! | WAAPI Namespace | Client Handle (`WaapiClient`) | Client Struct (Methods) | Types Module |
//! |---|---|---|---|
//! | `ak.soundengine.*` | `client.soundengine()` | [`SoundengineClient`](api::blocking_clients::SoundengineClient) | [`api::ak::soundengine`] |
//!
//! ## `ak.wwise.core` (Objects, Audio & Authoring)
//!
//! | WAAPI Namespace | Client Handle (`WaapiClient`) | Client Struct (Methods) | Types Module |
//! |---|---|---|---|
//! | `ak.wwise.core.*` | `client.core()` | [`WwiseCoreClient`](api::blocking_clients::WwiseCoreClient) | [`api::ak::wwise::core`] |
//! | `ak.wwise.core.object.*` | `client.object()` | [`WwiseCoreObjectClient`](api::blocking_clients::WwiseCoreObjectClient) | [`api::ak::wwise::core::object`] |
//! | `ak.wwise.core.audio.*` | `client.core().audio()` | [`WwiseCoreAudioClient`](api::blocking_clients::WwiseCoreAudioClient) | [`api::ak::wwise::core::audio`] |
//! | `ak.wwise.core.audioSourcePeaks.*` | `client.core().audio_source_peaks()` | [`WwiseCoreAudioSourcePeaksClient`](api::blocking_clients::WwiseCoreAudioSourcePeaksClient) | [`api::ak::wwise::core::audioSourcePeaks`] |
//! | `ak.wwise.core.blendContainer.*` | `client.core().blend_container()` | [`WwiseCoreBlendContainerClient`](api::blocking_clients::WwiseCoreBlendContainerClient) | [`api::ak::wwise::core::blendContainer`] |
//! | `ak.wwise.core.gameParameter.*` | `client.core().game_parameter()` | [`WwiseCoreGameParameterClient`](api::blocking_clients::WwiseCoreGameParameterClient) | [`api::ak::wwise::core::gameParameter`] |
//! | `ak.wwise.core.mediaPool.*` | `client.core().media_pool()` | [`WwiseCoreMediaPoolClient`](api::blocking_clients::WwiseCoreMediaPoolClient) | [`api::ak::wwise::core::mediaPool`] |
//! | `ak.wwise.core.project.*` | `client.core().project()` | [`WwiseCoreProjectClient`](api::blocking_clients::WwiseCoreProjectClient) | [`api::ak::wwise::core::project`] |
//! | `ak.wwise.core.sound.*` | `client.core().sound()` | [`WwiseCoreSoundClient`](api::blocking_clients::WwiseCoreSoundClient) | [`api::ak::wwise::core::sound`] |
//! | `ak.wwise.core.soundbank.*` | `client.core().soundbank()` | [`WwiseCoreSoundbankClient`](api::blocking_clients::WwiseCoreSoundbankClient) | [`api::ak::wwise::core::soundbank`] |
//! | `ak.wwise.core.sourceControl.*` | `client.core().source_control()` | [`WwiseCoreSourceControlClient`](api::blocking_clients::WwiseCoreSourceControlClient) | [`api::ak::wwise::core::sourceControl`] |
//! | `ak.wwise.core.switchContainer.*` | `client.core().switch_container()` | [`WwiseCoreSwitchContainerClient`](api::blocking_clients::WwiseCoreSwitchContainerClient) | [`api::ak::wwise::core::switchContainer`] |
//! | `ak.wwise.core.transport.*` | `client.core().transport()` | [`WwiseCoreTransportClient`](api::blocking_clients::WwiseCoreTransportClient) | [`api::ak::wwise::core::transport`] |
//! | `ak.wwise.core.undo.*` | `client.core().undo()` | [`WwiseCoreUndoClient`](api::blocking_clients::WwiseCoreUndoClient) | [`api::ak::wwise::core::undo`] |
//! | `ak.wwise.core.workUnit.*` | `client.core().work_unit()` | [`WwiseCoreWorkUnitClient`](api::blocking_clients::WwiseCoreWorkUnitClient) | [`api::ak::wwise::core::workUnit`] |
//!
//! ## `ak.wwise.core.profiler` & Diagnostics
//!
//! | WAAPI Namespace | Client Handle (`WaapiClient`) | Client Struct (Methods) | Types Module |
//! |---|---|---|---|
//! | `ak.wwise.core.profiler.*` | `client.core().profiler()` | [`WwiseCoreProfilerClient`](api::blocking_clients::WwiseCoreProfilerClient) | [`api::ak::wwise::core::profiler`] |
//! | `ak.wwise.core.profiler.captureLog.*` | `client.core().profiler().capture_log()` | [`WwiseCoreProfilerCaptureLogClient`](api::blocking_clients::WwiseCoreProfilerCaptureLogClient) | [`api::ak::wwise::core::profiler::captureLog`] |
//! | `ak.wwise.core.log.*` | `client.core().log()` | [`WwiseCoreLogClient`](api::blocking_clients::WwiseCoreLogClient) | [`api::ak::wwise::core::log`] |
//! | `ak.wwise.core.remote.*` | `client.core().remote()` | [`WwiseCoreRemoteClient`](api::blocking_clients::WwiseCoreRemoteClient) | [`api::ak::wwise::core::remote`] |
//!
//! ## `ak.wwise.ui`, `debug` & `waapi`
//!
//! | WAAPI Namespace | Client Handle (`WaapiClient`) | Client Struct (Methods) | Types Module |
//! |---|---|---|---|
//! | `ak.wwise.ui.*` | `client.ui()` | [`WwiseUiClient`](api::blocking_clients::WwiseUiClient) | [`api::ak::wwise::ui`] |
//! | `ak.wwise.ui.cli.*` | `client.ui().cli()` | [`WwiseUiCliClient`](api::blocking_clients::WwiseUiCliClient) | [`api::ak::wwise::ui::cli`] |
//! | `ak.wwise.ui.commands.*` | `client.ui().commands()` | [`WwiseUiCommandsClient`](api::blocking_clients::WwiseUiCommandsClient) | [`api::ak::wwise::ui::commands`] |
//! | `ak.wwise.ui.layout.*` | `client.ui().layout()` | [`WwiseUiLayoutClient`](api::blocking_clients::WwiseUiLayoutClient) | [`api::ak::wwise::ui::layout`] |
//! | `ak.wwise.ui.model.*` | `client.ui().model()` | [`WwiseUiModelClient`](api::blocking_clients::WwiseUiModelClient) | [`api::ak::wwise::ui::model`] |
//! | `ak.wwise.ui.project.*` | `client.ui().project()` | [`WwiseUiProjectClient`](api::blocking_clients::WwiseUiProjectClient) | [`api::ak::wwise::ui::project`] |
//! | `ak.wwise.ui.signal.*` | `client.ui().signal()` | [`WwiseUiSignalClient`](api::blocking_clients::WwiseUiSignalClient) | [`api::ak::wwise::ui::signal`] |
//! | `ak.wwise.ui.window.*` | `client.ui().window()` | [`WwiseUiWindowClient`](api::blocking_clients::WwiseUiWindowClient) | [`api::ak::wwise::ui::window`] |
//! | `ak.wwise.debug.*` | `client.wwise().debug()` | [`WwiseDebugClient`](api::blocking_clients::WwiseDebugClient) | [`api::ak::wwise::debug`] |
//! | `ak.wwise.waapi.*` | `client.wwise().waapi()` | [`WwiseWaapiClient`](api::blocking_clients::WwiseWaapiClient) | [`api::ak::wwise::waapi`] |

#![warn(missing_docs)]

pub mod api;
/// Re-exports of `serde_json::Map` and `serde_json::Value`.
pub mod types;
/// Auto-generated WAAPI RPC function URI constants and [`WaapiFunction`] enum.
pub mod waapi_function_api;
/// Auto-generated WAAPI subscription topic URI constants and [`WaapiTopic`] enum.
pub mod waapi_topics_api;

mod blocking;
mod waapi_client;
mod wamp;

pub use blocking::{BlockingReceiver, WaapiClient};
pub use serde_json;
pub use waapi_client::{
    Event, WaapiCallError, WaapiClientAsync, WaapiError, WaapiErrorDetails, WaapiErrorKind,
    WaapiErrorReason, WaapiResult,
};
pub use wamp::WampError;

/// Convenience wrapper around `serde_json::json!`.
///
/// This macro is re-exported from `wwise_waapi` so applications can build
/// raw WAAPI kwargs/options without adding a direct `serde_json` dependency.
#[macro_export]
macro_rules! json {
    ($($json:tt)*) => {
        $crate::serde_json::json!($($json)*)
    };
}
pub use api::{ChildObject, GameObjectRef, ObjectRef, ObjectType, Position, Property, Vector3};
pub use waapi_function_api::WaapiFunction;
pub use waapi_topics_api::WaapiTopic;

/// Convenience prelude re-exporting the most commonly used WAAPI client, query,
/// object, property, and SoundEngine types.
///
/// ```no_run
/// use wwise_waapi::prelude::*;
/// ```
pub mod prelude {
    pub use crate::api::{
        ChildObject, CursorMovePosition, CursorTime, EventRef, GameObjectRef, LanguageRef,
        ListMode, ObjectQuery, ObjectRef, ObjectReturnField, ObjectReturnOptions, ObjectType,
        OnNameConflict, PlatformRef, Position, ProfilerCursor, ProfilerDataType,
        ProfilerDataTypeEntry, Property, PropertyValue, RtpcRef, SoundEngineObjectRef, Transform,
        TransformSelect, Vector3, WwiseObject, WwiseObjectRef,
    };
    pub use crate::{
        BlockingReceiver, Event, WaapiCallError, WaapiClient, WaapiClientAsync, WaapiError,
        WaapiErrorDetails, WaapiErrorKind, WaapiErrorReason, WaapiFunction, WaapiResult,
        WaapiTopic, WampError,
    };
}
