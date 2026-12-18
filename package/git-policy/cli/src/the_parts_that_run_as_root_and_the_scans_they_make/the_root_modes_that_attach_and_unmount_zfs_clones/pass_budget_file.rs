//! What:
//!  Read and replace the elapsed pass time in the sweep folder.
//! Why:
//!  The run claim has a single writer.
//!  A reader must see either a whole old account or a whole new one,
//!  never a partial line that could hold the next request.
//!  The folder has already been proved by the taker.
//!  The file belongs to the same owner and is readable by the account running doctor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const window = readWindow(folder, bootTime);
//! saveWindow(folder, charge(window, ended, elapsed, period));
//! ```

use super::pass_budget_record::{Window,maximum_line_bytes};
use super::sweeps_folder::SweepsFolder;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::publishing_entries_in_one_open_folder::{
    create_new_entry, fill_entry_and_sync, remove_entry, rename_entry_replacing,
};
use std::ffi::OsStr;
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::os::unix::fs::MetadataExt;
use std::time::Duration;

/// The name and permissions specified by the lost event design's cost records.
pub(crate) const NAME: &str = "pass-budget";

/// The charge is public to local readers and writable only by the service.
const MODE: u32 = 0o644;

/// A run claim has one writer.
/// Reusing the same private name also bounds the space left by a killed writer.
const STAGING: &str = ".pass-budget-writing";

/// What:
///  Read an entire account under the folder owner's identity.
/// Why:
///  Absence is ordinary on a new boot.
///  All other read failures need a diagnostic before admission proceeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const current = readWindow(folder, now) ?? empty;
/// ```
pub(crate) fn read_window(
    folder: &SweepsFolder,
    now: Duration,
) -> Result<Option<Window>, String> {
    let path = folder.directory().join(NAME);
    let file: File = match open_plain_file(&path) {
        Ok(opened) => opened,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{} could not be opened ({error})", path.display())),
    };
    let metadata = match file.metadata() {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(format!(
                "{} could not be inspected ({error})",
                path.display()
            ));
        }
    };
    if metadata.uid() != folder.owner || metadata.mode() & 0o7777 != MODE {
        return Err(format!(
            "{} needs owner {} and mode {MODE:04o}, found owner {} and mode {:04o}",
            path.display(),
            folder.owner,
            metadata.uid(),
            metadata.mode() & 0o7777
        ));
    }
    let limit: u64 = maximum_line_bytes();
    let mut text: String = String::new();
    if let Err(error) = file.take(limit + 1).read_to_string(&mut text) {
        return Err(format!("{} could not be read ({error})", path.display()));
    }
    if text.len() as u64 > limit {
        return Err(format!(
            "{} exceeds the {limit} bytes of a complete account",
            path.display()
        ));
    }
    return match Window::read(&text, now) {
        Some(window) => Ok(Some(window)),
        None => Err(format!(
            "{} needs one v1 line with boot seconds no later than now, milliseconds spent and the opening timestamp with its offset",
            path.display()
        )),
    };
}

/// What:
///  Publish the whole charge before releasing the run claim.
/// Why:
///  Writing through an open folder keeps creation and replacement in one directory.
///  Only the temporary entry may be removed after an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// renameIn(folder, writeNew(window.line()), 'pass-budget');
/// ```
pub(super) fn save_window(
    folder: &SweepsFolder,
    window: &Window,
) -> std::io::Result<()> {
    let directory: File = File::open(folder.directory())?;
    let staging: &OsStr = OsStr::new(STAGING);
    let mut entry: File = match create_new_entry(&directory, staging, MODE) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            remove_entry(&directory, staging)?;
            create_new_entry(&directory, staging, MODE)?
        }
        Err(error) => return Err(error),
    };
    let saved = match fill_entry_and_sync(&mut entry, window.line().as_bytes(), MODE) {
        Ok(()) => rename_entry_replacing(&directory, staging, OsStr::new(NAME)),
        Err(error) => Err(error),
    };
    if saved.is_err() {
        remove_entry(&directory, staging)?;
    }
    return saved;
}

#[cfg(test)]
#[path = "pass_budget_file_tests.rs"]
mod tests;
