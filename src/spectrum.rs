//! FFT analysis and radial-spectrum data model.
use rustfft::{num_complex::Complex, FftPlanner};

/// One frequency band ready for the circular renderer.
#[derive(Debug, Clone, Copy, Default)]
pub struct FrequencyBand {
    /// Normalised magnitude in the range 0.0..=1.0.
    pub magnitude: f32,
    /// Smoothed magnitude used to avoid jitter.
    pub smoothed: f32,
}

/// Fixed-size spectrum model. The default design uses 64 logarithmic bands.
pub const DEFAULT_BAND_COUNT: usize = 64;
pub const DEFAULT_FFT_SIZE: usize = 2048;

#[derive(Debug, Clone)]
pub struct Spectrum {
    pub bands: [FrequencyBand; DEFAULT_BAND_COUNT],
    pub is_silent: bool,
}

impl Default for Spectrum {
    fn default() -> Self {
        Self { bands: [FrequencyBand::default(); DEFAULT_BAND_COUNT], is_silent: true }
    }
}

/// Stateful FFT analyser. Feed mono PCM samples in the range -1.0..=1.0.
pub struct SpectrumAnalyzer {
    planner: FftPlanner<f32>,
    previous: [f32; DEFAULT_BAND_COUNT],
    attack: f32,
    release: f32,
    silence_threshold: f32,
}

impl Default for SpectrumAnalyzer {
    fn default() -> Self {
        Self {
            planner: FftPlanner::new(),
            previous: [0.0; DEFAULT_BAND_COUNT],
            attack: 0.62,
            release: 0.16,
            silence_threshold: 0.012,
        }
    }
}

impl SpectrumAnalyzer {
    pub fn analyze(&mut self, samples: &[f32]) -> Spectrum {
        let mut output = Spectrum::default();
        if samples.len() < 64 { return output; }

        let size = samples.len().next_power_of_two().min(8192);
        let start = samples.len().saturating_sub(size);
        let mut buffer = vec![Complex::new(0.0, 0.0); size];
        for (i, sample) in samples[start..].iter().take(size).enumerate() {
            let hann = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / (size - 1) as f32).cos();
            buffer[i].re = *sample * hann;
        }

        let fft = self.planner.plan_fft_forward(size);
        fft.process(&mut buffer);
        let max_bin = size / 2;
        let mut energy = 0.0f32;

        // Logarithmic frequency buckets provide more detail in the bass and mids.
        let min_bin = 1.0f32;
        let max_log = (max_bin as f32).ln();
        for band in 0..DEFAULT_BAND_COUNT {
            let t0 = band as f32 / DEFAULT_BAND_COUNT as f32;
            let t1 = (band + 1) as f32 / DEFAULT_BAND_COUNT as f32;
            let lo = (min_bin * (max_log * t0).exp()).floor() as usize;
            let hi = ((min_bin * (max_log * t1).exp()).ceil() as usize).max(lo + 1);
            let end = hi.min(max_bin);
            let mut peak = 0.0f32;
            if lo < end {
                for value in &buffer[lo..end] {
                    peak = peak.max(value.norm() / size as f32);
                }
            }
            let magnitude = (peak * 18.0).sqrt().clamp(0.0, 1.0);
            let coefficient = if magnitude > self.previous[band] { self.attack } else { self.release };
            self.previous[band] += (magnitude - self.previous[band]) * coefficient;
            output.bands[band] = FrequencyBand { magnitude, smoothed: self.previous[band] };
            energy += magnitude * magnitude;
        }

        output.is_silent = (energy / DEFAULT_BAND_COUNT as f32).sqrt() < self.silence_threshold;
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_is_detected() {
        let mut analyser = SpectrumAnalyzer::default();
        let result = analyser.analyze(&vec![0.0; DEFAULT_FFT_SIZE]);
        assert!(result.is_silent);
    }

    #[test]
    fn tone_produces_energy() {
        let mut analyser = SpectrumAnalyzer::default();
        let samples: Vec<f32> = (0..DEFAULT_FFT_SIZE)
            .map(|i| (std::f32::consts::TAU * 440.0 * i as f32 / 48_000.0).sin())
            .collect();
        let result = analyser.analyze(&samples);
        assert!(!result.is_silent);
        assert!(result.bands.iter().any(|b| b.magnitude > 0.05));
    }
}
