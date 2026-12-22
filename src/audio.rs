//! System-output audio capture.
//!
//! Planned implementation: WASAPI loopback on the default render endpoint.
//! Loopback capture receives the mixed Windows output (browser, Spotify,
//! games, and other applications) without requiring a microphone.

#[derive(Debug, Clone, Copy)]
pub struct AudioConfig {
    pub sample_rate: u32,
    pub channels: u16,
    pub buffer_frames: u32,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            channels: 2,
            buffer_frames: 1_024,
        }
    }
}
