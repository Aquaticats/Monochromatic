//! What:
//! The free-room rule of the whole-folder step:
//! while room is below the bound,
//! take the least-recently-built young folders next,
//! one batch of them,
//! set them aside one by one,
//! remove the batch with several workers,
//! then read the room again before taking another batch.
//! Why:
//! Room exists only once a removal has run,
//! so the rule reads the room budget only after deleting the folders it set aside,
//! and removes nothing for room while the room is enough or cannot be read.
//! Thousands of folders can have to go in one run,
//! so their deletions run side by side.
//! Young folders are judged and claimed oldest first and one at a time;
//! a folder a lock or a readable process keeps stays and the next oldest is tried.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function applyRoomRule(state: JobState): void
//! ```
/// The one-folder claim attempt.
use super::candidate::{
    ClaimAttempt,
    ClaimCandidateRequest,
    claim_candidate,
};
/// How many folders one batch holds.
use super::deletion_workers::worker_count;
/// The deletion of a batch of claims and the record of each outcome.
use super::job_report::delete_and_record;
/// The job state and its pending claim type.
use super::removal_job::{
    JobState,
    PendingClaim,
    YoungCandidate,
};
/// The verdict and keep types.
use super::verdicts::{
    FolderKeepCause,
    FolderKeepReason,
    FolderOutcome,
    FolderVerdict,
};
/// The process scan taken again before a young folder is claimed.
use crate::lean_proc_scan::scan_processes;

/// What:
/// `fn keep_remaining(state, remaining, suffix)` marks the untouched young folders as kept while room is enough.
/// Why:
/// One place writes the within-a-day reason so every untouched folder says the same thing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepRemaining(state: JobState, remaining: YoungCandidate[], suffix: string): void { for (const c of remaining) { const age = state.now - c.newestSeconds; state.outcomes[c.slot] = { folder: c.folder, verdict: { keep: { cause: 'within-a-day', why: `its newest fixed timestamp was ${age} s ago, within the ${state.ageBarSeconds} s bar, and free room is enough${suffix}` } } }; } }
/// ```
fn keep_remaining(
    state: &mut JobState,
    remaining: &[YoungCandidate],
    suffix: &str,
) {
    for candidate in remaining {
        let age: i64 = state.now.saturating_sub(candidate.newest_seconds);
        state.outcomes[candidate.slot] = Some(FolderOutcome {
            folder: candidate.folder.clone(),
            verdict: FolderVerdict::Keep(FolderKeepReason {
                cause: FolderKeepCause::WithinADay,
                why: format!(
                    "its newest fixed timestamp was {age} s ago, within the {} s bar, and free room is enough{suffix}",
                    state.age_bar_seconds
                ),
            }),
        });
    }
}

/// What:
/// `fn skip_remaining(state, remaining, why)` marks young folders the deadline or a cut never reached.
/// Why:
/// Those folders stay in the build base and the next run judges them again;
/// none is counted removed or kept by a rule this pass did not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipRemaining(state: JobState, remaining: YoungCandidate[], why: string): void { for (const c of remaining) state.outcomes[c.slot] = { folder: c.folder, verdict: { skip: why } }; }
/// ```
fn skip_remaining(
    state: &mut JobState,
    remaining: &[YoungCandidate],
    why: &str,
) {
    for candidate in remaining {
        state.outcomes[candidate.slot] = Some(FolderOutcome {
            folder: candidate.folder.clone(),
            verdict: FolderVerdict::Skip(String::from(why)),
        });
    }
}

