//! What:
//!  The one act a forced removal of a clone the wrapper could not prove does about the snapshot that clone was made from:
//!  after the clone's head goes,
//!  the snapshot the clone's own `origin` property named is destroyed,
//!  on whatever dataset of the pool it stands,
//!  when no other clone depends on it.
//! Why:
//!  The owner answered on 2026-11-28 that two forces destroy that snapshot too (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "Two forces destroy the origin snapshot of a clone the wrapper could not prove"):
//!  after the clone's destroy,
//!  "the removal destroys the snapshot the clone's origin property named,
//!  when no other clone depends on it",
//!  and the same day's later answer widened it to "any origin,
//!  wherever it is" (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "Two forces destroy the origin snapshot wherever it stands"):
//!  "on whatever dataset of the pool it stands".
//!  The owner chose it knowing what it costs:
//!  "a snapshot is destroyed without proof that the wrapper made it",
//!  so a clone a person made by hand from a snapshot of their own,
//!  another repository's or their own data,
//!  loses that snapshot for good.
//!  The name is the plan's,
//!  which the live proof read from the clone's own `origin` property before the destroy,
//!  and never the name the add's record holds,
//!  which is about another object when a name was reused.
//!  The act writes no origin cleanup record:
//!  that record is the add's own word about a snapshot it made,
//!  and this run has no such word,
//!  so a snapshot a dependant keeps and a request the pool refuses are named in the report and left for a person,
//!  and the removal still ends as a removal of the slot.
//!  The one count that stops the act before any request is the pool's own clone count,
//!  read after the clone went:
//!  a snapshot another clone is still made from reports it and is not asked for.
//!  A snapshot a person holds a reference on is not counted here and stands too,
//!  because the kernel refuses its destroy with `EBUSY` and the refusal is reported;
//!  and a snapshot another writer marked never reaches this act,
//!  because the removal's own deferred-origin check refuses that origin before its first snapshot request (`src/worktree_removal_deferred_origin_check/`).
//!  The one request names one snapshot and carries no `defer` key.
//!
//!  In TS you'd write (pseudocode):
//! ```ts
//! const origin = theOriginOfACloneThePoolDidNotProve(input, plan);
//! console.log(origin.line);
//! ```

/// The line one destroyed snapshot prints,
///  which is the same sentence the origin cleanup's own attempt writes.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_lines::line_of_a_destruction;
/// The reason a snapshot stood,
///  in the words the package's refusals use.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
/// The plan,
///  whose facts name the snapshot this run destroys.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
/// The seams one whole removal drives.
use super::origin_cleanup_attempt::an_errno_number;
use super::removal_reads::the_second_of_a_pair;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
/// One live object of a listing.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject;
/// What the report says the origin act did.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::OriginCleanupDone;
/// Every way a removal stops.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
/// The snapshot's own reply,
///  which carries the pool's clone count.
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;

