//! What:
//!  The names the plan recorded settled by their GUIDs against the live inventory:
//!  the new own snapshots the clone's history holds,
//!  the amended plan a new own snapshot takes,
//!  and the one line each settlement appends.
//! Why:
//!  A snapshot ends only when no live snapshot carries its recorded GUID,
//!  never from a missing name alone,
//!  because a name may be absent and then present again
//!  and a reused name holds another object
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The absence rule,
//! object by object").
//!  The amended-plan rule submits a newly created own snapshot by the wrapper and keeps every earlier line,
//!  and history at or below the clone's own transaction group is transferred from the origin,
//!  which no removal of a clone destroys.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! settleTheRecordedNames(plan, live);
//! const added = theNewOwnSnapshots(plan, live);
//! amendThePlan(plan, added);
//! ```

use super::removal_reads::the_second_of_a_pair;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::{
    DestructionPlan,
    PlanAttempt,
    PlanSnapshot,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::SnapshotOutcome;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::{
    RemovalStop,
    WhatBecameOfTheClone,
};
use std::path::Path;

/// What:
///  Every name the plan has not settled,
///  judged by the live inventory:
///  absent by GUID is `destroyed`,
///  live with its recorded GUID and group is `intact`,
///  and a live GUID with another group refuses.
/// Why:
///  The three answers are the design's own,
///  and the third is permanent:
///  a live snapshot carrying the recorded GUID in another transaction group is another object,
///  and no wrapper command replaces an outcome with a guess.
///
/// # Throws
/// A snapshot whose recorded GUID answers with another group,
/// or a line the plan's merge rule refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = settleTheRecordedNames(plan, live, 'standing');
/// ```
fn a_plan_line_or_its_stop<T>(
    result: Result<
        T,
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_refusal::PlanRefusal,
    >,
    what_became_of_the_clone: WhatBecameOfTheClone,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(value) => Ok(value),
        Err(refusal) => Err(RemovalStop::ThePlanCouldNotHoldTheAnswer {
            slot: None,
            path: std::path::PathBuf::new(),
            said: refusal.message(Path::new("the plan")),
            what_became_of_the_clone,
        }),
    };
}

pub fn settle_the_recorded_names(
    plan: &mut DestructionPlan,
    live: &[LiveObject],
    what_became_of_the_clone: WhatBecameOfTheClone,
) -> Result<Vec<String>, RemovalStop> {
    let named: Vec<PlanSnapshot> = plan.named_snapshots();
    let mut settled: Vec<String> = Vec::new();
    for snapshot in named {
        let destroyed: bool = match plan.current_state(snapshot.name.as_str()) {
            Some(held) => held.outcome == SnapshotOutcome::Destroyed,
            None => false,
        };
        if destroyed {
            continue;
        }
        let mut found: Option<&LiveObject> = None;
        for object in live.iter() {
            if object.guid == snapshot.guid {
                found = Some(object);
                break;
            }
        }
        let Some(live_found) = found else {
            push_a_line(
                plan,
                &snapshot,
                SnapshotOutcome::Destroyed,
                None,
                what_became_of_the_clone,
            )?;
            settled.push(snapshot.name.clone());
            continue;
        };
        let own_name: &str = snapshot
            .name
            .rsplit_once('@')
            .map_or(snapshot.name.as_str(), the_second_of_a_pair);
        if live_found.createtxg != snapshot.createtxg || live_found.name != own_name {
            return Err(RemovalStop::ASnapshotIsNotTheRecordedOne {
                snapshot: snapshot.name.clone(),
                recorded_guid: snapshot.guid.file_name(),
                recorded_txg: snapshot.createtxg,
                live_txg: live_found.createtxg,
                live_name: format!("{}@{}", live_found.owning_dataset, live_found.name),
            });
        }
        push_a_line(
            plan,
            &snapshot,
            SnapshotOutcome::Intact,
            None,
            what_became_of_the_clone,
        )?;
    }
    return Ok(settled);
}

