# Luma

A lightweight native Windows desktop audio visualizer.

**Current status:** early development. The repository currently contains the project foundation and implementation plan; it is not yet a working visualizer.

## Goals

- Native Windows application; no Chromium, Electron, or wallpaper engine.
- Capture all Windows output audio through WASAPI loopback.
- Analyse the live signal with an FFT.
- Render a clean circular frequency spectrum with Direct2D.
- Sit on the desktop layer, behind ordinary application windows, without covering the taskbar.
- Keep CPU and memory use low; reduce rendering work when audio is silent.
- Read current-track metadata and album artwork from Windows media sessions when available.

## Album artwork

The circular visualizer is designed with album art in its centre. Luma will use Windows Global System Media Transport Controls (GSMTC) to request the active media session's title, artist, and thumbnail. This is separate from WASAPI: loopback audio provides sound data, not song identity.

Metadata and artwork availability depends on the player and whether it publishes a Windows media session. Spotify and supported browsers are intended targets; unsupported sessions will show Luma's built-in fallback artwork.

## Development

The first milestone is the native window and rendering foundation. Audio capture, FFT analysis, media-session metadata, and Direct2D drawing will be added in separate, testable stages.

### Requirements

- Windows 10/11 x64
- Rust stable toolchain
- Windows SDK / Visual Studio C++ build tools

### Build

```powershell
cargo build --release
```

The application is under active development. A successful build does not yet imply that all planned features are implemented.

## Roadmap

- [ ] Native desktop-layer window
- [ ] Direct2D device and render target
- [ ] WASAPI loopback capture
- [ ] FFT frequency analysis
- [ ] Circular radial spectrum
- [ ] GSMTC track metadata and album artwork
- [ ] Ambient idle animation
- [ ] Settings UI
- [ ] Windows installer and startup option

## License

MIT.