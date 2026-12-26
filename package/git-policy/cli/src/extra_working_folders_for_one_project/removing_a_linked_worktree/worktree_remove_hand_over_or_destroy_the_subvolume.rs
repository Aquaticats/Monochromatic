//! What:
//!  The destroy of one worktree's subvolume:
//!  the record written before anything is destroyed,
//!  the hand-over to the commit service when it can take the subvolume,
//!  the kernel's destroy here when it cannot,
//!  and the marker that says the files left the path.
//! Why:
//!  A command killed between the destroy and the removal of the registration leaves a state the next command can finish
//!  instead of one only `git worktree prune` could,
//!  and a subvolume the service can take costs the person one rename and no kernel delete.
//!  It is its own file because `worktree_remove_when_every_condition_holds.rs` was at the crate's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordAndHandOverOrDestroyTheSubvolume(operations, request, held, registration, target, recordedDeletions): boolean // or outcome
//! ```

use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::RemoveOperations;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::{
    RemoveRequest,
    TAG,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::{
    forget_destroy,
    record_destroy,
    record_destroyed,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_takes_its_pending_deletions::{
    VolumesBelow,
    take_the_pending_deletions_below,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_reports::pending_deletion_report;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_around::go_around;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
use std::path::Path;

/// What:
///  Record that this subvolume is about to be destroyed,
///  hand it to the commit service or destroy it here,
///  and write the marker that says its files left the path.
/// Why:
///  The marker lets a later command finish a removal a kill cut short,
///  and a failed kernel destroy is answered with the removal around a volume that appeared below the tree or the
///  ending that leaves the recorded deletions to Git.
///  `Ok(marked)` means the destroy is recorded and the caller finishes the registration;
///  `Err(outcome)` is the ending this removal returns at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordAndHandOverOrDestroyTheSubvolume(
///   operations: RemoveOperations,
///   request: RemoveRequest,
///   held: Held,
///   registration: Registration,
///   target: string,
///   recordedDeletions: string | undefined,
/// ): boolean // throws an outcome
/// ```
pub(crate) fn record_and_hand_over_or_destroy_the_subvolume(
    operations: &dyn RemoveOperations,
    request: &RemoveRequest<'_>,
    held: &Held,
    registration: &Registration,
    target: &Path,
    recorded_deletions: Option<String>,
) -> Result<bool, RemoveOutcome> {
    // What: `if let Err(reason)` writes the destroy record before the kernel call and runs the block only on failure.
    // Why:  a command killed between the destroy and the removal of the registration leaves a state the next command can
    //  finish instead of one only `git worktree prune` could,
    //  and a record that cannot be written costs that finish and nothing else, so the destruction goes on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failed = recordDestroy(request.commonDir, registration.id, held.adminIdentity, target);
    // if (failed !== undefined) warn(TAG, `... ${failed}`);
    // ```
    if let Err(reason) = record_destroy(
        request.common_dir,
        registration.id.as_os_str(),
        &held.admin_identity,
        target,
    ) {
        warn(TAG, format!("the destroy of {} is not recorded, so a command that dies before its registration is removed leaves it to `git worktree prune`: {reason}", target.display()).as_str());
    }
    // What: `marked` says the record already says the files left this path, so the last write can be skipped.
    // Why:  the kernel call is next and nothing marks it afterwards, and a directory renamed away needs the marker too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let marked = false;
    // ```
    let mut marked: bool = false;
    // What: `match operations.hand_over(..)` tries the service's rename first and runs the kernel destroy in the `Err` arm.
    // Why:  the service's own call deletes the subvolume later, so the person waits for one rename and no kernel delete.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { handOver(...); debug(TAG, `...recorded for the service's delete`); }
    // catch (why) { debug(TAG, `... destroyed here`); ... }
    // ```
    match operations.hand_over(
        request.context,
        request.common_dir,
        held,
        target,
        registration.id.as_os_str(),
    ) {
        // What: `Ok(())` is the hand-over the service accepted.
        // Why:  the subvolume is recorded for the service's delete and this removal writes the marker below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // debug(TAG, `the subvolume of ${target} is recorded for the service's delete`);
        // ```
        Ok(()) => debug(
            TAG,
            format!(
                "the subvolume of {} is recorded for the service's delete",
                target.display()
            )
            .as_str(),
        ),
        // What: `Err(why)` is the hand-over this removal cannot make, so the kernel destroys the subvolume here.
        // Why:  the person then waits for the kernel call this removal makes itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (why) { debug(TAG, `${why}; the subvolume of ${target} is destroyed here`); ... }
        // ```
        Err(why) => {
            debug(
                TAG,
                format!(
                    "{why}; the subvolume of {} is destroyed here",
                    target.display()
                )
                .as_str(),
            );
            // The kernel call is next and nothing marks it afterwards, so the record says now that the files leave this path:
            // a command killed inside the call leaves a marked record whose path is gone, which the next command finishes,
            // while a path that is still there is dropped with nothing changed (a review finding, F4).
            record_destroyed(request.common_dir, registration.id.as_os_str());
            marked = true;
            // What: `if let Err(error)` runs the kernel destroy and enters the block only when it failed.
            // Why:  a destroy that returned has left the files off the path, so only a refusal needs another look.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const failed = operations.destroy(held);
            // if (failed !== undefined) { ... }
            // ```
            if let Err(error) = operations.destroy(held) {
                debug(TAG, format!("the subvolume of {} was not destroyed ({error}); the tree is looked at again", target.display()).as_str());
                forget_destroy(request.common_dir, registration.id.as_os_str());
                // The destroy ran after the walk, and the two are not one step: a worktree added below this one since the
                // walk is what makes the kernel refuse the call (`ENOTEMPTY`), and Git's own removal would unlink that
                // worktree's files. A volume the tree holds now is gone around, and anything else is Git's, which is what
                // it was before this proof existed.
                match take_the_pending_deletions_below(request.common_dir, held, target) {
                    // What: `Ok(VolumesBelow::Foreign(_found))` means a volume this removal did not make stands below.
                    // Why:  Git's own removal would unlink a nested worktree's files, so the removal goes around it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return failWith(goAround(request, held, registration));
                    // ```
                    Ok(VolumesBelow::Foreign(_found)) => {
                        return Err(go_around(request, held, registration));
                    }
                    // What: `Err(reason)` is the unreadable tree that made the pending deletion scan fail.
                    // Why:  the person reads its report, and the ending is the refusal that reports it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const report = pendingDeletionReport(target, reason);
                    // debug(TAG, report);
                    // return failWith(refused(report));
                    // ```
                    Err(reason) => {
                        let report: String = pending_deletion_report(target, reason.as_str());
                        debug(TAG, report.as_str());
                        return Err(RemoveOutcome::Refused(report));
                    }
                    // What: `Ok(VolumesBelow::Clear | VolumesBelow::Unreadable(_))` is a tree with nothing to go around.
                    // Why:  the removal then leaves the recorded deletions to Git as its ending says.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // // nothing to go around
                    // ```
                    Ok(VolumesBelow::Clear | VolumesBelow::Unreadable(_)) => {}
                }
                // What: `Some(recorded_deletions)` wraps the recorded entries in the ending that leaves them to Git.
                // Why:  the failed kernel destroy changed nothing, so Git decides what happens to the tree.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return failWith(leftToGitAfterRecording(recordedDeletions));
                // ```
                return Err(RemoveOutcome::LeftToGitAfterRecording(recorded_deletions));
            }
        }
    }
    // Either the kernel call returned or the directory was renamed away, so the record now proves the files are gone from the
    // path the person named; only that proof lets a later command remove the registration.
    if !marked {
        record_destroyed(request.common_dir, registration.id.as_os_str());
    }
    // What: `Ok(marked)` answers whether the record was already marked before this last write.
    // Why:  the caller hands that answer to the ending of a finished removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return marked;
    // ```
    return Ok(marked);
}
