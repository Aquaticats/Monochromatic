//! What:
//! The background removal job of the whole-folder step:
//! it finishes claims left in the trash by an earlier run,
//! deletes this pass's old folders in the order they were set aside,
//! then applies the free-room rule to the remaining young folders,
//! and stops starting deletions once the run's deadline passes.
//! Why:
//! Setting a folder aside in the trash is quick;
//! deleting thousands of folders takes hours.
//! The job runs while Podman and the other steps of the run go on,
//! counts disk bytes as deleted only when a deletion has actually run,
//! and leaves unstarted claims in the trash for the next run rather than counting them done.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class FolderRemovalJob { finish(): FolderJobResult }
//! export function startRemovalJob(state: JobState): FolderRemovalJob
//! ```

/// Paths.
use std::path::PathBuf;
/// The thread handle.
use std::thread::JoinHandle;

/// The verdict types and counts.
use super::verdicts::{
    FolderCollection,
    FolderOutcome,
    FolderVerdict,
};
/// The outcome and final report writers.
use super::job_report::{
    finalize_job,
    record_claim,
};
/// The claim record of a folder set aside by this pass.
use super::removal_guard::ClaimedFolder;
/// The deletion workers and their results.
use super::deletion_workers::{
    ClaimDeleter,
    DeletionResult,
    OrderedItem,
    delete_ordered,
};
/// The free-space budget.
use super::space_rule::RoomBudget;
/// The guard environment.
use crate::lean_guard::GuardEnvironment;
/// The deadline.
use crate::lean_identity::Deadline;
/// The claim identity.
use crate::lean_removal::ClaimIdentity;
/// The removal types and log lines.
use crate::lean_removal::{
    TrashSweep,
    emit_sweep,
};

/// One young folder waiting for the free-room rule.
#[derive(Clone, Debug)]
pub(super) struct YoungCandidate {
    /// Its slot in the outcome list.
    pub(super) slot: usize,
    /// Its path.
    pub(super) folder: PathBuf,
    /// Its newest fixed timestamp.
    pub(super) newest_seconds: i64,
}

/// One old folder set aside by the fast phase and waiting for its deletion.
#[derive(Clone, Debug)]
pub(super) struct PendingClaim {
    /// Its slot in the outcome list.
    pub(super) slot: usize,
    /// The claim.
    pub(super) claim: ClaimedFolder,
}

/// One claim left in the trash by an earlier run.
#[derive(Clone, Debug)]
pub(super) struct TrashEntry {
    /// Its path in the trash.
    pub(super) path: PathBuf,
    /// The identity its name records.
    pub(super) identity: ClaimIdentity,
}

/// Everything the background thread needs.
pub(super) struct JobState {
    /// Survey-time collection,
    /// whose outcome list is filled here.
    pub(super) collection: FolderCollection,
    /// One outcome slot per surveyed folder.
    pub(super) outcomes: Vec<Option<FolderOutcome>>,
    /// Removal log lines emitted as the job runs.
    pub(super) log: Vec<String>,
    /// The trash directory on the same file system.
    pub(super) trash: PathBuf,
    /// The host build base,
    /// for a fresh process scan.
    pub(super) base: PathBuf,
    /// The process and lock environment.
    pub(super) environment: GuardEnvironment,
    /// The pass's corrected clock.
    pub(super) now: i64,
    /// The age bar.
    pub(super) age_bar_seconds: i64,
    /// The run's deadline.
    pub(super) deadline: Deadline,
    /// Disk bytes deleted so far and the first free reading.
    pub(super) room: RoomBudget,
    /// The deletion primitive.
    pub(super) deleter: ClaimDeleter,
    /// Old folders set aside by this pass in age order.
    pub(super) old_claims: Vec<PendingClaim>,
    /// Claims an earlier run left in the trash,
    /// deleted first.
    pub(super) existing_trash: Vec<TrashEntry>,
    /// Trash entries whose names record no judgement and are left alone.
    pub(super) trash_left: Vec<PathBuf>,
    /// Young folders in age order.
    pub(super) young: Vec<YoungCandidate>,
    /// The next serial number for a claim.
    pub(super) serial: u64,
    /// Whether the deadline stopped the job.
    pub(super) cut: bool,
}

