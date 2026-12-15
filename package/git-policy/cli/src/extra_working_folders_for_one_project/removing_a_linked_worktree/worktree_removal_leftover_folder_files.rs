//! What:
//!  The depth-first walk over a leftover folder
//!  and the comparison of its unignored entries with main.
//! Why:
//!  The look keeps the whole folder for a nested repository or a file that differs from main,
//!  and this module holds the per-directory and per-entry steps that the comparison calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! visitDirectory(target, current, pending, stack);
//! compareChunk(look, target, rules, temp, reader, chunk);
//! ```

/// Import the Git setup and the rule types the steps read.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_main_rules::{
    MainRules,
    TempIgnoreRules,
    ignored_paths,
};
/// Import the descriptor-root helpers for listing and reading entries.
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::read_link_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::handle_path;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_at;
/// Import the plain-file reader that refuses links and pipes.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file_at;
/// Import the long-lived object reader that compares main's blob bytes.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_long_lived_cat_file_process::ObjectReader;
/// Import the candidate modes named by the comparison.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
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
    relative: Vec<u8>,
    /// Held descriptor of the directory holding the entry.
    parent: File,
    /// The entry's plain name.
    name: OsString,
    /// The entry's kind.
    kind: EntryKind,
}

/// What:
///  One directory waiting to be visited by the depth-first walk.
/// Why:
///  A work stack keeps depth bounded by memory on the heap rather than the call stack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Directory = { directory: File; relative: Buffer };
/// ```
pub(crate) struct Directory {
    /// Held descriptor of the directory.
    pub(crate) directory: File,
    /// Repository-relative path bytes of the directory,
    /// empty at the top.
    pub(crate) relative: Vec<u8>,
}

/// What:
///  List one directory,
///  refuse a nested repository there,
///  and record its subdirectories and files for the walk.
///  `Option<String>` is a reason to keep the folder or nothing.
/// Why:
///  Every nested repository keeps the whole folder,
///  and every directory is entered through a fresh descriptor that follows no link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visitDirectory(...args): string | undefined
/// ```
pub(crate) fn visit_directory(
    target: &Path,
    current: &Directory,
    pending: &mut Vec<PendingEntry>,
    stack: &mut Vec<Directory>,
) -> Option<String> {
    // What: the directory's listing.
    // Why: a directory this process cannot list keeps the folder.
    // In TS you'd write (pseudocode):
    // ```ts
    // let listing; try { listing = readdirSync(handlePath(current.directory)); } catch (e) { return reason(e); }
    // ```
    let listing = match std::fs::read_dir(handle_path(&current.directory)) {
        Ok(found) => found,
        Err(error) => {
            return Some(format!(
                "{} cannot be listed ({error})",
                shown_relative(target, current.relative.as_slice())
            ));
        }
    };
    // What: whether this directory holds the three names of a bare repository.
    // Why: a nested repository may be bare and have no `.git` entry.
    // In TS you'd write (pseudocode):
    // ```ts
    // let hasHead = false, hasObjects = false, hasRefs = false;
    // ```
    let mut has_head: bool = false;
    let mut has_objects: bool = false;
    let mut has_refs: bool = false;
    for found in listing {
        let entry: std::fs::DirEntry = match found {
            Ok(entry) => entry,
            Err(error) => {
                return Some(format!(
                    "{} cannot be listed ({error})",
                    shown_relative(target, current.relative.as_slice())
                ));
            }
        };
        let name: OsString = entry.file_name();
        let file_type: std::fs::FileType = match entry.file_type() {
            Ok(kind) => kind,
            Err(error) => {
                return Some(format!(
                    "{} cannot be examined ({error})",
                    shown_relative(target, current.relative.as_slice())
                ));
            }
        };
        // What: this entry's repository-relative path bytes.
        // Why: the same relative path names the file in main and in the ignore query.
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = current.relative.length ? Buffer.concat([current.relative, Buffer.from('/'), nameBytes]) : nameBytes;
        // ```
        let mut relative: Vec<u8> = current.relative.clone();
        if !relative.is_empty() {
            relative.push(b'/');
        }
        relative.extend_from_slice(name.as_bytes());
        // What: whether the entry is a nested repository's `.git` pointer.
        // Why: a repository inside the folder keeps the whole folder.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (name === '.git') return `a nested repository stands at ${relative}`;
        // ```
        if name.as_bytes() == b".git" {
            return Some(format!(
                "a nested repository stands at {}",
                shown_relative(target, relative.as_slice())
            ));
        }
        if file_type.is_dir() {
            if name.as_bytes() == b"objects" {
                has_objects = true;
            }
            if name.as_bytes() == b"refs" {
                has_refs = true;
            }
            // What: the subdirectory opened without following a link.
            // Why: a link or mount at this name is refused here and keeps the folder.
            // In TS you'd write (pseudocode):
            // ```ts
            // const inner = openDirectoryAt(current.directory, name);
            // ```
            let inner: File = match open_directory_at(&current.directory, name.as_os_str()) {
                Ok(opened) => opened,
                Err(error) => {
                    return Some(format!(
                        "{} cannot be entered without following a link ({error})",
                        shown_relative(target, relative.as_slice())
                    ));
                }
            };
            stack.push(Directory {
                directory: inner,
                relative,
            });
            continue;
        }
        if name.as_bytes() == b"HEAD" && file_type.is_file() {
            has_head = true;
        }
        // What: the entry's kind for the comparison.
        // Why: only a regular file and a symlink can equal a main file, and the two differ.
        // In TS you'd write (pseudocode):
        // ```ts
        // const kind = fileType.isSymlink() ? 'symlink' : fileType.isFile() ? 'file' : 'other';
        // ```
        let kind: EntryKind = if file_type.is_symlink() {
            EntryKind::Symlink
        } else if file_type.is_file() {
            EntryKind::File
        } else {
            EntryKind::Other
        };
        // What: the held descriptor of this entry's parent duplicated for the later read.
        // Why: the comparison must read the entry through the same directory it was listed in.
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = current.directory.tryClone();
        // ```
        let parent: File = match current.directory.try_clone() {
            Ok(cloned) => cloned,
            Err(error) => {
                return Some(format!(
                    "the directory {} cannot be held ({error})",
                    shown_relative(target, current.relative.as_slice())
                ));
            }
        };
        pending.push(PendingEntry {
            relative,
            parent,
            name,
            kind,
        });
    }
    // What: whether the directory's names make it a bare repository.
    // Why: a bare repository inside the folder is a nested repository too.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hasHead && hasObjects && hasRefs) return `a nested repository stands at ${shown}`;
    // ```
    if has_head && has_objects && has_refs {
        return Some(format!(
            "a nested repository stands at {}",
            shown_relative(target, current.relative.as_slice())
        ));
    }
    return None;
}

