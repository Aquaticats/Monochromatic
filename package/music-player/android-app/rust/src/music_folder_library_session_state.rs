//! The request shapes and the session state of one open music-folder library.
//!
//! What:
//! one measured level,
//! one listening place,
//! the requests the owner's thread serves,
//! the open library and what the thread keeps beside it,
//! and the nanosecond scale the time comparison uses.
//! Why:
//! the serving methods stay in their own file while these shapes stay within the code-line budget.

/// Levels that wait for the first look at their file;
/// TS would use a `Map`.
use std::collections::HashMap;

/// A set that keeps its members sorted
/// (its sibling `HashSet` has no order),
/// for the tracks touched since the last answer:
/// each is named once,
/// in one order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Set.
/// ```
use std::collections::BTreeSet;

/// A measured gain with its peak and length.
use truepeak_core::Decision;

/// The saved place shape.
use truepeak_core::appended_records::ListeningState;

/// The walk shape.
use truepeak_core::facts_of_a_library::FolderLook;

/// The library.
use truepeak_core::music_folder_library::MusicFolderLibrary;

/// Nanoseconds in one second.
pub(super) const NANOS_PER_SECOND: i128 = 1_000_000_000;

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

/// The open library and what the thread keeps beside it.
pub(crate) struct Session {
    /// The shared library.
    pub(super) library: MusicFolderLibrary,
    /// The opened folder's path below the folder holding the cache.
    pub(super) prefix: Vec<u8>,
    /// Gives a track address's path below the opened folder.
    pub(super) opened_path_of: Box<dyn Fn(&str) -> Option<Vec<u8>> + Send>,
    /// Levels of files no look or record has shown yet,
    /// by path below the folder holding the cache.
    pub(super) unseen: HashMap<Vec<u8>, Measured>,
    /// A listening place whose write failed.
    pub(super) kept_place: Option<ListeningState>,
    /// Whether the last facts write failed,
    /// so records wait for the folder to take writing again.
    pub(super) facts_refused: bool,
    /// Paths below the folder holding the cache of the tracks whose facts were touched since the last answer
    /// to a look or a flush.
    /// The next such answer carries these rows and no others,
    /// so it costs what changed and not what the library holds.
    pub(super) touched: BTreeSet<Vec<u8>>,
}
