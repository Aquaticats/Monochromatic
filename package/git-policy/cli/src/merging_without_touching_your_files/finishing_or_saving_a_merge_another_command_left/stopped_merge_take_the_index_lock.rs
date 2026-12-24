//! What:
//!  Takes the worktree's index lock for a stopped merge beside staged files,
//! as a second name of a file in the merge's private directory.
//! Why:
//!  A later command can tell this merge's lock from another program's by that shared file,
//! so the taking stands apart from the merge made under the lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held = takeTheLock(index, lock, privateDirectory);
//! ```

/// What:
///  `told` turns a failed filesystem call into one sentence that says what could not be done.
///  It comes from the file of this folder that runs real Git for a stopped merge.
/// Why:
///  The file the lock is taken with may not be creatable,
///  and the person is told which file that was for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { told } from './stopped_merge_git_runs';
/// ```
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::told;
/// What:
///  The wait for an index lock another program holds,
///  which names the holder while it waits.
/// Why:
///  A person's other Git command finishes first instead of the merge failing at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForIndexReleaseHere } from './index_holder_wait';
/// ```
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::wait_for_index_release_here;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` an owned one.
/// Why:
///  The caller's paths are only read,
///  and the private file's path is built here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// How often the index lock is asked for again after another program took it first,
/// each time after the wait for its holder.
const LOCK_ATTEMPTS: usize = 20;

/// Take the worktree's index lock,
/// waiting for a holder as long as a merge waits.
pub(super) fn take_the_lock(
    index: &Path,
    lock: &Path,
    private: &Path,
) -> Result<std::fs::File, String> {
    let ours: PathBuf = private.join("lock");
    let file: std::fs::File = told(
        std::fs::File::create(ours.as_path()),
        "the file the index lock is taken with could not be made",
    )?;
    let mut refused: String = String::new();
    for _ in 0..LOCK_ATTEMPTS {
        // The wait blocks while a holder lives, so another attempt follows only a lock that was free and taken again.
        wait_for_index_release_here(index, "merge");
        match std::fs::hard_link(ours.as_path(), lock) {
            Ok(()) => return Ok(file),
            Err(error) => {
                refused = error.to_string();
                if error.kind() != std::io::ErrorKind::AlreadyExists {
                    break;
                }
            }
        }
    }
    return Err(format!(
        "the index lock {} could not be taken: {refused}",
        lock.display()
    ));
}
