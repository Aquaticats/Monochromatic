//! What:
//! The free-room rule of the whole-folder step:
//! while room is below the bound,
//! take the least-recently-built young folder next,
//! set it aside,
//! remove it,
//! then read the room again before taking another.
//! Why:
//! Room exists only once a removal has run,
//! so the rule reads the room budget only after deleting the folder it set aside,
//! and removes nothing for room while the room is enough or cannot be read.
//! Young folders are taken oldest first and one at a time;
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
/// The deletion worker for the one young folder taken next.
use super::deletion_workers::{
    DeletionResult,
    OrderedItem,
    delete_ordered,
};
/// The job state and its pending claim type.
use super::removal_job::{
    JobState,
    PendingClaim,
    YoungCandidate,
};
/// The outcome recorder of one claim.
use super::job_report::record_claim;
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
/// `pub(super) fn apply_room_rule(state: &mut JobState)` removes the least-recently-built young folders until room is restored.
/// Why:
/// Room is read only after the previous removal has actually run,
/// and the oldest build is set aside before any younger one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function applyRoomRule(state: JobState): void { const young = state.young.splice(0); for (let index = 0; index < young.length; index += 1) { if (deadline.passed()) { state.cut = true; skipRemaining(state, young.slice(index), 'the deadline passed before the room rule reached it'); return; } const below = state.room.belowBound(); if (below === false) { keepRemaining(state, young.slice(index), ''); return; } if (below === undefined) { keepRemaining(state, young.slice(index), '; free room could not be read, so no folder was removed for room'); return; } const scan = scanProcesses(...); if (scan === undefined) { state.cut = true; skipRemaining(...); return; } ... } }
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
        let base_path: &std::path::Path = state.base.as_path();
        let scan = match scan_processes(
            &state.environment.proc_root,
            &[base_path],
            &[],
            state.environment.own_pid,
            &state.deadline,
        ) {
            Some(found) => found,
            None => {
                state.cut = true;
                skip_remaining(
                    state,
                    &young[index..],
                    "the deadline passed while the process table was scanned before the room rule",
                );
                return;
            }
        };
        let candidate: &YoungCandidate = &young[index];
        state.serial += 1;
        match claim_candidate(ClaimCandidateRequest {
            folder: &candidate.folder,
            surveyed_newest: candidate.newest_seconds,
            age_bar_seconds: state.age_bar_seconds,
            now: state.now,
            environment: &state.environment,
            scan: &scan,
            room_below: true,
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
                let pending: PendingClaim = PendingClaim {
                    slot: candidate.slot,
                    claim,
                };
                let item: OrderedItem = OrderedItem {
                    path: pending.claim.claimed.clone(),
                    identity: pending.claim.identity,
                };
                let result: DeletionResult =
                    delete_ordered(std::slice::from_ref(&item), &state.deleter, &state.deadline)
                        .into_iter()
                        .next()
                        .unwrap_or(DeletionResult::NotStarted);
                record_claim(state, &pending, result);
                if state.cut {
                    skip_remaining(
                        state,
                        &young[index + 1..],
                        "the deadline passed before the room rule reached it",
                    );
                    return;
                }
            }
            ClaimAttempt::Removed {
                reason: _,
                claim: None,
            } => {
                state.outcomes[candidate.slot] = Some(FolderOutcome {
                    folder: candidate.folder.clone(),
                    verdict: FolderVerdict::Skip(String::from(
                        "the folder was not claimed into the trash",
                    )),
                });
            }
            ClaimAttempt::Kept { reason } => {
                state.outcomes[candidate.slot] = Some(FolderOutcome {
                    folder: candidate.folder.clone(),
                    verdict: FolderVerdict::Keep(reason),
                });
            }
            ClaimAttempt::Skipped { why } => {
                state.outcomes[candidate.slot] = Some(FolderOutcome {
                    folder: candidate.folder.clone(),
                    verdict: FolderVerdict::Skip(why),
                });
            }
            ClaimAttempt::Cut => {
                state.cut = true;
                skip_remaining(
                    state,
                    &young[index..],
                    "the deadline passed before the room rule reached it",
                );
                return;
            }
        }
        index += 1;
    }
}
