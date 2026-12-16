//! What:
//!  The entry kinds of a leftover folder walk and the comparison of one entry with main.
//! Why:
//!  A symlink is compared by its target and never followed,
//!  and a regular file's bytes are read through its parent descriptor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kind = entryKind(fileType); const why = differsFromMain(target, reader, entry, expected);
//! ```

/// Import the descriptor-relative link reader.
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::read_link_at;
/// Import the plain-file reader that refuses links and pipes.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file_at;
/// Import the long-lived object reader that compares main's blob bytes.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_long_lived_cat_file_process::ObjectReader;
/// Import the candidate modes named by the comparison.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
/// Import the tree record type of main's listing.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_tree_listings::TreeRecord;
/// Import owned OS names and raw OS bytes.
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::OsStrExt;
/// Import File for held directory descriptors.
use std::fs::File;
/// Import borrowed and owned paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The kind of one non-directory entry the comparison met.
/// Why:
///  A regular file and a symlink must match main as the same kind,
///  and any other kind is never equal to main's file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EntryKind = 'file' | 'symlink' | 'other';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum EntryKind {
    /// A regular file.
    File,
    /// A symbolic link,
    /// compared by its target and never followed.
    Symlink,
    /// A socket,
    /// FIFO,
    /// device or other entry a regular file cannot equal.
    Other,
}

/// What:
///  One entry waiting in a chunk for the ignore query.
/// Why:
///  The entry's held parent directory and plain name let the comparison read it without resolving a path again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingEntry = { relative: Buffer; parent: File; name: OsString; kind: EntryKind };
/// ```
pub(crate) struct PendingEntry {
    /// Repository-relative path bytes.
    pub(crate) relative: Vec<u8>,
    /// Held descriptor of the directory holding the entry.
    pub(crate) parent: File,
    /// The entry's plain name.
    pub(crate) name: OsString,
    /// The entry's kind.
    pub(crate) kind: EntryKind,
}

/// What:
///  Whether one unignored entry differs from main's record at the same path,
///  or nothing when kind and bytes agree.
/// Why:
///  A symlink is compared by its target and never followed,
///  and a regular file's bytes are read through its parent descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function differsFromMain(...): string | undefined
/// ```
pub(crate) fn differs_from_main(
    target: &Path,
    reader: &mut ObjectReader,
    entry: &PendingEntry,
    expected: &TreeRecord,
) -> Option<String> {
    // What: the candidate path as a person reads it.
    // Why: every refusal names the file that did not match.
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = shownRelative(target, entry.relative);
    // ```
    let shown: String = shown_relative(target, entry.relative.as_slice());
    match expected.mode {
        CandidateMode::Gitlink => {
            return Some(format!(
                "{shown} is a submodule in main, and a leftover folder holds no matching submodule"
            ));
        }
        CandidateMode::Regular | CandidateMode::Executable => {
            if entry.kind != EntryKind::File {
                return Some(format!(
                    "the entry {shown} is not a regular file as main holds it"
                ));
            }
        }
        CandidateMode::Symlink => {
            if entry.kind != EntryKind::Symlink {
                return Some(format!(
                    "the entry {shown} is not a symbolic link as main holds it"
                ));
            }
        }
    }
    // What: main's exact blob bytes for this path.
    // Why: both a regular file and a symlink target are compared with these bytes.
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedBytes = reader.blob(expected.object);
    // ```
    let expected_bytes = match reader.blob(&expected.object) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Some(format!(
                "the bytes main holds at {shown} cannot be read, so nothing is removed: {}",
                error.message
            ));
        }
    };
    match expected.mode {
        CandidateMode::Symlink => {
            // What: the link's own target bytes, never resolved.
            // Why: a symlink whose target text equals main's blob is the same link.
            // In TS you'd write (pseudocode):
            // ```ts
            // const actual = readLinkAt(entry.parent, entry.name);
            // ```
            let actual: PathBuf = match read_link_at(&entry.parent, entry.name.as_os_str()) {
                Ok(found) => found,
                Err(error) => {
                    return Some(format!("the link {shown} cannot be read ({error})"));
                }
            };
            if actual.as_os_str().as_bytes() != expected_bytes.as_ref() {
                return Some(format!(
                    "{shown} is a symbolic link whose target differs from main's"
                ));
            }
        }
        CandidateMode::Regular | CandidateMode::Executable => {
            // What: the candidate file's bytes, bounded to the size main's blob has.
            // Why: a larger file cannot equal this blob and is refused before reading past its size.
            // In TS you'd write (pseudocode):
            // ```ts
            // const actual = readPlainFileAt(entry.parent, entry.name, expectedBytes.length);
            // ```
            let limit: u64 = u64::try_from(expected_bytes.len()).unwrap_or(u64::MAX);
            let actual: Vec<u8> = match read_plain_file_at(
                &entry.parent,
                Path::new(entry.name.as_os_str()),
                limit,
            ) {
                Ok(found) => found,
                Err(error) => {
                    return Some(format!(
                        "the bytes at {shown} cannot be read to compare them with main ({error})"
                    ));
                }
            };
            if actual.as_slice() != expected_bytes.as_ref() {
                return Some(format!(
                    "{shown} holds bytes that differ from main's at the same path"
                ));
            }
        }
        CandidateMode::Gitlink => {
            return Some(format!("{shown} cannot equal a submodule of main"));
        }
    }
    return None;
}

/// What:
///  The path a message names for one repository-relative entry.
/// Why:
///  Messages name the folder as the person typed it and the entry below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shownRelative(target: string, relative: Buffer): string
/// ```
pub(crate) fn shown_relative(
    target: &Path,
    relative: &[u8],
) -> String {
    // What: the folder joined with the relative bytes.
    // Why: the result is a path a person reads in the report.
    // In TS you'd write (pseudocode):
    // ```ts
    // return relative.length ? `${target}/${relative}` : target;
    // ```
    if relative.is_empty() {
        return target.display().to_string();
    }
    let mut shown: PathBuf = target.to_path_buf();
    shown.push(OsStr::from_bytes(relative));
    return shown.display().to_string();
}
