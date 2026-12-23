//! What:
//! One folder's qualification under the locks:
//! lock its profile directories without waiting,
//! check the process evidence read for this pass,
//! read its age again under the locks,
//! and claim it into the trash or say why it stays.
//! Why:
//! A folder held by a Cargo lock or used by a readable process stays at any age.
//! A process that hides what it runs keeps nothing.
//! A folder whose age or lock changed while the earlier survey ran is judged again under the locks,
//! and nothing is claimed while a lock is not held.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function claimCandidate(request: ClaimCandidateRequest): ClaimAttempt
//! ```

/// The age reader.
use super::folder_age::{
    AgeUnknown,
    read_folder_age,
};
/// The locked claims and lock refusals.
use super::removal_guard::{
    ClaimRequest,
    ClaimedFolder,
    LockRefusal,
    claim_folder,
    lock_folder_profiles,
    locks_proof,
};
/// The reasons and keep causes.
use super::verdicts::{
    FolderKeepCause,
    FolderKeepReason,
    RemovalReason,
};
/// The guard environment and process scan.
use crate::lean_guard::GuardEnvironment;
use crate::lean_proc_scan::ScanReport;
/// The deadline and paths.
use crate::lean_identity::Deadline;
use std::path::{
    Path,
    PathBuf,
};

/// What one candidate's qualification is given.
pub struct ClaimCandidateRequest<'a> {
    /// The folder.
    pub folder: &'a Path,
    /// The profile directories found in the survey.
    pub profiles: &'a [PathBuf],
    /// The age bar.
    pub age_bar_seconds: i64,
    /// The pass's corrected clock.
    pub now: i64,
    /// The guard environment.
    pub environment: &'a GuardEnvironment,
    /// The process scan for this pass.
    pub scan: &'a ScanReport,
    /// Whether free room was below the bound when this candidate was reached.
    pub room_below: bool,
    /// Whether this is a dry run.
    pub dry_run: bool,
    /// The trash directory.
    pub trash: &'a Path,
    /// The claim's serial number.
    pub serial: u64,
    /// The pass deadline.
    pub deadline: &'a Deadline,
}

/// What happened to one candidate.
pub enum ClaimAttempt {
    /// It qualified and was claimed,
    /// or in a dry run would be.
    Removed {
        /// Why it qualified.
        reason: RemovalReason,
        /// The claim,
        /// absent in a dry run.
        claim: Option<ClaimedFolder>,
    },
    /// It stayed for this reason.
    Kept(FolderKeepReason),
    /// It was skipped for this refusal text.
    Skipped(String),
    /// The deadline stopped the pass here.
    Cut,
}

/// What:
/// `fn keep(cause: FolderKeepCause, why: String) -> ClaimAttempt` builds one kept attempt.
/// Why:
/// One helper keeps the call sites naming the cause and sentence together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keep = (cause: FolderKeepCause, why: string): ClaimAttempt => ({ keep: { cause, why } })
/// ```
fn keep(
    cause: FolderKeepCause,
    why: String,
) -> ClaimAttempt {
    return ClaimAttempt::Kept(FolderKeepReason {
        cause,
        why,
    });
}

