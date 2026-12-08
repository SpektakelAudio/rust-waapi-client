// Generated bindings for ak.wwise.core.profiler.exportAudioAsWav

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.profiler.exportAudioAsWav`.
///
/// Exports the audio captured by the profiler to a 16-bit PCM WAV file, according to the given file path. Requires the "audio" profiler data type to have been enabled during the capture, either from the Profiler Settings or with ak.wwise.core.profiler.enableProfilerData. The captured packets are concatenated as they were received: idle periods are not padded with silence, so the file can be shorter than the capture duration. The file uses the widest channel configuration found in the capture; packets with fewer channels have their extra channels filled with silence.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreProfilerExportAudioAsWavArgs {
    /// File path to a.wav file.
    pub file: String,
}

impl CoreProfilerExportAudioAsWavArgs {
    /// Creates a new [`CoreProfilerExportAudioAsWavArgs`] with the required fields.
    pub fn new(file: impl Into<String>) -> Self {
        Self { file: file.into() }
    }
}
