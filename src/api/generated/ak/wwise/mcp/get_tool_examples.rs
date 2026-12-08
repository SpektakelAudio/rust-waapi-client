// Generated bindings for ak.wwise.mcp.getToolExamples

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.mcp.getToolExamples`.
///
/// Returns usage examples (title, description and arguments) of a WAAPI function, optionally filtered by keywords.
#[derive(Debug, Clone, serde::Serialize)]
pub struct McpGetToolExamplesArgs {
    /// The WAAPI function URI to get examples for (e.g. ak.soundengine.postEvent).
    pub uri: String,
    /// Optional space-separated words. An example is returned if any of the words appears (case-insensitive) in its title or description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<String>,
    /// Maximum number of examples to return; prevents large output. Must be at least 1. Defaults to 10.
    #[serde(rename = "maxResults", skip_serializing_if = "Option::is_none")]
    pub max_results: Option<i64>,
}

impl McpGetToolExamplesArgs {
    /// Creates a new [`McpGetToolExamplesArgs`] with the required fields.
    pub fn new(uri: impl Into<String>) -> Self {
        Self {
            uri: uri.into(),
            keywords: None,
            max_results: None,
        }
    }

    /// Optional space-separated words. An example is returned if any of the words appears (case-insensitive) in its title or description.
    pub fn keywords(mut self, keywords: impl Into<String>) -> Self {
        self.keywords = Some(keywords.into());
        self
    }

    /// Maximum number of examples to return; prevents large output. Must be at least 1. Defaults to 10.
    pub fn max_results(mut self, max_results: i64) -> Self {
        self.max_results = Some(max_results);
        self
    }
}

/// Response from `ak.wwise.mcp.getToolExamples`.
///
/// Returns usage examples (title, description and arguments) of a WAAPI function, optionally filtered by keywords.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct McpGetToolExamplesResponse {
    /// The matching examples for the function.
    #[serde(default)]
    pub examples: Vec<serde_json::Value>,
}