/// What:
/// `pub fn claim_candidate(request: ClaimCandidateRequest<'_>) -> ClaimAttempt` locks,
/// checks and claims one folder.
/// Why:
/// The locks are held from before the process check and age reread to after the atomic rename into the trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function claimCandidate(req: ClaimCandidateRequest): ClaimAttempt { const held = lockFolderProfiles(req.profiles, req.environment.lockTable); if (!('held' in held)) return lockRefusal(held); if (req.deadline.passed()) return { cut: true }; const used = req.scan.blocks(req.folder); if (used) return keep('running-program', `a readable process uses it: pid ${used.pid} uses ${used.path} as ${used.how}`); const age = readFolderAge(req.folder, req.deadline); if (age.kind === 'deadline') return { cut: true }; if (!('newestSeconds' in age)) return keep('unreadable', ...); const older = req.now - age.newestSeconds > req.ageBarSeconds; if (!older && !req.roomBelow) return keep('within-a-day', ...); const reason = older ? 'older-than-a-day' : 'room-below-bound'; if (req.dryRun) return { removed: { reason } }; const claim = claimFolder({ folder: req.folder, reason, trash: req.trash, serial: req.serial, proof: locksProof(held.held), scan: req.scan }); return { removed: { reason, claim } }; }
/// ```
pub fn claim_candidate(request: ClaimCandidateRequest<'_>) -> ClaimAttempt {
    let held = match lock_folder_profiles(request.profiles, &request.environment.lock_table) {
        Ok(found) => found,
        Err(LockRefusal::Busy(file)) => {
            return keep(
                FolderKeepCause::BuildLockHeld,
                format!("busy: a build holds {}", file.display()),
            );
        }
        Err(LockRefusal::Waiting(file)) => {
            return keep(
                FolderKeepCause::BuildLockHeld,
                format!("a build is queued behind {}", file.display()),
            );
        }
        Err(LockRefusal::Unlockable {
            file,
            reason,
        }) => {
            return keep(
                FolderKeepCause::Other,
                format!("{} cannot be locked here: {reason}", file.display()),
            );
        }
        Err(LockRefusal::NoLockFile(profile)) => {
            return keep(
                FolderKeepCause::NoLockFile,
                format!(
                    "{}: {}",
                    profile.display(),
                    crate::lean_guard::NO_LOCK_FILE
                ),
            );
        }
    };
    if request.deadline.passed() {
        return ClaimAttempt::Cut;
    }
    if let Some(used) = request.scan.blocks(request.folder) {
        return keep(
            FolderKeepCause::RunningProgram,
            format!(
                "a readable process uses it: pid {} uses {} as {}",
                used.pid,
                used.path.display(),
                used.how
            ),
        );
    }
    let reading = match read_folder_age(request.folder, request.deadline) {
        Ok(found) => found,
        Err(AgeUnknown::DeadlinePassed) => return ClaimAttempt::Cut,
        Err(AgeUnknown::FolderNotRead(not_read)) => {
            return keep(
                FolderKeepCause::Unreadable,
                format!(
                    "the folder {:?} could not be listed: {}",
                    not_read.folder, not_read.why
                ),
            );
        }
        Err(AgeUnknown::Unreadable {
            path,
            why,
        }) => {
            return keep(
                FolderKeepCause::Unreadable,
                format!("{} could not be read: {why}", path.display()),
            );
        }
        Err(AgeUnknown::Gone) => {
            return keep(
                FolderKeepCause::GoneBeforeJudged,
                String::from("it was gone before this pass judged it"),
            );
        }
    };
    let age: i64 = request.now.saturating_sub(reading.newest_seconds);
    let older: bool = age > request.age_bar_seconds;
    if !older && !request.room_below {
        return keep(
            FolderKeepCause::WithinADay,
            format!(
                "its newest fixed timestamp was {age} s ago, within the {} s bar, and free room is enough",
                request.age_bar_seconds
            ),
        );
    }
    let reason: RemovalReason = if older {
        RemovalReason::OlderThanADay
    } else {
        RemovalReason::RoomBelowBound
    };
    if request.dry_run {
        return ClaimAttempt::Removed {
            reason,
            claim: None,
        };
    }
    let proof: String = locks_proof(&held);
    return match claim_folder(ClaimRequest {
        folder: request.folder,
        reason,
        trash: request.trash,
        serial: request.serial,
        proof,
        scan: request.scan,
    }) {
        Ok(claim) => ClaimAttempt::Removed {
            reason,
            claim: Some(claim),
        },
        Err(error) => ClaimAttempt::Skipped(error),
    };
}
