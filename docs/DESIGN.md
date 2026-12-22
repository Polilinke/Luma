# Luma design notes

## Visual language: liquid glass

Luma's controls and settings surfaces use a restrained liquid-glass language:
- Translucent dark glass panels with soft background blur where supported.
- Fine low-opacity edge highlights, rounded corners, and restrained cyan/violet accent lighting.
- Layered depth and subtle specular highlights; avoid heavy gradients, bright borders, or excessive glow.
- Keep text high-contrast and readable. Glass is a surface treatment, not an excuse to reduce legibility.
- The desktop visualizer itself remains visually light and transparent; the settings surface can use richer glass treatment.
- If native Direct2D composition cannot provide a requested blur reliably, use a translucent fallback rather than adding a web runtime.

## Desktop layering

Luma is not a topmost overlay. Its native window must live at the Windows
desktop layer so ordinary application windows naturally cover it. It must
not draw over the taskbar, steal focus, or intercept mouse input.

The exact desktop-host integration will be implemented and tested on
Windows 11. If Explorer's desktop host changes, Luma should fail safely
rather than create an always-on-top window.

## Circular visualizer

- 64 frequency bands by default.
- Logarithmic frequency mapping.
- Smooth attack and decay to reduce flicker.
- Thin radial bars with configurable radius, length, colour, and opacity.
- Album artwork is the circular centrepiece, cropped to a perfect circle and scaled to fit without distortion.
- Radial spectrum bars form a complete ring around the artwork, outside its edge, with a deliberate gap; bars must never overlap the cover.
- Default artwork radius: 78 px; artwork-to-bars gap: 12 px; ring inner radius: 104 px.
- A soft halo around the cover reacts to low-frequency energy, especially bass.
- When a track changes, crossfade the old and new circular artwork over approximately 650 ms.
- When artwork is unavailable, show Luma's fallback mark in the same circular centre area.
- Track title and artist, when enabled, sit discreetly below the circle rather than over the artwork.
- On silence, spectrum bars gently fade away and a slow breathing ambient ring takes over.

## Album artwork and metadata

Use Windows GSMTC to enumerate media sessions and select the active session.
Read title, artist, album, and thumbnail from its media properties. Decode
the thumbnail once when it changes, cache the decoded image, and reuse it
for every frame. Never fetch artwork from the internet as a requirement.
An optional Last.fm lookup may later act as a fallback, not a mandatory dependency.

When there is no active session, no thumbnail, or an unsupported player,
display Luma's bundled fallback artwork.

## Performance rules

- Audio capture and analysis run separately from rendering.
- Avoid allocations in the render loop.
- Cache decoded album art and Direct2D brushes/bitmaps.
- Render at a capped frame rate while audio is active.
- Reduce frame rate substantially while silent; stop unnecessary work when
  the desktop is covered or the display is asleep.
- Keep the release build optimised and avoid an embedded browser runtime.
