//! What:
//! The first step of `cargo-shadow lean run`:
//! it removes whole Cargo build folders of the host build base by their last build.
//! Why:
//! The owner decided on 2026-12-23 that a build folder goes whole once it was not built for a day,
//! whatever is known about its workspace;
//! that while free room is below 344 GiB
//! (or a quarter of a drive under four times that bound)
//! the least-recently-built folder goes next until room is restored;
//! and that a folder held by a Cargo build lock or used by a readable process stays at any age
//! (`doc/decision/owner-answers-of-2026-12-23-on-the-full-home-drive.md`,
//! "The cleanup of build folders has to be stronger").
//! The step judges each folder by a handful of `stat` calls and never reads a folder's contents;
//! it takes the profile locks without waiting,
//! checks readable process evidence,
//! renames a qualifying folder into one trash directory on the same file system,
//! releases the locks,
//! and deletes the claimed folder with several workers.
//! A killed run leaves claimed folders in that trash directory,
//! and the next run empties it first.
//! The free-room budget counts the disk blocks this step deleted as well as any larger observed reading,
//! so a file system that returns freed space late does not make the step keep removing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function collectBuildFolders(request: FolderCollectionRequest, log: string[]): FolderCollection
//! ```

/// Paths.
use std::path::{
    Path,
    PathBuf,
};

/// The listing's tree and its base.
use crate::lean_build_trees::Tree;
/// The guard environment and process scan.
use crate::lean_guard::GuardEnvironment;
use crate::lean_proc_scan::scan_processes;
/// The deadline.
use crate::lean_identity::Deadline;
/// The claim primitive and its deletion result text.
use crate::lean_removal::{
    TRASH_DIRECTORY_NAME,
    emit_sweep,
    modes_named,
};
/// The streaming log line.
use crate::lean_run_report::emit;

/// The age reader.
mod folder_age;
/// The one-folder lock,
/// check and claim.
mod candidate;
/// The deletion workers and parallel trash sweep.
mod deletion_workers;
/// The lock evidence and the atomic claim.
mod removal_guard;
/// The free-space bound and late-returning free-space accounting.
mod space_rule;
/// The verdicts and counts.
mod verdicts;

/// Re-exports what a folder's age reading answers.
pub use self::folder_age::{
    AgeUnknown,
    FolderReading,
    read_folder_age,
};
/// Re-exports the one-folder claim entry.
use self::candidate::{
    ClaimAttempt,
    ClaimCandidateRequest,
    claim_candidate,
};
/// Imports the deletion workers.
use self::deletion_workers::{
    ClaimDeletion,
    delete_claims,
    empty_trash_in_parallel,
};
/// Imports the locked claim record.
use self::removal_guard::ClaimedFolder;
/// Re-exports the free-room bound and budget.
pub use self::space_rule::{
    RoomBudget,
    free_room_bound,
};
/// Re-exports the verdicts,
/// keep causes and counts.
pub use self::verdicts::{
    FOLDER_KEEP_CAUSES,
    FolderCollection,
    FolderKeepCause,
    FolderKeepReason,
    FolderOutcome,
    FolderVerdict,
    RemovalReason,
    counted_by_cause,
};

/// What one pass over the build folders is given.
pub struct FolderCollectionRequest<'a> {
    /// The host build base,
    /// where the one trash directory sits.
    pub base: &'a Path,
    /// The base's trees.
    pub trees: &'a [Tree],
    /// The age after which every folder goes.
    pub age_bar_seconds: i64,
    /// The guard environment.
    pub environment: &'a GuardEnvironment,
    /// The pass's corrected clock.
    pub now: i64,
    /// The drive's total size,
    /// for the small-drive bound.
    pub drive_total_bytes: u64,
    /// The free-room reader,
    /// injected by tests.
    pub free_room: &'a mut dyn FnMut() -> Option<u64>,
    /// Whether this pass removes nothing.
    pub dry_run: bool,
    /// The pass deadline.
    pub deadline: &'a Deadline,
}

/// One surveyed tree entry.
struct Surveyed {
    /// The tree.
    tree: Tree,
    /// Its age reading,
    /// or why it could not be read.
    reading: Result<FolderReading, AgeUnknown>,
}

