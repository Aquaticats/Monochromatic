//! What:
//!  The commit service's entry for settling proof-refused clones whose worktree is gone,
//!  over this machine's own pool seam.
//! Why:
//!  The service runs on its own schedule with nobody watching,
//!  so a proof failure writes the notice a person reads on their next command,
//!  and each ending returns one line for the service's own log.
//!  No settling clone means no device open.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = settleTheLiveProofRefusedClones(commonDir);
//! ```

use super::settling_proof_refused_clone_steps::{
    SettledCloneEnd,
    proof_refused_slots_whose_worktree_is_gone,
};
use super::settling_proof_refused_clones::settle_proof_refused_clones_with_the_worktree_gone;
use super::the_live_settling_clone_pool::TheLiveSettlingClonePool;
/// Import the removal of the second copies adds handed over.
/// What:
///     `settle_left_over_comparison_clones` removes them and answers a line for each.
/// Why:
///     The same service pass removes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleLeftOverComparisonClones } from './add_proof_left_over_comparison_clone';
/// ```
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_left_over_comparison_clone::settle_left_over_comparison_clones;
/// Import the sweep of notices whose settling has ended.
/// What:
///     `end_the_notices_of_ended_settlings` removes them.
/// Why:
///     The service pass is one of the two places that reads the notices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endTheNoticesOfEndedSettlings } from './settling-clone-notices';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::settling_clone_notices::end_the_notices_of_ended_settlings;
use std::path::Path;
/// Import the look through the clones adds set aside.
/// What:
///     `settle_the_given_up_clones` takes them one at a time.
/// Why:
///     The service pass is where they are removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleTheGivenUpClones } from './settling_given_up_clones';
/// ```
use super::settling_given_up_clones::settle_the_given_up_clones;
/// Import the clones adds set aside.
/// What:
///     `given_up_clones` lists them.
/// Why:
///     A repository with none opens no device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { givenUpClones } from './given_up_clone_records';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::given_up_clones;

/// What:
///  Settle the live proof-refused clones of one repository
///  and answer the lines the service logs.
/// Why:
///  A repository with no such slot pays one listing and no device open,
///  and a device that cannot be opened is one line rather than silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = settleTheLiveProofRefusedClones(commonDir);
/// ```
pub fn settle_the_live_proof_refused_clones(common_dir: &Path) -> Vec<String> {
    // The second copies adds handed over go first: each keeps a snapshot of the checkout standing.
    let mut lines: Vec<String> = settle_left_over_comparison_clones(common_dir);
    lines.extend(settle_the_clones_of_gone_worktrees(common_dir));
    lines.extend(look_through_the_given_up_clones(common_dir));
    return lines;
}

/// What:
///     The live pass over the clones adds set aside;
///     a repository with none opens no device.
/// Why:
///     Each of them was set aside for this service to look through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = lookThroughTheGivenUpClones(commonDir);
/// ```
fn look_through_the_given_up_clones(common_dir: &Path) -> Vec<String> {
    if given_up_clones(common_dir).is_empty() {
        return Vec::new();
    }
    // `match` takes the opened pool or the reason it did not open.
    let pool: TheLiveSettlingClonePool = match TheLiveSettlingClonePool::open() {
        Ok(pool) => pool,
        Err(said) => {
            return vec![format!(
                "the set-aside clones could not be looked through because the pool could not be opened ({said})"
            )];
        }
    };
    return settle_the_given_up_clones(common_dir, &pool);
}

/// The settle of the proof-refused clones whose worktree is gone.
fn settle_the_clones_of_gone_worktrees(common_dir: &Path) -> Vec<String> {
    // A settling another route ended takes its notice with it, also when no clone is left to settle.
    end_the_notices_of_ended_settlings(common_dir);
    let slots: Vec<String> = match proof_refused_slots_whose_worktree_is_gone(common_dir) {
        Ok(slots) => slots,
        Err(said) => {
            return vec![format!(
                "the proof-refused settling clones could not be listed ({said})"
            )];
        }
    };
    if slots.is_empty() {
        return Vec::new();
    }
    let pool: TheLiveSettlingClonePool = match TheLiveSettlingClonePool::open() {
        Ok(pool) => pool,
        Err(said) => {
            return vec![format!(
                "the proof-refused settling clones could not be settled because the pool could not be opened ({said})"
            )];
        }
    };
    let ends: Vec<SettledCloneEnd> =
        match settle_proof_refused_clones_with_the_worktree_gone(common_dir, &pool) {
            Ok(ends) => ends,
            Err(said) => {
                return vec![format!(
                    "the proof-refused settling clones could not be settled ({said})"
                )];
            }
        };
    let mut lines: Vec<String> = Vec::new();
    for end in ends {
        match end {
            SettledCloneEnd::Settled {
                slot,
                snapshots,
            } => {
                lines.push(format!(
                    "settled the proof-refused clone of the gone worktree `{slot}` and destroyed {snapshots} of its own snapshots"
                ));
            }
            SettledCloneEnd::LeftInSettling {
                slot,
                reason,
            } => {
                lines.push(format!(
                    "left the proof-refused clone of `{slot}` in settling and recorded its one notice: {reason}"
                ));
            }
            SettledCloneEnd::Refused {
                slot,
                reason,
            } => {
                lines.push(format!(
                    "the proof-refused clone of `{slot}` was not settled ({reason})"
                ));
            }
        }
    }
    return lines;
}
