//! What:
//! The dry-run judgement of the whole-folder step:
//! every folder is judged without claiming anything into the trash or deleting anything.
//! Why:
//! A dry run previews what the rule would remove,
//! counts old folders and,
//! while room stays short,
//! every young one,
//! and reads the same profile locks and process scan as a real pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function prepareDryRun(collection: FolderCollection, surveyed: Surveyed[], room: RoomBudget, ...): FolderCollection
//! ```
/// The claim attempt of one folder.
use super::candidate::{
    ClaimAttempt,
    ClaimCandidateRequest,
    claim_candidate,
};
/// The folder age reading.
use super::folder_age::FolderReading;
/// The kept and skipped outcomes shared with the real phase.
use super::outcome_helpers::{
    keep_from_age_error,
    skip_outcome,
};
/// The free-space budget.
use super::space_rule::RoomBudget;
/// One surveyed folder and its age reading.
use super::survey::Surveyed;
/// The verdict and keep types.
use super::verdicts::{
    FolderCollection,
    FolderKeepCause,
    FolderKeepReason,
    FolderOutcome,
    FolderVerdict,
    count_collection,
};
/// The guard environment.
use crate::lean_guard::GuardEnvironment;
/// The deadline.
use crate::lean_identity::Deadline;
/// The process scan.
use crate::lean_proc_scan::ScanReport;
/// What:
///     `UnreadTable` says the process table was not read whole.
/// Why:
///     The dry run hands the scan's answer,
///     report or refusal,
///     to the same judgement as a real run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type UnreadTable } from '../lean-proc-scan.ts'
/// ```
use crate::lean_proc_scan::UnreadTable;
/// The path types.
use std::path::Path;

/// What:
/// `pub(super) fn prepare_dry_run(...)` judges every folder without setting any aside or deleting any.
/// Why:
/// The dry run is synchronous and prints its counts at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function prepareDryRun(collection, surveyed, room, ageBarSeconds, now, environment, scan, trash, deadline): FolderCollection { ... }
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn prepare_dry_run(
    mut collection: FolderCollection,
    surveyed: &[Surveyed],
    room: &mut RoomBudget,
    age_bar_seconds: i64,
    now: i64,
    environment: &GuardEnvironment,
    scan: &Result<ScanReport, UnreadTable>,
    trash: &Path,
    deadline: &Deadline,
) -> FolderCollection {
    let mut outcomes: Vec<Option<FolderOutcome>> = surveyed
        .iter()
        .map(|entry| {
            return Some(skip_outcome(
                &entry.folder,
                String::from("the deadline passed before this folder was judged"),
            ));
        })
        .collect();
    let mut serial: u64 = 0;
    for (slot, entry) in surveyed.iter().enumerate() {
        if deadline.passed() {
            collection.cut = true;
            break;
        }
        let reading: &FolderReading = match &entry.reading {
            Ok(found) => found,
            Err(error) => {
                outcomes[slot] = Some(keep_from_age_error(&entry.folder, error));
                continue;
            }
        };
        let age: i64 = now.saturating_sub(reading.newest_seconds);
        // A folder of a gone workspace goes as an old one does, without asking about room.
        let older: bool = age > age_bar_seconds || entry.gone_folder.is_some();
        let below: Option<bool> = if older {
            Some(false)
        } else {
            room.below_bound()
        };
        if !older && below != Some(true) {
            let suffix: &str = if below.is_none() {
                "; free room could not be read, so no folder was removed for room"
            } else {
                ""
            };
            outcomes[slot] = Some(FolderOutcome {
                folder: entry.folder.clone(),
                verdict: FolderVerdict::Keep(FolderKeepReason {
                    cause: FolderKeepCause::WithinADay,
                    why: format!(
                        "its newest fixed timestamp was {age} s ago, within the {age_bar_seconds} s bar, and free room is enough{suffix}"
                    ),
                }),
            });
            continue;
        }
        serial += 1;
        match claim_candidate(ClaimCandidateRequest {
            folder: &entry.folder,
            surveyed_newest: reading.newest_seconds,
            age_bar_seconds,
            now,
            environment,
            scan,
            room_below: !older,
            gone_folder: entry.gone_folder.as_deref(),
            dry_run: true,
            trash,
            serial,
            deadline,
        }) {
            ClaimAttempt::Removed {
                reason,
                claim: None,
            } => {
                outcomes[slot] = Some(FolderOutcome {
                    folder: entry.folder.clone(),
                    verdict: FolderVerdict::Removed {
                        reason,
                        bytes: 0,
                    },
                });
            }
            ClaimAttempt::Removed {
                reason: _,
                claim: Some(_),
            } => {
                outcomes[slot] = Some(skip_outcome(
                    &entry.folder,
                    String::from("a dry run claimed a folder into the trash"),
                ));
            }
            ClaimAttempt::Kept {
                reason,
            } => {
                outcomes[slot] = Some(FolderOutcome {
                    folder: entry.folder.clone(),
                    verdict: FolderVerdict::Keep(reason),
                });
            }
            ClaimAttempt::Skipped {
                why,
            } => {
                outcomes[slot] = Some(skip_outcome(&entry.folder, why));
            }
            ClaimAttempt::Cut => {
                collection.cut = true;
                outcomes[slot] = Some(skip_outcome(
                    &entry.folder,
                    String::from("the deadline passed before this folder was judged"),
                ));
                break;
            }
        }
    }
    collection.outcomes = outcomes.into_iter().flatten().collect();
    collection.free_after = room.effective_free();
    collection.counted_removed_bytes = room.credited();
    count_collection(&mut collection);
    return collection;
}
