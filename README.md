# Luma

A lightweight native Windows desktop audio visualizer built in Rust.

## Version 0.2 foundation

The repository includes:
- FFT-based spectrum analysis with 64 logarithmic bands, attack/release smoothing, and silence detection.
- Renderer-independent circular-bar scene generation with a dedicated centre-artwork radius and spacing gap.
- Bass-reactive artwork halo strength and crossfade timing for track changes.
- Breathing ambient idle-state model with a low-FPS target.
- Persistent TOML settings for appearance, liquid-glass surfaces, audio, ambient mode, desktop placement, and Windows startup preferences.
- WASAPI loopback dependency selected for capturing the Windows system output mix.
- Windows build workflow for compile/test validation.

**Important:** This is an implementation milestone, not yet a finished desktop app. The native Direct2D renderer, actual WASAPI capture worker, GSMTC thumbnail retrieval, desktop-host window placement, settings UI, startup registration, and installer still require Windows integration and testing. The scene model exposes the values the renderer needs for artwork crossfades and bass-reactive glow; it does not yet draw those effects.

## Design commitments

- Native Rust; no Electron, Chromium, or wallpaper engine.
- Direct2D rendering; no GPU-heavy web runtime.
- WASAPI system loopback for browser, Spotify, games, and other Windows audio.
- Circular radial spectrum with album art in the centre and bars outside a clear gap.
- Liquid-glass visual language for the settings interface.
- Bass-reactive artwork glow, smooth artwork changes, and ambient animation when audio is silent.
- Desktop-layer window: ordinary windows cover Luma, taskbar remains unobstructed, and Luma never steals focus or intercepts clicks.
- Low resource use: audio/DSP/rendering are separated; idle frame rate target is 8 FPS.

## Build

Requirements: Windows 10/11 x64, stable Rust, Windows SDK and Visual Studio C++ Build Tools.

```powershell
cargo test
cargo build --release
```

## Current implementation status

| Feature | Status |
|---|---|
| FFT + logarithmic frequency bands | Implemented in core |
| Spectrum smoothing + silence detection | Implemented in core |
| Circular visualizer scene geometry and artwork spacing | Implemented in core |
| Ambient breathing state | Implemented in core |
| Artwork crossfade and bass-glow scene values | Implemented in core; drawing pending |
| Liquid-glass design specification and settings | Specified/configurable; native UI pending |
| Settings model + TOML persistence | Implemented in core |
| WASAPI loopback | Dependency and interface added; worker pending |
| GSMTC metadata/artwork | Data model added; Windows session integration pending |
| Direct2D renderer | Pending |
| Desktop-layer window/taskbar handling | Pending |
| Settings UI and startup integration | Pending |
| Installer | Pending |

## License

MIT.