/// What:
///  Judge one chunk of entries:
///  ask main's rules which are ignored,
///  and compare every other entry with main at the same path.
///  `Option<String>` is a reason to keep the folder or nothing.
/// Why:
///  Ignored entries are never compared,
///  and one unignored entry that main lacks or holds differently keeps the whole folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareChunk(look, target, rules, temp, reader, chunk): string | undefined
/// ```
pub(crate) fn compare_chunk(
    context: &GitContext,
    common_dir: &Path,
    target: &Path,
    rules: &MainRules,
    temp: &TempIgnoreRules,
    reader: &mut ObjectReader,
    chunk: Vec<PendingEntry>,
) -> Option<String> {
    // What: the relative path bytes of the chunk.
    // Why: the ignore query receives one list and answers the ignored subset.
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = chunk.map((one) => one.relative);
    // ```
    let paths: Vec<Vec<u8>> = chunk
        .iter()
        .map(|one| return one.relative.clone())
        .collect();
    // What: the ignored subset of this chunk.
    // Why: an ignored entry may be any kind and needs no comparison with main.
    // In TS you'd write (pseudocode):
    // ```ts
    // const ignored = ignoredPaths(context, commonDir, temp, paths);
    // ```
    let ignored: std::collections::HashSet<Vec<u8>> =
        match ignored_paths(context, common_dir, temp, paths.as_slice()) {
            Ok(found) => found,
            Err(reason) => {
                return Some(format!(
                    "Git cannot judge the files of main's rules, so nothing is removed: {reason}"
                ));
            }
        };
    for entry in chunk {
        if ignored.contains(&entry.relative) {
            continue;
        }
        // What: main's record at this same path.
        // Why: an unignored file main does not hold is not equal to main.
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = rules.files.get(entry.relative);
        // ```
        let expected = match rules.files.get(&entry.relative) {
            Some(found) => found,
            None => {
                return Some(format!(
                    "{} is neither ignored by main's rules nor held by main at that path",
                    shown_relative(target, entry.relative.as_slice())
                ));
            }
        };
        // What: the reason this entry differs from main, or nothing when it equals main.
        // Why: one different file keeps the whole folder.
        // In TS you'd write (pseudocode):
        // ```ts
        // const why = differsFromMain(look, target, rules, reader, &entry, expected);
        // ```
        if let Some(why) = differs_from_main(target, reader, &entry, expected) {
            return Some(why);
        }
    }
    return None;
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
fn differs_from_main(
    target: &Path,
    reader: &mut ObjectReader,
    entry: &PendingEntry,
    expected: &crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_tree_listings::TreeRecord,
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
fn shown_relative(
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
