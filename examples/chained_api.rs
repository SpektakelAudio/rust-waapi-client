//! Demonstrates the chained namespace API mirroring WAAPI URI paths.
//!
//! Requires Wwise running with WAAPI enabled on 127.0.0.1:8080.
//! Run with: cargo run --example chained_api

use log::info;
use wwise_waapi::api::ak::wwise::core::object::{CoreObjectGetArgs, CoreObjectGetOptions};
use wwise_waapi::api::ak::wwise::ui::UiGetSelectedObjectsOptions;
use wwise_waapi::prelude::*;

fn main() -> WaapiResult<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let client = WaapiClient::connect()?;

    let info = client.ak().wwise().core().get_info()?;
    info!(
        "Connected to {} ({})",
        info.display_name, info.version.display_name
    );

    let get_args = CoreObjectGetArgs::from(ObjectQuery::path(r"\Containers"));
    let get_options = CoreObjectGetOptions::from_return_fields([
        ObjectReturnField::Id,
        ObjectReturnField::Name,
        ObjectReturnField::Type,
    ]);

    let get_objects = client.object().get(get_args, get_options)?;

    info!("object.get returned {} objects", get_objects.objects.len());

    let selected_options = UiGetSelectedObjectsOptions::from_return_fields([
        ObjectReturnField::Name,
        ObjectReturnField::Type,
    ]);

    let selected = client.ui().get_selected_objects(selected_options)?;
    info!("{} objects selected in the UI", selected.objects.len());

    client.shutdown()?;
    Ok(())
}
