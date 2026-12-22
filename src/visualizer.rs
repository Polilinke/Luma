//! Renderer-independent scene model for Luma's circular liquid-glass visualizer.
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
    /// 0..1 crossfade progress for the currently displayed artwork.
    pub artwork_transition: f32,
    /// Bass-reactive halo strength, smoothed by the audio analyser.
    pub artwork_glow: f32,
    /// Subtle breathing value for the idle ring.
    pub ambient_level: f32,
    pub artwork_changed: bool,
    previous_track_key: String,
    previous_bass: f32,
}

impl Default for VisualizerScene {
    fn default() -> Self {
        Self {
            mode: DisplayMode::Ambient,
            bars: Vec::with_capacity(64),
            track: TrackInfo::default(),
            artwork_visible: false,
            ambient_phase: 0.0,
            artwork_transition: 1.0,
            artwork_glow: 0.0,
            ambient_level: 0.0,
            artwork_changed: false,
            previous_track_key: String::new(),
            previous_bass: 0.0,
        }
    }
}

impl VisualizerScene {
    /// Build radial geometry without doing FFT work or allocating per frame
    /// beyond the small geometry vector. The artwork is always inside the bars.
    pub fn update(&mut self, spectrum: &Spectrum, track: &TrackInfo, settings: &Settings, delta_seconds: f32) {
        let track_key = format!("{}\u{1f}{}\u{1f}{}",
            track.title.as_deref().unwrap_or(""),
            track.artist.as_deref().unwrap_or(""),
            track.album.as_deref().unwrap_or(""));
        self.artwork_changed = !self.previous_track_key.is_empty()
            && track_key != self.previous_track_key;
        if self.artwork_changed {
            self.artwork_transition = 0.0;
        } else {
            let duration = (settings.visualizer.artwork_transition_ms as f32 / 1000.0).max(0.05);
            self.artwork_transition = (self.artwork_transition + delta_seconds / duration).min(1.0);
        }
        self.previous_track_key = track_key;
        self.track = track.clone();
        self.artwork_visible = settings.visualizer.show_artwork && track.has_artwork();

        let count = settings.visualizer.band_count.clamp(16, 128).min(spectrum.bands.len());
        let bass = if count == 0 { 0.0 } else {
            let bass_count = (count / 8).max(1);
            spectrum.bands.iter().take(bass_count)
                .map(|band| band.smoothed).sum::<f32>() / bass_count as f32
        };
        let target_glow = (bass * settings.visualizer.sensitivity).clamp(0.0, 1.0)
            * settings.visualizer.glow_intensity;
        let glow_smoothing = 1.0 - (-delta_seconds.max(0.0) * 8.0).exp();
        self.artwork_glow += (target_glow - self.artwork_glow) * glow_smoothing;
        self.previous_bass = bass;

        if spectrum.is_silent && settings.ambient.enabled {
            self.mode = DisplayMode::Ambient;
            self.ambient_phase = (self.ambient_phase + delta_seconds * 0.22).rem_euclid(std::f32::consts::TAU);
            self.ambient_level = settings.ambient.intensity
                * (0.5 + 0.5 * self.ambient_phase.sin());
            self.bars.clear();
            return;
        }

        self.mode = DisplayMode::Spectrum;
        self.ambient_level = 0.0;
        self.bars.clear();
        let step = std::f32::consts::TAU / count.max(1) as f32;
        // The ring starts outside the artwork plus a deliberate visual gap.
        let artwork_edge = settings.visualizer.artwork_radius + settings.visualizer.artwork_gap;
        let inner = settings.visualizer.radius.max(artwork_edge);
        for index in 0..count {
            let level = (spectrum.bands[index].smoothed * settings.visualizer.sensitivity).clamp(0.0, 1.0);
            self.bars.push(RadialBar {
                angle_radians: index as f32 * step - std::f32::consts::FRAC_PI_2,
                inner_radius: inner,
                outer_radius: inner + settings.visualizer.bar_length * level,
                intensity: level,
            });
        }
    }
}
