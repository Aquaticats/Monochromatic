//! What:
//! The line a run prints for one tree a person named with `--why-tree`.
//! Why:
//! A count says how many trees a reason kept,
//! and a person asking about one tree needs that one tree's sentence:
//! what the pass decided about it,
//! or that it is not one of the base's trees,
//! or that the deadline stopped the pass before it.
//! It sits in a file of its own because `src/lean_run_trees.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function whyKept(asked: string, outcomes: TreeOutcome[], start: number, trees: Tree[], dryRun: boolean): string
//! ```

/// What:
/// `use super::same_tree;` imports the comparison of two spellings of one tree.
/// Why:
/// The tree a person named is compared with the trees of the base rather than matched as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sameTree } from './lean_run_trees.ts'
/// ```
use super::same_tree;
/// What:
/// `use crate::lean_build_trees::Tree;` imports one tree of the base.
/// Why:
/// A tree the pass never judged is answered by its place in the base's list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Tree = { path: string; kind: { layout: 'legacy' } | { keyed: string } }
/// ```
use crate::lean_build_trees::Tree;
/// What:
/// `use crate::lean_idle_trees::{TreeOutcome, TreeVerdict};` imports what the pass decided about each tree.
/// Why:
/// A tree that was judged has one verdict,
/// and this line says which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreeVerdict = { keep: KeepReason } | { removed: { reason: string } } | { skip: string } | { partlyRemoved: { remaining: string } }
/// ```
use crate::lean_idle_trees::{
    TreeOutcome,
    TreeVerdict,
};
/// What:
/// `use std::path::Path;` imports the borrowed path type.
/// Why:
/// The tree a person named and the trees of the base are both read as borrowed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;

/// What:
/// `fn why_kept(asked: &Path, outcomes: &[TreeOutcome], start: usize, trees: &[Tree], dry_run: bool) -> String` is the line a run prints for
/// one tree a person named,
/// saying what the pass decided about it and why.
/// Why:
/// A person who wonders about one tree needs that tree's own sentence,
/// and a tree the pass never judged must say so rather than nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyKept = (asked: string, outcomes: TreeOutcome[], start: number, trees: Tree[]): string => {
///   const found = outcomes.find((outcome) => outcome.tree === asked);
///   if (found === undefined) return trees.slice(0, start).some((tree) => tree.path === asked) ? `why ${asked}: the pass started after it, so it was not judged` : `why ${asked}: it is not one of this base's trees`;
///   const verdict = found.verdict;
///   if ('keep' in verdict) return `why ${asked}: kept, because ${verdict.keep.why}`;
///   if ('removed' in verdict) return `why ${asked}: ${verdict.removed.reason}`;
///   if ('skip' in verdict) return `why ${asked}: skipped, ${verdict.skip}`;
///   return `why ${asked}: partly removed, ${verdict.partlyRemoved.remaining}`;
/// };
/// ```
pub(super) fn why_kept(
    asked: &Path,
    outcomes: &[TreeOutcome],
    start: usize,
    trees: &[Tree],
    dry_run: bool,
) -> String {
    for outcome in outcomes {
        if !same_tree(&outcome.tree, asked) {
            continue;
        }
        return match &outcome.verdict {
            TreeVerdict::Keep(kept) => {
                format!("  why {}: kept, because {}", asked.display(), kept.why)
            }
            // What: the verb a real pass and a dry run print is the one each of them did, so the same sentence is not printed for two
            // different outcomes.
            // Why: a dry run printed a removed tree's reason with no verb, and read as a removal that had happened
            // (Low 5 of the alpha.21 read).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const verb = dryRun ? 'would remove' : 'removed';
            // ```
            TreeVerdict::Removed {
                reason,
                ..
            } => format!(
                "  why {}: {}: {reason}",
                asked.display(),
                if dry_run { "would remove" } else { "removed" }
            ),
            TreeVerdict::Skip(why) => format!("  why {}: skipped, {why}", asked.display()),
            TreeVerdict::PartlyRemoved {
                remaining,
                ..
            } => format!("  why {}: partly removed, {remaining}", asked.display()),
        };
    }
    for (index, tree) in trees.iter().enumerate() {
        if !same_tree(&tree.path, asked) {
            continue;
        }
        if index < start {
            return format!(
                "  why {}: the pass started after it, so it was not judged",
                asked.display()
            );
        }
    }
    // What: a tree of this base that is after the recorded position and has no outcome is one the deadline stopped the pass before,
    // and a tree of another base is the one sentence that says so.
    // Why: both fell to "it is not one of the trees of this base", which was false for a tree the deadline left unjudged
    // (Low 5 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (trees.slice(start).some((tree) => sameTree(tree.path, asked))) return `why ${asked}: the deadline stopped this pass before it was judged`;
    // ```
    if trees[start..].iter().any(|tree| {
        return same_tree(&tree.path, asked);
    }) {
        return format!(
            "  why {}: the deadline stopped this pass before it was judged",
            asked.display()
        );
    }
    return format!(
        "  why {}: it is not one of the trees of this base",
        asked.display()
    );
}
