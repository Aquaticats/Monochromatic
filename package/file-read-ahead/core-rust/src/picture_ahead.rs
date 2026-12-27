//! How much room a file with a moving picture gets ahead of its place.
//!
//! A song is kept whole when memory allows,
//! because the whole of it is short.
//! A film is much longer than is heard at once,
//! and keeping it whole makes it read far more from a slow drive than is played.
//! The room of such a file holds only a stretch ahead of the place that is heard.

/// Seconds of a picture-bearing file kept ahead of the playing place.
///
/// 6.5 seconds is the stretch that let 10 s of a 15 s film play without a gap
/// on an imitated drive of 2 MB/s with 20 ms per read
/// (`picture_room_tests::a_film_on_a_slow_drive_plays_without_a_gap`).
/// It matches the longest wait of that drive family measured in
/// `package/music-player/desktop-app/README.md`,
/// section "A folder being read for the first time":
/// the first rows of an imitated distant share appeared after 2.7,
/// 2.8 and 6.5 seconds.
///
/// Measured on a rented 8 vCPU,
/// 32 GiB machine,
/// counting `/proc/self/io` `rchar` and held bytes,
/// with the full room at 5,458,068,480 bytes:
/// - 97,753,049-byte 16 s WebM (VP9 50 Mbit/s with Opus):
///   listing and header 2,390 bytes;
///   10 s played from the file 60,357,925 bytes;
///   held play read 97,863,980 bytes and held 39,557,081 bytes of its 39,692,330-byte room;
///   a seek to 8.004 s read 64,598,355 bytes and held 39,583,744 bytes;
///   10 s of it played without a gap on a 2 MB/s drive with 20 ms per read.
/// - 9,993,238,158-byte 6,684 s Matroska (H.264 11.4 Mbit/s with AAC):
///   listing and header 17,381 bytes;
///   10 s played from the file 14,991,334 bytes;
///   held play read 24,563,721 bytes and held 9,699,328 bytes of its 9,718,069-byte room;
///   a seek to 3,342 s read 31,379,465 bytes and held 9,699,328 bytes.
/// - The next film fetched after a whole song,
///   a 122,827,959-byte WebM:
///   read 39,570,034 bytes and held 39,557,081 bytes instead of the whole file.
/// - Control,
///   a 40,358,435-byte 280 s FLAC with a PNG cover:
///   held whole,
///   read 40,368,033 bytes,
///   room the full 5,489,196,032 bytes,
///   as before the stretch.
/// - Background full measuring reads films whole (D165):
///   the 97 MB WebM read 97,753,753 bytes to the end.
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
