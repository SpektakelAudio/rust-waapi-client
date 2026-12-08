// Generated bindings for ak.wwise.core.profiler.startReplay

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.profiler.startReplay`.
///
/// Starts replay of a profiling session file. This allows replaying captured profiling data for analysis and debugging.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreProfilerStartReplayArgs {
    /// The path to the profiling session file (.prof) to replay.
    #[serde(rename = "profFile")]
    pub prof_file: String,
    /// The replay start time in milliseconds. It's an absolute value in the capture's timeframe and not an offset from the beginning. Default is 0.
    #[serde(rename = "startTime", skip_serializing_if = "Option::is_none")]
    pub start_time: Option<i64>,
    /// Don't replay bank commands. Useful when replaying from Authoring directly with Live Edit. Default is false.
    #[serde(rename = "ignoreBankCommands", skip_serializing_if = "Option::is_none")]
    pub ignore_bank_commands: Option<bool>,
    /// When reaching the end of the file, restart again. Default is false.
    #[serde(rename = "loop", skip_serializing_if = "Option::is_none")]
    pub loop_: Option<bool>,
}

impl CoreProfilerStartReplayArgs {
    /// Creates a new [`CoreProfilerStartReplayArgs`] with the required fields.
    pub fn new(prof_file: impl Into<String>) -> Self {
        Self {
            prof_file: prof_file.into(),
            start_time: None,
            ignore_bank_commands: None,
            loop_: None,
        }
    }

    /// The replay start time in milliseconds. It's an absolute value in the capture's timeframe and not an offset from the beginning. Default is 0.
    pub fn start_time(mut self, start_time: i64) -> Self {
        self.start_time = Some(start_time);
        self
    }

    /// Don't replay bank commands. Useful when replaying from Authoring directly with Live Edit. Default is false.
    pub fn ignore_bank_commands(mut self, ignore_bank_commands: bool) -> Self {
        self.ignore_bank_commands = Some(ignore_bank_commands);
        self
    }

    /// When reaching the end of the file, restart again. Default is false.
    pub fn loop_(mut self, loop_: bool) -> Self {
        self.loop_ = Some(loop_);
        self
    }
}
