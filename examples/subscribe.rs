//! Subscribe to WAAPI topics using the typed subscription API (requires a running Wwise instance).
//!
//! Run with: cargo run --example subscribe

use log::{error, info};
use wwise_waapi::api::ak::wwise::core::object::CoreObjectCreatedOptions;
use wwise_waapi::prelude::*;

fn main() -> WaapiResult<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let address = "127.0.0.1:8080";
    info!("Connecting to WAAPI at {address}");

    let client = WaapiClient::connect_to(address)?;
    info!("Successfully connected to WAAPI");

    let options = CoreObjectCreatedOptions::new().return_fields([
        ObjectReturnField::Id,
        ObjectReturnField::Name,
        ObjectReturnField::Type,
    ]);

    let (subscription_id, mut events) = client.object().subscribe_created(Some(options))?;
    info!("Subscribed to ak.wwise.core.object.created with id {subscription_id}");

    // Block until the next created-object payload arrives, then unsubscribe.
    if let Some(payload) = events.recv() {
        info!(
            "Created object: id={:?} name={:?} type={:?}",
            payload.object.id(),
            payload.object.name(),
            payload.object.object_type()
        )
    }

    if let Err(e) = client.unsubscribe(subscription_id) {
        error!("Unsubscribe failed: {e}");
    }

    client.shutdown()?;
    Ok(())
}
