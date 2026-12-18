//! What:
//!  The marker one command takes in the journal root before it stages an owed copy,
//!  the removal of the markers whose owners no longer run,
//!  and the name order the markers are judged in.
//! Why:
//!  Two commands that find the same dead add's claim would both stage into one name,
//! and one of them would remove the other's live stage.
//!  The marker is one exclusive create whose name carries its owner,
//! so exactly one command copies,
//! a marker whose owner died is taken over rather than left waiting,
//! and a marker a killed command left is swept by the next pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await removeDeadTakingMarks(root);
//! const taking = await takeTheCopy(root, claim); // undefined when another command holds it
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::{
    CopyOwner,
    current_copy_owner,
    token_owner_is_dead,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The marker one command writes in the journal root before it stages a copy,
/// and removes when it is done with that destination.
/// Why:
///   Two commands that find the same dead add's claim would both stage into one name and one of them would remove the
/// other's live stage;
/// the marker is one exclusive create whose name carries its owner,
/// so exactly one command copies and a marker
///  whose owner died is taken over rather than left waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using taking = await takeTheCopy(root, claim); // undefined when another command holds it
/// ```
pub(crate) struct Taking {
    /// The marker file this command created.
    path: PathBuf,
}

impl Drop for Taking {
    /// Removes the marker however this command ends,
    /// so a copy that fails leaves no claim that another command holds it.
    fn drop(&mut self) {
        let _removed: std::io::Result<()> = std::fs::remove_file(self.path.as_path());
    }
}

/// The suffix of that marker.
const TAKING_SUFFIX: &str = ".taking";

/// What:
///  The marks one add's identifier has been given,
/// in name order.
/// Why:
///   A command that finds a dead owner's marker removes it and takes the copy;
/// one that finds a live owner's leaves the copy to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const marks = takingMarksOf(root, id);
/// ```
fn taking_marks_of(
    root: &Path,
    identifier: &str,
) -> Result<Vec<PathBuf>, WorktreeCopyError> {
    let listing = match std::fs::read_dir(root) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::raw_failure(
                &error,
            ));
        }
    };
    let prefix: String = format!("{identifier}.");
    let mut marks: Vec<PathBuf> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for listed in listing {
        let name: String = listed
            .map_err(crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::raw_failure_of)?
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.starts_with(prefix.as_str()) && name.ends_with(TAKING_SUFFIX) {
            names.push(name);
        }
    }
    names.sort_by(mark_name_order);
    for name in names {
        marks.push(root.join(name.as_str()));
    }
    return Ok(marks);
}

/// What:
///  Order two mark names the way JavaScript's default sort does.
/// Why:
///   Which marker is judged first must not depend on the directory's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// marks.sort(([left], [right]) => compareJs(left, right))
/// ```
/// What:
///  Order two taking-mark names as the filesystem's own order does.
/// Why:
///  `sort_by` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markNameOrder(left: string, right: string): number { return byMarkName(left, right); }
/// ```
fn mark_name_order(
    left: &String,
    right: &String,
) -> std::cmp::Ordering {
    return by_mark_name(left.as_str(), right.as_str());
}

fn by_mark_name(
    left: &str,
    right: &str,
) -> std::cmp::Ordering {
    return crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::js_order(left, right);
}

/// What:
///  Takes the copy of one add's destination,
/// or answers that another command holds it.
/// Why:
///   The take is one exclusive create whose name carries this command's owner,
/// so of two commands that find the same dead claim exactly one copies;
/// a marker whose owner died is taken over,
/// because nothing of that command runs and the worktree it would have filled is still unfilled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taking = await takeTheCopy(root, claim);
/// ```
pub(crate) fn take_the_copy(
    root: &Path,
    claim: &Path,
) -> Result<Option<Taking>, WorktreeCopyError> {
    let Some(stem) = claim.file_stem() else {
        return Ok(None);
    };
    let identifier: String = stem.to_string_lossy().into_owned();
    let owner: CopyOwner = current_copy_owner()?;
    // A marker whose owner is proven dead holds nothing, so it is removed; one whose owner lives keeps the copy.
    let mut held: bool = false;
    for mark in taking_marks_of(root, identifier.as_str())? {
        let token: Option<String> = match std::fs::read_to_string(mark.as_path()) {
            Ok(text) => Some(text.trim().to_string()),
            Err(_unreadable) => None,
        };
        if !token_owner_is_dead(token.as_deref(), mark.as_path())? {
            held = true;
            break;
        }
        // The name carries the owner, and the file is a marker of this namespace alone.
        let _removed: std::io::Result<()> = std::fs::remove_file(mark.as_path());
    }
    if held {
        return Ok(None);
    }
    let path: PathBuf = root.join(format!("{identifier}.{}{TAKING_SUFFIX}", owner.token()));
    // `match` on the exclusive create: the one command that made the file copies, and the rest read it as another's, so no
    // second attempt is needed, not even when two commands removed the same dead marker.
    return match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path.as_path())
    {
        Ok(mut written) => {
            use std::io::Write as _;
            written
                .write_all(owner.token().as_bytes())
                .map_err(crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::raw_failure_of)?;
            written
                .sync_all()
                .map_err(crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::raw_failure_of)?;
            Ok(Some(Taking {
                path,
            }))
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(None),
        Err(error) => Err(crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::raw_failure(
            &error,
        )),
    };
}

