//! System-output audio capture configuration and backend contract.
//! WASAPI loopback captures the Windows output mix (browser, music players,
//! games and other apps). The capture worker must own its COM interfaces on
//! one dedicated thread; do not send COM objects across threads.
use std::sync::mpsc::Receiver;

#[derive(Debug, Clone, Copy)]
pub struct AudioConfig {
    pub sample_rate: u32,
    pub channels: u16,
    pub buffer_frames: u32,
}
impl Default for AudioConfig {
    fn default() -> Self { Self { sample_rate: 48_000, channels: 2, buffer_frames: 1_024 } }
}

#[derive(Debug)]
pub enum AudioError {
    UnsupportedPlatform,
    Backend(String),
}

/// A bounded PCM stream boundary for the capture worker and FFT worker.
/// Samples are interleaved float PCM normalised to -1.0..=1.0.
pub struct AudioInput {
    pub samples: Receiver<Vec<f32>>,
}

#[cfg(not(windows))]
pub fn start_loopback(_config: AudioConfig) -> Result<AudioInput, AudioError> {
    Err(AudioError::UnsupportedPlatform)
}

/// WASAPI backend is isolated here so its COM lifetime stays on the capture
/// thread. The concrete event-driven loopback worker is the next Windows
/// integration step; the dependency is pinned in Cargo.toml.
#[cfg(windows)]
pub fn start_loopback(_config: AudioConfig) -> Result<AudioInput, AudioError> {
    Err(AudioError::Backend("WASAPI capture worker is not wired into the app lifecycle yet".into()))
}