/// What:
/// `fn claim_next_batch(state, young, next, batch) -> Option<&'static str>` claims young folders into `batch`,
/// oldest first,
/// until it holds one folder for every deletion worker or no young folder is left.
/// `&mut` lends a value to be changed:
/// `next` is the place of the next folder to judge and `batch` collects the claims.
/// `Option<&'static str>` is "a text fixed in the program,
/// or nothing":
/// the reason the deadline gave for stopping,
/// or nothing when it did not stop.
/// Why:
/// The deletions are what takes long,
/// so several claimed folders are deleted at once,
/// while the judging stays one folder after the other:
/// each folder gets its own reading of the process table right before its own claim,
/// and a younger folder is claimed only after every older one was judged.
/// A folder that stays does not take a place in the batch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function claimNextBatch(state: JobState, young: YoungCandidate[], next: { index: number }, batch: PendingClaim[]): string | undefined
/// ```
fn claim_next_batch(
    state: &mut JobState,
    young: &[YoungCandidate],
    next: &mut usize,
    batch: &mut Vec<PendingClaim>,
) -> Option<&'static str> {
    // What: `worker_count` answers how many deletion workers this many folders get; `*next` reads the place `next` points at.
    // Why: a batch of this size keeps every worker busy and removes at most this many folders less one beyond what room needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const size = workerCount(young.length - next.index)
    // ```
    let size: usize = worker_count(young.len() - *next);
    while batch.len() < size && *next < young.len() {
        let base_path: &std::path::Path = state.base.as_path();
        let Some(scan) = scan_processes(
            &state.environment.proc_root,
            &[base_path],
            &[],
            state.environment.own_pid,
            &state.deadline,
        ) else {
            // What: `Some(..)` is the "there is a reason" variant.
            // Why: an unfinished reading of the process table claims nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'the deadline passed while ...'
            // ```
            return Some(
                "the deadline passed while the process table was scanned before the room rule",
            );
        };
        let candidate: &YoungCandidate = &young[*next];
        state.serial += 1;
        let outcome: FolderVerdict = match claim_candidate(ClaimCandidateRequest {
            folder: &candidate.folder,
            surveyed_newest: candidate.newest_seconds,
            age_bar_seconds: state.age_bar_seconds,
            now: state.now,
            environment: &state.environment,
            scan: &scan,
            room_below: true,
            gone_folder: None,
            dry_run: false,
            trash: &state.trash,
            serial: state.serial,
            deadline: &state.deadline,
        }) {
            ClaimAttempt::Removed {
                reason: _,
                claim: Some(claim),
            } => {
                state.collection.set_aside += 1;
                batch.push(PendingClaim {
                    slot: candidate.slot,
                    claim,
                });
                *next += 1;
                continue;
            }
            ClaimAttempt::Removed {
                reason: _,
                claim: None,
            } => FolderVerdict::Skip(String::from("the folder was not claimed into the trash")),
            ClaimAttempt::Kept {
                reason,
            } => FolderVerdict::Keep(reason),
            ClaimAttempt::Skipped {
                why,
            } => FolderVerdict::Skip(why),
            ClaimAttempt::Cut => {
                return Some("the deadline passed before the room rule reached it");
            }
        };
        state.outcomes[candidate.slot] = Some(FolderOutcome {
            folder: candidate.folder.clone(),
            verdict: outcome,
        });
        *next += 1;
    }
    // What: `None` is the "nothing" variant, returned as the last line.
    // Why: the deadline did not stop the claiming.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined
    // ```
    return None;
}

/// What:
/// `pub(super) fn apply_room_rule(state: &mut JobState)` removes the least-recently-built young folders,
/// a batch at a time,
/// until room is restored.
/// Why:
/// Room is read again only after the whole previous batch has been deleted and counted,
/// so the rule removes at most one batch less one folder beyond what room needed:
/// with eight workers,
/// seven folders.
/// A batch the deadline reached is deleted as far as it was started;
/// the rest of its claims stay in the trash for the next run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function applyRoomRule(state: JobState): void { const young = state.young.splice(0); let index = 0; while (index < young.length) { if (deadline.passed()) return skip(young.slice(index)); const below = state.room.belowBound(); if (below !== true) return keep(young.slice(index)); const batch = []; const stopped = claimNextBatch(state, young, index, batch); deleteAndRecord(state, batch); if (stopped || state.cut) return skip(young.slice(index)); } }
/// ```
pub(super) fn apply_room_rule(state: &mut JobState) {
    let young: Vec<YoungCandidate> = std::mem::take(&mut state.young);
    let mut index: usize = 0;
    while index < young.len() {
        if state.deadline.passed() {
            state.cut = true;
            skip_remaining(
                state,
                &young[index..],
                "the deadline passed before the room rule reached it",
            );
            return;
        }
        let below: Option<bool> = state.room.below_bound();
        if below == Some(false) {
            keep_remaining(state, &young[index..], "");
            return;
        }
        if below.is_none() {
            keep_remaining(
                state,
                &young[index..],
                "; free room could not be read, so no folder was removed for room",
            );
            return;
        }
        let mut batch: Vec<PendingClaim> = Vec::new();
        let stopped: Option<&'static str> = claim_next_batch(state, &young, &mut index, &mut batch);
        delete_and_record(state, &batch);
        // What: `if let Some(why) = stopped` runs only when there is a reason, and names it `why`.
        // Why: the claiming itself met the deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stopped !== undefined) { ... }
        // ```
        if let Some(why) = stopped {
            state.cut = true;
            skip_remaining(state, &young[index..], why);
            return;
        }
        if state.cut {
            skip_remaining(
                state,
                &young[index..],
                "the deadline passed before the room rule reached it",
            );
            return;
        }
    }
}
