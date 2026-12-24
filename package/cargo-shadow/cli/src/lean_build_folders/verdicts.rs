//! What:
//! What the whole-folder step did with one folder,
//! why a folder was kept,
//! and the figures one pass reports.
//! Why:
//! A person reading a dry run or a real pass needs the reason a folder stayed
//! and the counts of what went for age and for room.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RemovalReason = 'older-than-a-day' | 'room-below-bound' | 'workspace-gone'
//! type FolderKeepCause = 'within-a-day' | 'build-lock-held' | 'running-program' | 'unreadable' | 'gone-before-judged' | 'changed-since-surveyed' | 'other'
//! type FolderVerdict = { removed: { reason: RemovalReason; bytes: number } } | { partlyRemoved: { reason: RemovalReason; bytes: number; remaining: string } } | { keep: FolderKeepReason } | { skip: string } | { leftInTrash: { reason: RemovalReason; why: string } }
//! type FolderCollection = { outcomes: FolderOutcome[]; judged: number; given: number; ... }
//! ```

/// The borrowed and owned path types the outcomes carry.
use std::path::PathBuf;

/// Why a folder was removed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RemovalReason {
    /// It had not been built for a day.
    OlderThanADay,
    /// Free room was below the bound and this was the least-recently-built folder next.
    RoomBelowBound,
    /// The workspace it was made for is confirmed gone,
    /// so nothing can build in it again.
    WorkspaceGone,
}

/// The words a removal reason is reported with.
impl RemovalReason {
    /// What:
    /// `pub fn words(self) -> &'static str` is the phrase a report prints for this reason.
    /// Why:
    /// The dry run and the real pass must use the same words for the same rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const words = (r: RemovalReason): string => ({ 'older-than-a-day': 'not built for a day', 'room-below-bound': 'free room below the bound', 'workspace-gone': 'its workspace no longer exists' })[r];
    /// ```
    pub fn words(self) -> &'static str {
        return match self {
            RemovalReason::OlderThanADay => "not built for a day",
            RemovalReason::RoomBelowBound => "free room below the bound",
            RemovalReason::WorkspaceGone => "its workspace no longer exists",
        };
    }
}

/// Why a folder stayed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FolderKeepCause {
    /// Its newest fixed timestamp is within a day and there is room.
    WithinADay,
    /// A Cargo build lock was held or a build was queued behind it.
    BuildLockHeld,
    /// A readable process uses something inside it.
    RunningProgram,
    /// Its timestamps or a profile directory could not be read.
    Unreadable,
    /// It was gone before the pass judged it.
    GoneBeforeJudged,
    /// It changed after the survey that gave it its place.
    ChangedSinceSurveyed,
    /// The process table was not read whole,
    /// so no running program could be ruled out.
    ProcessTableUnread,
    /// Another refusal kept it.
    Other,
}

/// Every keep cause in the order a report counts them.
pub const FOLDER_KEEP_CAUSES: [FolderKeepCause; 8] = [
    FolderKeepCause::WithinADay,
    FolderKeepCause::BuildLockHeld,
    FolderKeepCause::RunningProgram,
    FolderKeepCause::Unreadable,
    FolderKeepCause::GoneBeforeJudged,
    FolderKeepCause::ChangedSinceSurveyed,
    FolderKeepCause::ProcessTableUnread,
    FolderKeepCause::Other,
];

/// The words one keep cause is reported with.
impl FolderKeepCause {
    /// What:
    /// `pub fn words(self) -> &'static str` is the phrase a report prints for this cause.
    /// Why:
    /// A kept count is grouped by one stable phrase.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const words = (c: FolderKeepCause): string => c === 'within-a-day' ? 'built within a day while there is room' : ...
    /// ```
    pub fn words(self) -> &'static str {
        return match self {
            FolderKeepCause::WithinADay => "built within a day while there is room",
            FolderKeepCause::BuildLockHeld => "held by a build lock or a queued build",
            FolderKeepCause::RunningProgram => "a readable process uses it",
            FolderKeepCause::Unreadable => {
                "its timestamps or a profile directory could not be read"
            }
            FolderKeepCause::GoneBeforeJudged => "it was gone before it was judged",
            FolderKeepCause::ChangedSinceSurveyed => "it changed after it was surveyed",
            FolderKeepCause::ProcessTableUnread => "the process table could not be read",
            FolderKeepCause::Other => "another refusal kept it",
        };
    }
}

/// One folder kept and the sentence naming why.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FolderKeepReason {
    /// The kind the count groups.
    pub cause: FolderKeepCause,
    /// The sentence a person reads.
    pub why: String,
}

/// What the step did with one folder.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FolderVerdict {
    /// Removed,
    /// or in a dry run would be removed.
    Removed {
        /// Why it qualified.
        reason: RemovalReason,
        /// Disk bytes freed,
        /// zero in a dry run because a dry run does not walk the contents.
        bytes: u64,
    },
    /// Part of it is gone and part stayed.
    PartlyRemoved {
        /// Why it qualified.
        reason: RemovalReason,
        /// Disk bytes freed.
        bytes: u64,
        /// One reason for each part that stayed.
        remaining: String,
    },
    /// Kept for this reason.
    Keep(
        /// The reason.
        FolderKeepReason,
    ),
    /// Skipped for a reason other than a keep cause.
    Skip(
        /// The sentence.
        String,
    ),
    /// Set aside in the trash and left there because the deadline stopped the removal.
    /// It is not counted as removed;
    /// the next run finishes the claim first.
    LeftInTrash {
        /// Why it was set aside.
        reason: RemovalReason,
        /// The sentence naming that the removal did not run yet.
        why: String,
    },
}

