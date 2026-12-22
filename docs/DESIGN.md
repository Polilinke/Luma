# Luma design notes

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
- Album artwork clipped to a circle in the centre.
- Minimal ambient idle motion after silence is detected.

## Album artwork and metadata

Use Windows GSMTC to enumerate media sessions and select the active session.
Read title, artist, album, and thumbnail from its media properties. Decode
the thumbnail once when it changes, cache the decoded image, and reuse it
for every frame. Never fetch artwork from the internet as a requirement.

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
