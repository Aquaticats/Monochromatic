//! What:
//! One folder's qualification under the locks:
//! list and lock its profile directories as they are now,
//! without waiting,
//! check the process evidence read for this pass,
//! read its age again under the locks,
//! and claim it into the trash or say why it stays.
//! Why:
//! A folder held by a Cargo lock or used by a readable process stays at any age.
//! A process that hides what it runs keeps nothing.
//! The survey can be hours old when the free-room rule reaches a folder,
//! so a folder that changed since then stays,
//! and nothing is claimed while a lock is not held.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function claimCandidate(request: ClaimCandidateRequest): ClaimAttempt
//! ```

/// The age reader.
use super::folder_age::{
    AgeUnknown,
    FolderReading,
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
/// The guard environment.
use crate::lean_guard::GuardEnvironment;
/// The process scan.
use crate::lean_proc_scan::ScanReport;
/// What:
///     `UnreadTable` says the process table was not read whole.
/// Why:
///     It is the other side of the scan's `Result`,
///     which this judgement has to open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type UnreadTable } from '../lean-proc-scan.ts'
/// ```
use crate::lean_proc_scan::UnreadTable;
/// The deadline.
use crate::lean_identity::Deadline;
/// The path type.
use std::path::Path;
/// The ledger the shim stamps when a build starts.
use crate::lean_keyed_folder::LEDGER_FILE;

/// What:
/// A place where one control may act between the last walk of a folder and the last reading of its ledger.
/// `thread_local!` gives every thread a value of its own,
/// `RefCell` lets that value be changed through a shared name,
/// `Option` is "a function or nothing",
/// and `Box<dyn FnOnce()>` is any function that is called at most once.
/// Why:
/// The stamp of a build that starts during the walk has to arrive at exactly that moment in a test.
/// It exists in test builds only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let hook: (() => void) | undefined
/// ```
#[cfg(test)]
pub(super) mod after_the_age_walk {
    /// What:
    /// `RefCell` is a box whose content can be swapped while the box itself is only borrowed.
    /// Why:
    /// The stored function is put in and taken out.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // A plain mutable variable.
    /// ```
    use std::cell::RefCell;

    thread_local! {
        /// The function the next walk on this thread is followed by.
        static HOOK: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
    }

    /// Puts `action` after the next walk on this thread.
    pub(in super::super) fn set(action: impl FnOnce() + 'static) {
        HOOK.with(|hook| return *hook.borrow_mut() = Some(Box::new(action)));
    }

    /// Runs and forgets the stored function,
    /// when there is one.
    pub(super) fn run() {
        let action: Option<Box<dyn FnOnce()>> = HOOK.with(|hook| return hook.borrow_mut().take());
        if let Some(found) = action {
            found();
        }
    }
}

/// What one candidate's qualification is given.
pub struct ClaimCandidateRequest<'a> {
    /// The folder.
    pub folder: &'a Path,
    /// The newest time the survey read,
    /// which fixes the folder's place in the order.
    pub surveyed_newest: i64,
    /// The age bar.
    pub age_bar_seconds: i64,
    /// The pass's corrected clock.
    pub now: i64,
    /// The guard environment.
    pub environment: &'a GuardEnvironment,
    /// The process scan for this pass.
    pub scan: &'a Result<ScanReport, UnreadTable>,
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
    Kept {
        /// Why it stayed.
        reason: FolderKeepReason,
    },
    /// It was skipped for this refusal text.
    Skipped {
        /// The refusal text.
        why: String,
    },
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
    return ClaimAttempt::Kept {
        reason: FolderKeepReason {
            cause,
            why,
        },
    };
}

/// What:
/// `fn kept_for_age_error(error: AgeUnknown) -> ClaimAttempt` turns a failed reading into the attempt that says why
/// the folder stays.
/// `AgeUnknown` is the reader's own error type.
/// Why:
/// The folder is read once to know which locks to take and once more under them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptForAgeError(error: AgeUnknown): ClaimAttempt
/// ```
fn kept_for_age_error(error: AgeUnknown) -> ClaimAttempt {
    return match error {
        AgeUnknown::DeadlinePassed => ClaimAttempt::Cut,
        AgeUnknown::FolderNotRead(not_read) => keep(
            FolderKeepCause::Unreadable,
            format!(
                "the folder {:?} could not be listed: {}",
                not_read.folder, not_read.why
            ),
        ),
        AgeUnknown::Unreadable {
            path,
            why,
        } => keep(
            FolderKeepCause::Unreadable,
            format!("{} could not be read: {why}", path.display()),
        ),
        AgeUnknown::Gone => keep(
            FolderKeepCause::GoneBeforeJudged,
            String::from("it was gone before this pass judged it"),
        ),
    };
}