/// One claimed folder waiting for its deletion worker and its outcome slot.
struct PendingClaim {
    /// The outcome slot in the age-sorted survey.
    slot: usize,
    /// The claim.
    claim: ClaimedFolder,
}

/// What:
/// `fn keep_outcome(slot, folder, reason) -> FolderOutcome` builds one kept outcome.
/// Why:
/// Every kept folder has one slot in the age-sorted outcome list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keepOutcome = (folder: string, reason: FolderKeepReason): FolderOutcome => ({ folder, verdict: { keep: reason } })
/// ```
fn keep_outcome(
    folder: &Path,
    reason: FolderKeepReason,
) -> FolderOutcome {
    return FolderOutcome {
        folder: folder.to_path_buf(),
        verdict: FolderVerdict::Keep(reason),
    };
}

/// What:
/// `fn keep_from_age_error(folder, error) -> Option<FolderOutcome>` turns a survey failure into a kept outcome.
/// Why:
/// A folder that vanished is counted as gone before judged;
/// a folder whose times or profile directories could not be read stays under its own reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keepFromAgeError = (folder: string, error: AgeUnknown): FolderOutcome => error.kind === 'gone' ? keepOutcome(folder, { cause: 'gone-before-judged', why: 'it was gone before this pass judged it' }) : ...
/// ```
fn keep_from_age_error(
    folder: &Path,
    error: &AgeUnknown,
) -> FolderOutcome {
    return match error {
        AgeUnknown::Gone => keep_outcome(
            folder,
            FolderKeepReason {
                cause: FolderKeepCause::GoneBeforeJudged,
                why: String::from("it was gone before this pass judged it"),
            },
        ),
        AgeUnknown::FolderNotRead(not_read) => keep_outcome(
            folder,
            FolderKeepReason {
                cause: FolderKeepCause::Unreadable,
                why: format!(
                    "the folder {:?} could not be listed, so its timestamps were not read: {}",
                    not_read.folder, not_read.why
                ),
            },
        ),
        AgeUnknown::Unreadable {
            path,
            why,
        } => keep_outcome(
            folder,
            FolderKeepReason {
                cause: FolderKeepCause::Unreadable,
                why: format!("{} could not be read: {why}", path.display()),
            },
        ),
        AgeUnknown::DeadlinePassed => keep_outcome(
            folder,
            FolderKeepReason {
                cause: FolderKeepCause::Unreadable,
                why: String::from("the deadline passed while its profile directories were listed"),
            },
        ),
    };
}

/// What:
/// `fn note_removal(collection, room, reason, bytes)` adds one completed removal's figures.
/// Why:
/// The age and room counts and the late-returning-space credit move together in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noteRemoval = (collection: FolderCollection, room: RoomBudget, reason: RemovalReason, bytes: number): void => { if (reason === 'older-than-a-day') { collection.removedForAge += 1; collection.bytesForAge += bytes; } else { collection.removedForRoom += 1; collection.bytesForRoom += bytes; } room.credit(bytes); }
/// ```
fn note_removal(
    collection: &mut FolderCollection,
    room: &mut RoomBudget<'_>,
    reason: RemovalReason,
    bytes: u64,
) {
    match reason {
        RemovalReason::OlderThanADay => {
            collection.removed_for_age += 1;
            collection.bytes_for_age += bytes;
        }
        RemovalReason::RoomBelowBound => {
            collection.removed_for_room += 1;
            collection.bytes_for_room += bytes;
        }
    }
    room.credit(bytes);
}

