//! How much room a file with a moving picture gets ahead of its place.
//!
//! A song is kept whole when memory allows,
//! because the whole of it is short.
//! A film is much longer than is heard at once,
//! and keeping it whole makes it read far more from a slow drive than is played.
//! The room of such a file holds only a stretch ahead of the place that is heard.

/// Seconds of a picture-bearing file kept ahead of the playing place.
///
/// The largest measured wait of the slow drives this crate was built for is
/// 6.5 seconds,
/// in `package/music-player/desktop-app/README.md`,
/// section "A folder being read for the first time":
/// the first rows of an imitated distant share appeared after 2.7,
/// 2.8 and 6.5 seconds.
pub const PICTURE_AHEAD_SECONDS: f64 = 6.5;

/// Bytes a picture-bearing file of `file_bytes` over `duration_secs` may keep ahead,
/// never more than `room_bytes`.
///
/// The answer uses the file's average bytes per second,
/// since the container does not say how its bytes fall over time.
/// A duration that is missing or not positive leaves the whole room.
#[must_use]
pub fn picture_room(
    file_bytes: u64,
    duration_secs: f64,
    room_bytes: usize,
) -> usize {
    if !duration_secs.is_finite() || duration_secs <= 0.0 {
        return room_bytes;
    }
    let bytes_per_second = file_bytes as f64 / duration_secs;
    let wanted = bytes_per_second * PICTURE_AHEAD_SECONDS;
    if !wanted.is_finite() || wanted <= 0.0 {
        return room_bytes;
    }
    // A value at or above the room keeps the room, also when the conversion would saturate.
    if wanted >= room_bytes as f64 {
        return room_bytes;
    }
    return wanted.ceil() as usize;
}
