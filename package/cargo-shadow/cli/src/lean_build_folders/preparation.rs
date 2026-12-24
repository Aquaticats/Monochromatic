//! What:
//! The fast first phase of the whole-folder step:
//! survey every folder's timestamps,
//! scan processes once,
//! set every folder older than a day aside in the trash in oldest-first order,
//! and hand the slow deletions and the free-room rule to a background job.
//! Why:
//! Setting aside is quick and comes first;
//! deleting is the slow part and must not keep Podman and the other steps waiting.
//! A dry run removes nothing and is answered synchronously.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function prepareFolders(request: FolderCollectionRequest): StartedFolders
//! ```

/// The request type from the parent module.
use super::FolderCollectionRequest;
/// The claim attempt of one folder.
use super::candidate::{
    ClaimAttempt,
    ClaimCandidateRequest,
    claim_candidate,
};
/// The default deletion worker.
use super::deletion_workers::default_claim_deleter;
/// The dry-run judgement.
use super::dry_run::prepare_dry_run;
/// The folder age reading.
use super::folder_age::FolderReading;
/// The outcomes shared with the dry run.
use super::outcome_helpers::{
    keep_from_age_error,
    skip_outcome,
};
/// The background job state and start.
use super::removal_job::{
    JobState,
    PendingClaim,
    StartedFolders,
    TrashEntry,
    YoungCandidate,
    spawn_removal_job,
};
/// The free-space budget.
use super::space_rule::RoomBudget;
/// The folder survey sorted oldest first.
use super::survey::{
    Surveyed,
    sort_by_age,
    survey,
};
/// The verdict and keep types.
use super::verdicts::{
    FolderCollection,
    FolderOutcome,
    FolderVerdict,
    count_collection,
};
/// The process scan.
use crate::lean_proc_scan::scan_processes;
/// The trash sweep helpers.
use crate::lean_removal::{
    TRASH_DIRECTORY_NAME,
    claim_order_of_trash_name,
    judged_identity_of_trash_name,
};
/// The file system and path types.
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// `fn scan_trash(trash) -> (Vec<TrashEntry>, Vec<PathBuf>)` reads earlier claims and names entries with no judged identity.
/// Why:
/// The next run finishes earlier claims first and leaves an entry whose name records no judgement for a person.
pub(super) fn scan_trash(trash: &Path) -> (Vec<TrashEntry>, Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(trash) else {
        return (Vec::new(), Vec::new());
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| return entry.path()).collect();
    // What: `sort_by_key` orders the paths by the time and serial number each claim's name records.
    // Why: the oldest claim is removed first,
    // and a name sorts by its process id before its time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // paths.sort(byClaimOrder)
    // ```
    paths.sort_by_key(|path| return claim_order_of_trash_name(path));
    let mut known: Vec<TrashEntry> = Vec::new();
    let mut left: Vec<PathBuf> = Vec::new();
    for path in paths {
        match judged_identity_of_trash_name(&path) {
            Some(identity) => known.push(TrashEntry {
                path,
                identity,
            }),
            None => left.push(path),
        }
    }
    return (known, left);
}

