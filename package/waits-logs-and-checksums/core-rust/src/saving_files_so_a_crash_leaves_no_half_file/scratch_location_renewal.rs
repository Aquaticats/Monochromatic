//! What:
//!  Renewing a scratch directory's modification time while the command that keeps it is alive,
//!  so a sweep that removes entries by age never takes a directory someone is still using.
//! Why:
//!  The sweep of `scratch_location.rs` removes entries by modification time,
//!  which says nothing about whether the command that made the entry still runs;
//!  the renewal ties the entry's age to the command's liveness,
//!  with no lock and no record of the process.
//!  It lives in a file of its own because the places and the renewal are two jobs:
//!  one says where scratch lives and what its names are,
//!  the other keeps a live command's folder young,
//!  and `scratch_location.rs` reaches the 300-code-line budget a file of this crate keeps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await utimes(path, new Date(), new Date())
//! ```

/// The age a sweep removes a scratch entry at,
/// which sets the refresh interval.
use crate::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::SCRATCH_STALE_AFTER;
/// The module tag the renewal's debug lines are written under.
use crate::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::TAG;
/// Writes a debug line when a scratch directory cannot be renewed.
use crate::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// A borrowed filesystem path:
/// the scratch directory to renew.
use std::path::Path;
/// `Duration` is the length of the refresh interval;
/// `SystemTime` is the wall-clock time written to the directory.
use std::time::{
    Duration,
    SystemTime,
};

/// How many times in the stale age a command that waits renews the modification time of its scratch directory.
const REFRESHES_PER_STALE_AGE: u64 = 24;

/// How often a command that waits renews its scratch directory:
/// a twenty-fourth of `SCRATCH_STALE_AFTER`,
/// so a sweep that runs at any moment finds a waiter's directory at most an hour old,
/// and a directory whose waiter died stops being renewed
///  and ages out as before.
/// The renewal is one `utimensat` call an hour.
pub const SCRATCH_REFRESH_EVERY: Duration =
    Duration::from_secs(SCRATCH_STALE_AFTER.as_secs() / REFRESHES_PER_STALE_AGE);

/// What:
///  Sets the modification time of `path` to now.
/// Why:
///   The sweep removes entries by modification time,
/// which says nothing about whether the command that made the entry still runs;
/// renewing the time while the command lives ties the entry's age to the command's liveness,
/// with no lock and no record of the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await utimes(path, new Date(), new Date())
/// ```
pub fn renew(path: &Path) {
    // The modification time is set only when the file opened; an open failure is the result as it was.
    // The open is the non-blocking one (`crate::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_without_blocking`): a scratch entry may be a directory, and a
    //  name that holds a named pipe answers at once instead of waiting for a writer that may never come.
    let renewed: std::io::Result<()> =
        match crate::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_without_blocking(path) {
            Ok(opened) => opened.set_modified(SystemTime::now()),
            Err(error) => Err(error),
        };
    if let Err(error) = renewed {
        debug(
            TAG,
            format!("could not renew {}: {error}", path.display()).as_str(),
        );
    }
}
