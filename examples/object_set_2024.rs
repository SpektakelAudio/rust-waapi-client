//! Demonstrates the type-safe `client.object().set(...)` wrapper (`ak.wwise.core.object.set`).
//!
//! **Wwise 2024 variant** — uses the pre-2025 `Actor-Mixer Hierarchy` path
//! (renamed to `Containers` in Wwise 2025). See `object_set.rs` for the 2025
//! variant.
//!
//! Requires Wwise running with WAAPI enabled on 127.0.0.1:8080.
//! Run with: cargo run --example object_set_2024

use log::{error, info};
use wwise_waapi::api::ak::wwise::core::object::{
    CoreObjectSetArgs, CoreObjectSetItem, CoreObjectSetOptions,
};
use wwise_waapi::prelude::*;

fn main() -> WaapiResult<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let client = WaapiClient::connect()?;

    // Rename an object and set its Volume property.
    let item = CoreObjectSetItem::new(ObjectRef::path(
        r"\Actor-Mixer Hierarchy\Default Work Unit\MySound",
    ))
    .name("MyRenamedSound")
    .property(Property::Volume, -6.0);

    let set_args = CoreObjectSetArgs::from_item(item);
    let options =
        CoreObjectSetOptions::new().return_fields([ObjectReturnField::Id, ObjectReturnField::Name]);

    match client.object().set(set_args, options) {
        Ok(response) => {
            for obj in response.objects {
                info!(
                    "Modified: id={:?}  name={:?}  children={}",
                    obj.id(),
                    obj.name(),
                    obj.children.len()
                );
            }
        }
        Err(e) => error!("Error: {e}"),
    }

    client.shutdown()?;
    Ok(())
}
