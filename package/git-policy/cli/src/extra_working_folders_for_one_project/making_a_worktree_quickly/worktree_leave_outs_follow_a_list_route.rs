//! What:
//!  The route that follows the newest usable kept leave-out list to this add's own snapshot,
//!  or answers the walk when a list cannot serve or asking costs too long.
//! Why:
//!  The kept list an earlier add wrote beside its slot's record spares this add the full walk,
//!  and the pool and snapshot tree are asked through the shapes the folder's types file holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const followed = followAnEarlierList({ home, to, pool, tree, elapsedMs });
//! ```

use super::worktree_leave_outs_follow_a_list::{
    EarlierListPool,
    Followed,
    LISTS_READ_AT_MOST,
    LISTS_TRIED_AT_MOST,
    the_earlier_snapshot_that_stands,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::DifferenceWork;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::{
    tracked_dirs_digest,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::{
    KeptList,
    LEAVE_OUT_RULES_VERSION,
    read_kept_list,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    SnapshotIdentity,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::AskingClock;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_changes::{
    asking_budget_ms,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::{
    DifferenceRefusal,
    DiffRecord,
    PoolDifference,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_change_records::{
    changes_from_pool_records_until,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_candidates::{
    Candidate,
    candidate_lists,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_from_kept_list_and_changes::{
    leave_outs_from_kept_list_and_changes,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_changes_reconciler::{
    LeaveOutAnswer,
    TreeOfTheSnapshot,
};
use std::collections::HashSet;
use std::path::Path;

/// Follow the newest usable kept list in `home` to this add's own snapshot,
/// or answer the walk with the reason and cost.
pub(crate) fn follow_an_earlier_list(
    home: &Path,
    to: SnapshotIdentity,
    to_name: &str,
    tracked: &HashSet<Vec<u8>>,
    prune: Prune,
    tree: &mut dyn TreeOfTheSnapshot,
    pool: &mut dyn EarlierListPool,
    elapsed_ms: &mut dyn AskingClock,
    now_seconds: u64,
) -> Followed {
    let candidates: Vec<Candidate> = match candidate_lists(home) {
        Ok(found) => found,
        Err(reason) => {
            return Followed {
                answer: LeaveOutAnswer::Walk(reason),
                way: "walk",
                list_slot: None,
                list_age_ms: None,
                pool_work: DifferenceWork::default(),
                asking_ms: elapsed_ms.millis(),
                note: None,
            };
        }
    };
    let add_digest: u64 = tracked_dirs_digest(tracked);
    let mut read: usize = 0;
    let mut tried: usize = 0;
    let mut last_reason: String =
        String::from("no kept leave-out list stands in the record folder");
    for candidate in candidates {
        if read >= LISTS_READ_AT_MOST {
            last_reason = format!(
                "the first {read} kept leave-out lists could not serve this add: {last_reason}"
            );
            break;
        }
        read += 1;
        let list: KeptList = match read_kept_list(candidate.path.as_path()) {
            Ok(found) => found,
            Err(reason) => {
                last_reason = format!(
                    "the kept list in {} cannot be read ({reason})",
                    candidate.path.display()
                );
                continue;
            }
        };
        if list.rules_version != LEAVE_OUT_RULES_VERSION {
            last_reason = format!(
                "the kept list in {} follows rules version {} where this wrapper applies {}",
                candidate.path.display(),
                list.rules_version,
                LEAVE_OUT_RULES_VERSION
            );
            continue;
        }
        if list.snapshot != candidate.snapshot {
            last_reason = format!(
                "the kept list in {} names snapshot {} at transaction group {} where its file name names another",
                candidate.path.display(),
                list.snapshot.guid,
                list.snapshot.creation_txg
            );
            continue;
        }
        if list.tracked_dirs_digest != add_digest {
            last_reason = format!(
                "the kept list in {} was made with a different set of tracked folders",
                candidate.path.display()
            );
            continue;
        }
        if tried >= LISTS_TRIED_AT_MOST {
            last_reason = format!(
                "the first {tried} kept leave-out lists could not serve this add: {last_reason}"
            );
            break;
        }
        tried += 1;
        let earlier_name: String = match the_earlier_snapshot_that_stands(pool, &candidate, &list) {
            Ok(name) => name,
            Err(reason) => {
                last_reason = reason;
                continue;
            }
        };
        let age_ms: u64 = now_seconds
            .saturating_sub(list.walked_at_seconds)
            .saturating_mul(1_000);
        let allowed_ms: u64 = asking_budget_ms(list.walk_ms);
        if elapsed_ms.millis() >= allowed_ms {
            let reason: String = if allowed_ms == 0 {
                format!(
                    "a full search is quicker here: the walk that made the kept list in {} took only {} ms, too little to give the pool a share of its time to ask in",
                    candidate.path.display(),
                    list.walk_ms
                )
            } else {
                format!(
                    "the time spent asking the pool passed {allowed_ms} ms, the share of the walk's time the kept list in {} recorded",
                    candidate.path.display()
                )
            };
            return Followed {
                answer: LeaveOutAnswer::Walk(reason),
                way: "walk",
                list_slot: Some(candidate.slot),
                list_age_ms: Some(age_ms),
                pool_work: DifferenceWork::default(),
                asking_ms: elapsed_ms.millis(),
                note: None,
            };
        }
        let (records, work): (Vec<DiffRecord>, DifferenceWork) = match pool
            .difference_records(earlier_name.as_str(), to_name)
        {
            Ok(found) => found,
            Err(DifferenceRefusal::PermissionDenied(said)) => {
                return Followed {
                    answer: LeaveOutAnswer::Walk(format!(
                        "the account may not ask the pool for the difference between the snapshots ({said})"
                    )),
                    way: "walk",
                    list_slot: Some(candidate.slot),
                    list_age_ms: Some(age_ms),
                    pool_work: DifferenceWork::default(),
                    asking_ms: elapsed_ms.millis(),
                    note: Some(format!(
                        "the account may not ask the pool for the difference (Operation not permitted), so the walk ran; grant it with `zfs allow -d -u <account> diff <the checkout's dataset>`"
                    )),
                };
            }
            Err(DifferenceRefusal::Other(said)) => {
                return Followed {
                    answer: LeaveOutAnswer::Walk(format!(
                        "the pool could not answer the difference for the kept list in {} ({said})",
                        candidate.path.display()
                    )),
                    way: "walk",
                    list_slot: Some(candidate.slot),
                    list_age_ms: Some(age_ms),
                    pool_work: DifferenceWork::default(),
                    asking_ms: elapsed_ms.millis(),
                    note: Some(format!(
                        "the pool could not answer the difference ({said}), so the walk ran"
                    )),
                };
            }
        };
        let pool_difference: PoolDifference = changes_from_pool_records_until(
            records.as_slice(),
            work,
            Some(allowed_ms),
            elapsed_ms,
            pool,
        );
        let asking_ms: u64 = elapsed_ms.millis();
        match pool_difference {
            PoolDifference::Walk {
                work: walk_work,
                reason,
            } => {
                return Followed {
                    answer: LeaveOutAnswer::Walk(reason),
                    way: "walk",
                    list_slot: Some(candidate.slot),
                    list_age_ms: Some(age_ms),
                    pool_work: walk_work,
                    asking_ms,
                    note: None,
                };
            }
            PoolDifference::Changes {
                snapshot: difference,
            } => {
                let pool_work: DifferenceWork = difference.work;
                let answer: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
                    &list,
                    list.snapshot,
                    to,
                    difference.changes.as_slice(),
                    false,
                    tracked,
                    prune,
                    tree,
                );
                if matches!(answer, LeaveOutAnswer::FromList(_)) {
                    // The pool answered the difference and the tree reads may have asked it too,
                    // so ask again whether the earlier snapshot still stands before trusting the list.
                    // A snapshot destroyed meanwhile then ends in the walk instead of a list built from stale answers.
                    match pool.snapshot_that_stands(candidate.slot.as_str(), list.snapshot) {
                        Ok(Some(_still_there)) => {}
                        Ok(None) => {
                            return Followed {
                                answer: LeaveOutAnswer::Walk(format!(
                                    "the snapshot {} at transaction group {} of the kept list in {} no longer stands after asking the pool",
                                    list.snapshot.guid,
                                    list.snapshot.creation_txg,
                                    candidate.path.display()
                                )),
                                way: "walk",
                                list_slot: Some(candidate.slot),
                                list_age_ms: Some(age_ms),
                                pool_work,
                                asking_ms,
                                note: None,
                            };
                        }
                        Err(reason) => {
                            return Followed {
                                answer: LeaveOutAnswer::Walk(format!(
                                    "the snapshot of the kept list in {} cannot be checked again after asking the pool ({reason})",
                                    candidate.path.display()
                                )),
                                way: "walk",
                                list_slot: Some(candidate.slot),
                                list_age_ms: Some(age_ms),
                                pool_work,
                                asking_ms,
                                note: None,
                            };
                        }
                    }
                }
                let way: &'static str = match answer {
                    LeaveOutAnswer::FromList(_) => "list",
                    LeaveOutAnswer::Walk(_) => "walk",
                };
                return Followed {
                    answer,
                    way,
                    list_slot: Some(candidate.slot),
                    list_age_ms: Some(age_ms),
                    pool_work,
                    asking_ms,
                    note: None,
                };
            }
        }
    }
    return Followed {
        answer: LeaveOutAnswer::Walk(last_reason),
        way: "walk",
        list_slot: None,
        list_age_ms: None,
        pool_work: DifferenceWork::default(),
        asking_ms: elapsed_ms.millis(),
        note: None,
    };
}