/// What:
/// `pub fn claim_candidate(request: ClaimCandidateRequest<'_>) -> ClaimAttempt` locks,
/// checks and claims one folder.
/// Why:
/// The locks are held from before the process check and age reread to after the atomic rename into the trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function claimCandidate(req: ClaimCandidateRequest): ClaimAttempt { const seen = readFolderAge(req.folder); const held = lockFolderProfiles(seen.profiles, req.environment.lockTable); if (!('held' in held)) return lockRefusal(held); if (req.deadline.passed()) return { cut: true }; if (req.scan instanceof UnreadTable) return keep('process-table-unread', ...); const used = req.scan.blocks(req.folder); if (used) return keep('running-program', ...); const reading = readFolderAge(req.folder); if (!sameList(reading.profiles, seen.profiles) || reading.newestSeconds > req.surveyedNewest) return keep('changed-since-surveyed', ...); const older = req.now - reading.newestSeconds > req.ageBarSeconds; if (!older && !req.roomBelow) return keep('within-a-day', ...); const reason = older ? 'older-than-a-day' : 'room-below-bound'; if (req.dryRun) return { removed: { reason } }; const claim = claimFolder({ folder: req.folder, reason, trash: req.trash, serial: req.serial, proof: locksProof(held.held), scan }); return { removed: { reason, claim } }; }
/// ```
pub fn claim_candidate(request: ClaimCandidateRequest<'_>) -> ClaimAttempt {
    // What: `match read_folder_age(...)` takes the reading,
    // or returns at once with the attempt that says why there is none.
    // Why: the locks are taken on the profile directories the folder has now,
    // not on those the survey saw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen = readFolderAge(request.folder); if (isUnknown(seen)) return keptForAgeError(seen)
    // ```
    let seen: FolderReading = match read_folder_age(request.folder, request.deadline) {
        Ok(found) => found,
        Err(error) => return kept_for_age_error(error),
    };
    let held = match lock_folder_profiles(&seen.profiles, &request.environment.lock_table) {
        Ok(found) => found,
        Err(LockRefusal::Busy { file }) => {
            return keep(
                FolderKeepCause::BuildLockHeld,
                format!("busy: a build holds {}", file.display()),
            );
        }
        Err(LockRefusal::Waiting { file }) => {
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
    };
    if request.deadline.passed() {
        return ClaimAttempt::Cut;
    }
    // What: `match` opens the scan's `Result`: the report, or the reason there is none.
    // Why: without a report nothing shows the folder unused, and the cause of its own lets the report say so once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (req.scan instanceof UnreadTable) return keep('process-table-unread', ...)
    // ```
    let scan: &ScanReport = match request.scan {
        Ok(found) => found,
        Err(unread) => {
            return keep(
                FolderKeepCause::ProcessTableUnread,
                format!("{}, so no running program could be ruled out", unread.why),
            );
        }
    };
    if let Some(used) = scan.blocks(request.folder) {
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
    let reading: FolderReading = match read_folder_age(request.folder, request.deadline) {
        Ok(found) => found,
        Err(error) => return kept_for_age_error(error),
    };
    // What: `!=` on two lists of paths is true when they differ in any entry.
    // Why: a profile directory that appeared after the locks were taken is one no lock was taken for,
    // and a newer time means the folder is no longer where the survey's order put it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!sameList(reading.profiles, seen.profiles) || reading.newestSeconds > request.surveyedNewest) return keep(...)
    // ```
    if reading.profiles != seen.profiles || reading.newest_seconds > request.surveyed_newest {
        return keep(
            FolderKeepCause::ChangedSinceSurveyed,
            String::from(
                "it changed after this pass surveyed it (a build, or a removal inside it)",
            ),
        );
    }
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
    // What: `#[cfg(test)]` keeps this call in test builds only,
    // where a control may act here, between the walk of the profiles and the reading that follows.
    // Why: a stamp that arrives during the walk cannot be timed from outside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isTest) runTheHook()
    // ```
    #[cfg(test)]
    after_the_age_walk::run();
    // What: `stated_or_real_times` reads the ledger's times, answering nothing when there is no ledger;
    // `is_some_and` is true when there are times and the test in the closure `|times|` holds.
    // Why: the shim stamps the ledger just before it starts Cargo, and the second reading of the age read the ledger
    // before it walked every profile, so this is the last thing read before the rename:
    // a build announced since then keeps its folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((timesOf(join(folder, LEDGER_FILE))?.modified ?? 0) > reading.newestSeconds) return keep(...)
    // ```
    if crate::lean_identity::stated_or_real_times(&request.folder.join(LEDGER_FILE))
        .is_some_and(|times| return times.modified > reading.newest_seconds)
    {
        return keep(
            FolderKeepCause::ChangedSinceSurveyed,
            String::from("it changed while it was judged: a build stamped its ledger"),
        );
    }
    return match claim_folder(ClaimRequest {
        folder: request.folder,
        reason,
        trash: request.trash,
        serial: request.serial,
        proof,
        scan,
    }) {
        Ok(claim) => ClaimAttempt::Removed {
            reason,
            claim: Some(claim),
        },
        Err(error) => ClaimAttempt::Skipped {
            why: error,
        },
    };
}
