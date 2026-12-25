//! The values the music-folder worker sends its owner thread.

/// Import the walk shape a look request carries.
/// What:
///     `FolderLook` is the files a walk found,
/// their names,
/// sizes and times.
/// Why:
///     A look request carries one walk to the owner's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderLook } from "truepeak-core/factsOfALibrary";
/// ```
use truepeak_core::facts_of_a_library::FolderLook;
/// Import the measured gain shape.
/// What:
///     `Decision` is the gain,
/// peak,
/// kind and length one measurement found.
/// Why:
///     A measured level carries it to the owner's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Decision } from "truepeak-core";
/// ```
use truepeak_core::Decision;

/// One level the app measured,
/// with what the measurer knows about the file.
pub(crate) struct Measured {
    /// The track's address,
    /// as the walk or the media index gave it.
    pub(crate) track_uri: String,
    /// File length in bytes.
    pub(crate) size: u64,
    /// Modification time in nanoseconds;
    /// it may be known only to the second.
    pub(crate) time_nanos: i128,
    /// The gain,
    /// peak,
    /// kind and length measured.
    pub(crate) decision: Decision,
    /// The file's content ID when reading it revealed one.
    pub(crate) content_id: Option<u128>,
}

/// The last track and position,
/// with the caller's time of writing.
pub(crate) struct Place {
    /// The track's address.
    pub(crate) track_uri: String,
    /// Playback position in seconds.
    pub(crate) position_secs: f64,
    /// Nanoseconds since 1970.
    pub(crate) written_at_nanos: i128,
}

/// One request to the owner's thread.
pub(crate) enum Request {
    /// Apply one walk.
    Look {
        /// Names,
        /// sizes and times below the opened folder.
        look: FolderLook,
        /// Day number for the gone rule.
        day: u32,
    },
    /// Hold one measured level.
    Record(
        /// The level.
        Measured,
    ),
    /// Write the listening place.
    Listen(
        /// The place.
        Place,
    ),
    /// Write whatever waits.
    Flush,
    /// Write whatever waits and end.
    Close,
}