/// What one background job answers when it ends.
pub struct FolderJobResult {
    /// The final collection with every outcome and count.
    pub collection: FolderCollection,
    /// Every line the job emitted on standard error.
    pub log: Vec<String>,
}

/// What:
/// The handle one started removal job returns.
/// Why:
/// The run continues with its other mechanisms while this job deletes in the background.
pub struct FolderRemovalJob {
    /// The background coordinator.
    handle: JoinHandle<FolderJobResult>,
}

/// What:
/// The fast phase's summary and the background job it started,
/// when any.
/// Why:
/// The early summary lets the run go on to Podman first;
/// the job's final collection is printed when the run joins it.
pub struct StartedFolders {
    /// Counts known after the fast phase.
    pub early: FolderCollection,
    /// The background removal job,
    /// absent in a dry run or when the deadline stopped the fast phase.
    pub job: Option<FolderRemovalJob>,
}

/// What:
/// `pub(super) fn spawn_removal_job(state: JobState) -> FolderRemovalJob` starts the background job.
/// Why:
/// One place spawns the named coordinator thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const spawnRemovalJob = (state: JobState): FolderRemovalJob => new FolderRemovalJob(threads.spawn(() => finishJob(state)))
/// ```
pub(super) fn spawn_removal_job(state: JobState) -> FolderRemovalJob {
    // What: `#[cfg(test)]` keeps this line in test builds only,
    // where it copies the times a control stated on this thread.
    // Why: stated times belong to one thread,
    // and the room rule reads folder times on the new one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stated = snapshot()
    // ```
    #[cfg(test)]
    let stated = crate::lean_identity::age_times::snapshot();
    let handle: JoinHandle<FolderJobResult> = std::thread::Builder::new()
        .name(String::from("cargo-shadow-folder-removal"))
        .spawn(move || {
            // What: in a test build,
            // state the same times again on this thread.
            // Why: so the job reads what the control stated.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [path, times] of stated) stateTheTimes(path, times)
            // ```
            #[cfg(test)]
            for (path, times) in stated {
                crate::lean_identity::age_times::state_the_times(&path, times);
            }
            return finish_job(state);
        })
        .expect("the folder removal thread starts");
    return FolderRemovalJob {
        handle,
    };
}

/// What a removal job does with its own state.
impl FolderRemovalJob {
    /// What:
    /// `pub fn finish(self) -> FolderJobResult` waits for the background coordinator and answers its final collection.
    /// Why:
    /// The run joins the job at its end,
    /// after the other mechanisms have had their turn.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): FolderJobResult { return this.handle.join() }
    /// ```
    pub fn finish(self) -> FolderJobResult {
        return match self.handle.join() {
            Ok(result) => result,
            Err(_) => FolderJobResult {
                collection: FolderCollection {
                    cut: true,
                    ..FolderCollection::default()
                },
                log: vec![String::from(
                    "the background folder removal stopped unexpectedly; what it did not remove stays in the trash for the next run",
                )],
            },
        };
    }
}

/// What:
/// `fn finish_job(state: JobState) -> FolderJobResult` runs the background work in order.
/// Why:
/// Earlier trash is emptied first,
/// then old folders in set-aside order,
/// then the free-room rule,
/// all stopping at the deadline without counting unstarted claims removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishJob(state: JobState): FolderJobResult { deleteEarlierTrash(state); if (!state.cut) deleteOldClaims(state); if (!state.cut) applyRoomRule(state); return finalize(state); }
/// ```
fn finish_job(mut state: JobState) -> FolderJobResult {
    delete_earlier_trash(&mut state);
    if state.cut {
        mark_old_claims_left(&mut state);
        skip_young(&mut state);
    } else {
        delete_old_claims(&mut state);
        if !state.cut {
            super::room_pressure::apply_room_rule(&mut state);
        } else {
            skip_young(&mut state);
        }
    }
    return finalize_job(state);
}

