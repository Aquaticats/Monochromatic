//! What the in-memory folder notes of each write,
//! force and name change,
//! for replaying a power loss.

/// Import the owned file-name type.
use std::ffi::OsString;
/// Import the shared,
/// locked list the folder and its file handles write to.
use std::sync::{
    Arc,
    Mutex,
};

/// What one write,
/// force or name change did.
#[derive(Clone)]
pub(crate) enum Step {
    /// A file appeared under a name.
    Created {
        /// The name.
        name: OsString,
        /// Number of the file.
        file: u64,
    },
    /// A file got another name.
    Renamed {
        /// The name it had.
        from: OsString,
        /// The name it has.
        to: OsString,
    },
    /// A name was removed.
    Deleted {
        /// The name.
        name: OsString,
    },
    /// The folder was forced to the disk:
    /// every name change so far stays.
    FolderForced,
    /// A file's content changed and is not yet forced to the disk.
    Wrote {
        /// Number of the file.
        file: u64,
        /// Its whole content after the change.
        bytes: Vec<u8>,
    },
    /// A file's content was forced to the disk.
    Forced {
        /// Number of the file.
        file: u64,
    },
}

/// The steps since the folder was made,
/// shared with its file handles.
pub(crate) type Journal = Arc<Mutex<Vec<Step>>>;