/// What:
/// `pub(super) fn prepare(request) -> StartedFolders` runs the fast survey and set-aside phase.
/// Why:
/// Old folders are renamed into the trash in age order here,
/// and the slow deletion job is started for the caller to join at the end of the run.
pub(super) fn prepare(request: FolderCollectionRequest<'_>) -> StartedFolders {
    let FolderCollectionRequest {
        base,
        trees,
        owners,
        age_bar_seconds,
        environment,
        now,
        drive_total_bytes,
        free_room,
        dry_run,
        deadline,
        deleter,
    } = request;
    let mut room: RoomBudget = RoomBudget::start(drive_total_bytes, free_room);
    let mut collection: FolderCollection = FolderCollection {
        given: trees.len(),
        bound_bytes: room.bound_bytes,
        drive_total_bytes,
        free_before: room.baseline(),
        ..FolderCollection::default()
    };
    let Some(mut surveyed): Option<Vec<Surveyed>> = survey(trees, owners, deadline) else {
        collection.cut = true;
        collection.free_after = room.effective_free();
        collection.counted_removed_bytes = room.credited();
        return StartedFolders {
            early: collection,
            job: None,
        };
    };
    sort_by_age(&mut surveyed);
    let scan = match scan_processes(
        &environment.proc_root,
        std::slice::from_ref(&base),
        &[],
        environment.own_pid,
        deadline,
    ) {
        Some(found) => found,
        None => {
            collection.cut = true;
            collection.free_after = room.effective_free();
            collection.counted_removed_bytes = room.credited();
            return StartedFolders {
                early: collection,
                job: None,
            };
        }
    };
    let trash: PathBuf = base.join(TRASH_DIRECTORY_NAME);
    if dry_run {
        let dry: FolderCollection = prepare_dry_run(
            collection,
            &surveyed,
            &mut room,
            age_bar_seconds,
            now,
            environment,
            &scan,
            &trash,
            deadline,
        );
        return StartedFolders {
            early: dry,
            job: None,
        };
    }
    let (existing_trash, trash_left) = scan_trash(&trash);
    let mut outcomes: Vec<Option<FolderOutcome>> = surveyed
        .iter()
        .map(|entry| {
            return Some(skip_outcome(
                &entry.folder,
                String::from("the deadline passed before this folder was judged"),
            ));
        })
        .collect();
    let mut old_claims: Vec<PendingClaim> = Vec::new();
    let mut young: Vec<YoungCandidate> = Vec::new();
    let mut serial: u64 = 0;
    let mut claimed_cut: bool = false;
    for (slot, entry) in surveyed.iter().enumerate() {
        let reading: &FolderReading = match &entry.reading {
            Ok(found) => found,
            Err(error) => {
                outcomes[slot] = Some(keep_from_age_error(&entry.folder, error));
                continue;
            }
        };
        let age: i64 = now.saturating_sub(reading.newest_seconds);
        // A young folder waits for the room rule, unless its workspace is gone.
        if age <= age_bar_seconds && entry.gone_folder.is_none() {
            young.push(YoungCandidate {
                slot,
                folder: entry.folder.clone(),
                newest_seconds: reading.newest_seconds,
            });
            continue;
        }
        if deadline.passed() {
            claimed_cut = true;
            break;
        }
        serial += 1;
        match claim_candidate(ClaimCandidateRequest {
            folder: &entry.folder,
            surveyed_newest: reading.newest_seconds,
            age_bar_seconds,
            now,
            environment,
            scan: &scan,
            room_below: false,
            gone_folder: entry.gone_folder.as_deref(),
            dry_run: false,
            trash: &trash,
            serial,
            deadline,
        }) {
            ClaimAttempt::Removed {
                reason: _,
                claim: Some(claim),
            } => {
                collection.set_aside += 1;
                old_claims.push(PendingClaim {
                    slot,
                    claim,
                });
            }
            ClaimAttempt::Removed {
                reason: _,
                claim: None,
            } => {
                outcomes[slot] = Some(skip_outcome(
                    &entry.folder,
                    String::from("the folder was not claimed into the trash"),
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
                claimed_cut = true;
                break;
            }
        }
    }
    if claimed_cut {
        return cut_after_claims(outcomes, old_claims, young, collection, room);
    }
    collection.judged = surveyed.len();
    let early: FolderCollection = collection.clone();
    let state: JobState = JobState {
        collection,
        outcomes,
        log: Vec::new(),
        trash,
        base: base.to_path_buf(),
        environment: environment.clone(),
        now,
        age_bar_seconds,
        deadline: *deadline,
        room,
        deleter: deleter.unwrap_or_else(default_claim_deleter),
        old_claims,
        existing_trash,
        trash_left,
        young,
        serial,
        cut: false,
    };
    return StartedFolders {
        early,
        job: Some(spawn_removal_job(state)),
    };
}

/// What:
/// `fn cut_after_claims(...)` marks what a cut during set-aside left behind for the next run.
/// Why:
/// Old claims already renamed stay in the trash and are not counted removed;
/// young folders not reached wait for the next run.
fn cut_after_claims(
    mut outcomes: Vec<Option<FolderOutcome>>,
    old_claims: Vec<PendingClaim>,
    young: Vec<YoungCandidate>,
    mut collection: FolderCollection,
    mut room: RoomBudget,
) -> StartedFolders {
    for pending in &old_claims {
        outcomes[pending.slot] = Some(FolderOutcome {
            folder: pending.claim.folder.clone(),
            verdict: FolderVerdict::LeftInTrash {
                reason: pending.claim.reason,
                why: String::from(
                    "the run's deadline passed before its removal started; the claim stays in the trash for the next run",
                ),
            },
        });
    }
    for candidate in &young {
        outcomes[candidate.slot] = Some(skip_outcome(
            &candidate.folder,
            String::from("the deadline passed before the room rule reached it"),
        ));
    }
    collection.cut = true;
    collection.outcomes = outcomes.into_iter().flatten().collect();
    collection.free_after = room.effective_free();
    collection.counted_removed_bytes = room.credited();
    count_collection(&mut collection);
    return StartedFolders {
        early: collection,
        job: None,
    };
}
