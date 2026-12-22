# Luma

A lightweight native Windows desktop audio visualizer built in Rust.

## Version 0.3 — Direct2D renderer milestone

The Windows application now has a native Win32 window backed by Direct2D. It draws:
- A circular radial ring of 64 thin bars around a dedicated centre-artwork viewport.
- A softly breathing ambient animation capped at 8 FPS while the audio pipeline is idle.
- A dark liquid-glass card, fine translucent edge highlights, and cyan/violet accents.
- A bass-halo visual placeholder whose intensity will be driven by live audio after WASAPI is connected.

**This is the first visible renderer milestone, not the finished music visualizer.** The current bars are ambient preview motion, not live audio. Album art is represented by the circular centre viewport and Luma mark until GSMTC thumbnail decoding and circular bitmap clipping are implemented. The app currently opens as a normal, non-topmost window; Explorer desktop-layer placement is deliberately not enabled until it can be validated safely.

## Architecture

- Rust + native Win32 window.
- Direct2D rendering; no Electron, Chromium, or wallpaper engine.
- WASAPI system loopback is planned for browser, Spotify, games, and other Windows audio.
- GSMTC is planned for current track metadata and album artwork; optional Last.fm fallback is not required.
- TOML settings persist appearance, audio, ambient, desktop, and startup preferences.
- Release builds use LTO and a single codegen unit.

## Build

Requirements: Windows 10/11 x64, stable Rust, Windows SDK and Visual Studio C++ Build Tools.

```powershell
cargo test
cargo build --release
```

## Status

| Feature | Status |
|---|---|
| FFT + logarithmic frequency bands | Implemented in core |
| Circular scene geometry + artwork gap | Implemented in core |
| Ambient breathing model | Implemented in core |
| Artwork crossfade and bass-glow scene values | Implemented in core; renderer hookup pending |
| Win32 application window | Implemented |
| Direct2D circular renderer | Implemented as animated preview |
| Liquid-glass renderer surfaces | Initial native treatment implemented |
| WASAPI loopback worker | Pending |
| GSMTC track/artwork integration | Pending |
| Live spectrum + reactive artwork | Pending |
| Desktop-layer attachment and taskbar-safe placement | Pending |
| Settings UI, startup registration, installer | Pending |

## License

MIT.
