//! Filesystem reads:
//!  list a directory into an immutable,
//!  sorted snapshot.

/// What:
///  imports the ordering enum returned by comparison closures.
/// Why:
///  `sort_entries` returns `Ordering` from its comparator.
use std::cmp::Ordering;
/// What:
///  imports the standard filesystem module and its `DirEntry`/`FileType` types.
/// Why:
///  `read_directory` walks `fs::read_dir` and inspects each entry's type and metadata.
use std::fs;
/// What:
///  imports the standard I/O module for its `Result` alias.
/// Why:
///  `read_directory` surfaces the directory-open error to the caller.
use std::io;
/// What:
///  imports the borrowed and owned filesystem-path types.
/// Why:
///  `read_directory` takes the directory to list by reference;
///  the entry builder owns the path it stores.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  imports the domain entry,
///  kind,
///  and snapshot types.
/// Why:
///  reads are converted straight into these stack-agnostic values.
use crate::types::{
    DirectorySnapshot,
    EntryKind,
    FileEntry,
};

/// What:
///  read `path` into a sorted `DirectorySnapshot` tagged with `generation`.
/// Why:
///  per-entry metadata is best-effort (a failed stat yields `None` fields rather than dropping the row),
///  and an unreadable single entry is skipped with a warning,
///  so one bad child never fails the whole read;
///  only a failure to open the directory itself propagates.
pub fn read_directory(
    path: &Path,
    generation: u64,
) -> io::Result<DirectorySnapshot> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(path)? {
        match entry {
            Ok(dir_entry) => {
                if let Some(file_entry) = to_file_entry(&dir_entry) {
                    entries.push(file_entry);
                }
            }
            Err(error) => tracing::warn!(%error, "skipping unreadable directory entry"),
        }
    }
    sort_entries(&mut entries);
    return Ok(DirectorySnapshot {
        path: path.to_path_buf(),
        generation,
        entries,
    });
}

/// What:
///  convert one `read_dir` entry into a `FileEntry`,
///  or nothing when its type cannot be read.
/// Why:
///  resolves kind without following symlinks (`file_type`) and reads size/modified best-effort (`metadata`),
///  lossily decoding the name so non-UTF-8 entries still show;
///  a failed type lookup is logged and skipped rather than folded into a click-driving kind.
fn to_file_entry(entry: &fs::DirEntry) -> Option<FileEntry> {
    let metadata = entry.metadata().ok();
    return file_entry_from(
        entry.file_name().to_string_lossy().into_owned(),
        entry.path(),
        entry.file_type(),
        metadata,
    );
}

/// What:
///  assemble a `FileEntry` from its name,
///  path,
///  type lookup result,
///  and optional metadata.
/// Why:
///  splitting the type lookup out lets the failure path be unit-tested without a real `DirEntry`;
///  an error is logged with the path and yields no row.
pub(crate) fn file_entry_from(
    name: String,
    path: PathBuf,
    file_type: io::Result<fs::FileType>,
    metadata: Option<fs::Metadata>,
) -> Option<FileEntry> {
    let kind = match file_type {
        Ok(resolved_type) => kind_of(resolved_type),
        Err(error) => {
            tracing::warn!(%error, path = %path.display(), "skipping entry whose type could not be read");
            return None;
        }
    };
    return Some(FileEntry {
        name,
        path,
        kind,
        size: metadata.as_ref().map(fs::Metadata::len),
        modified: metadata.as_ref().and_then(modified_of),
    });
}

/// What:
///  read an entry's modification time,
///  or nothing when the platform or the entry cannot provide it.
/// Why:
///  a named function lets `and_then` take it by path instead of through a closure.
fn modified_of(metadata: &fs::Metadata) -> Option<std::time::SystemTime> {
    return metadata.modified().ok();
}

/// What:
///  classify a std `FileType` into the domain `EntryKind`.
/// Why:
///  symlink is checked first because a symlink also answers `is_dir`/`is_file` inconsistently across platforms;
///  an unresolved link stays its own kind.
fn kind_of(file_type: fs::FileType) -> EntryKind {
    if file_type.is_symlink() {
        return EntryKind::Symlink;
    } else if file_type.is_dir() {
        return EntryKind::Directory;
    } else {
        return EntryKind::File;
    }
}

/// What:
///  sort entries directories-first,
///  then case-insensitively by name,
///  with an exact-name tiebreak.
/// Why:
///  deterministic,
///  stable order so the same directory always renders identically;
///  names differing only in case fall back to their exact bytes instead of filesystem read order;
///  symlinks sort with files since their target is unresolved.
pub fn sort_entries(entries: &mut [FileEntry]) {
    entries.sort_by(compare_entries);
}

/// What:
///  order two entries directories-first,
///  then case-insensitively by name,
///  then by exact name.
/// Why:
///  a named comparator lets `sort_by` take it by path instead of through a closure;
///  the order is the one `sort_entries` documents.
fn compare_entries(
    left: &FileEntry,
    right: &FileEntry,
) -> Ordering {
    match (is_dir(left), is_dir(right)) {
        (true, false) => return Ordering::Less,
        (false, true) => return Ordering::Greater,
        _ => {
            let folded = left.name.to_lowercase().cmp(&right.name.to_lowercase());
            if folded != Ordering::Equal {
                return folded;
            }
            return left.name.cmp(&right.name);
        }
    }
}

/// What:
///  whether an entry sorts into the directories-first group.
/// Why:
///  true only for real directories;
///  symlinks and files share the second group.
fn is_dir(entry: &FileEntry) -> bool {
    return matches!(entry.kind, EntryKind::Directory);
}
