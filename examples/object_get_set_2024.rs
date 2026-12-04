//! Playground for the chained typed API: get an object, then modify it with
//! `object.set`.
//!
//! **Wwise 2024 variant** — uses the pre-2025 `Actor-Mixer Hierarchy` path
//! (renamed to `Containers` in Wwise 2025). See `object_get_set.rs` for the
//! 2025 variant.
//!
//! Requires Wwise running with WAAPI enabled on 127.0.0.1:8080.
//! Run with: cargo run --example object_get_set_2024
//!
//! The example modifies whatever object is currently selected in the Wwise
//! authoring UI (sets its notes and Volume), so select something first.

use log::{error, info};
use wwise_waapi::api::ak::wwise::core::object::{
    CoreObjectGetArgs, CoreObjectGetOptions, CoreObjectSetArgs, CoreObjectSetItem,
    CoreObjectSetOptions,
};
use wwise_waapi::api::ak::wwise::ui::UiGetSelectedObjectsOptions;
use wwise_waapi::prelude::*;

fn main() -> WaapiResult<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let client = WaapiClient::connect()?;

    // 1. Get an object by path. The Default Work Unit exists in every project.
    let get_args = CoreObjectGetArgs::new(ObjectQuery::path(
        r"\Actor-Mixer Hierarchy\Default Work Unit",
    ));
    let get_options = CoreObjectGetOptions::new().return_fields([
        ObjectReturnField::Id,
        ObjectReturnField::Name,
        ObjectReturnField::ChildrenCount,
    ]);

    let get = client.object().get(get_args, get_options)?;

    for obj in &get.objects {
        info!(
            "get: {:?} ({:?}) has {:?} children",
            obj.name(),
            obj.id(),
            obj.children_count
        );
    }

    // 2. See what is selected in the Wwise UI.
    let selected_options = UiGetSelectedObjectsOptions::new().return_fields([
        ObjectReturnField::Id,
        ObjectReturnField::Name,
        ObjectReturnField::Type,
    ]);

    let selected = client.ui().get_selected_objects(selected_options)?;

    if selected.objects.is_empty() {
        info!("Nothing selected in Wwise - select an object and run again.");
        client.shutdown()?;
        return Ok(());
    }

    let target = &selected.objects[0];
    let target_id = target.id().expect("requested id return field");

    info!(
        "Selected: {:?} (type {:?})",
        target.name(),
        target.object_type()
    );

    // 3. Modify it: set notes and the Volume property.
    let item = CoreObjectSetItem::new(ObjectRef::guid(target_id))
        .notes("Modified by the wwise-waapi object_get_set_2024 example.")
        .property(Property::Volume, -3.0);

    let set_args = CoreObjectSetArgs::from_item(item);
    let set_options = CoreObjectSetOptions::new().return_fields([
        ObjectReturnField::Id,
        ObjectReturnField::Name,
        ObjectReturnField::Property(Property::Volume),
    ]);

    match client.object().set(set_args, set_options) {
        Ok(response) => {
            for obj in &response.objects {
                info!(
                    "set: {:?} ({:?}) @Volume is now {:?}",
                    obj.name(),
                    obj.id(),
                    obj.property_f64(Property::Volume)
                );
            }
        }
        Err(e) => error!("object.set failed (does this object have a Volume?): {e}"),
    }

    client.shutdown()?;
    Ok(())
}
