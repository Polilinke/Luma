//! FFT analysis and radial-spectrum data model.

/// One frequency band ready for the circular renderer.
#[derive(Debug, Clone, Copy, Default)]
pub struct FrequencyBand {
    /// Normalised magnitude in the range 0.0..=1.0.
    pub magnitude: f32,
    /// Smoothed magnitude used to avoid jitter.
    pub smoothed: f32,
}

/// Fixed-size spectrum model. The initial visual design uses 64 bands;
/// the setting will become user-adjustable once the renderer is implemented.
pub const DEFAULT_BAND_COUNT: usize = 64;

#[derive(Debug, Clone)]
pub struct Spectrum {
    pub bands: [FrequencyBand; DEFAULT_BAND_COUNT],
    pub is_silent: bool,
}

impl Default for Spectrum {
    fn default() -> Self {
        Self {
            bands: [FrequencyBand::default(); DEFAULT_BAND_COUNT],
            is_silent: true,
        }
    }
}