/// What:
///  The live snapshots of the clone the plan does not name,
///  as the amended plan's new lines:
///  the clone's own history,
/// verified by its transaction group.
/// Why:
///  The proposal's amended-plan rule submits a newly created own snapshot by the wrapper and keeps every earlier line,
///  and history at or below the clone's own group is transferred from the origin,
///  which no removal of a clone destroys.
///
/// # Throws
/// A live snapshot that is not the clone's own history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const added = theNewOwnSnapshots(plan, live);
/// ```
pub fn the_new_own_snapshots(
    plan: &DestructionPlan,
    live: &[LiveObject],
) -> Result<Vec<PlanSnapshot>, RemovalStop> {
    let mut added: Vec<PlanSnapshot> = Vec::new();
    for object in live {
        if plan
            .current_state(&format!("{}@{}", object.owning_dataset, object.name))
            .is_some()
        {
            continue;
        }
        let mut already_named: bool = false;
        for held in plan.named_snapshots().iter() {
            if held.guid == object.guid {
                already_named = true;
                break;
            }
        }
        if already_named {
            continue;
        }
        if object.createtxg <= plan.facts.clone_createtxg {
            return Err(RemovalStop::TransferredHistory {
                clone: plan.facts.clone_dataset.clone(),
                snapshot: object.full_name(),
                createtxg: object.createtxg,
                clone_createtxg: plan.facts.clone_createtxg,
            });
        }
        added.push(PlanSnapshot {
            name: object.full_name(),
            guid: object.guid,
            createtxg: object.createtxg,
        });
    }
    return Ok(added);
}

/// What:
///  The plan with one `planned` line at attempt `0` for each new own snapshot,
///  and the earlier lines kept.
/// Why:
///  The amended record is one rewrite with every earlier tuple and its outcome kept,
///  so a person reading it still sees what the earlier attempts did.
///
/// # Throws
/// A line the plan's merge rule refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// amendThePlan(plan, added);
/// ```
pub fn amend_the_plan(
    plan: &mut DestructionPlan,
    added: &[PlanSnapshot],
    what_became_of_the_clone: WhatBecameOfTheClone,
) -> Result<(), RemovalStop> {
    for snapshot in added {
        let mut existing: Option<&PlanAttempt> = None;
        for line in plan.attempts.iter() {
            if line.snapshot.guid == snapshot.guid {
                existing = Some(line);
                break;
            }
        }
        let Some(planned_line) = existing else {
            let line: PlanAttempt = PlanAttempt {
                snapshot: snapshot.clone(),
                attempt: 0,
                outcome: SnapshotOutcome::Planned,
                errno: None,
            };
            a_plan_line_or_its_stop(plan.record_line(line), what_became_of_the_clone)?;
            continue;
        };
        if planned_line.snapshot.name != snapshot.name {
            return Err(RemovalStop::ASnapshotIsNotTheRecordedOne {
                snapshot: snapshot.name.clone(),
                recorded_guid: planned_line.snapshot.guid.file_name(),
                recorded_txg: planned_line.snapshot.createtxg,
                live_txg: snapshot.createtxg,
                live_name: snapshot.name.clone(),
            });
        }
    }
    return Ok(());
}

/// What:
///  One line appended at one name's next attempt.
/// Why:
///  The merge rule reads a name's highest attempt,
///  so a settlement is a new line and never an edit of an old one.
///
/// # Throws
/// A duplicate attempt or a line after a `destroyed` one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plan.recordLine({ snapshot, attempt: next(name), outcome });
/// ```
pub fn push_a_line(
    plan: &mut DestructionPlan,
    snapshot: &PlanSnapshot,
    outcome: SnapshotOutcome,
    errno: Option<u32>,
    what_became_of_the_clone: WhatBecameOfTheClone,
) -> Result<(), RemovalStop> {
    let attempt: u64 = match plan.current_state(snapshot.name.as_str()) {
        Some(held) => held.attempt + 1,
        None => 1,
    };
    let line: PlanAttempt = PlanAttempt {
        snapshot: snapshot.clone(),
        attempt,
        outcome,
        errno,
    };
    return a_plan_line_or_its_stop(plan.record_line(line), what_became_of_the_clone);
}
