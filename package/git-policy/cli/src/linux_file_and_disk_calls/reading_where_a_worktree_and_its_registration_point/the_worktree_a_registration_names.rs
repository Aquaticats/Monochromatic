//! What:
//!  The worktree one registration names,
//!  and the registration that names one place.
//! Why:
//!  The landed sweep,
//!  the removal and the push that moves a branch ask the same record,
//!  and a worktree whose folder is gone can be found only from its registration.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const root = recordedWorktree(admin); // a path, or throws
//! const gitDirectory = gitDirectoryOfMissingWorktree(commonDir, place); // string | undefined
//! ```

use super::worktree_registration_record::read_record_here;
// What: this import brings the trait that turns the bytes of a path record into a path.
// Why:  a worktree path is bytes, and a text conversion loses any byte that is not UTF-8.
//
// In TS you'd write (pseudocode):
// ```ts
// import { pathFromBytes } from '../path_bytes';
// ```
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The worktree root one registration's `gitdir` record names,
///  or the reason that record cannot be read.
/// Why:
///  The record is the only thing that says where the worktree is,
///  and its own bytes are the path it names:
///  one that is not text still names a worktree,
///  and the reading keeps every byte it was given rather than putting a replacement character where one stood
///  (issue 6428's finding 4).
///  A record that cannot be read at all may name a worktree inside the one being removed:
///  a reading that answered "not there" for it deletes that worktree's files and its own record with the outer one.
///  A path whose directory has gone is kept as recorded,
///  because a registration Git has not pruned yet may stand for a worktree that is still there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = recordedWorktree(admin); // a path, or throws
/// ```
pub(crate) fn recorded_worktree(admin: &Path) -> Result<PathBuf, String> {
    let bytes: Vec<u8> = match read_record_here(
        admin.join("gitdir").as_path(),
        "the record that names its worktree",
    ) {
        Ok(bytes) => bytes,
        Err(refusal) => {
            return Err(format!("cannot be read ({})", refusal.into_words()));
        }
    };
    // What: the record's own bytes, kept as bytes, never turned into text.
    // Why:  a reader that decoded them put a replacement character where a byte that is not UTF-8 stood,
    //       canonicalized a path that names nothing,
    //       and skipped the registration as one to read,
    //       so a removal of the worktree around it took that worktree's files and its own record
    //       (issue 6428's finding 4).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = Buffer.from(bytes.subarray(0, trimEnd)); // the bytes, never a lossy decode
    // ```
    let recorded: PathBuf = PathBuf::from(std::ffi::OsStr::from_bytes(bytes.trim_ascii_end()));
    let pointer: PathBuf = if recorded.is_absolute() {
        recorded
    } else {
        admin.join(recorded)
    };
    let Some(parent) = pointer.parent() else {
        return Err(String::from("names no directory"));
    };
    // A word that names no folder of its own is a record nothing can place: its own bytes are kept, so a path
    // that is not text resolves like any other, and one that resolves to the registration's own folder names no
    // worktree at all. Its folder is then told by nothing here.
    if parent == admin {
        return Err(String::from("names no folder of its own"));
    }
    return Ok(match std::fs::canonicalize(parent) {
        Ok(resolved) => resolved,
        Err(_) => parent.to_path_buf(),
    });
}

/// What:
///  The Git directory of a listed worktree whose folder is gone,
///  read from the registration in the common Git directory.
/// Why:
///  No Git may start in a folder that is not there,
///  yet an operation a missing worktree's registration records still refuses the branch it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitDirectoryOfMissingWorktree(commonDir, place): string | undefined;
/// ```
pub(crate) fn git_directory_of_missing_worktree(
    common_dir: &Path,
    place: &Path,
) -> Option<PathBuf> {
    if common_dir.parent() == Some(place) {
        return Some(common_dir.to_path_buf());
    }
    let listing = std::fs::read_dir(common_dir.join("worktrees")).ok()?;
    for entry in listing.flatten() {
        let admin: PathBuf = entry.path();
        if let Ok(worktree) = recorded_worktree(admin.as_path())
            && worktree == place
        {
            return Some(admin);
        }
    }
    return None;
}
