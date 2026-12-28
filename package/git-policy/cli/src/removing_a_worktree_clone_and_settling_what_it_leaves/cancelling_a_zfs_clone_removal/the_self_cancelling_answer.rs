//! What:
//!  The account's answer to a removal that a holder stopped:
//!  one `mount` request,
//!  its verified answer,
//!  the staged folder's settlement and the plan's one action.
//! Why:
//!  The removal order may not name this folder,
//!  and this folder already reads the order's records,
//!  so the answer is here and the order asks it through
//!  `removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam`
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
//!  Every write is the one the design gives a cancellation:
//!  the intent first,
//!  because a standing `unmount` request must not be acted on again,
//!  and the plan last,
//!  so a kill between any two steps leaves a state the next command settles
//!  (`doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md`,
//!  "The cancelling sequence's own states").
//!  The binding is read again here rather than carried across the seam:
//!  every deciding read of this route is repeated under the claim,
//!  and the removal holds that claim while it asks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cancelled = theSelfCancellingAnswer().cancelTheRemoval(stopped);
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_cancelled_removal::{
    TheSelfCancellation,
    WhereItStopped,
    the_removal_cancels_itself,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_reversing_request::LiveTheMountRequest;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_staged_state::LiveTheStagedFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::read_the_recorded_binding;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::{
    LiveRemovalReads,
    RemovalPoolReads,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::{
    TheCancellationFailed,
    TheCancelledRemoval,
    TheRemovalCancelling,
    TheStopPoint,
    TheStoppedRemoval,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::passwd_home_of;
use std::path::PathBuf;

/// What:
///  The release's answer to a removal that stopped at a holder.
/// Why:
///  It holds nothing:
///  everything it writes is decided by the records the removal names,
///  so one value serves every stop point of every removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = new TheSelfCancellingAnswer();
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TheSelfCancellingAnswer;

/// What the design's stop point is called in this folder's own words.
fn where_it_stopped(stop: TheStopPoint) -> WhereItStopped {
    return match stop {
        TheStopPoint::InStaging => WhereItStopped::InStaging,
        TheStopPoint::AtTheRootScan => WhereItStopped::AtTheRootScan,
        TheStopPoint::AtTheUnmount => WhereItStopped::AtTheUnmount,
        TheStopPoint::AfterTheUnmount => WhereItStopped::AfterTheUnmount,
        TheStopPoint::ByAScanBeforeADelete => WhereItStopped::ByAScanBeforeADelete,
        TheStopPoint::AtTheHeadDestroy => WhereItStopped::AtTheHeadDestroy,
    };
}

/// The GUID the pool answers for the clone's name now.
///
/// # Errors
/// The pool could not be asked,
/// or no dataset has that name.
fn the_guid_the_name_answers(name: &str) -> Result<String, String> {
    let reads: LiveRemovalReads = LiveRemovalReads::open()?;
    return Ok(reads.identity(name)?.stats.dds_guid.to_string());
}

/// Why no mount request can bring the recorded clone back:
/// its name answers another GUID,
/// so nobody can answer a request under the recorded one.
/// A read that failed proves nothing about the clone,
/// so the way back is then asked for as ever.
fn another_clone_has_the_name(
    name: &str,
    recorded: &str,
    live: &Result<String, String>,
) -> Option<String> {
    return match live {
        Ok(found) if found != recorded => Some(format!(
            "the clone name `{name}` answers GUID `{found}` and the record holds `{recorded}`"
        )),
        _ => None,
    };
}

impl TheRemovalCancelling for TheSelfCancellingAnswer {
    fn cancel_the_removal(
        &self,
        request: &TheStoppedRemoval<'_>,
    ) -> Result<TheCancelledRemoval, TheCancellationFailed> {
        let recorded = match read_the_recorded_binding(request.common_dir, request.slot) {
            Ok(recorded) => recorded,
            Err(stop) => {
                return Err(TheCancellationFailed {
                    sentence: stop.message(),
                });
            }
        };
        let name: &str = recorded.clone_dataset.as_str();
        if let Some(reason) = another_clone_has_the_name(
            name,
            recorded.clone_guid.file_name().as_str(),
            &the_guid_the_name_answers(name),
        ) {
            let stands: String = if request.destroyed.is_empty() {
                String::from("no snapshot was destroyed, and the plan is the removal's record")
            } else {
                format!(
                    "the destroyed snapshots stand as the plan records them: {}",
                    request.destroyed.join(", ")
                )
            };
            return Err(TheCancellationFailed {
                sentence: format!(
                    "the removal could not take its own `unmount` request back: {reason}. No `mount` request was written and no answer was waited for. What stands: {stands}."
                ),
            });
        }
        let home: PathBuf = match passwd_home_of(unsafe { libc::geteuid() }) {
            Ok(home) => home,
            Err(refusal) => {
                return Err(TheCancellationFailed {
                    sentence: format!(
                        "this account's home could not be read ({}), so the staged folder cannot be settled.",
                        refusal.message()
                    ),
                });
            }
        };
        let mount_request = match LiveTheMountRequest::open(
            request.common_dir,
            recorded.clone_dataset.as_str(),
            recorded.clone_guid,
        ) {
            Ok(mount_request) => mount_request,
            Err(refusal) => {
                return Err(TheCancellationFailed {
                    sentence: refusal.message(),
                });
            }
        };
        let staged: LiveTheStagedFolder<'_> = LiveTheStagedFolder {
            home: home.as_path(),
            common_dir: request.common_dir,
        };
        let done = match the_removal_cancels_itself(&TheSelfCancellation {
            common_dir: request.common_dir,
            recorded: &recorded,
            slot_path: recorded.slot_path.as_path(),
            plan: request.plan,
            destroyed: request.destroyed,
            stop: where_it_stopped(request.stop),
            holders: request.holders,
            mount_request: &mount_request,
            staged: &staged,
        }) {
            Ok(done) => done,
            Err(refusal) => {
                return Err(TheCancellationFailed {
                    sentence: refusal.message(),
                });
            }
        };
        return Ok(TheCancelledRemoval {
            lines: done.lines(),
            code: done.exit_code(),
        });
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_self_cancelling_answer_tests.rs"]
mod tests;
