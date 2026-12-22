//! Persistent user preferences for Luma.
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub visualizer: VisualizerSettings,
    pub audio: AudioSettings,
    pub ambient: AmbientSettings,
    pub desktop: DesktopSettings,
    pub startup: StartupSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VisualizerSettings {
    pub size: u32,
    /// Inner radius of the radial spectrum ring.
    pub radius: f32,
    pub artwork_radius: f32,
    pub artwork_gap: f32,
    pub bar_width: f32,
    pub bar_length: f32,
    pub sensitivity: f32,
    pub smoothing: f32,
    pub opacity: f32,
    pub band_count: usize,
    pub inner_color: String,
    pub outer_color: String,
    pub show_track_info: bool,
    pub show_artwork: bool,
    pub glow_intensity: f32,
    pub artwork_transition_ms: u32,
    pub glass_enabled: bool,
    pub glass_opacity: f32,
    pub glass_blur: f32,
    pub glass_border_opacity: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioSettings {
    pub sample_rate: u32,
    pub fft_size: usize,
    pub silence_threshold: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AmbientSettings {
    pub enabled: bool,
    pub style: String,
    pub intensity: f32,
    pub idle_fps: u32,
    pub active_fps: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopSettings {
    pub enabled: bool,
    pub x: i32,
    pub y: i32,
    pub keep_above_desktop_icons: bool,
    pub click_through: bool,
    pub respect_taskbar: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StartupSettings {
    pub launch_with_windows: bool,
    pub start_minimised: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            visualizer: VisualizerSettings::default(),
            audio: AudioSettings::default(),
            ambient: AmbientSettings::default(),
            desktop: DesktopSettings::default(),
            startup: StartupSettings::default(),
        }
    }
}
impl Default for VisualizerSettings {
    fn default() -> Self {
        Self {
            size: 420, radius: 104.0, artwork_radius: 78.0, artwork_gap: 12.0,
            bar_width: 3.0, bar_length: 42.0, sensitivity: 1.0, smoothing: 0.72,
            opacity: 0.96, band_count: 64, inner_color: "#35D9FF".into(),
            outer_color: "#A78BFA".into(), show_track_info: true, show_artwork: true,
            glow_intensity: 0.65, artwork_transition_ms: 650, glass_enabled: true,
            glass_opacity: 0.22, glass_blur: 18.0, glass_border_opacity: 0.28,
        }
    }
}
impl Default for AudioSettings {
    fn default() -> Self { Self { sample_rate: 48_000, fft_size: 2048, silence_threshold: 0.012 } }
}
impl Default for AmbientSettings {
    fn default() -> Self {
        Self { enabled: true, style: "soft_orbit".into(), intensity: 0.35, idle_fps: 8, active_fps: 60 }
    }
}
impl Default for DesktopSettings {
    fn default() -> Self {
        Self { enabled: true, x: 80, y: 80, keep_above_desktop_icons: false, click_through: true, respect_taskbar: true }
    }
}
impl Default for StartupSettings {
    fn default() -> Self { Self { launch_with_windows: false, start_minimised: true } }
}

impl Settings {
    pub fn path() -> Option<PathBuf> {
        directories::ProjectDirs::from("com", "Polilinke", "Luma")
            .map(|dirs| dirs.config_dir().join("settings.toml"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::path() else { return Self::default(); };
        fs::read_to_string(path).ok()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> io::Result<()> {
        let Some(path) = Self::path() else {
            return Err(io::Error::new(io::ErrorKind::NotFound, "Could not locate Luma config directory"));
        };
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        let text = toml::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(path, text)
    }
}
