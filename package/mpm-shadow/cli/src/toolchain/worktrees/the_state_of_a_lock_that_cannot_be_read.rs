//! What:
//! The words for a lock this run could not read:
//! not JSON,
//! a folder where the file belongs,
//! a link whose target is not there,
//! a link above the lock that leads nowhere,
//! and a file this account may not read.
//! Why:
//! A lock read as naming nothing is a lock that protects nothing,
//! so every state a lock can be in without being readable has to be told from an absent lock by the operating
//! system's own answer,
//! and the sentence a person reads has to say which state it met.
//! It stands in a file of its own because `worktrees.rs` is at the crate's code-line limit (`rust/max-lines`,
//! 300),
//! and the two readers of a lock ask this one question.
//! A caller imports from `worktrees` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function theStateOfALockThatIsThereAndCannotBeReadThrough(file: string, error: Error): string | undefined
//! ```

/// Imports the error type a read hands back,
/// so the state of a lock that is there can quote it.
use std::io::Error;
/// Imports the file-system module,
/// which asks a path's own metadata without following a symbolic link.
use std::fs;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports what the deepest folder above a path is,
/// which tells a link that leads nowhere from a path that is not there.
use super::the_machine_wide_lock_that_is_not_there::{
    TheFolderAbove,
    the_folder_above,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The words for a lock path that is there and whose bytes could not be read because the read said "no such file",
/// or nothing when the path itself is not there.
/// Why:
/// Reading through a symbolic link whose target is missing reports "no such file or directory",
/// which is the answer an absent file gives too,
/// and the two states are not the same:
/// a lock that is not there names nothing,
/// while a lock
/// that is there and cannot be read through may name any install,
/// so the run keeps what it may ask for
/// (the second-pass read of `0.2.7-alpha.28`,
/// M1).
/// `symlink_metadata` is what tells them apart,
/// because it asks about the path itself and never follows the link.
/// The same mistake one folder up is the second state named here:
/// a folder above the lock that is a link whose target is gone answers "no such file or directory" for a lock that
/// may name any install,
/// and a person reading the line has to be told where the link points to put its target back
/// (F1 and F4 of the second-pass read of `0.2.7-alpha.29`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStateOfALockThatIsThereAndCannotBeReadThrough(file: string, error: Error): string | undefined {
///   const metadata = lstatSync(file);  // undefined when the path itself is not there
///   if (metadata && metadata.isSymbolicLink()) return `is a symbolic link whose target ${readlink(file)} is not there, so the lock it points at cannot be read`;
///   if (metadata) return `is there and cannot be read (${error.message})`;
///   const above = theFolderAbove(file);  // the deepest folder that is there
///   if (above.kind === 'link-to-nothing') return `is behind ${above.link}, which is a symbolic link whose target ${above.target} is not there, so the lock behind it cannot be read`;
///   return undefined;
/// }
/// ```
pub fn the_state_of_a_lock_that_is_there_and_cannot_be_read_through(
    file: &Path,
    error: &Error,
) -> Option<String> {
    // The path's own metadata, which is an error only when the path itself is not there (or cannot be reached).
    let metadata: fs::Metadata = match fs::symlink_metadata(file) {
        Ok(found) => found,
        // What: the state of a path whose own metadata says it is not there.
        // Why: the answer is not always "absent": a folder above the lock can be a link whose target is gone, which is
        //  the state a disk that is not mounted and a folder a person moved both leave.
        Err(_) => {
            let above: TheFolderAbove = the_folder_above(file);
            return match above {
                TheFolderAbove::LinkToNothing {
                    link,
                    target,
                } => Some(format!(
                    "is behind {}, which is a symbolic link whose target {} is not there, so the lock behind it \
                     cannot be read",
                    shown_in_a_sentence(&link),
                    shown_in_a_sentence(&target)
                )),
                _ => None,
            };
        }
    };
    if metadata.file_type().is_symlink() {
        // What: what the link says it points at, so the line tells a person what to put back.
        // Why: "check where the link points" without the target sent its reader to `readlink` to learn what the line
        //  already knew (F4 of the second-pass read of `0.2.7-alpha.29`).
        let target: PathBuf = fs::read_link(file).unwrap_or_else(|_| return file.to_path_buf());
        return Some(format!(
            "is a symbolic link whose target {} is not there, so the lock it points at cannot be read",
            shown_in_a_sentence(&target)
        ));
    }
    return Some(format!("is there and cannot be read ({error})"));
}