/// What:
///  Which command is filling one stage,
///  as the markers in the journal root say.
/// Why:
///   A marker is the one record of exactly one live command working on one destination,
/// and its owner is in its own name,
/// so a reaping that meets a stage under a dead add's claim asks this before it judges anything,
/// and a live filler keeps the stage whoever the claim names.
/// A marker whose owner cannot be judged is not read as a dead one's:
/// what it holds is a folder being written,
/// so nothing is removed on a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filling = await theCommandFillingTheStage(root, claim); // undefined | { pid } | { unjudged: reason }
/// ```
pub(crate) fn the_command_filling_the_stage(
    root: &Path,
    claim: &Path,
) -> Result<Option<Filling>, WorktreeCopyError> {
    let Some(stem) = claim.file_stem() else {
        return Ok(None);
    };
    let identifier: String = stem.to_string_lossy().into_owned();
    for mark in taking_marks_of(root, identifier.as_str())? {
        // A marker is a file this wrapper wrote, and it is read through the plain reader so a pipe at its name cannot
        // wait: the same reason the take above reads its own markers that way.
        let token: Option<String> =
            match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(mark.as_path()) {
                Ok(text) => Some(text.trim().to_string()),
                Err(_unreadable) => None,
            };
        let from_name: Option<CopyOwner> = match mark.file_name() {
            Some(name) => {
                let written = name.to_string_lossy();
                match written.strip_suffix(TAKING_SUFFIX) {
                    Some(stem) => match stem.rsplit_once('.') {
                        Some((_item, owner)) => CopyOwner::from_token(owner),
                        None => None,
                    },
                    None => None,
                }
            }
            None => None,
        };
        let named: Option<CopyOwner> = token
            .as_deref()
            .and_then(CopyOwner::from_token)
            .or(from_name);
        // `match` on the owner's standing: a live marker is a live filler, a dead one holds nothing, and a marker whose
        // owner this command will not judge is kept as one that holds the stage.
        match token_owner_is_dead(token.as_deref(), mark.as_path()) {
            Ok(false) => {
                return Ok(Some(match named {
                    Some(owner) => Filling::Running {
                        pid: owner.pid,
                    },
                    None => Filling::Unjudged {
                        reason: String::from(
                            "a marker of a command whose owner its name does not spell stands in the journal root",
                        ),
                    },
                }));
            }
            Ok(true) => {}
            Err(error) => {
                return Ok(Some(Filling::Unjudged {
                    reason: error.0,
                }));
            }
        }
    }
    return Ok(None);
}

/// What:
///  Which command a stage's own marker says is filling it,
///  or why this command will not judge that.
/// Why:
///   Both answers keep the stage,
/// and the person reads which of the two it was:
/// a command that runs now,
/// or one this command's rules will not call dead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Filling = { kind: 'running'; pid: number } | { kind: 'unjudged'; reason: string };
/// ```
pub(crate) enum Filling {
    /// A command that runs now is filling the stage.
    Running {
        /// The process that holds the marker.
        pid: i64,
    },
    /// Nothing here proves the filler gone,
    /// in the words the person reads.
    Unjudged {
        /// Why the marker's owner could not be judged.
        reason: String,
    },
}

/// What:
///  Removes the taking markers of commands that no longer run.
/// Why:
///   A marker holds the copy of one destination back for as long as its owner lives,
/// and a command killed after making one leaves it behind;
/// removing it loses nothing,
/// because the marker says only which command was copying,
/// and its name carries the owner that is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await removeDeadTakingMarks(root);
/// ```
pub(crate) fn remove_dead_taking_marks(root: &Path) -> Result<(), WorktreeCopyError> {
    let listing = match std::fs::read_dir(root) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::raw_failure(
                &error,
            ));
        }
    };
    for listed in listing {
        let path: PathBuf = listed
            .map_err(crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::raw_failure_of)?
            .path();
        let name: String = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if !name.ends_with(TAKING_SUFFIX) {
            continue;
        }
        // The name is `<identifier>.<owner>.taking`, and the owner field is the one before the suffix.
        let token: Option<String> = match name.strip_suffix(TAKING_SUFFIX) {
            Some(stem) => match stem.rsplit_once('.') {
                Some((_item, owner)) => Some(owner.to_string()),
                None => None,
            },
            None => None,
        };
        if token_owner_is_dead(token.as_deref(), path.as_path())? {
            let _removed: std::io::Result<()> = std::fs::remove_file(path.as_path());
        }
    }
    return Ok(());
}
