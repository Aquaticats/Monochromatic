//! What:
//!  Whether one entry of a tree that is about to be deleted is proved to stand,
//! byte for byte,
//! in the tree that is kept,
//!  and whether a file was written since a moment a reading covers.
//! Why:
//!  A modification time is evidence a person can set with `touch`,
//! `cp --preserve`,
//! `tar --extract` or `rsync --archive`,
//! so it is never the proof that a tree's bytes survive the deletion of the other tree.
//! The bytes are read and compared.
//!  A file's change time is the kernel's and no program can set it,
//!  so a file whose change time is before a reading's moment still holds the bytes that reading saw,
//!  and only a file written since then needs its bytes read.
//! One proof serves every way a name reached the kept tree:
//! a copy the migration made,
//! a name hard-linked to an earlier copy,
//! a file that equaled its copy when the pass listed it,
//! and an entry a write put there after that listing,
//! because no entry is asked how it got there.
//! A directory is proved by its children,
//! a symbolic link by the name it holds,
//! a named pipe by its kind,
//! and a socket or a device node holds no bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const proved = provedToStand(deleted, kept, relative, kind);
//! const ours = isBookkeepingOfThisProgram(relative);
//! const written = writtenAtOrAfter(stat, since);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file;
use crate::converting_the_main_checkout::subvolume_sync_pass_state_and_checks::PARTIAL_NAME;
use std::ffi::OsStr;
use std::io::Read;
use std::os::unix::fs::FileTypeExt;
use std::path::{
    Path,
    PathBuf,
};

/// How many bytes of two files are compared at a time.
///  A power of two that one page and one filesystem block fit inside,
/// and small enough that comparing two large files holds this much memory and no more.
const CHUNK: usize = 64 * 1024;

/// What:
///  Whether the entry at `relative` is one this program writes while it builds a tree,
///  which holds no bytes of a person's and is not proved.
/// Why:
///  The migration rewrites the Git index's stat fields on purpose,
/// so the index of the tree it installs differs from the one it copied and that difference is no loss;
/// Git holds `index.lock` while it writes an index;
/// a kill leaves this program's own partial copy under `PARTIAL_NAME`;
/// and the records this program keeps of the processes it starts are its bookkeeping,
/// which its own sweep takes away.
///  Every other name is the person's,
/// a file called `index` and a person's own `mine.lock` included,
/// and its bytes are read like any other entry's.
///  The answer reads the path's shape and lists nothing,
/// because the walk over a tree asks it once per entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ours = (relative) => name(relative) === PARTIAL_NAME
///   || relative.startsWith('.git/cli-git-lock-holders/')
///   || ['.git/index', '.git/index.lock'].includes(relative)
///   || /^\.git\/worktrees\/[^/]+\/(index|index\.lock)$/.test(relative);
/// ```
pub(crate) fn is_bookkeeping_of_this_program(relative: &Path) -> bool {
    if relative.file_name() == Some(OsStr::new(PARTIAL_NAME)) {
        return true;
    }
    // The folder the writer itself names, so the folder this program leaves alone and the folder it fills cannot drift apart.
    if relative
        .starts_with(crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::folder_of(Path::new(".git")).as_path())
    {
        return true;
    }
    let Some(last) = relative.file_name() else {
        return false;
    };
    let is_an_index_name: bool = last == OsStr::new("index") || last == OsStr::new("index.lock");
    if !is_an_index_name {
        return false;
    }
    // `.git/index` and `.git/index.lock` are the checkout's, and `.git/worktrees/<name>/` holds one pair per linked
    //  worktree; a branch called `index` is the person's, and it lies one directory deeper.
    if relative.parent() == Some(Path::new(".git")) {
        return true;
    }
    return relative.starts_with(".git/worktrees") && relative.iter().count() == 4;
}

