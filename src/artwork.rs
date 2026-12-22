//! Current-track metadata and album artwork.
//!
//! Audio loopback cannot identify the song. Track information and cover art
//! will be obtained separately through Windows GSMTC (Global System Media
//! Transport Controls) sessions. A player must publish a media session and
//! provide a thumbnail for artwork to be available.

#[derive(Debug, Clone, Default)]
pub struct TrackInfo {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    /// Decoded cover-art bytes (typically JPEG or PNG), when supplied by
    /// the active Windows media session.
    pub artwork: Option<Vec<u8>>,
}

impl TrackInfo {
    pub fn has_artwork(&self) -> bool {
        self.artwork.as_ref().is_some_and(|bytes| !bytes.is_empty())
    }
}