/// What:
/// `fn mark_old_claims_left(state: &mut JobState)` marks old claims the deadline stopped before deletion.
/// Why:
/// Their trash claims wait for the next run and are not counted removed.
fn mark_old_claims_left(state: &mut JobState) {
    for pending in &state.old_claims {
        if state.outcomes[pending.slot].as_ref().is_some_and(|outcome| {
            return matches!(outcome.verdict, FolderVerdict::LeftInTrash { .. });
        }) {
            continue;
        }
        state.outcomes[pending.slot] = Some(FolderOutcome {
            folder: pending.claim.folder.clone(),
            verdict: FolderVerdict::LeftInTrash {
                reason: pending.claim.reason,
                why: String::from(
                    "the run's deadline passed before its removal started; the claim stays in the trash for the next run",
                ),
            },
        });
    }
}

/// What:
/// `fn skip_young(state: &mut JobState)` marks young folders the deadline stopped before the room rule.
/// Why:
/// They stay in the build base for the next run and are not counted removed.
fn skip_young(state: &mut JobState) {
    for candidate in &state.young {
        state.outcomes[candidate.slot] = Some(FolderOutcome {
            folder: candidate.folder.clone(),
            verdict: FolderVerdict::Skip(String::from(
                "the deadline passed before the room rule reached it",
            )),
        });
    }
}

/// What:
/// `fn delete_earlier_trash(state: &mut JobState)` finishes claims a stopped run left in the trash before this pass's claims.
/// Why:
/// The next run empties the trash first,
/// and a refusal or partial removal is named without stopping the others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteEarlierTrash(state: JobState): void { const items = state.existingTrash.map((entry) => ({ path: entry.path, identity: entry.identity })); const results = deleteOrdered(items, state.deleter, state.deadline); ... }
/// ```
fn delete_earlier_trash(state: &mut JobState) {
    let items: Vec<OrderedItem> = state
        .existing_trash
        .iter()
        .map(|entry| {
            return OrderedItem {
                path: entry.path.clone(),
                identity: entry.identity,
            };
        })
        .collect();
    let results: Vec<DeletionResult> = delete_ordered(&items, &state.deleter, &state.deadline);
    let mut sweep: TrashSweep = TrashSweep {
        left: state
            .trash_left
            .iter()
            .map(|path| return path.display().to_string())
            .collect(),
        ..TrashSweep::default()
    };
    for (entry, result) in state.existing_trash.iter().zip(results) {
        match result {
            DeletionResult::Removed { deleted } => {
                sweep.bytes += deleted.bytes;
                sweep.modes_added.extend(deleted.modes_added);
                sweep.deleted.push(entry.path.display().to_string());
            }
            DeletionResult::PartlyRemoved { mut deleted } => {
                sweep.bytes += deleted.bytes;
                sweep.modes_added.append(&mut deleted.modes_added);
                sweep.failures.push(
                    crate::lean_removal::Refusal::PartlyRemoved {
                        path: entry.path.clone(),
                        deleted,
                    }
                    .to_string(),
                );
            }
            DeletionResult::Gone => {}
            DeletionResult::Refused { reason } => sweep.failures.push(reason),
            DeletionResult::NotStarted => sweep.cut = true,
        }
    }
    state.room.credit(sweep.bytes);
    emit_sweep(&sweep, &state.trash, &mut state.log);
    if sweep.cut {
        state.cut = true;
    }
}

/// What:
/// `fn delete_old_claims(state: &mut JobState)` deletes the old folders set aside by this pass,
/// oldest first.
/// Why:
/// Every folder older than a day goes whatever room is left;
/// an unstarted claim stays in the trash and is not counted removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteOldClaims(state: JobState): void { const items = state.oldClaims.map((pending) => ({ path: pending.claim.claimed, identity: pending.claim.identity })); const results = deleteOrdered(items, state.deleter, state.deadline); ... }
/// ```
fn delete_old_claims(state: &mut JobState) {
    let items: Vec<OrderedItem> = state
        .old_claims
        .iter()
        .map(|pending| {
            return OrderedItem {
                path: pending.claim.claimed.clone(),
                identity: pending.claim.identity,
            };
        })
        .collect();
    let results: Vec<DeletionResult> = delete_ordered(&items, &state.deleter, &state.deadline);
    let old_claims: Vec<PendingClaim> = std::mem::take(&mut state.old_claims);
    for (pending, result) in old_claims.iter().zip(results) {
        record_claim(state, pending, result);
    }
}