/// What:
/// `fn record_deletions(pending, results, collection, room, slots, log)` records what the deletion workers did.
/// Why:
/// Every claim ends as removed,
/// partly removed,
/// or skipped by a refusal,
/// and its log line carries the lock and process proof taken before the rename.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordDeletions(pending: PendingClaim[], results: [number, ClaimDeletion][], collection, room, slots, log) { for (const [index, result] of results) { ... } }
/// ```
fn record_deletions(
    pending: &[PendingClaim],
    results: Vec<(usize, ClaimDeletion)>,
    collection: &mut FolderCollection,
    room: &mut RoomBudget<'_>,
    slots: &mut [Option<FolderOutcome>],
    log: &mut Vec<String>,
) {
    for (index, result) in results {
        let item: &PendingClaim = &pending[index];
        let claim: &ClaimedFolder = &item.claim;
        match result {
            ClaimDeletion::Removed(deleted) => {
                note_removal(collection, room, claim.reason, deleted.bytes);
                emit(
                    log,
                    format!(
                        "removed build folder {} (device {} inode {}): {}; proof: {};{}",
                        claim.folder.display(),
                        claim.item_device,
                        claim.item_inode,
                        claim.reason.words(),
                        claim.proof,
                        modes_named(&deleted.modes_added)
                    ),
                );
                slots[item.slot] = Some(FolderOutcome {
                    folder: claim.folder.clone(),
                    verdict: FolderVerdict::Removed {
                        reason: claim.reason,
                        bytes: deleted.bytes,
                    },
                });
            }
            ClaimDeletion::PartlyRemoved(deleted) => {
                collection.partly += 1;
                collection.partly_bytes += deleted.bytes;
                room.credit(deleted.bytes);
                let remaining: String = deleted.remaining.join("; ");
                emit(
                    log,
                    format!(
                        "partly removed build folder {} (device {} inode {}): {}; {} disk bytes are gone and {} part(s) stay{}; each stayed because: {}; proof: {}",
                        claim.folder.display(),
                        claim.item_device,
                        claim.item_inode,
                        claim.reason.words(),
                        deleted.bytes,
                        deleted.remaining.len(),
                        modes_named(&deleted.modes_added),
                        remaining,
                        claim.proof
                    ),
                );
                slots[item.slot] = Some(FolderOutcome {
                    folder: claim.folder.clone(),
                    verdict: FolderVerdict::PartlyRemoved {
                        reason: claim.reason,
                        bytes: deleted.bytes,
                        remaining,
                    },
                });
            }
            ClaimDeletion::Gone => {
                slots[item.slot] = Some(FolderOutcome {
                    folder: claim.folder.clone(),
                    verdict: FolderVerdict::Skip(String::from(
                        "another owner removed the claimed entry",
                    )),
                });
            }
            ClaimDeletion::Refused(reason) => {
                slots[item.slot] = Some(FolderOutcome {
                    folder: claim.folder.clone(),
                    verdict: FolderVerdict::Skip(reason),
                });
            }
        }
    }
}

/// What:
/// `fn finish_claims(pending, collection, room, slots, log)` deletes one batch of claims with several workers.
/// Why:
/// The old folders go into the trash while the locks are held and are deleted only after the locks are released.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishClaims(pending: PendingClaim[], collection, room, slots, log) { const claims = pending.map((p) => p.claim); const results = deleteClaims(claims); recordDeletions(pending, results, collection, room, slots, log); }
/// ```
fn finish_claims(
    pending: &[PendingClaim],
    collection: &mut FolderCollection,
    room: &mut RoomBudget<'_>,
    slots: &mut [Option<FolderOutcome>],
    log: &mut Vec<String>,
) {
    if pending.is_empty() {
        return;
    }
    let claims: Vec<ClaimedFolder> = pending
        .iter()
        .map(|item| return item.claim.clone())
        .collect();
    let results: Vec<(usize, ClaimDeletion)> = delete_claims(&claims);
    record_deletions(pending, results, collection, room, slots, log);
}

/// What:
/// `fn keep_young(folder, reading, now, bar, why_suffix) -> FolderOutcome` builds the within-a-day outcome.
/// Why:
/// A young folder kept because there is room is reported with its measured age and the bar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keepYoung = (folder, reading, now, bar, suffix) => keepOutcome(folder, { cause: 'within-a-day', why: `its newest fixed timestamp was ${now - reading.newestSeconds} s ago, within the ${bar} s bar${suffix}` })
/// ```
fn keep_young(
    folder: &Path,
    reading: &FolderReading,
    now: i64,
    bar: i64,
    suffix: &str,
) -> FolderOutcome {
    let age: i64 = now.saturating_sub(reading.newest_seconds);
    return keep_outcome(
        folder,
        FolderKeepReason {
            cause: FolderKeepCause::WithinADay,
            why: format!(
                "its newest fixed timestamp was {age} s ago, within the {bar} s bar{suffix}"
            ),
        },
    );
}

