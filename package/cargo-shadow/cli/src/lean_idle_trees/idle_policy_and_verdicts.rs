//! What:
//! The idle periods a pass judges a tree by and what the pass says it did with each tree.
//! Why:
//! The decision,
//! the removal and the pass all read these names,
//! and a reader of any one of them meets the types before the steps that use them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type IdlePolicy = { idleSeconds: number; unidentifiedIdleSeconds: number };
//! type KeepCause = 'workspace-present' | 'prerequisite-present' | 'within-its-period' | 'holds-a-workspace' | 'guards-another-tree' | 'gone-before-judged';
//! type KeepReason = { cause: KeepCause; why: string };
//! type TreeVerdict = { keep: KeepReason } | { skip: string } | { removed: { reason: string; bytes: number } } | { partlyRemoved: { reason: string; bytes: number; remaining: string } };
//! type TreeOutcome = { tree: string; verdict: TreeVerdict };
//! type TreeCollection = { outcomes: TreeOutcome[]; judged: number };
//! ```
/// Imports the owned path type the outcomes carry.
use std::path::PathBuf;
/// The idle periods of mechanism C.
#[derive(Clone, Copy, Debug)]
pub struct IdlePolicy {
    /// A tree whose workspace is gone (or whose toolchain is retired) is removed after this many seconds without a write.
    pub idle_seconds: i64,
    /// A tree nothing identifies is removed after this many seconds without a write.
    pub unidentified_idle_seconds: i64,
}

/// What:
/// `pub enum KeepCause` is the kind of reason a tree that stays stays for.
/// Why:
/// A person reading a dry run needs to count the kept trees by reason,
/// and the sentence of one reason holds paths and numbers that no count can group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeepCause = 'workspace-present' | 'prerequisite-present' | 'within-its-period' | 'holds-a-workspace' | 'guards-another-tree' | 'gone-before-judged';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum KeepCause {
    /// Its workspace exists,
    /// or its absence cannot be shown.
    WorkspacePresent,
    /// A prerequisite its dependency information lists exists,
    /// or its absence cannot be shown.
    PrerequisitePresent,
    /// What identifies it is gone,
    /// and it has not been idle for the period that would remove it.
    WithinItsPeriod,
    /// Another tree's workspace lies inside it.
    HoldsAWorkspace,
    /// Its own record is what keeps another tree from being removed.
    GuardsAnotherTree,
    /// It was gone before it was judged.
    GoneBeforeJudged,
}

/// Every cause,
/// in the order a pass counts them.
pub const KEEP_CAUSES: [KeepCause; 6] = [
    KeepCause::WithinItsPeriod,
    KeepCause::PrerequisitePresent,
    KeepCause::WorkspacePresent,
    KeepCause::HoldsAWorkspace,
    KeepCause::GuardsAnotherTree,
    KeepCause::GoneBeforeJudged,
];

/// The words one cause is counted under.
impl KeepCause {
    /// What:
    /// `pub fn words(self) -> &'static str` is the phrase a pass prints this cause with.
    /// Why:
    /// The count and the reason must read as one thing,
    /// and the phrase is written once here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const WORDS: Record<KeepCause, string> = { 'within-its-period': 'what identifies it is gone but its period has not passed', ... };
    /// ```
    pub fn words(self) -> &'static str {
        return match self {
            KeepCause::WithinItsPeriod => "what identifies it is gone, and its period has not passed",
            KeepCause::PrerequisitePresent => "a prerequisite its dependency information lists is there",
            KeepCause::WorkspacePresent => "its workspace is there, or cannot be shown to be gone",
            KeepCause::HoldsAWorkspace => "another tree's workspace lies inside it",
            KeepCause::GuardsAnotherTree => "its record is what keeps another tree from being removed",
            KeepCause::GoneBeforeJudged => "it was gone before it was judged",
        };
    }
}

/// What:
/// `pub struct KeepReason` is one kept tree's reason:
/// the kind it is counted under and the sentence a person reads.
/// Why:
/// Both are needed:
/// the sentence names the path a reader can check,
/// and the kind is what a count groups.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeepReason {
    /// The kind of reason.
    pub cause: KeepCause,
    /// The sentence.
    pub why: String,
}

/// What the collection did with one tree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TreeVerdict {
    /// Kept,
    /// for this reason.
    Keep(
        /// Why the tree is kept.
        KeepReason,
    ),
    /// Not judged or not removable now,
    /// for this reason.
    Skip(
        /// Why the tree was not judged or not removed.
        String,
    ),
    /// Removed (or in a dry run,
    /// would be) with these disk bytes.
    Removed {
        /// The reason it qualified.
        reason: String,
        /// Disk bytes freed or that would be.
        bytes: u64,
    },
    /// Part of it is gone and part of it stayed,
    /// because a directory the walk reached could not be emptied.
    PartlyRemoved {
        /// The reason it qualified.
        reason: String,
        /// Disk bytes its removal freed.
        bytes: u64,
        /// One reason for each part that stayed.
        remaining: String,
    },
}

/// One tree and what happened to it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TreeOutcome {
    /// The tree.
    pub tree: PathBuf,
    /// What was done.
    pub verdict: TreeVerdict,
}

/// What one pass over a list of trees did.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TreeCollection {
    /// One outcome per tree that was judged,
    /// in the order given.
    pub outcomes: Vec<TreeOutcome>,
    /// How many of the trees it was given the pass judged before the deadline stopped it,
    /// which is the position the next run continues after.
    pub judged: usize,
}