/// What:
///  The act that destroys the one snapshot the destroyed clone's `origin` property named.
/// Why:
///  The removal's own origin cleanup runs on a record this run does not have,
///  so the act is its own and answers a report line for every way it ends:
///  a snapshot the pool no longer holds,
///  one another clone is still made from,
///  one whose live reply does not match the plan,
///  a request the pool refused,
///  and a destroy whose absence proof holds.
///  Nothing here stops the removal:
///  the registration and the slot's records still go,
///  which is what the owner's answer asks for.
///
///  In TS you'd write (pseudocode):
/// ```ts
/// const origin = theOriginOfACloneThePoolDidNotProve(input, plan);
/// ```
pub(crate) fn the_origin_of_a_clone_the_pool_did_not_prove(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
) -> OriginCleanupDone {
    let snapshot: String = plan.facts.origin_snapshot.clone();
    let Some(pool) = plan
        .facts
        .origin_dataset
        .split('/')
        .next()
        .filter(a_named_pool_part)
    else {
        return left_standing(
            snapshot.as_str(),
            BlockReason::Unproved,
            String::from(
                "the origin dataset's name fixes no pool, so no request can carry the snapshot",
            ),
        );
    };
    let identity: Box<DatasetIdentity> = match the_live_snapshot(input, plan) {
        TheLiveSnapshotsAnswer::Absent => {
            return OriginCleanupDone::UnprovedClonesOrigin {
                snapshot: snapshot.clone(),
                stood: None,
                line: line_of_a_snapshot_already_gone(snapshot.as_str()),
            };
        }
        TheLiveSnapshotsAnswer::Unproved {
            said,
        } => {
            return left_standing(snapshot.as_str(), BlockReason::Unproved, said);
        }
        TheLiveSnapshotsAnswer::Live {
            identity,
        } => identity,
    };
    // What: the pool's own clone count decides whether another clone still depends on the snapshot.
    // Why: the union's `dds_num_clones` is the number of clones made from a snapshot, so a read taken
    //  after this clone went reports zero only when nothing else is made from it
    //  (`doc/planning/cli-git-zfs-deferred-destroy-checks-design.md`, F9).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (identity.stats.dds_num_clones !== 0) leaveItStanding();
    // ```
    let clones: u64 = identity.stats.dds_num_clones;
    if clones != 0 {
        return left_standing(
            snapshot.as_str(),
            BlockReason::Dependency,
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::the_count_that_pins_it(
                clones,
            ),
        );
    }
    if let Err(error) = input.snapshots.destroy_snaps(pool, &[snapshot.as_str()]) {
        let errno: u32 = error.errno().and_then(an_errno_number).unwrap_or(0);
        return left_standing(
            snapshot.as_str(),
            BlockReason::Refused,
            format!("the pool refused the destroy with errno {errno} ({error})"),
        );
    }
    return match the_live_snapshot(input, plan) {
        TheLiveSnapshotsAnswer::Absent => OriginCleanupDone::UnprovedClonesOrigin {
            snapshot: snapshot.clone(),
            stood: None,
            line: line_of_a_destruction(snapshot.as_str()),
        },
        TheLiveSnapshotsAnswer::Live {
            ..
        } => left_standing(
            snapshot.as_str(),
            BlockReason::Refused,
            String::from("the destroy answered success and the snapshot is still listed"),
        ),
        TheLiveSnapshotsAnswer::Unproved {
            said,
        } => left_standing(snapshot.as_str(), BlockReason::Unproved, said),
    };
}

/// What:
///  What one look at the origin dataset's snapshots found about the plan's snapshot.
/// Why:
///  The three answers lead three ways:
///  absent ends the act with nothing destroyed,
///  live goes on to the pool's count,
///  and unproved destroys nothing.
///  The absence is read from the dataset's own listing and the GUID,
///  because a request that names a snapshot which does not exist is silently ignored and a name alone would let a person's `zfs destroy` and a recreated snapshot pass for the one the plan holds (`doc/planning/cli-git-zfs-origin-cleanup-record-design.md`,
///  "What proves the origin's identity and lineage later").
///
///  In TS you'd write (pseudocode):
/// ```ts
/// const answer = theLiveSnapshot(input, plan);
/// ```
fn the_live_snapshot(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
) -> TheLiveSnapshotsAnswer {
    let listed: Vec<LiveObject> = match input.reads.snapshots_of(
        plan.facts.origin_dataset.as_str(),
        plan.facts.origin_dataset_guid,
    ) {
        Ok(objects) => objects,
        Err(said) => {
            return TheLiveSnapshotsAnswer::Unproved {
                said: format!(
                    "the snapshots of `{}` could not be listed ({said})",
                    plan.facts.origin_dataset
                ),
            };
        }
    };
    for object in listed {
        if object.guid != plan.facts.origin_snapshot_guid {
            continue;
        }
        if object.name != the_own_name(plan.facts.origin_snapshot.as_str())
            || object.createtxg != plan.facts.origin_snapshot_createtxg
        {
            return TheLiveSnapshotsAnswer::Unproved {
                said: format!(
                    "the snapshot with the plan's GUID is named `{}` in transaction group {} and the plan holds `{}` in {}",
                    object.name,
                    object.createtxg,
                    plan.facts.origin_snapshot,
                    plan.facts.origin_snapshot_createtxg
                ),
            };
        }
        let full_name: String = object.full_name();
        return match input.reads.identity(full_name.as_str()) {
            Ok(identity) => TheLiveSnapshotsAnswer::Live {
                identity: Box::new(identity),
            },
            Err(said) => TheLiveSnapshotsAnswer::Unproved {
                said: format!("the snapshot `{full_name}` did not answer ({said})"),
            },
        };
    }
    return TheLiveSnapshotsAnswer::Absent;
}

