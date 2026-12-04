//! Demonstrates the raw JSON escape hatch (`client.call` with `WaapiFunction` and `json!`).
//!
//! Requires Wwise running with WAAPI enabled on 127.0.0.1:8080.
//! Run with: cargo run --example raw_call

use log::{error, info};
use wwise_waapi::{WaapiClient, WaapiFunction, json};

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let client = WaapiClient::connect().expect("Failed to connect to WAAPI");

    // ========================================================================
    // Simple get info call with ak.wwise.core.getInfo
    // ========================================================================
    info!("Getting info:");
    match client.call(WaapiFunction::ak_wwise_core_getInfo, None, None) {
        Ok(value) => info!("getinfo result: {value}"),
        Err(e) => error!("getInfo failed: {e}"),
    }

    // ========================================================================
    // ak.wwise.core.object.get
    // ========================================================================
    info!("Getting Objects:");
    // Any known WAAPI URI works via WaapiFunction; args and options are plain serde_json values.
    let args = json!({
        "from": { "path": [r"\Containers\Default Work Unit\Testing"] }
    });
    let options = json!({
        "return": ["id", "type", "name", "notes"]
    });

    match client.call(
        WaapiFunction::ak_wwise_core_object_get,
        Some(args),
        Some(options),
    ) {
        Ok(value) => {
            if let Some(items) = value["return"].as_array() {
                for obj in items {
                    let id = obj["id"].as_str().unwrap_or_default();
                    let name = obj["name"].as_str().unwrap_or_default();
                    let obj_type = obj["type"].as_str().unwrap_or_default();
                    let notes = obj["notes"].as_str().unwrap_or_default();
                    info!("id = {id}");
                    info!("name = {name}");
                    info!("type = {obj_type}");
                    info!("notes = {notes}");
                }
            }
        }
        Err(e) => error!("object.get failed: {e}"),
    }
    // ========================================================================

    client.shutdown().unwrap();
}