/// What:
/// `pub fn collect_build_folders(request: FolderCollectionRequest<'_>, log: &mut Vec<String>) -> FolderCollection`
/// runs the whole-folder step over the listed trees.
/// Why:
/// It is the step's one place of order:
/// empty the trash first,
/// read every folder's age,
/// keep readable process evidence once for the pass,
/// remove every old folder,
/// and then remove the least-recently-built young folder while free room is below the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function collectBuildFolders(req: FolderCollectionRequest, log: string[]): FolderCollection { ... }
/// ```
pub fn collect_build_folders(
    request: FolderCollectionRequest<'_>,
    log: &mut Vec<String>,
) -> FolderCollection {
    let FolderCollectionRequest {
        base,
        trees,
        age_bar_seconds,
        environment,
        now,
        drive_total_bytes,
        free_room,
        dry_run,
        deadline,
    } = request;
    let trash: PathBuf = base.join(TRASH_DIRECTORY_NAME);
    let mut collection: FolderCollection = FolderCollection {
        given: trees.len(),
        drive_total_bytes,
        ..FolderCollection::default()
    };
    let mut room: RoomBudget<'_> = RoomBudget::start(drive_total_bytes, free_room);
    collection.bound_bytes = room.bound_bytes;
    collection.free_before = room.baseline();
    if !dry_run {
        let sweep = empty_trash_in_parallel(&trash, deadline);
        emit_sweep(&sweep, &trash, log);
    }
    let mut surveyed: Vec<Surveyed> = Vec::with_capacity(trees.len());
    for tree in trees {
        if deadline.passed() {
            collection.cut = true;
            break;
        }
        let reading: Result<FolderReading, AgeUnknown> = read_folder_age(&tree.path, deadline);
        if matches!(reading, Err(AgeUnknown::DeadlinePassed)) {
            collection.cut = true;
            break;
        }
        surveyed.push(Surveyed {
            tree: tree.clone(),
            reading,
        });
    }
    if collection.cut {
        collection.free_after = room.effective_free();
        collection.counted_removed_bytes = room.credited();
        return collection;
    }
    surveyed.sort_by(|left, right| {
        let left_key: i64 = match &left.reading {
            Ok(found) => found.newest_seconds,
            Err(_) => i64::MAX,
        };
        let right_key: i64 = match &right.reading {
            Ok(found) => found.newest_seconds,
            Err(_) => i64::MAX,
        };
        return left_key
            .cmp(&right_key)
            .then_with(|| return left.tree.path.cmp(&right.tree.path));
    });
    let Some(scan) = scan_processes(
        &environment.proc_root,
        &[base],
        &[],
        environment.own_pid,
        deadline,
    ) else {
        collection.cut = true;
        collection.free_after = room.effective_free();
        collection.counted_removed_bytes = room.credited();
        return collection;
    };
    let mut slots: Vec<Option<FolderOutcome>> =
        (0..surveyed.len()).map(|_| return None).collect();
    let mut serial: u64 = 0;
    let mut pending_age: Vec<PendingClaim> = Vec::new();
    let mut young_indices: Vec<usize> = Vec::new();
    for (index, entry) in surveyed.iter().enumerate() {
        if deadline.passed() {
            collection.cut = true;
            break;
        }
        let reading: &FolderReading = match &entry.reading {
            Ok(found) => found,
            Err(error) => {
                slots[index] = Some(keep_from_age_error(&entry.tree.path, error));
                continue;
            }
        };
        let age: i64 = now.saturating_sub(reading.newest_seconds);
        if age <= age_bar_seconds {
            young_indices.push(index);
            continue;
        }
        serial += 1;
        match claim_candidate(ClaimCandidateRequest {
            folder: &entry.tree.path,
            profiles: &reading.profiles,
            age_bar_seconds,
            now,
            environment,
            scan: &scan,
            room_below: false,
            dry_run,
            trash: &trash,
            serial,
            deadline,
        }) {
            ClaimAttempt::Removed {
                reason: _,
                claim: Some(claim),
            } => pending_age.push(PendingClaim {
                slot: index,
                claim,
            }),
            ClaimAttempt::Removed {
                reason,
                claim: None,
            } => {
                match reason {
                    RemovalReason::OlderThanADay => collection.removed_for_age += 1,
                    RemovalReason::RoomBelowBound => collection.removed_for_room += 1,
                }
                slots[index] = Some(FolderOutcome {
                    folder: entry.tree.path.clone(),
                    verdict: FolderVerdict::Removed {
                        reason,
                        bytes: 0,
                    },
                });
            }
            ClaimAttempt::Kept(reason) => {
                slots[index] = Some(keep_outcome(&entry.tree.path, reason));
            }
            ClaimAttempt::Skipped(why) => {
                slots[index] = Some(FolderOutcome {
                    folder: entry.tree.path.clone(),
                    verdict: FolderVerdict::Skip(why),
                });
            }
            ClaimAttempt::Cut => {
                collection.cut = true;
                break;
            }
        }
    }
    finish_claims(&pending_age, &mut collection, &mut room, &mut slots, log);
    if !collection.cut {
        let mut room_is_enough: bool = false;
        for index in young_indices {
            if deadline.passed() {
                collection.cut = true;
                break;
            }
            if slots[index].is_some() {
                continue;
            }
            let entry: &Surveyed = &surveyed[index];
            let Ok(reading): Result<&FolderReading, &AgeUnknown> = entry.reading.as_ref() else {
                continue;
            };
            if !room_is_enough {
                let below: Option<bool> = room.below_bound();
                if below != Some(true) {
                    room_is_enough = true;
                    let suffix: &str = if below.is_none() {
                        "; free room could not be read, so no folder was removed for room"
                    } else {
                        ""
                    };
                    slots[index] = Some(keep_young(
                        &entry.tree.path,
                        reading,
                        now,
                        age_bar_seconds,
                        suffix,
                    ));
                    continue;
                }
            } else {
                slots[index] = Some(keep_young(
                    &entry.tree.path,
                    reading,
                    now,
                    age_bar_seconds,
                    "",
                ));
                continue;
            }
            serial += 1;
            match claim_candidate(ClaimCandidateRequest {
                folder: &entry.tree.path,
                profiles: &reading.profiles,
                age_bar_seconds,
                now,
                environment,
                scan: &scan,
                room_below: true,
                dry_run,
                trash: &trash,
                serial,
                deadline,
            }) {
                ClaimAttempt::Removed {
                    reason: _,
                    claim: Some(claim),
                } => {
                    let pending: Vec<PendingClaim> = vec![PendingClaim {
                        slot: index,
                        claim,
                    }];
                    finish_claims(&pending, &mut collection, &mut room, &mut slots, log);
                }
                ClaimAttempt::Removed {
                    reason,
                    claim: None,
                } => {
                    match reason {
                        RemovalReason::OlderThanADay => collection.removed_for_age += 1,
                        RemovalReason::RoomBelowBound => collection.removed_for_room += 1,
                    }
                    slots[index] = Some(FolderOutcome {
                        folder: entry.tree.path.clone(),
                        verdict: FolderVerdict::Removed {
                            reason,
                            bytes: 0,
                        },
                    });
                }
                ClaimAttempt::Kept(reason) => {
                    slots[index] = Some(keep_outcome(&entry.tree.path, reason));
                }
                ClaimAttempt::Skipped(why) => {
                    slots[index] = Some(FolderOutcome {
                        folder: entry.tree.path.clone(),
                        verdict: FolderVerdict::Skip(why),
                    });
                }
                ClaimAttempt::Cut => {
                    collection.cut = true;
                    break;
                }
            }
        }
    }
    collection.outcomes = slots.into_iter().flatten().collect();
    collection.judged = collection.outcomes.len();
    collection.kept = collection
        .outcomes
        .iter()
        .filter(|outcome| {
            return matches!(outcome.verdict, FolderVerdict::Keep(_));
        })
        .count();
    collection.skipped = collection
        .outcomes
        .iter()
        .filter(|outcome| {
            return matches!(outcome.verdict, FolderVerdict::Skip(_));
        })
        .count();
    collection.free_after = room.effective_free();
    collection.counted_removed_bytes = room.credited();
    let _ = std::fs::remove_dir(&trash);
    return collection;
}

/// The tests of the whole-folder step.
#[cfg(test)]
#[path = "lean_build_folders_tests.rs"]
mod lean_build_folders_tests;