/// What:
///  What one look at the origin dataset's snapshots answered.
/// Why:
///  The three answers are the three ways the act's readings end,
///  and each is a value so the absence proof after the request is the same reading.
///
///  In TS you'd write (pseudocode):
/// ```ts
/// type TheLiveSnapshotsAnswer = { kind: 'absent' } | { kind: 'live'; identity } | { kind: 'unproved'; said };
/// ```
enum TheLiveSnapshotsAnswer {
    /// No live snapshot of the origin dataset carries the plan's GUID.
    Absent,
    /// The plan's snapshot answers with its own name and group.
    Live {
        /// The snapshot's own reply,
        /// boxed so the enum stays small.
        identity: Box<DatasetIdentity>,
    },
    /// Something the look needs could not be read or did not match.
    Unproved {
        /// What the read answered.
        said: String,
    },
}

fn a_named_pool_part(first: &&str) -> bool {
    return !first.is_empty();
}

///  The own name of one full snapshot name,
///  which is what a listing reports for one of its dataset's objects.
fn the_own_name(full: &str) -> &str {
    return full
        .split_once('@')
        .map(the_second_of_a_pair)
        .unwrap_or(full);
}

/// What:
///  The answer for a snapshot this run left standing,
///  with the reason in the words the package's refusals use.
/// Why:
///  The report is the only trace of an act this run did not finish,
///  and the reason is the clause a person reads,
///  so the code and the sentence come from one place.
///
///  In TS you'd write (pseudocode):
/// ```ts
/// const done = { kind: 'unproved-clones-origin', snapshot, stood: reason, line };
/// ```
fn left_standing(
    snapshot: &str,
    reason: BlockReason,
    detail: String,
) -> OriginCleanupDone {
    return OriginCleanupDone::UnprovedClonesOrigin {
        snapshot: String::from(snapshot),
        stood: Some(reason),
        line: line_of_a_snapshot_this_run_left(snapshot, reason, detail.as_str()),
    };
}

/// What:
///  The line one snapshot this run left prints.
/// Why:
///  A person reads which snapshot stands,
///  why,
///  and that nothing of this route tries it again,
///  because this run wrote no record for it.
///
///  In TS you'd write (pseudocode):
/// ```ts
/// lineOfASnapshotThisRunLeft(name, reason, detail);
/// ```
fn line_of_a_snapshot_this_run_left(
    snapshot: &str,
    reason: BlockReason,
    detail: &str,
) -> String {
    return format!(
        "the snapshot `{snapshot}` the destroyed clone's origin property named is still there: {} ({detail}); two forces destroy that snapshot only when no other clone depends on it, this removal wrote no record that would try it again, and the checkout keeps it until a person destroys it.",
        reason.clause()
    );
}

/// What:
///  The line one snapshot that was already gone prints.
/// Why:
///  A removal that found no snapshot destroyed none,
///  and a person has to read that this is no destruction of this run.
///
///  In TS you'd write (pseudocode):
/// ```ts
/// lineOfASnapshotAlreadyGone(name);
/// ```
fn line_of_a_snapshot_already_gone(snapshot: &str) -> String {
    return format!(
        "the snapshot `{snapshot}` the destroyed clone's origin property named is not on the checkout, so this removal destroyed no snapshot of it; the checkout keeps every other snapshot it holds."
    );
}

/// What:
///  One stop after the origin act,
///  with the line that act printed ahead of it.
/// Why:
///  The report is written only by a removal that finishes,
///  so a run that destroyed a snapshot of the checkout and then stopped at its
///  settle or at its own records would otherwise lose the only line that says so,
///  and the plan's file names the snapshot and not its fate
///  (the shape issue 6672 fixed for the line that names both GUIDs).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw theActsOfForceBeforeTheStop([origin.line], stop);
/// ```
pub(crate) fn the_stop_carrying_the_origins_line(
    stop: RemovalStop,
    origin: &OriginCleanupDone,
) -> RemovalStop {
    let OriginCleanupDone::UnprovedClonesOrigin {
        line,
        ..
    } = origin
    else {
        return stop;
    };
    return RemovalStop::TheActsOfForceBeforeTheStop {
        lines: vec![line.clone()],
        then: Box::new(stop),
    };
}

/// What:
///  One result whose stop carries the origin cleanup's line.
pub(super) fn a_stop_carrying_the_origins_line_for<T>(
    result: Result<T, RemovalStop>,
    origin: &OriginCleanupDone,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(value) => Ok(value),
        Err(stop) => Err(the_stop_carrying_the_origins_line(stop, origin)),
    };
}

///  Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_origin_of_an_unproved_clone_tests.rs"]
mod tests;
