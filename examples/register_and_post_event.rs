//! Registers game objects, sets the emitter position, and posts a SoundEngine event.
//!
//! Requires Wwise running with WAAPI enabled on 127.0.0.1:8080 and an event
//! named `Play_TestSound` in the current project.
//! Run with: cargo run --example register_and_post_event

use log::info;
use wwise_waapi::api::ak::soundengine::{
    SoundenginePostEventArgs, SoundengineRegisterGameObjArgs, SoundengineSetDefaultListenersArgs,
    SoundengineSetPositionArgs, SoundengineUnregisterGameObjArgs,
};
use wwise_waapi::prelude::*;

const LISTENER_ID: u64 = 1;
const EMITTER_ID: u64 = 2;
const EVENT_NAME: &str = "Play_TestSound";

fn main() -> WaapiResult<()> {
    env_logger::init();

    let client = WaapiClient::connect()?;
    let se = client.soundengine();

    let listener = GameObjectRef::id(LISTENER_ID);
    let emitter = GameObjectRef::id(EMITTER_ID);

    // Register a listener and an emitter game object.
    let register_listener_args =
        SoundengineRegisterGameObjArgs::new(listener, "WaapiExampleListener");
    se.register_game_obj(register_listener_args)?;

    let register_emitter_args = SoundengineRegisterGameObjArgs::new(emitter, "WaapiExampleEmitter");
    se.register_game_obj(register_emitter_args)?;

    // Make the listener the default listener for all emitters.
    let default_listeners_args = SoundengineSetDefaultListenersArgs::new(vec![listener]);
    se.set_default_listeners(default_listeners_args)?;

    // Place the listener at the origin with default forward/up orientation.
    let listener_position_args = SoundengineSetPositionArgs::new(listener, Position::origin());
    se.set_position(listener_position_args)?;

    // Offset the emitter using Vector3 arithmetic: 2 units behind and 2 units right of the listener.
    let emitter_position = Vector3::forward * -2.0 + Vector3::right * 2.0;
    let emitter_position_args =
        SoundengineSetPositionArgs::new(emitter, Position::new(emitter_position));
    se.set_position(emitter_position_args)?;

    // Post the event on the emitter game object.
    let post_event_args =
        SoundenginePostEventArgs::new(EventRef::name(EVENT_NAME)).game_object(emitter);
    let response = se.post_event(post_event_args)?;

    info!("Posted {EVENT_NAME} on game object {EMITTER_ID}");
    info!("Playing ID: {:?}", response.playing_id);

    // Clean up.
    let unregister_emitter_args = SoundengineUnregisterGameObjArgs::new(emitter);
    se.unregister_game_obj(unregister_emitter_args)?;

    let unregister_listener_args = SoundengineUnregisterGameObjArgs::new(listener);
    se.unregister_game_obj(unregister_listener_args)?;

    client.shutdown()?;
    Ok(())
}
