//! Create a Random Sequence Container named "Boom" with two Sound children
//! at the top level of `\Containers\Default Work Unit`.
//!
//! Mirrors the Audiokinetic WAAPI example "Creating a Random Container with two
//! Sound objects" (`ak.wwise.core.object.create`).
//!
//! Requires Wwise running with WAAPI enabled on 127.0.0.1:8080.
//! Run with: cargo run --example create_object

use log::info;
use wwise_waapi::api::ak::wwise::core::object::CoreObjectCreateArgs;
use wwise_waapi::api::ak::wwise::ui::UiGetSelectedObjectsOptions;
use wwise_waapi::prelude::*;

fn main() -> WaapiResult<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let client = WaapiClient::connect()?;

    // Get the selected object from Wwise UI
    let ui_select = client
        .ui()
        .get_selected_objects(UiGetSelectedObjectsOptions::basic());

    // If the selected object is present, and the ID string is valid, we can proceed
    if let Ok(selected) = ui_select
        && let Some(first) = selected.objects.first()
        && let Some(id_string) = first.id()
    {
        // Create an object ref as an ID from the ID string,
        let parent_object = ObjectRef::id(id_string);

        // Set the Arguments for Create, with the parent as the selected object, and create a
        // RandomContainer with the name "Boom"
        // We set the property to be Random with the RandomOrSeqence property
        // and create two more children, of the type Sound with the name "A" and "B"
        let args =
            CoreObjectCreateArgs::new(parent_object, ObjectType::RandomSequenceContainer, "Boom")
                .on_name_conflict(OnNameConflict::Replace)
                .property(Property::RandomOrSequence, 1)
                // For the children we can create objects and set properties on these too.
                // Here we set the volume of the children to -3 and -4
                .children(vec![
                    ChildObject::new(ObjectType::Sound, "A").property(Property::Volume, -3),
                    ChildObject::new(ObjectType::Sound, "B").property(Property::Volume, -4),
                ]);

        let response = client.object().create(args)?;

        info!("Created: {:?} ({:?})", response.name(), response.id());
        for child in &response.children {
            info!("  child: {:?} ({:?})", child.name(), child.id());
        }
    } else {
        info!("Nothing was selected");
    }

    client.shutdown()?;
    Ok(())
}
