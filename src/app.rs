//! Application lifecycle and native desktop-window integration.
//!
//! The window implementation is intentionally kept separate from audio,
//! spectrum analysis, and media metadata so each subsystem can be tested
//! independently.

use std::error::Error;

pub fn run() -> Result<(), Box<dyn Error>> {
    #[cfg(windows)]
    {
        windows_app::run()
    }

    #[cfg(not(windows))]
    {
        Err("Luma currently targets Windows 10/11.".into())
    }
}

#[cfg(windows)]
mod windows_app {
    use std::error::Error;

    pub fn run() -> Result<(), Box<dyn Error>> {
        // Milestone 1 implementation point:
        // create a non-activating native window attached to the desktop layer,
        // then initialise a Direct2D render target.
        //
        // Do not use a topmost overlay: normal application windows must cover
        // Luma, and the taskbar must remain unobstructed.
        Err("Luma's native window and Direct2D renderer are under construction.".into())
    }
}
