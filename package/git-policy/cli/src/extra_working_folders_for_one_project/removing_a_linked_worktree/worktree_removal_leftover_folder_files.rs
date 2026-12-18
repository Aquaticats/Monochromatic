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
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::handle_path;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_at;
/// Import owned OS names and raw OS bytes.
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;
/// Import File for held directory descriptors.
use std::fs::File;
/// Import the entry types and helper this module compares through.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_folder_entry::{
    EntryKind,
    PendingEntry,
    differs_from_main,
    shown_relative,
};
/// Import the object reader type.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_long_lived_cat_file_process::ObjectReader;
/// Import borrowed paths.
use std::path::Path;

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
///  The entry that kept a folder and the words for it.
/// Why:
///  The proof records the entry's relative path so a later command can ask about that one entry alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChunkBlocker = { why: string; relative: Buffer };
/// ```
pub(crate) struct ChunkBlocker {
    /// The words saying why the folder stays.
    pub(crate) why: String,
    /// Repository-relative path bytes of the entry that kept it.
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
) -> Option<ChunkBlocker> {
    // What: the directory's listing.
    // Why: a directory this process cannot list keeps the folder.
    // In TS you'd write (pseudocode):
    // ```ts
    // let listing; try { listing = readdirSync(handlePath(current.directory)); } catch (e) { return reason(e); }
    // ```
    let listing = match std::fs::read_dir(handle_path(&current.directory)) {
        Ok(found) => found,
        Err(error) => {
            return Some(ChunkBlocker {
                why: format!(
                    "{} cannot be listed ({error})",
                    shown_relative(target, current.relative.as_slice())
                ),
                relative: current.relative.clone(),
            });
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
                return Some(ChunkBlocker {
                    why: format!(
                        "{} cannot be listed ({error})",
                        shown_relative(target, current.relative.as_slice())
                    ),
                    relative: current.relative.clone(),
                });
            }
        };
        let name: OsString = entry.file_name();
        let file_type: std::fs::FileType = match entry.file_type() {
            Ok(kind) => kind,
            Err(error) => {
                return Some(ChunkBlocker {
                    why: format!(
                        "{} cannot be examined ({error})",
                        shown_relative(target, current.relative.as_slice())
                    ),
                    relative: current.relative.clone(),
                });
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
            return Some(ChunkBlocker {
                why: format!(
                    "a nested repository stands at {}",
                    shown_relative(target, relative.as_slice())
                ),
                relative,
            });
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
                    return Some(ChunkBlocker {
                        why: format!(
                            "{} cannot be entered without following a link ({error})",
                            shown_relative(target, relative.as_slice())
                        ),
                        relative,
                    });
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
                return Some(ChunkBlocker {
                    why: format!(
                        "the directory {} cannot be held ({error})",
                        shown_relative(target, current.relative.as_slice())
                    ),
                    relative: current.relative.clone(),
                });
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
        return Some(ChunkBlocker {
            why: format!(
                "a nested repository stands at {}",
                shown_relative(target, current.relative.as_slice())
            ),
            relative: current.relative.clone(),
        });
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
) -> Option<ChunkBlocker> {
    // What: the relative path bytes of the chunk.
    // Why: the ignore query receives one list and answers the ignored subset.
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = chunk.map((one) => one.relative);
    // ```
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for one in chunk.iter() {
        if !rules.files.contains_key(&one.relative) {
            paths.push(one.relative.clone());
        }
    }
    // What: the ignored subset of this chunk.
    // Why: an ignored entry may be any kind and needs no comparison with main.
    // In TS you'd write (pseudocode):
    // ```ts
    // const ignored = ignoredPaths(context, commonDir, temp, paths);
    // ```
    let ignored: std::collections::HashSet<Vec<u8>> = match ignored_paths(
        context,
        common_dir,
        temp,
        paths.as_slice(),
    ) {
        Ok(found) => found,
        Err(reason) => {
            return Some(ChunkBlocker {
                why: format!(
                    "Git cannot judge the files of main's rules, so nothing is removed: {reason}"
                ),
                relative: Vec::new(),
            });
        }
    };
    for entry in chunk {
        // What: main's record at this same path, and whether main holds the path at all.
        // Why: ignore rules judge only a path main does not hold,
        //      and a tracked file its own ignore rules cover is still compared with main.
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = rules.files.get(entry.relative);
        // if (expected === undefined) { if (ignored.has(entry.relative)) continue; return blocker(...); }
        // ```
        let expected = match rules.files.get(&entry.relative) {
            Some(found) => found,
            None => {
                if ignored.contains(&entry.relative) {
                    continue;
                }
                return Some(ChunkBlocker {
                    why: format!(
                        "{} is neither ignored by main's rules nor held by main at that path",
                        shown_relative(target, entry.relative.as_slice())
                    ),
                    relative: entry.relative,
                });
            }
        };
        // What: the reason this entry differs from main, or nothing when it equals main.
        // Why: one different file keeps the whole folder.
        // In TS you'd write (pseudocode):
        // ```ts
        // const why = differsFromMain(target, reader, &entry, expected);
        // ```
        if let Some(why) = differs_from_main(target, reader, &entry, expected) {
            return Some(ChunkBlocker {
                why,
                relative: entry.relative,
            });
        }
    }
    return None;
}
