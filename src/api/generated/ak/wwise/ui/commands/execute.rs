// Generated bindings for ak.wwise.ui.commands.execute

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.ui.commands.execute`.
///
/// Executes a command. Some commands can take a list of objects as parameters. See the Wwise global command IDs reference for the available commands.
#[derive(Debug, Clone, serde::Serialize)]
pub struct UiCommandsExecuteArgs {
    /// A value to pass to the command. Some commands can take a value as an argument. See the commands for more information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<PropertyValue>,
    /// An array of platform. Each platform is an ID (GUID) or a unique name. Some commands can take platforms as arguments. See the commands for more information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platforms: Option<Vec<PlatformRef>>,
    /// The ID of the command to execute. See the Wwise global command IDs reference for the lists of commands.
    pub command: String,
    /// An array of objects. Each object is an ID (GUID), name, or path of the object. Some commands can take objects as arguments. See the commands for more information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objects: Option<Vec<ObjectRef>>,
    /// An array of files. Each object is an path to a file. Some commands can take files as arguments. See the commands for more information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<String>>,
}

impl UiCommandsExecuteArgs {
    /// Creates a new [`UiCommandsExecuteArgs`] with the required fields.
    pub fn new(command: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            value: None,
            platforms: None,
            objects: None,
            files: None,
        }
    }

    /// A value to pass to the command. Some commands can take a value as an argument. See the commands for more information.
    pub fn value(mut self, value: impl Into<PropertyValue>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// An array of platform. Each platform is an ID (GUID) or a unique name. Some commands can take platforms as arguments. See the commands for more information.
    pub fn platforms(mut self, platforms: impl Into<Vec<PlatformRef>>) -> Self {
        self.platforms = Some(platforms.into());
        self
    }

    /// An array of objects. Each object is an ID (GUID), name, or path of the object. Some commands can take objects as arguments. See the commands for more information.
    pub fn objects(mut self, objects: impl Into<Vec<ObjectRef>>) -> Self {
        self.objects = Some(objects.into());
        self
    }

    /// An array of files. Each object is an path to a file. Some commands can take files as arguments. See the commands for more information.
    pub fn files(mut self, files: impl Into<Vec<String>>) -> Self {
        self.files = Some(files.into());
        self
    }
}
