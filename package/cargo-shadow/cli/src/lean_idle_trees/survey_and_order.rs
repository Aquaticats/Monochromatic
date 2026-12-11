//! What:
//! The two things a pass over a build base reads of every tree before it judges one:
//! the order it judges them in,
//! and the age that proves a tree is too young to go without walking what it holds.
//! Why:
//! A pass over fifty thousand trees is longer than the bound it runs under,
//! so the order decides when the space it frees comes out:
//! measured 2026-11-12 on this host,
//! a pass in the file system's own order judged 12,555 of 56,521 trees in 1,190 s,
//! freed 5.36 GiB in two trees,
//! and reached the first of them 610 s in,
//! because the front of that order is the newest worktrees.
//! Ordering the whole base by the newest write among each tree's own directories put those two trees at the front of the
//! same bound.
//! The recorded position still bounds the window a pass judges,
//! so a pass that is cut always leaves ground behind it and the next one continues after it instead of reading the same
//! front again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function surveyAges(trees: Tree[], deadline: Deadline): Survey
//! export function judgingOrder(trees: Tree[], survey: Survey): number[]
//! ```

/// The tree and the newest write among its own directories.
use crate::lean_build_trees::{
    ActivityUnknown,
    Tree,
    recent_write_hint,
};
/// The run's deadline.
use crate::lean_identity::Deadline;

/// What:
/// `pub enum SurveyCut` says which read of every tree the deadline stopped before the pass judged one.
/// Why:
/// The two reads are not the same work:
/// the records of the base are the guard list a removal needs,
/// and the ages of the trees are the order it judges them in,
/// so a person reading why a pass judged nothing reads which of the two ended it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SurveyCut = 'records' | 'ages';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SurveyCut {
    /// The deadline passed while the records of the base's trees were read.
    Records,
    /// The deadline passed while the age of the trees was read.
    Ages,
}

/// The words a cut is reported with.
impl SurveyCut {
    /// What:
    /// `pub fn words(self) -> &'static str` is the part of a sentence that says what the deadline stopped.
    /// Why:
    /// The sentence is printed once,
    /// and the two reads it can name are written once here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const words = (cut: SurveyCut): string => cut === 'records' ? "the records of the base's trees" : 'the age of the trees';
    /// ```
    pub fn words(self) -> &'static str {
        return match self {
            SurveyCut::Records => "the records",
            SurveyCut::Ages => "the ages",
        };
    }
}

/// What:
/// `pub struct Survey` is what a pass read of the trees it was given before it judged one:
/// one hint per tree,
/// how many it read,
/// and which read the deadline stopped.
/// Why:
/// The order and the hint come from the same few `stat`s per tree,
/// and a reader that kept them apart would ask the file system twice for one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Survey = { hints: (number | undefined)[]; read: number; cut: SurveyCut | undefined };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Survey {
    /// One hint per tree,
    /// in the order the pass was given them:
    /// the newest time among the tree's root,
    /// its profile directories and their working directories,
    /// or nothing when the deadline stopped the survey before it read that tree's.
    pub hints: Vec<Option<i64>>,
    /// How many trees the survey read.
    pub read: usize,
    /// Which read the deadline stopped,
    /// and nothing when it read every tree.
    pub cut: Option<SurveyCut>,
}

/// What:
/// `pub fn survey_ages(trees: &[Tree], deadline: &Deadline) -> Survey` reads the age of every tree of a window.
/// Why:
/// It orders the pass,
/// so the space a bounded pass frees comes before it has read every tree.
/// Only the times of the tree's own directories are read here,
/// never the units it holds,
/// so the cost is a few `stat`s per tree and not the walk that decides idleness.
/// Reading stops at the deadline,
/// and a cut is a pass that judges nothing:
/// the window it would judge is the one this order names,
/// and an order that covers part of the window would spend the next pass on the front it already read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function surveyAges(trees: Tree[], deadline: Deadline): Survey
/// ```
pub fn survey_ages(
    trees: &[Tree],
    deadline: &Deadline,
) -> Survey {
    let mut survey: Survey = Survey {
        hints: Vec::with_capacity(trees.len()),
        ..Survey::default()
    };
    for tree in trees {
        // What: `deadline.passed()` stops the survey, and the pass reads no tree at all on its answer.
        // Why: the order is what a bounded pass spends its bound on, so a pass that could not read the whole window would judge
        // the same front again on the next run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (deadline.passed()) { survey.cut = 'ages'; return survey; }
        // ```
        if deadline.passed() {
            survey.cut = Some(SurveyCut::Ages);
            return survey;
        }
        // What: a tree whose age the deadline or an unlistable folder stopped has no hint, and the order puts it last.
        // Why: the hint is an order and never a proof, so a tree without one is judged after the trees whose time is known,
        // by the walk that decides it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // survey.hints.push(recentWriteHint(tree.path, deadline).kind === 'read' ? hint : undefined);
        // ```
        let hint: Option<i64> = match recent_write_hint(&tree.path, deadline) {
            Ok(found) => Some(found),
            Err(ActivityUnknown::DeadlinePassed) => {
                survey.cut = Some(SurveyCut::Ages);
                return survey;
            }
            Err(ActivityUnknown::FolderNotRead(_)) => None,
        };
        survey.hints.push(hint);
        survey.read += 1;
    }
    return survey;
}

/// What:
/// `pub fn judging_order(trees: &[Tree], survey: &Survey) -> Vec<usize>` is the indexes of the trees in the order the pass judges them:
/// the oldest last write first,
/// and path order within one time.
/// Why:
/// A pass that is cut by its deadline judges only the front of this order,
/// so the order decides when the space comes out of the pass.
/// A tree whose hint the deadline stopped,
/// or whose folders could not all be listed,
/// is judged after the ones with a time,
/// because the pass has no answer about it and the ones with an answer are the ones it can free now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judgingOrder = (trees: Tree[], survey: Survey): number[] => trees.map((_, index) => index).sort((a, b) => (survey.hints[a] ?? Infinity) - (survey.hints[b] ?? Infinity) || (trees[a].path < trees[b].path ? -1 : trees[a].path > trees[b].path ? 1 : 0));
/// ```
pub fn judging_order(
    trees: &[Tree],
    survey: &Survey,
) -> Vec<usize> {
    let mut order: Vec<usize> = (0..trees.len()).collect();
    order.sort_by(|left, right| {
        let left_hint: i64 = survey
            .hints
            .get(*left)
            .copied()
            .flatten()
            .unwrap_or(i64::MAX);
        let right_hint: i64 = survey
            .hints
            .get(*right)
            .copied()
            .flatten()
            .unwrap_or(i64::MAX);
        return left_hint
            .cmp(&right_hint)
            .then_with(|| return trees[*left].path.cmp(&trees[*right].path));
    });
    return order;
}
