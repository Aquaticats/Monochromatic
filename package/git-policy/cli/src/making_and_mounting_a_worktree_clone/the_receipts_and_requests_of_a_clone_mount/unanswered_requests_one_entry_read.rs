//! What:
//!  The read of one attempt's entry:
//!  the file opened as a plain file with no link followed,
//!  proved regular,
//!  the account's own and private,
//!  bounded to one page,
//!  and parsed by the entry's own grammar.
//! Why:
//!  A command reads this folder before it runs,
//!  so a link,
//!  a pipe or a device at an entry's name could lead it elsewhere or stop it
//!  (`doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`,
//!  "The record:
//! one file per clone").
//!  The bound is the start-time gate's per-file bound,
//!  which is one page,
//!  and every field of an entry is bounded,
//!  so a longer file is corrupt rather than a long request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const entry = readOne(folder, name); // no link, one page, the account's own
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_entry::{
    MAXIMUM_ENTRY_BYTES,
    RequestEntry,
    parse_entry,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_names::EntryName;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_refusals::RequestsRefusal;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    open_entry_for_reading,
    open_folder,
};
use std::ffi::OsStr;
use std::fs::{
    File,
    Metadata,
};
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// The bits a file of the account's own may not carry.
const OTHER_WRITERS: u32 = 0o077;

/// A folder refusal naming its path and reason.
fn folder_refusal(
    directory: &Path,
    reason: String,
) -> RequestsRefusal {
    return RequestsRefusal::Folder {
        path: directory.to_path_buf(),
        reason,
    };
}

/// An entry file refusal naming its path and reason.
fn file_refusal(
    path: &Path,
    reason: String,
) -> RequestsRefusal {
    return RequestsRefusal::File {
        path: path.to_path_buf(),
        reason,
    };
}

/// Open only the account's private request folder.
/// Keep this handle through listing and publication so a replacement cannot redirect the operation.
pub(super) fn open_requests(
    directory: &Path,
    account: u32,
) -> Result<File, RequestsRefusal> {
    let folder = match open_folder(directory) {
        Ok(folder) => folder,
        Err(error) => return Err(folder_refusal(directory, error.to_string())),
    };
    let facts = match folder.metadata() {
        Ok(facts) => facts,
        Err(error) => return Err(folder_refusal(directory, error.to_string())),
    };
    if facts.uid() != account || facts.mode() & OTHER_WRITERS != 0 {
        return Err(folder_refusal(
            directory,
            format!(
                "the folder belongs to account {} with mode {:o}. Only account {account} may access its requests",
                facts.uid(),
                facts.mode() & 0o777,
            ),
        ));
    }
    return Ok(folder);
}

/// Read one attempt's entry of one folder.
///
/// # Errors
/// The file is not a regular file of the account's own,
/// it is larger than one page,
/// or its text is not one entry.
#[cfg(test)]
pub(crate) fn read_one(
    directory: &Path,
    account: u32,
    name: EntryName,
) -> Result<RequestEntry, RequestsRefusal> {
    let folder = open_requests(directory, account)?;
    return read_at(&folder, directory, account, name);
}

/// Read one name relative to the folder that was listed.
/// The name and the private line must identify the same clone.
pub(super) fn read_at(
    folder: &File,
    directory: &Path,
    account: u32,
    name: EntryName,
) -> Result<RequestEntry, RequestsRefusal> {
    return match read_or_empty(folder, directory, account, name)? {
        Some((entry, _facts)) => Ok(entry),
        None => Err(RequestsRefusal::File {
            path: directory.join(name.file_name()),
            reason: String::from("the attempt is empty"),
        }),
    };
}

/// Only a verified empty claim may be skipped before a destructive operation.
/// The modification time and the entry come from the same open file.
pub(super) fn read_or_empty(
    folder: &File,
    directory: &Path,
    account: u32,
    name: EntryName,
) -> Result<Option<(RequestEntry, Metadata)>, RequestsRefusal> {
    let leaf = name.file_name();
    let path: PathBuf = directory.join(&leaf);
    let file = match open_entry_for_reading(folder, OsStr::new(&leaf)) {
        Ok(file) => file,
        Err(error) => {
            let reason: String = match error {
                ReadRefusal::Missing => String::from("the attempt disappeared"),
                ReadRefusal::NotRegular => String::from("the attempt is not a regular file"),
                ReadRefusal::TooLarge => String::from("the attempt exceeds one page"),
                ReadRefusal::Io(reason) => reason.to_string(),
            };
            return Err(file_refusal(path.as_path(), reason));
        }
    };
    let facts: Metadata = match file.metadata() {
        Ok(facts) => facts,
        Err(error) => return Err(file_refusal(path.as_path(), error.to_string())),
    };
    if facts.uid() != account {
        return Err(file_refusal(
            path.as_path(),
            format!(
                "it belongs to account {}, and this account is {account}",
                facts.uid()
            ),
        ));
    }
    if facts.mode() & OTHER_WRITERS != 0 {
        return Err(file_refusal(
            path.as_path(),
            format!(
                "its mode is {:o}, and only the account may read or write it",
                facts.mode() & 0o777
            ),
        ));
    }
    if facts.len() == 0 {
        return Ok(None);
    }
    if facts.len() > MAXIMUM_ENTRY_BYTES as u64 {
        return Err(file_refusal(
            path.as_path(),
            format!(
                "it holds {} bytes, and one entry may take at most {MAXIMUM_ENTRY_BYTES}",
                facts.len()
            ),
        ));
    }
    let mut bytes: Vec<u8> = Vec::<u8>::with_capacity(MAXIMUM_ENTRY_BYTES);
    if let Err(error) = file
        .take(MAXIMUM_ENTRY_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
    {
        return Err(file_refusal(path.as_path(), error.to_string()));
    }
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(error) => return Err(file_refusal(path.as_path(), error.to_string())),
    };
    let entry = match parse_entry(text) {
        Ok(entry) => entry,
        Err(entry_refusal) => {
            return Err(RequestsRefusal::Text {
                path: path.clone(),
                refusal: entry_refusal,
            });
        }
    };
    if entry.guid != name.guid {
        return Err(file_refusal(
            path.as_path(),
            format!(
                "the filename names dataset {} while the request names dataset {}",
                name.guid.value(),
                entry.guid.value(),
            ),
        ));
    }
    return Ok(Some((entry, facts)));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "unanswered_requests_one_entry_read_tests.rs"]
mod tests;
