//! Stand-in track value for search_results.

/// Stand-in for the track value that `search_results::search_library` reads.
pub struct Track {
    /// Opaque playable address the stand-in carries unchanged;
    /// Search never reads its contents.
    pub uri: String,
    /// Library-relative path whose folder and file name result rows derive from.
    pub display_path: String,
}
