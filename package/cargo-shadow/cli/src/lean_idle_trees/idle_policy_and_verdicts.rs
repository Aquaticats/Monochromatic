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
/// Imports which read of every tree the deadline stopped before the pass judged one.
use super::survey_and_order::SurveyCut;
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
/// type KeepCause = 'workspace-present' | 'retirement-frozen' | 'prerequisite-present' | 'within-its-period' | 'holds-a-workspace' | 'guards-another-tree' | 'gone-before-judged';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum KeepCause {
    /// Its workspace exists,
    /// or its absence cannot be shown.
    WorkspacePresent,
    /// Its toolchain would be retired,
    /// and a pin file or a ledger this pass could not read may name it,
    /// so the toolchains pass keeps every dated nightly and this pass keeps the tree.
    RetirementFrozen,
    /// A prerequisite its dependency information lists exists,
    /// or its absence cannot be shown.
    PrerequisitePresent,
    /// What names it is gone,
    /// and it has not been idle for the period that would remove it.
    WithinItsPeriod,
    /// Nothing identifies its workspace,
    /// and it has not been idle for the period that would remove it.
    UnidentifiedWithinItsPeriod,
    /// Its dependency information could not be read whole,
    /// so none of its leads was weighed.
    UnreadInformation,
    /// Another tree's workspace lies inside it.
    HoldsAWorkspace,
    /// Its own record is what keeps another tree from being removed.
    GuardsAnotherTree,
    /// It was gone before it was judged.
    GoneBeforeJudged,
}

/// Every cause,
/// in the order a pass counts them.
pub const KEEP_CAUSES: [KeepCause; 9] = [
    KeepCause::WithinItsPeriod,
    KeepCause::UnidentifiedWithinItsPeriod,
    KeepCause::PrerequisitePresent,
    KeepCause::WorkspacePresent,
    KeepCause::RetirementFrozen,
    KeepCause::UnreadInformation,
    KeepCause::HoldsAWorkspace,
    KeepCause::GuardsAnotherTree,
    KeepCause::GoneBeforeJudged,
];

/// The order the causes are counted in,
/// and the guard that keeps a new cause from being counted nowhere.
impl KeepCause {
    /// What:
    /// `pub fn first_counted() -> KeepCause` is the cause a pass counts first.
    /// Why:
    /// The order is a chain,
    /// and its head is written once here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const firstCounted = (): KeepCause => 'within-its-period';
    /// ```
    pub fn first_counted() -> KeepCause {
        return KeepCause::WithinItsPeriod;
    }

    /// What:
    /// `pub fn counted_after(self) -> Option<KeepCause>` is the cause a pass counts after this one.
    /// Why:
    /// Its match has one arm per variant and no wildcard,
    /// so a new cause does not compile until it is given a place in the order,
    /// and the test `a_pass_counts_every_cause_in_the_order_it_is_written_in` walks the chain and fails until
    /// `KEEP_CAUSES` is the same chain:
    /// a cause a pass counts nowhere is one a reader of the count never sees.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const countedAfter = (cause: KeepCause): KeepCause | undefined => { switch (cause) { case 'within-its-period': return 'unidentified-within-its-period'; ... case 'gone-before-judged': return undefined; } };
    /// ```
    pub fn counted_after(self) -> Option<KeepCause> {
        return match self {
            KeepCause::WithinItsPeriod => Some(KeepCause::UnidentifiedWithinItsPeriod),
            KeepCause::UnidentifiedWithinItsPeriod => Some(KeepCause::PrerequisitePresent),
            KeepCause::PrerequisitePresent => Some(KeepCause::WorkspacePresent),
            KeepCause::WorkspacePresent => Some(KeepCause::RetirementFrozen),
            KeepCause::RetirementFrozen => Some(KeepCause::UnreadInformation),
            KeepCause::UnreadInformation => Some(KeepCause::HoldsAWorkspace),
            KeepCause::HoldsAWorkspace => Some(KeepCause::GuardsAnotherTree),
            KeepCause::GuardsAnotherTree => Some(KeepCause::GoneBeforeJudged),
            KeepCause::GoneBeforeJudged => None,
        };
    }
}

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
            KeepCause::WithinItsPeriod => {
                "what names it is gone or retired, and its period has not passed"
            }
            KeepCause::UnidentifiedWithinItsPeriod => {
                "nothing identifies its workspace, and its period has not passed"
            }
            KeepCause::PrerequisitePresent => {
                "a prerequisite its dependency information lists is there"
            }
            KeepCause::WorkspacePresent => "its workspace is there, or cannot be shown to be gone",
            KeepCause::RetirementFrozen => {
                "its toolchain would be retired, and a pin file or a ledger this pass could not read may name it"
            }
            KeepCause::UnreadInformation => "its dependency information could not be read whole",
            KeepCause::HoldsAWorkspace => "another tree's workspace lies inside it",
            KeepCause::GuardsAnotherTree => {
                "its record is what keeps another tree from being removed"
            }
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
    /// in the order the pass judged them.
    pub outcomes: Vec<TreeOutcome>,
    /// How many of the trees it was given the pass judged before the deadline stopped it,
    /// which is the position the next run continues after.
    pub judged: usize,
    /// How many of the trees it judged were removed or would be removed on a gone absolute lead while the files that lead was read
    /// from also listed relative prerequisites.
    /// Why it is counted:
    /// the reader cannot resolve a relative prerequisite,
    /// so such a tree is removed at the seven-day bar on evidence that may name a source that exists,
    /// and the owner decides from a number whether the bar should weigh them
    /// (Medium 3 of the alpha.22 read).
    pub gone_lead_with_relative: usize,
    /// How many trees this pass read the age of before it judged one.
    pub surveyed: usize,
    /// Which read of every tree the deadline stopped before this pass judged one,
    /// and nothing when it judged from the whole base.
    /// Why it is kept:
    /// a pass that judged nothing has to say what ended it,
    /// and the records of the base and the age of its trees are two different reads with two different costs.
    pub stopped_before_judging: Option<SurveyCut>,
    /// The last tree this pass reached along the path order,
    /// when it did not judge its whole window;
    /// the next pass continues after it.
    /// Why it is a path and not a count:
    /// the pass judges the oldest write first, so the count of judged trees indexes no place in the list.
    pub resume_after: Option<PathBuf>,
}
