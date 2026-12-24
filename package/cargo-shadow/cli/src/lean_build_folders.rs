//! What:
//! The first step of `cargo-shadow lean run`:
//! it removes whole Cargo build folders of the host build base by their last build and free room.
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
//! setting a folder aside by atomic rename into the trash is quick and runs first,
//! and the slow deletion runs in a background job while Podman and the other steps of the run go on.
//! The free-room rule reads the room only after deletions have run;
//! a run that reaches its deadline stops starting new deletions and leaves the remaining claims in the trash for the next run,
//! not counted as removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function startBuildFolders(request: FolderCollectionRequest): StartedFolders
//! export function collectBuildFolders(request: FolderCollectionRequest, log: string[]): FolderCollection
//! ```

/// The background jobs a run joins at its end.
mod background;
/// What one folder's qualification under the locks does.
mod candidate;
/// The ordered deletion workers and their deadline stop.
mod deletion_workers;
/// The dry-run judgement of the whole-folder step.
mod dry_run;
/// How the whole-folder step reads when a host build folder was last built.
mod folder_age;
/// The outcome and final-count writers of the background job.
mod job_report;
/// The outcome constructors shared by the fast phase and the dry run.
mod outcome_helpers;
/// The fast survey and set-aside phase.
mod preparation;
/// The lock evidence and the atomic claim.
mod removal_guard;
/// The background removal job and its result.
mod removal_job;
/// The free-room rule applied after deletions have run.
mod room_pressure;
/// The free-space bound and late-returning free-space accounting.
mod space_rule;
/// The age survey sorted oldest first.
mod survey;
/// The verdicts and counts.
mod verdicts;

/// The borrowed path type of a request.
use std::path::Path;
/// The deletion seam of the request.
pub use self::deletion_workers::ClaimDeleter as FolderClaimDeleter;
/// The tree type of a request.
use crate::lean_build_trees::Tree;
/// The guard environment of a request.
use crate::lean_guard::GuardEnvironment;
/// The deadline of a request.
use crate::lean_identity::Deadline;

/// Re-exports the background job registry.
pub use self::background::BackgroundRemovals;
/// Re-exports the folder's age reader answers.
pub use self::folder_age::{
    AgeUnknown,
    FolderReading,
    read_folder_age,
};
/// Re-exports the background job handle and result.
pub use self::removal_job::{
    FolderJobResult,
    FolderRemovalJob,
    StartedFolders,
};
/// Re-exports the free-room bound.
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
    count_collection,
    counted_by_cause,
};

/// What one fast phase over the build folders is given.
pub struct FolderCollectionRequest<'a> {
    /// The host build base,
    /// where the one trash directory sits.
    pub base: &'a Path,
    /// The base's trees.
    pub trees: &'a [Tree],
    /// Which workspace each of the trees belongs to,
    /// for the folders whose workspace is known.
    pub owners: &'a crate::lean_folder_owners::FolderOwners,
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
    /// injected by tests and owned by the background job.
    pub free_room: Box<dyn FnMut() -> Option<u64> + Send>,
    /// Whether this pass removes nothing.
    pub dry_run: bool,
    /// The pass deadline.
    pub deadline: &'a Deadline,
    /// The deletion worker a test injects,
    /// or the identity-checked deletion when absent.
    pub deleter: Option<FolderClaimDeleter>,
}

/// What:
/// `pub fn start_build_folders(request) -> StartedFolders` runs the fast phase and starts the background deletion job.
/// Why:
/// The caller can go on to Podman and the other steps while the job deletes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const startBuildFolders = (request: FolderCollectionRequest): StartedFolders => prepare(request)
/// ```
pub fn start_build_folders(request: FolderCollectionRequest<'_>) -> StartedFolders {
    return preparation::prepare(request);
}

/// What:
/// `pub fn collect_build_folders(request, log) -> FolderCollection` runs the whole step and waits for its job.
/// Why:
/// One entry serves a control that wants the final collection and its removal log lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function collectBuildFolders(request, log) { const started = startBuildFolders(request); if (started.job === undefined) return started.early; const result = started.job.finish(); log.push(...result.log); return result.collection; }
/// ```
pub fn collect_build_folders(
    request: FolderCollectionRequest<'_>,
    log: &mut Vec<String>,
) -> FolderCollection {
    let started: StartedFolders = start_build_folders(request);
    let Some(job) = started.job else {
        return started.early;
    };
    let result: FolderJobResult = job.finish();
    log.extend(result.log);
    return result.collection;
}

/// The tests of the whole-folder step.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_build_folders_tests.rs"]
mod lean_build_folders_tests;
/// The controls of the background removal job.
#[cfg(test)]
#[path = "lean_build_folders_removal_tests.rs"]
mod lean_build_folders_removal_tests;

/// One run of the step over listed folders,
/// which several controls share.
#[cfg(test)]
#[path = "lean_build_folders_collect_fixture.rs"]
mod lean_build_folders_collect_fixture;

/// The controls of what the step does with a walk that did not finish,
/// a spent deadline and a folder that went away.
#[cfg(test)]
#[path = "lean_build_folders_walk_answers_tests.rs"]
mod lean_build_folders_walk_answers_tests;

/// The control of a running program reached through a link to the base.
#[cfg(test)]
#[path = "lean_build_folders_running_program_tests.rs"]
mod lean_build_folders_running_program_tests;

/// The control that a dry run judges as a real run does.
#[cfg(test)]
#[path = "lean_build_folders_dry_run_tests.rs"]
mod lean_build_folders_dry_run_tests;

/// The control that a named pipe inside the base does not hold the step.
#[cfg(test)]
#[path = "lean_build_folders_pipes_tests.rs"]
mod lean_build_folders_pipes_tests;

/// The control that the counted keep causes leave none out.
#[cfg(test)]
#[path = "lean_build_folders_keep_causes_tests.rs"]
mod lean_build_folders_keep_causes_tests;

/// The controls of the free-room rule deleting a batch at a time.
#[cfg(test)]
#[path = "lean_build_folders_room_tests.rs"]
mod lean_build_folders_room_tests;

/// The measured run over fixture folders of the free-room rule.
#[cfg(test)]
#[path = "lean_build_folders_rate_tests.rs"]
mod lean_build_folders_rate_tests;
