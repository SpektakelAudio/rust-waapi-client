// Generated bindings for ak.soundengine.resetRTPCValue

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.soundengine.resetRTPCValue`.
///
/// Resets the value of a real-time parameter control to its default value, as specified in the Wwise project. See `AK::SoundEngine::ResetRTPCValue`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct SoundengineResetRtpcValueArgs {
    /// Either the ID (GUID), name, or Short ID of the real-time parameter control.
    pub rtpc: SoundEngineObjectRef,
    /// Associated game object ID. Use AK_INVALID_GAME_OBJECT (-1) for the global scope. The default value is transport game object.
    #[serde(rename = "gameObject", skip_serializing_if = "Option::is_none")]
    pub game_object: Option<GameObjectRef>,
}

impl SoundengineResetRtpcValueArgs {
    /// Creates a new [`SoundengineResetRtpcValueArgs`] with the required fields.
    pub fn new(rtpc: SoundEngineObjectRef) -> Self {
        Self {
            rtpc,
            game_object: None,
        }
    }

    /// Associated game object ID. Use AK_INVALID_GAME_OBJECT (-1) for the global scope. The default value is transport game object.
    pub fn game_object(mut self, game_object: GameObjectRef) -> Self {
        self.game_object = Some(game_object);
        self
    }
}