/// What:
///  Whether the file at this metadata was written at or after `since`,
///  by its change time.
/// Why:
///  A file's change time is the kernel's:
/// every write,
/// every change of its mode,
/// its owner or its extended attributes moves it,
/// and no program can set it back (`touch` and `cp --preserve` set the modification time and not this one).
///  So a file whose change time is before the moment a reading covers still holds the bytes it held then,
///  and a file whose change time is at or after it may hold others,
///  which is the set a deletion must read rather than trust.
///  A file whose change time cannot be read is read like one written since,
///  which is slower and never wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writtenSince = (stat, since) => stat.ctimeMs >= since.getTime();
/// ```
pub(crate) fn written_at_or_after(
    found: &std::fs::Metadata,
    since: std::time::SystemTime,
) -> bool {
    let Some(changed) = change_time(found) else {
        return true;
    };
    return changed >= since;
}

/// The change time of a file,
/// as the system's own clock states it.
fn change_time(found: &std::fs::Metadata) -> Option<std::time::SystemTime> {
    use std::os::unix::fs::MetadataExt;
    let seconds: u64 = u64::try_from(found.ctime()).ok()?;
    let nanos: u32 = u32::try_from(found.ctime_nsec()).ok()?;
    return Some(std::time::UNIX_EPOCH + std::time::Duration::new(seconds, nanos));
}

/// What:
///  Whether the entry at `relative` of the tree at `deleted` stands in the tree at `kept` with the same bytes,
///  or with nothing to compare.
/// Why:
///  One comparison per kind,
/// and every failure of a read is a failure of the proof:
/// nothing is taken for proved because it could not be read,
/// and the deletion of the other tree is held back over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proved = (deleted, kept, relative, kind) =>
///   kind.isFile() ? sameBytes(deleted.join(relative), kept.join(relative))
///   : kind.isSymbolicLink() ? readLink(deleted.join(relative)) === readLink(kept.join(relative))
///   : kind.isNamedPipe() ? isNamedPipe(kept.join(relative))
///   : true; // a socket or a device node holds no bytes
/// ```
pub(crate) fn proved_to_stand(
    deleted: &Path,
    kept: &Path,
    relative: &Path,
    kind: std::fs::FileType,
) -> bool {
    let here: PathBuf = deleted.join(relative);
    let there: PathBuf = kept.join(relative);
    let Ok(found) = std::fs::symlink_metadata(&there) else {
        return false;
    };
    if kind.is_file() {
        if !found.is_file() {
            return false;
        }
        return same_bytes(&here, &there);
    }
    if kind.is_symlink() {
        return found.file_type().is_symlink()
            && std::fs::read_link(&here).ok() == std::fs::read_link(&there).ok();
    }
    if kind.is_fifo() {
        return found.file_type().is_fifo();
    }
    // A socket and a device node are never recreated by a copy, so they hold nothing a tree could lose.
    return true;
}

/// What:
///  Whether two files hold the same bytes,
///  read a block at a time through the plain-file open.
/// Why:
///  The plain-file open refuses a name turned into a pipe or a device instead of waiting for a writer that may never
///  come,
/// which is the wait a program holding `.git/index.lock` may not enter;
/// and a file either side cannot read is not proved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const same = (a, b) => {
///   const left = openPlainFile(a), right = openPlainFile(b);
///   for (;;) { const x = read(left, CHUNK), y = read(right, CHUNK);
///              if (!x.equals(y)) return false; if (x.length === 0) return true; }
/// };
/// ```
pub(crate) fn same_bytes(
    first: &Path,
    second: &Path,
) -> bool {
    let Ok(mut left) = open_plain_file(first) else {
        return false;
    };
    let Ok(mut right) = open_plain_file(second) else {
        return false;
    };
    let mut mine: Vec<u8> = vec![0; CHUNK];
    let mut theirs: Vec<u8> = vec![0; CHUNK];
    loop {
        let read_left: usize = match Read::read(&mut left, mine.as_mut_slice()) {
            Ok(read) => read,
            Err(_unreadable) => return false,
        };
        let read_right: usize = match Read::read(&mut right, theirs.as_mut_slice()) {
            Ok(read) => read,
            Err(_unreadable) => return false,
        };
        if read_left != read_right || mine.get(..read_left) != theirs.get(..read_right) {
            return false;
        }
        if read_left == 0 {
            return true;
        }
    }
}

/// Tree proof controls stay out of the release executable.
#[cfg(test)]
#[path = "subvolume_tree_proof_tests.rs"]
mod tests;
