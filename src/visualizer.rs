//! Renderer-independent scene model: circular bars, artwork and ambient idle state.
use crate::{artwork::TrackInfo, settings::Settings, spectrum::Spectrum};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayMode { Spectrum, Ambient }

#[derive(Debug, Clone, Copy, Default)]
pub struct RadialBar {
    pub angle_radians: f32,
    pub inner_radius: f32,
    pub outer_radius: f32,
    pub intensity: f32,
}

#[derive(Debug, Clone)]
pub struct VisualizerScene {
    pub mode: DisplayMode,
    pub bars: Vec<RadialBar>,
    pub track: TrackInfo,
    pub artwork_visible: bool,
    pub ambient_phase: f32,
}

impl Default for VisualizerScene {
    fn default() -> Self {
        Self { mode: DisplayMode::Ambient, bars: Vec::with_capacity(64),
            track: TrackInfo::default(), artwork_visible: false, ambient_phase: 0.0 }
    }
}

impl VisualizerScene {
    /// Convert the live spectrum into radial geometry. A Direct2D renderer can
    /// draw these bars without doing FFT work or allocating per frame.
    pub fn update(&mut self, spectrum: &Spectrum, track: &TrackInfo, settings: &Settings, delta_seconds: f32) {
        self.track = track.clone();
        self.artwork_visible = settings.visualizer.show_artwork && track.has_artwork();
        if spectrum.is_silent && settings.ambient.enabled {
            self.mode = DisplayMode::Ambient;
            self.ambient_phase = (self.ambient_phase + delta_seconds * 0.22).rem_euclid(std::f32::consts::TAU);
            self.bars.clear();
            return;
        }

        self.mode = DisplayMode::Spectrum;
        self.bars.clear();
        let count = settings.visualizer.band_count.clamp(16, 128).min(spectrum.bands.len());
        let step = std::f32::consts::TAU / count as f32;
        for index in 0..count {
            let level = (spectrum.bands[index].smoothed * settings.visualizer.sensitivity).clamp(0.0, 1.0);
            let inner = settings.visualizer.radius;
            self.bars.push(RadialBar {
                angle_radians: index as f32 * step - std::f32::consts::FRAC_PI_2,
                inner_radius: inner,
                outer_radius: inner + settings.visualizer.bar_length * level,
                intensity: level,
            });
        }
    }
}
