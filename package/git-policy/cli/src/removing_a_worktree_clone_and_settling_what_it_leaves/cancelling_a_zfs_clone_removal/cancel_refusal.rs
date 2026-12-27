//! What:
//!  Every state that prevents the cancel command,
//!  with its exit code and the sentence a person reads,
//!  and every state that prevents a removal's own cancellation.
//! Why:
//!  The design lists the refusals one by one and gives the two whose state the open item asks about their own words
//!  (`doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md`,
//!  "What it refuses" and "Exit codes and streams").
//!  A caller's mistake exits `2`,
//!  a state that prevents the command exits `1`,
//!  and every sentence names the state it found,
//!  what it changed,
//!  and the step that repairs it,
//!  so no person has to read the code to learn what to do.
//!  One value carries them all,
//!  so the command has one place to print from and cannot print half a refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Refusal = { kind: 'unknown-outcome'; ... } | ...;
//! console.error(refusal.message()); process.exit(refusal.exitCode());
//! ```

use super::the_refusal_for_a_slot_pointer;
use std::path::PathBuf;

/// The exit code of a caller's mistake.
pub const CALLERS_MISTAKE: i32 = 2;

/// The exit code of a state that prevents the command.
pub const THE_OPERATION_FAILED: i32 = 1;

/// What:
///  One state in which a removal is not reversed.
/// Why:
///  Each arm names the record or the object it read and the step that repairs the state,
///  because the command changes nothing it could not prove and never attaches over an unknown outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Refusal = { kind: 'not-being-removed'; slot } | { kind: 'live-removal'; owner } | ...;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CancelRefusal {
    /// Nothing about this slot is a removal.
    NotBeingRemoved {
        /// The slot that was named.
        slot: String,
        /// The records that were read and are not there.
        found: String,
    },
    /// The slot's pointer names another repository's registration.
    ASlotOfAnotherRepository {
        /// The slot that was named.
        slot: String,
        /// What the slot's pointer names.
        points_at: String,
        /// The registration this repository's slot would have.
        this_repository: String,
    },
    /// The slot's `.git` pointer could not be read,
    /// is not one `gitdir:` line,
    /// or names no registration of this repository.
    ThePointerIsNotOneGitdirLine {
        /// The slot that was named.
        slot: String,
        /// What the read answered.
        said: String,
    },
    /// The add's binding record is absent or unreadable.
    NoBinding {
        /// The slot the record is filed under.
        slot: String,
        /// What the read answered.
        reason: String,
    },
    /// The binding record names another slot or lacks a field the proof needs.
    TheBindingIsNotThisSlots {
        /// The slot the command proves.
        slot: String,
        /// What the record says instead.
        said: String,
    },
    /// Two records that must name one clone name different values.
    TheRecordsDisagree {
        /// The field or the pair of records that disagree.
        what: String,
        /// The first reading.
        first: String,
        /// The second reading.
        second: String,
    },
    /// A live removal holds the clone's claim.
    ALiveRemoval {
        /// The owner the claim names.
        owner: String,
    },
    /// The removal claim could not be taken at all.
    TheClaimCouldNotBeTaken {
        /// What the claim's own mechanism answered.
        said: String,
    },
    /// The clone's dataset does not answer the pool.
    TheCloneDoesNotAnswer {
        /// The dataset the records name.
        dataset: String,
        /// What the read answered.
        reason: String,
    },
    /// The clone answers with another identity than the records name.
    TheCloneIsNotTheRecordedOne {
        /// The field that differs.
        field: &'static str,
        /// What the record says.
        recorded: String,
        /// What the pool answers.
        live: String,
    },
    /// The clone's own desired-state property is no local request.
    TheIntentIsNotALocalRequest {
        /// The clone.
        clone: String,
        /// What the property holds instead.
        said: String,
    },
    /// The clone's snapshots could not be listed completely.
    TheInventoryIsUnreadable {
        /// The clone.
        clone: String,
        /// What the read answered.
        reason: String,
    },
    /// The plan records a snapshot whose outcome cannot be settled.
    AnUnknownOutcome {
        /// The snapshot's recorded name.
        snapshot: String,
        /// The snapshot's recorded GUID.
        guid: String,
        /// What proves the outcome unknown,
        /// in the plan's or the pool's own words.
        said: String,
    },
    /// A live snapshot carries the recorded name with another GUID.
    ASnapshotNameIsReused {
        /// The recorded name.
        name: String,
        /// The recorded GUID.
        recorded_guid: String,
        /// The live GUID.
        live_guid: String,
    },
    /// The removal's plan says its destruction is owed until the last copy of its mount is gone,
    /// so this removal cannot be cancelled.
    AnOwedRemovalCannotBeCancelled {
        /// The slot whose removal is owed.
        slot: String,
        /// The clone dataset whose destruction is owed.
        clone: String,
        /// The plan file that records it.
        path: PathBuf,
    },
    /// The clone's head is gone,
    /// so nothing can attach it again.
    TheHeadIsGone {
        /// The slot whose clone is gone.
        slot: String,
        /// The clone the records name.
        dataset: String,
        /// Its recorded GUID.
        guid: String,
        /// What proves the absence.
        said: String,
    },
    /// A mount request without a plan leaves only the staging record to prove a removal.
    TheStagingLookupFailed {
        /// The slot whose removal cannot be decided.
        slot: String,
        /// The account record the proof could not check.
        path: PathBuf,
        /// The file system's answer.
        said: String,
    },
    /// The destruction plan could not be read.
    ThePlanIsUnreadable {
        /// The plan's file.
        path: PathBuf,
        /// What the read answered.
        said: String,
    },
    /// The plan that stands names another clone than the records do.
    ThePlanIsOfAnotherClone {
        /// The plan's file.
        path: PathBuf,
        /// The clone's GUID the plan carries.
        plan_guid: String,
        /// The GUID the records carry.
        recorded_guid: String,
    },
    /// The one plan a cancellation removes could not be removed.
    ThePlanCouldNotGo {
        /// The plan's file.
        path: PathBuf,
        /// What the unlink answered.
        said: String,
    },
    /// The `mount` request could not be written.
    TheMountRequestCouldNotBeWritten {
        /// What the writer answered.
        said: String,
    },
    /// The handler answered the `mount` request with a refusal,
    /// a failure or a word this route does not read.
    TheHandlerRefused {
        /// The word the answer carried.
        outcome: String,
        /// The step the answer names,
        /// where it names one.
        step: String,
        /// The errno the answer names,
        /// where it names one.
        errno: String,
    },
    /// The `mount` request's answer never arrived.
    NoAnswerAtTheDeadline {
        /// What the wait last saw,
        /// in its own words.
        said: String,
    },
    /// The clone's staged state cannot be settled safely.
    TheStagedStateIsKept {
        /// The step that kept it.
        step: String,
        /// What refused.
        said: String,
    },
    /// The clone's mount state could not be read or is not the one the answer claims.
    TheMountStateIsNotTheAnswers {
        /// What the read or the answer said.
        said: String,
    },
    /// Entries in the bare slot folder could not be moved aside.
    TheSlotEntriesCouldNotBeSetAside {
        /// The slot whose entries were read.
        slot: String,
        /// What the read or rename answered.
        said: String,
    },
    /// A process still works in the bare slot folder.
    TheSlotFolderIsInUse {
        /// The slot whose folder holds a process.
        slot: String,
        /// The processes the walk found.
        processes: String,
    },
    /// The entries moved aside,
    /// and a later step of the command refused.
    TheFilesWereMovedAside {
        /// What the later step said.
        said: String,
        /// The folder that holds the files now.
        folder: PathBuf,
    },
}

impl CancelRefusal {
    /// What:
    ///  The status the command exits with.
    /// Why:
    ///  Only the two caller mistakes exit `2`;
    ///  every other arm is a state that prevents the command and exits `1`,
    ///  which is what the repository's exit codes mean by an operation that failed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const code = refusal.exitCode(); // 1 or 2
    /// ```
    pub fn exit_code(&self) -> i32 {
        return match self {
            CancelRefusal::NotBeingRemoved {
                ..
            } => CALLERS_MISTAKE,
            CancelRefusal::ASlotOfAnotherRepository {
                ..
            } => CALLERS_MISTAKE,
            _ => THE_OPERATION_FAILED,
        };
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "cancel_refusal_tests.rs"]
mod tests;
