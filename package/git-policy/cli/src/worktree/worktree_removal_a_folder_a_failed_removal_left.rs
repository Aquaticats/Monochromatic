//! What:
//!  The folder a removal that ended in `failed` left standing at a worktree's path,
//!  and the one sentence the next command of the repository says about it.
//! Why:
//!  A landed sweep hands a worktree's removal to the commit service
//!  (`worktree_remove_hand_over_queue_and_wake.rs`),
//!  and the service proves the worktree again before it destroys anything.
//!  One of those readings can fail after the worktree's own `.git` file and its
//!  registration are gone while the folder stays:
//!  on 2026-12-08T17:03:16-05:00 the service kept
//!  `.claude/worktrees/pi-git-policy-cli-mains-tip-builds-...`
//!  because the worktree's pointer did not exist, and its record settled `failed`.
//!  A record in `failed` is read by `requeue_removals_an_earlier_release_refused`,
//!  which asks the repository to register the worktree again and passes over one
//!  it does not:
//!  a folder whose registration went is then read by no command at all,
//!  and the copies of this repository's ignored state that stand in it
//!  hold their space for good and are never named.
//!  The project's rule for a removal is that it finishes or says once, by name,
//!  what it kept and why,
//!  and this is the step that says it for that state.
//!  Nothing here deletes anything:
//!  the proof that the folder is still the worktree the record was written for
//!  lived beside the registration and inside the worktree's own Git directory,
//!  and both are gone with the registration,
//!  so a command that deleted the folder would be discarding what nothing proves
//!  it wrote (`SPEC.md`,
//!  "A removal reports success only for a folder that is gone";
//!  the same file's "Every other folder stays" for the look a removal takes).
//!  The sentence is said once because the record goes with it:
//!  the command that takes the record is the one that prints,
//!  and a command whose standard error no reader takes never reaches this step.
//!  The look reads the record's own fields and the folder's own state,
//!  and never the worktree of the command that runs it:
//!  a folder is judged by its own record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said: string[] = theFoldersAFailedRemovalLeft(commonDir); // one line per record this command took
//! ```

use crate::foundation::plain_file::read_plain_text;
use crate::landing::service_work_acceptable_records_and_claims::work_directory;
use crate::landing::work_item_kinds_and_their_names::WorkKind;
use crate::landing::work_item_record::WorkItem;
use crate::landing::work_item_state_directories_and_claim_names::{
    FAILED,
    entries_oldest_first,
    state_directory,
};
// What:     `use crate::worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE;`
//           imports the reference a whole-worktree removal is recorded under.
// Why:      A record of a renamed subvolume carries another reference, and that
//           one is a leaving a different step reads and queues again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WORKTREE_REMOVAL_REFERENCE } from './worktree_remove_hand_over_queue_and_wake';
// ```
use crate::worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE;
// What:     `use crate::worktree::worktree_remove_registry::registered_worktree;` imports the
//           question which registration serves a directory, and the reason none does.
// Why:      A folder the repository still registers is a worktree the removal's own
//           queue and service still act on, and this step leaves it to them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { registeredWorktree } from './worktree_remove_registry';
// ```
use crate::worktree::worktree_remove_registry::registered_worktree;
// What:     `use crate::worktree::worktree_remove_reports::{...};` imports the names a
//           folder holds at its top and the sentence a person reads.
// Why:      The words of every report of this subject stand in one file, so two
//           steps cannot describe one state in two ways.
//
// In TS you'd write (pseudocode):
// ```ts
// import { aFoldersFirstNames, aRemovalThatDidNotFinishLeftAFolderReport } from './worktree_remove_reports';
// ```
use crate::worktree::worktree_remove_reports::{
    a_folders_first_names,
    a_removal_that_did_not_finish_left_a_folder_report,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One sentence for every record of a handed-over removal whose folder still stands
///  while no registration serves it,
///  each record taken as its sentence is made.
/// Why:
///   The sentence is the person's only statement about that folder,
///  so it is made while the record that decides it is still read,
///  and the record is removed by the command that prints it:
///  two commands that read the same record must not both print,
///  and this command says it once.
///  A folder that is not there is a removal that finished,
///  and one a registration still serves belongs to the queue and the service,
///  so both are left exactly as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFoldersAFailedRemovalLeft(commonDir: Path): string[]; // one line per record this command took
/// ```
pub(crate) fn the_folders_a_failed_removal_left(common_dir: &Path) -> Vec<String> {
    // What:     the lines this command prints, one per record it took.
    // Why:      a command says every folder it met, in the order the records were written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said: string[] = [];
    // ```
    let mut said: Vec<String> = Vec::new();
    let work: PathBuf = work_directory(common_dir);
    let failed: PathBuf = state_directory(work.as_path(), FAILED);
    for (id, _queued) in entries_oldest_first(work.as_path(), FAILED) {
        let record: PathBuf = failed.join(id.as_str());
        // What:     the record's bytes, which a named pipe or a device at its name answers
        //           as unreadable at once rather than holding the command.
        // Why:      a file this command cannot read as a record says nothing about a folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let text: string; try { text = readPlainText(record); } catch { continue; }
        // ```
        let Ok(text) = read_plain_text(record.as_path()) else {
            continue;
        };
        let Ok(item) = WorkItem::decode(text.as_str()) else {
            continue;
        };
        // A record of a renamed subvolume is a leaving of its own, which another step queues again; a push or a review
        //  names no folder at all.
        if item.kind != WorkKind::SubvolumeDelete || item.branch_ref != WORKTREE_REMOVAL_REFERENCE {
            continue;
        }
        let target: PathBuf = PathBuf::from(item.parent.as_str());
        if !target.is_absolute() {
            continue;
        }
        // A path with nothing at it is a removal that finished, and one a file stands at is no folder a removal left:
        //  both are left as they are, with the record that names them.
        match std::fs::symlink_metadata(target.as_path()) {
            Ok(found) if found.is_dir() => {}
            _ => continue,
        }
        // What:     why the repository does not serve this folder as a worktree, which is the
        //           sentence's plain reason, or nothing when it still does.
        // Why:      a worktree the repository still registers is one the queue and the
        //           service still act on, and this step would only say what they say better.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let reason: string; { const served = registeredWorktree(commonDir, target); if (served.ok) continue; reason = served.reason; }
        // ```
        let reason: String = match registered_worktree(common_dir, target.as_path()) {
            Ok(_served) => continue,
            Err(reason) => reason,
        };
        let (names, more): (Vec<String>, bool) = a_folders_first_names(target.as_path());
        let _line: String = a_removal_that_did_not_finish_left_a_folder_report(
            common_dir,
            target.as_path(),
            reason.as_str(),
            names.as_slice(),
            more,
        );
        // What:     whether this command is the one that took the record, which is the one that prints.
        // Why:      the sentence is said once: a record another command removed is a sentence
        //           that command already printed, and a record that cannot be removed stays
        //           for the command that can.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { rmSync(record); said.push(line); } catch { /* the next command says it */ }
        // ```
        match std::fs::remove_file(record.as_path()) {
            // The arm the control is red on: the record is taken and the sentence is not made.
            Ok(()) => {},
            Err(_kept_for_the_next_command) => {}
        }
    }
    return said;
}

/// Controls of the folder a failed removal left stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_a_folder_a_failed_removal_left_tests.rs"]
mod tests;
