//! What:
//!  The named worktree files this route stages as plain files:
//!  the read of one such file's bytes and stat data,
//!  the modes and the bound that read follows,
//!  and the index entry the file is written as.
//! Why:
//!  A link,
//!  a directory,
//!  an executable file,
//!  an absent file and a file past the bound are each a mode or a read only Git answers,
//!  so each answers with nothing here and leaves that path to `git add`.
//!  A path the index holds no entry at may be one an ignore rule covers,
//!  and an entry carrying a mark of its own is one a commit takes another way,
//!  so Git's refusal of the first and its own staging of the second stand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const found = symlinkMetadata(file); if (!found.isFile() || (found.mode & EXECUTABLE_BITS) !== 0) return undefined;
//! const held = entries.find((each) => each.path === path); return held?.mode === PLAIN_FILE_MODE ? { ...held, id: object } : undefined;
//! ```

/// The one read of a plain file that is bounded and never of a named pipe.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
/// The whole index file's entry,
/// which is what one named file is written as.
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::FullEntry;
/// The nine stat fields one index entry records.
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::stat_fields_of_an_entry::StatData;
/// The permissions and times of a file,
/// read from the metadata the read used.
use std::os::unix::fs::MetadataExt as _;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// The largest worktree file this reads to hash:
/// a file past it is left to `git add`,
/// which streams it,
/// so nothing is lost and only the saving is.
///  The bound is the crate's own for a file it reads into memory whole
/// (`plain_file::SMALL_FILE_LIMIT`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_LIMIT_BYTES = SMALL_FILE_LIMIT;
/// ```
const FILE_LIMIT_BYTES: u64 = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT;

/// The mode of a plain,
/// non-executable file,
/// which is the only one this stages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAIN_FILE_MODE = 0o100644;
/// ```
pub(crate) const PLAIN_FILE_MODE: u32 = 0o100644;

/// The bits of a file's permissions that make Git call it executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_BITS = 0o111;
/// ```
const EXECUTABLE_BITS: u32 = 0o111;

/// What:
///  One named file's bytes and the stat data the index records for it,
///  or nothing when this route leaves the file to `git add`.
/// Why:
///   A link,
///  a directory,
///  an executable file,
///  an absent one and a file past the bound are each a mode or a read only Git answers,
///  so each answers with nothing here and costs the start that answered before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = symlinkMetadata(file); if (!found.isFile() || (found.mode & 0o111) !== 0) return undefined;
/// const bytes = readPlainFile(file, FILE_LIMIT_BYTES); return { bytes, stat: statDataOf(found) };
/// ```
pub(crate) fn plain_file_at(file: &Path) -> Option<(Vec<u8>, StatData)> {
    let found: std::fs::Metadata = std::fs::symlink_metadata(file).ok()?;
    if !found.is_file() {
        return None;
    }
    // The permission bits and the times are read from the metadata the read used rather than from a second look,
    // so a file that moves between the two cannot be recorded as it was not.
    if found.mode() & EXECUTABLE_BITS != 0 {
        return None;
    }
    let stat: StatData = stat_data_of(&found);
    let bytes: Vec<u8> = read_plain_file(file, FILE_LIMIT_BYTES).ok()?;
    return Some((bytes, stat));
}

/// What:
///  The nine stat fields an index entry records,
///  each cut to the 32 bits an entry stores.
/// Why:
///   The entry written here must describe the file Git would have hashed,
///  so the refresh of the private index finds it current and hashes nothing
///  (`commit_index_stat_staleness.rs`),
///  and the fields are the ones `StatData` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stat = { ctimeSec, ctimeNsec, mtimeSec, mtimeNsec, dev, ino, uid, gid, size };
/// ```
fn stat_data_of(metadata: &std::fs::Metadata) -> StatData {
    return StatData {
        ctime_sec: metadata.ctime() as u32,
        ctime_nsec: metadata.ctime_nsec() as u32,
        mtime_sec: metadata.mtime() as u32,
        mtime_nsec: metadata.mtime_nsec() as u32,
        dev: metadata.dev() as u32,
        ino: metadata.ino() as u32,
        uid: metadata.uid(),
        gid: metadata.gid(),
        size: metadata.size() as u32,
    };
}

/// What:
///  The entry one index path's file is staged as,
///  or nothing when this route leaves that path to `git add`.
/// Why:
///   An entry the index does not hold may be a path an ignore rule covers,
///  and Git's refusal of it is the command line's answer;
///  an entry whose mode is not the plain-file one is a link,
///  an executable file or a submodule,
///  which Git decides,
///  and an entry carrying a mark of its own (assume-valid,
///  skip-worktree or a merge stage) is one a commit takes another way.
///  The mode and the marks are the entry's own,
///  so what this writes changes the object and the stat data and nothing else,
///  and a repository whose `core.fileMode` is off keeps the mode its index recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = entries.find((entry) => entry.path === path); if (!held || held.mode !== PLAIN_FILE_MODE || held.flags !== 0 || held.extended !== 0) return undefined;
/// ```
pub(crate) fn entry_for(
    held: &[FullEntry],
    path: &[u8],
    object: &[u8],
    stat: StatData,
) -> Option<FullEntry> {
    let at: usize = held.binary_search_by_key(&path, entry_path).ok()?;
    let found: &FullEntry = held.get(at)?;
    if found.mode != PLAIN_FILE_MODE
        || found.flags != 0
        || found.extended != 0
        || found.stage() != 0
    {
        return None;
    }
    return Some(FullEntry {
        stat,
        mode: found.mode,
        id: object.to_vec(),
        flags: 0,
        extended: 0,
        path: found.path.clone(),
        monitor_valid: false,
    });
}

/// What:
///  The path bytes of one full index entry.
/// Why:
///  `binary_search_by_key` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryPath(entry: FullEntry): Uint8Array {
///   return entry.path;
/// }
/// ```
fn entry_path(entry: &FullEntry) -> &[u8] {
    return entry.path.as_slice();
}