/// One folder and its verdict.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FolderOutcome {
    /// The folder.
    pub folder: PathBuf,
    /// What happened.
    pub verdict: FolderVerdict,
}

/// What one pass over the build folders did.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FolderCollection {
    /// One outcome per folder judged,
    /// in the order judged.
    pub outcomes: Vec<FolderOutcome>,
    /// Folders judged.
    pub judged: usize,
    /// Folders given.
    pub given: usize,
    /// Folders set aside into the trash by this pass's fast phase.
    pub set_aside: usize,
    /// Set-aside folders left in the trash at the deadline for the next run to finish.
    pub left_for_next_run: usize,
    /// Folders removed for age.
    pub removed_for_age: usize,
    /// Folders removed for room.
    pub removed_for_room: usize,
    /// Disk bytes freed by age removals.
    pub bytes_for_age: u64,
    /// Disk bytes freed by room removals.
    pub bytes_for_room: u64,
    /// Folders removed because their workspace is gone.
    pub removed_for_gone: usize,
    /// Disk bytes freed by those removals.
    pub bytes_for_gone: u64,
    /// Folders only partly removed.
    pub partly: usize,
    /// Disk bytes freed by partial removals.
    pub partly_bytes: u64,
    /// Folders kept.
    pub kept: usize,
    /// Folders skipped.
    pub skipped: usize,
    /// The free-space bound this pass used.
    pub bound_bytes: u64,
    /// The drive size the bound was computed from.
    pub drive_total_bytes: u64,
    /// Free room when the step started,
    /// when readable.
    pub free_before: Option<u64>,
    /// Effective free room when the step ended,
    /// when readable.
    pub free_after: Option<u64>,
    /// Disk bytes the step itself deleted and counted against the bound.
    pub counted_removed_bytes: u64,
    /// Whether the deadline stopped the pass before it finished its list.
    pub cut: bool,
}

/// What:
/// `pub fn count_collection(collection: &mut FolderCollection)` fills every count from its outcomes.
/// Why:
/// The dry run,
/// the early deadline path and the background job all report the same counts from the same outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countCollection(collection: FolderCollection): void { collection.judged = collection.outcomes.length; ... }
/// ```
pub fn count_collection(collection: &mut FolderCollection) {
    collection.judged = collection.outcomes.len();
    collection.kept = 0;
    collection.skipped = 0;
    collection.partly = 0;
    collection.partly_bytes = 0;
    collection.removed_for_age = 0;
    collection.removed_for_room = 0;
    collection.bytes_for_age = 0;
    collection.bytes_for_room = 0;
    collection.removed_for_gone = 0;
    collection.bytes_for_gone = 0;
    collection.left_for_next_run = 0;
    for outcome in &collection.outcomes {
        match &outcome.verdict {
            FolderVerdict::Removed {
                reason,
                bytes,
            } => match reason {
                RemovalReason::OlderThanADay => {
                    collection.removed_for_age += 1;
                    collection.bytes_for_age += *bytes;
                }
                RemovalReason::RoomBelowBound => {
                    collection.removed_for_room += 1;
                    collection.bytes_for_room += *bytes;
                }
                RemovalReason::WorkspaceGone => {
                    collection.removed_for_gone += 1;
                    collection.bytes_for_gone += *bytes;
                }
            },
            FolderVerdict::PartlyRemoved {
                bytes,
                ..
            } => {
                collection.partly += 1;
                collection.partly_bytes += *bytes;
            }
            FolderVerdict::Keep(FolderKeepReason {
                ..
            }) => collection.kept += 1,
            FolderVerdict::Skip(_) => collection.skipped += 1,
            FolderVerdict::LeftInTrash {
                ..
            } => collection.left_for_next_run += 1,
        }
    }
}

/// What:
/// `pub fn counted_by_cause(outcomes: &[FolderOutcome]) -> Vec<(FolderKeepCause, usize)>` counts kept folders by cause.
/// Why:
/// The summary line has one count per cause and one place to miss a cause would be a missing count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const countedByCause = (outcomes: FolderOutcome[]): [FolderKeepCause, number][] => FOLDER_KEEP_CAUSES.map((cause) => [cause, outcomes.filter((o) => 'keep' in o.verdict && o.verdict.keep.cause === cause).length])
/// ```
pub fn counted_by_cause(outcomes: &[FolderOutcome]) -> Vec<(FolderKeepCause, usize)> {
    let mut counted: Vec<(FolderKeepCause, usize)> = FOLDER_KEEP_CAUSES
        .iter()
        .map(|cause| return (*cause, 0))
        .collect();
    for outcome in outcomes {
        let FolderVerdict::Keep(kept) = &outcome.verdict else {
            continue;
        };
        for (cause, count) in &mut counted {
            if *cause == kept.cause {
                *count += 1;
            }
        }
    }
    return counted;
}
