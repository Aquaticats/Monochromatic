//! What:
//!  The repositories the notes of one claim watch name,
//!  each once,
//! read without keeping anything.
//! Why:
//!  A journal outlives the worktrees its notes were written for,
//! so the sweep of a removed worktree's units asks these notes once the worktree is gone,
//! to map the instance it must forget.
//! A note whose repository,
//! or whose work directory,
//! is gone names nothing.
//! What the notes say about the work a look would find is read where the cleanup of a stopped
//! instance's journal needs it (`service_files_of_a_stopped_instance_journal_entries.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! namedRepositories(directory) // the decoded paths of the notes, each once
//! ```

use super::service_claim_watch_note_format::{
    WATCH_EXTENSION,
    decode,
    read_file,
};
use crate::service::service_files_of_a_stopped_instance_journal_entries::notes_of;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The notes of `directory`,
///  sorted by name,
///  and nothing when the folder is not there.
/// Why:
///   The answer about a claim watch is read in one listing of its notes,
/// and the folder sorts so that two readings of it name the same note.
/// The reader that answers what the notes say about the repositories they name reads the same listing,
/// which stays here beside the reader that names them.
pub(crate) fn notes_of(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let listing = match std::fs::read_dir(directory) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("it could not be listed ({error})")),
    };
    let mut notes: Vec<PathBuf> = Vec::new();
    for listed in listing {
        let entry = match listed {
            Ok(entry) => entry,
            Err(error) => return Err(format!("an entry of it could not be listed ({error})")),
        };
        notes.push(entry.path());
    }
    notes.sort();
    return Ok(notes);
}

/// What:
///  The Git directories the notes of `directory` name,
///  each once,
///  in the order of the notes' names.
/// Why:
///   A note names the Git directory of the repository whose work a look would drain,
/// and this instance's journal holds notes only for its own repository
/// (`of_another_instance` refuses every other),
/// so a note is one more record of whose units these are once the worktree is gone:
/// the sweep reads it when neither the note beside the socket nor a record of the journal names one.
/// A note that holds no whole path names nothing and is left out,
/// because the store removes such a note itself (`scan`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namedRepositories(directory) // the decoded paths of the notes, each once
/// ```
pub fn named_repositories(directory: &Path) -> Vec<PathBuf> {
    let notes: Vec<PathBuf> = match notes_of(directory) {
        Ok(notes) => notes,
        Err(_unreadable) => return Vec::new(),
    };
    let mut named: Vec<PathBuf> = Vec::new();
    for note in notes {
        if note.extension().and_then(std::ffi::OsStr::to_str) != Some(WATCH_EXTENSION) {
            continue;
        }
        let Ok(bytes) = read_file(note.as_path()) else {
            continue;
        };
        let Ok(git_dir) = decode(bytes.as_slice()) else {
            continue;
        };
        if !named.contains(&git_dir) {
            named.push(git_dir);
        }
    }
    return named;
}
