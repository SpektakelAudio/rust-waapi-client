// Generated bindings for ak.wwise.core.object.create

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.object.create`.
///
/// Creates an object of type 'type', as a child of 'parent'. See the WAAPI Import documentation for more information about creating objects. Also see `ak.wwise.core.audio.import` to import audio files to Wwise. To create Effect or Source plug-ins, use `ak.wwise.core.object.set`, and see the Wwise Objects Reference for the classId.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreObjectCreateArgs {
    /// For internal use only! The ID (GUID) to assign to the newly created Object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name of the new object.
    pub name: String,
    /// The notes or comments of the new object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// The ID (GUID), name, or path of the parent of the new object.
    pub parent: ObjectRef,
    /// An array of child objects to be created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<ChildObject>>,
    /// The name of the list in which to insert the object. If this argument is set, the object gets inserted in a list owned by the parent and not as a child.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list: Option<String>,
    /// The type of the new object. See the Wwise Objects Reference for possible object types.
    #[serde(rename = "type")]
    pub object_type: ObjectType,
    /// The ID (GUID) or unique name of the platform used when setting properties via this command. Not specifying a platform sets the value for all linked platforms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<PlatformRef>,
    /// Determines if Wwise automatically performs an Add source control operation for affected work units. Defaults to true.
    #[serde(
        rename = "autoAddToSourceControl",
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_add_to_source_control: Option<bool>,
    /// The action to take if "parent" already has a child with the same name. Default value is "fail". See the WAAPI object creation modes documentation for more information.
    #[serde(rename = "onNameConflict", skip_serializing_if = "Option::is_none")]
    pub on_name_conflict: Option<OnNameConflict>,
    /// Additional `@`-prefixed properties, references, or list values.
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
}

impl CoreObjectCreateArgs {
    /// Creates a new [`CoreObjectCreateArgs`] with the required fields.
    pub fn new(parent: ObjectRef, object_type: ObjectType, name: impl Into<String>) -> Self {
        Self {
            parent,
            object_type,
            name: name.into(),
            id: None,
            notes: None,
            children: None,
            list: None,
            platform: None,
            auto_add_to_source_control: None,
            on_name_conflict: None,
            extra: std::collections::HashMap::new(),
        }
    }

    /// For internal use only! The ID (GUID) to assign to the newly created Object.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The notes or comments of the new object.
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    /// An array of child objects to be created.
    pub fn children(mut self, children: impl Into<Vec<ChildObject>>) -> Self {
        self.children = Some(children.into());
        self
    }

    /// The name of the list in which to insert the object. If this argument is set, the object gets inserted in a list owned by the parent and not as a child.
    pub fn list(mut self, list: impl Into<String>) -> Self {
        self.list = Some(list.into());
        self
    }

    /// The ID (GUID) or unique name of the platform used when setting properties via this command. Not specifying a platform sets the value for all linked platforms.
    pub fn platform(mut self, platform: PlatformRef) -> Self {
        self.platform = Some(platform);
        self
    }

    /// Determines if Wwise automatically performs an Add source control operation for affected work units. Defaults to true.
    pub fn auto_add_to_source_control(mut self, auto_add_to_source_control: bool) -> Self {
        self.auto_add_to_source_control = Some(auto_add_to_source_control);
        self
    }

    /// The action to take if "parent" already has a child with the same name. Default value is "fail". See the WAAPI object creation modes documentation for more information.
    pub fn on_name_conflict(mut self, on_name_conflict: OnNameConflict) -> Self {
        self.on_name_conflict = Some(on_name_conflict);
        self
    }

    /// Set a `@`-prefixed property, reference, or list field.
    /// Accepts a [`Property`] variant (e.g. `Property::Volume`) or a bare property name (`"Volume"`).
    pub fn property(mut self, name: impl AsRef<str>, value: impl serde::Serialize) -> Self {
        let name = name.as_ref().strip_prefix('@').unwrap_or(name.as_ref());
        self.extra.insert(
            format!("@{name}"),
            serde_json::to_value(value).expect("value must serialize to JSON"),
        );
        self
    }

    /// Set an arbitrary `@`-prefixed property, reference, or list field.
    /// The key must include the `@` prefix, e.g. `"@Volume"`.
    pub fn extra(mut self, key: impl Into<String>, value: impl Into<serde_json::Value>) -> Self {
        self.extra.insert(key.into(), value.into());
        self
    }
}

/// Response from `ak.wwise.core.object.create`.
///
/// Creates an object of type 'type', as a child of 'parent'. See the WAAPI Import documentation for more information about creating objects. Also see `ak.wwise.core.audio.import` to import audio files to Wwise. To create Effect or Source plug-ins, use `ak.wwise.core.object.set`, and see the Wwise Objects Reference for the classId.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreObjectCreateResponse {
    /// The ID (GUID) of the newly created Object.
    #[serde(default)]
    pub id: Option<String>,
    /// The name of the newly created Object.
    #[serde(default)]
    pub name: Option<String>,
    /// The children of objects created.
    #[serde(default)]
    pub children: Vec<CoreObjectCreateResponse>,
}

impl CoreObjectCreateResponse {
    /// Returns the object GUID string (`id`), if present in the response.
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Returns the object name (`name`), if present in the response.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}
