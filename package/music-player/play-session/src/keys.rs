//! Stored names both apps write and read.
//!
//! What:
//! `DESKTOP` names the desktop session JSON fields;
//! `ANDROID_SESSION` and `ANDROID_SETTINGS` name the Android preference keys;
//! `ANDROID_TEMPLATE_PREFIX` names the template keys.
//! Why:
//! the released 0.2.1-alpha.6 files use these names,
//! so the new apps must keep reading and writing the same names.

/// Desktop session JSON field names.
pub mod desktop {
    /// Last track and place by path hash.
    pub const LAST_PLACE: &str = "last_place";
    /// Opened folder path.
    pub const SOURCE_ROOT: &str = "source_root";
    /// Sealed selected-track text.
    pub const SELECTED_SEALED: &str = "selected_sealed";
    /// Whether a visit may have written a newer folder place.
    pub const VISITED_SINCE_THE_PLACE: &str = "visited_since_the_place";
    /// Resume position in seconds.
    pub const POSITION_SECS: &str = "position_secs";
    /// Time the saved position was written.
    pub const POSITION_WRITTEN_AT_NANOS: &str = "position_written_at_nanos";
    /// Stored playback mode name.
    pub const PLAYBACK_MODE: &str = "playback_mode";
    /// Saved track rows template.
    pub const TRACK_ROWS_TEMPLATE: &str = "track_rows_template";
    /// Saved playing track template.
    pub const PLAYING_TEMPLATE: &str = "playing_template";
    /// Auto-play on select switch.
    pub const AUTO_PLAY_ON_SELECT: &str = "auto_play_on_select";
    /// Invert theme switch.
    pub const INVERT_THEME: &str = "invert_theme";
    /// Chosen memory limit in whole MB.
    pub const MEMORY_LIMIT_MB: &str = "memory_limit_mb";
    /// App volume in whole percent.
    pub const APP_VOLUME_PERCENT: &str = "app_volume_percent";
    /// The four text-size keys in `TextElement::ALL` order.
    pub const TEXT_SIZES: [&str; 4] = [
        "text_size_pane_title_px",
        "text_size_group_heading_px",
        "text_size_folder_name_px",
        "text_size_track_title_px",
    ];
}

/// Android session preference keys (the released store's file).
pub mod android_session {
    /// Sealed selected-track Base64 text.
    pub const SELECTED_SEALED: &str = "selected_sealed";
    /// Resume position as raw double bits.
    pub const POSITION_BITS: &str = "position_bits";
    /// Mark of the library the saved place belongs to.
    pub const PLACE_LIBRARY: &str = "place_library";
    /// Time the saved place was written.
    pub const PLACE_WRITTEN_AT: &str = "place_written_at";
    /// Stored playback mode name.
    pub const PLAYBACK_MODE: &str = "playback_mode";
    /// Whether the music-access prompt was asked.
    pub const AUDIO_ACCESS_REQUESTED: &str = "audio_access_requested";
    /// Whether the notification prompt was asked.
    pub const NOTIFICATION_ACCESS_REQUESTED: &str = "notification_access_requested";
    /// Prefix of a remembered read-only folder notice.
    pub const READ_ONLY_FOLDER_NOTICE_PREFIX: &str = "read_only_folder_notice_";
    /// Marker that settings moved into their own file.
    pub const SETTINGS_SPLIT_MIGRATED: &str = "settings_split_migrated";
}

/// Android settings preference keys.
pub mod android_settings {
    /// Auto-play on select switch.
    pub const AUTO_PLAY_ON_SELECT: &str = "auto_play_on_select";
    /// App volume in whole percent.
    pub const APP_VOLUME_PERCENT: &str = "app_volume_percent";
    /// Invert theme switch.
    pub const INVERT_THEME: &str = "invert_theme";
    /// Chosen memory limit in whole MB.
    pub const TRACK_LEVEL_MEMORY_LIMIT: &str = "track_level_memory_limit";
    /// Prefix of one template's preference key.
    pub const TEMPLATE_PREFIX: &str = "template_";
}
