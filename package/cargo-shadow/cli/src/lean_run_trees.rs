//! What:
//! The idle-trees mechanism of `cargo-shadow lean run`:
//! what a pass over the host build base's trees found,
//! and the summary it reports.
//! Why:
//! One pass over thirty thousand trees is the longest mechanism of the run,
//! so what it counts and where it stopped are written and tested here,
//! apart from the run's order and its other steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function treeReport(trees: Tree[], start: number, options: RunOptions, deadline: Deadline, env: GuardEnvironment, base: string, pinned: Set<string>): MechanismReport
//! ```

/// Sets and paths.
use std::{
    collections::HashSet,
    path::{
        Path,
        PathBuf,
    },
};

/// The trees of the host build base,
/// and the folders of it this pass could not list.
use crate::lean_build_trees::{
    NotABuildTree,
    NotRead,
    SourceScopes,
    Tree,
    TreeListing,
    list_trees_with_the_folders_not_listed,
};
/// The guard's environment.
use crate::lean_guard::GuardEnvironment;
/// The run's deadline and the clock the idle periods are measured against.
use crate::lean_identity::Deadline;
/// The tree collection and its verdicts.
use crate::lean_idle_trees::{
    IdlePolicy,
    KEEP_CAUSES,
    KeepCause,
    TreeOutcome,
    TreeVerdict,
    collect_idle_trees,
};
/// The idle periods of the trees.
use crate::lean_policy::{
    TREE_IDLE_SECONDS,
    UNIDENTIFIED_TREE_IDLE_SECONDS,
};
/// The retirement of the dated nightlies a tree's folder names,
/// which this pass counts under.
use crate::lean_run::Retirement;
/// The run's options and the report of one mechanism.
use crate::lean_run::{
    MechanismReport,
    RunOptions,
};
/// The names the checkouts pin,
/// and the pin files that could not be read.
use crate::lean_rustup_toolchains::Pins;
/// The line a run prints for one tree a person named with `--why-tree`.
mod why_kept;
/// Imports that one line.
use self::why_kept::why_kept;
/// The figures the summary line shows.
use crate::lean_run_report::gib;

/// What:
/// `pub struct TreeTally` is what a pass over the trees found,
/// by count,
/// so the summary line is written and tested in one place.
/// Why:
/// A tree that was only partly removed is neither removed nor skipped,
/// and a summary that counted it as either would say something untrue about it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TreeTally {
    /// Trees the pass judged.
    pub judged: usize,
    /// Trees it was given.
    pub given: usize,
    /// Trees removed whole.
    pub removed: usize,
    /// Disk bytes they freed.
    pub bytes: u64,
    /// Trees of which part stayed.
    pub partly: usize,
    /// Disk bytes their partial removals freed.
    pub partly_bytes: u64,
    /// Trees kept.
    pub kept: usize,
    /// How many of them were kept under each kind of reason,
    /// in the order `KEEP_CAUSES` names them.
    pub kept_by_cause: Vec<(KeepCause, usize)>,
    /// Trees skipped for a reason other than the deadline.
    pub skipped: usize,
    /// Trees judged on a gone absolute lead while their files also listed relative prerequisites,
    /// whether removed,
    /// would be removed,
    /// or kept inside the seven-day period.
    pub gone_lead_with_relative: usize,
}

/// What:
/// `pub fn line(&self, verb: &str) -> String` is the idle-trees summary line.
/// Why:
/// It says how far the pass got out of what it was given,
/// and it counts a partly removed tree as partly removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = (tally: TreeTally, verb: string): string => `idle trees: ${tally.judged} of ${tally.given} trees judged; ${verb} ${tally.removed} (${gib(tally.bytes)} by disk blocks); partly removed ${tally.partly} (${gib(tally.partlyBytes)} by disk blocks freed, what stayed is named); kept ${tally.kept}; skipped ${tally.skipped}`;
/// ```
impl TreeTally {
    /// The summary line,
    /// with the verb the run earns (`removed` or `would remove`).
    pub fn line(
        &self,
        verb: &str,
    ) -> String {
        return format!(
            "idle trees: {} of {} trees judged; {verb} {} ({} by disk blocks); partly removed {} ({} by disk blocks freed, what stayed is named); kept {}; skipped {}",
            self.judged,
            self.given,
            self.removed,
            gib(self.bytes),
            self.partly,
            gib(self.partly_bytes),
            self.kept,
            self.skipped
        );
    }
}

/// What:
/// `pub(crate) fn trees_in_order(base: &Path, deadline: &Deadline) -> Option<Vec<Tree>>` lists the base's trees in one order,
/// so a position in that order names the same place on the next run,
/// and answers nothing when the deadline stopped the listing.
/// Why:
/// The record of where a pass stopped is a path,
/// and it is only a position if the list it indexes is ordered the same way every time.
/// It is a test's entry and not the pass's:
/// the pass lists the trees with the folders of the base it could not list,
/// which `trees_in_order_with_the_folders_not_listed` answers,
/// so a control that judges trees it built itself needs no folder line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const treesInOrder = (base: string, deadline: Deadline): Tree[] | undefined => listTrees(base, deadline)?.sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
/// ```
#[cfg(test)]
pub(crate) fn trees_in_order(
    base: &Path,
    deadline: &Deadline,
) -> Option<Vec<Tree>> {
    return match trees_in_order_with_the_folders_not_listed(base, deadline) {
        Some(mut listing) => {
            listing.trees.sort_by(by_path);
            Some(listing.trees)
        }
        None => None,
    };
}

/// What:
/// `pub(crate) fn trees_in_order_with_the_folders_not_listed(base: &Path, deadline: &Deadline) -> Option<TreeListing>` is the same listing in the
/// same order,
/// with the folders of the base this pass could not list,
/// and nothing when the deadline stopped the listing.
/// Why:
/// A folder that is there and cannot be listed hides the trees inside it,
/// and a pass that counted the base as whole left them out with no line
/// (Medium 3 of the second-pass read of `0.1.5-alpha.25`).
/// The listing of a loaded base is itself longer than a bound,
/// so the deadline reaches it and the pass judges nothing when it was cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const treesInOrderWithTheFoldersNotListed = (base: string, deadline: Deadline): TreeListing | undefined => { const listing = listTreesWithTheFoldersNotListed(base, deadline); listing?.trees.sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0); return listing; };
/// ```
pub(crate) fn trees_in_order_with_the_folders_not_listed(
    base: &Path,
    deadline: &Deadline,
) -> Option<TreeListing> {
    let mut listing: TreeListing = list_trees_with_the_folders_not_listed(base, deadline)?;
    listing.trees.sort_by(by_path);
    return Some(listing);
}

/// What:
/// `pub(crate) fn by_path(left: &Tree, right: &Tree) -> std::cmp::Ordering` is the order a recorded position indexes.
/// Why:
/// Two runs must walk the trees in the same order for a key to name a place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const byPath = (left: Tree, right: Tree): number => left.path < right.path ? -1 : left.path > right.path ? 1 : 0;
/// ```
fn by_path(
    left: &Tree,
    right: &Tree,
) -> std::cmp::Ordering {
    return left.path.cmp(&right.path);
}

/// Re-exports the comparison of two spellings of one tree,
/// which lives in a file of its own because this one has no code line left (`rust/max-lines`,
/// 300),
/// and keeps its path for the caller that answers `--why-tree`.
pub(crate) use crate::lean_run::tree_spellings::same_tree;

/// What:
/// `pub(crate) fn counted_by_cause(outcomes: &[TreeOutcome]) -> Vec<(KeepCause, usize)>` is one count per cause a pass can keep a tree
/// for,
/// in the order `KEEP_CAUSES` names them.
/// Why:
/// It is the `kept by reason` line a person reads,
/// and the count is the one place a cause is missed:
/// a cause that is not in `KEEP_CAUSES` is counted nowhere,
/// so every count starts at zero for every cause and the control that covers each of them reads this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const countedByCause = (outcomes: TreeOutcome[]): [KeepCause, number][] => { const counted = KEEP_CAUSES.map((cause) => [cause, 0] as [KeepCause, number]); for (const outcome of outcomes) { if ('keep' in outcome.verdict) { const found = counted.find(([cause]) => cause === outcome.verdict.keep.cause); if (found !== undefined) found[1] += 1; } } return counted; };
/// ```
pub(crate) fn counted_by_cause(outcomes: &[TreeOutcome]) -> Vec<(KeepCause, usize)> {
    let mut counted: Vec<(KeepCause, usize)> = KEEP_CAUSES
        .iter()
        .map(|cause| {
            return (*cause, 0);
        })
        .collect();
    for outcome in outcomes {
        let TreeVerdict::Keep(kept) = &outcome.verdict else {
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

/// What:
/// `pub(crate) fn tree_report(trees: &[Tree], start: usize, options: &RunOptions, deadline: &Deadline, environment: &GuardEnvironment, scopes: &SourceScopes, pinned: &Pins) -> MechanismReport`
/// runs mechanism C from the recorded position and returns its summary lines and where it stopped.
/// Why:
/// It reports removed trees by count and size,
/// a tree that was only partly removed as such,
/// the trees the deadline left for the next run,
/// and every kept or skipped tree by its reason.
/// The trees before the recorded position go in as guards rather than as work:
/// they are not judged again,
/// and the trees this pass does judge cannot be removed while one of them records a workspace inside them.
/// It is a test's entry and not the pass's:
/// the pass answers the folders of the base it could not list through `tree_report_with_the_folders_not_listed`,
/// and a control whose fixture is whole has none to answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treeReport(trees: Tree[], start: number, options: RunOptions, deadline: Deadline, env: GuardEnvironment, scopes: SourceScopes, pinned: Pins): MechanismReport
/// ```
#[cfg(test)]
pub(crate) fn tree_report(
    trees: &[Tree],
    start: usize,
    options: &RunOptions,
    deadline: &Deadline,
    environment: &GuardEnvironment,
    scopes: &SourceScopes,
    pinned: &Pins,
) -> MechanismReport {
    return tree_report_with_the_folders_not_listed(
        trees,
        &[],
        &[],
        start,
        options,
        deadline,
        environment,
        scopes,
        pinned,
    );
}

/// What:
/// `pub(crate) fn tree_report_with_the_folders_not_listed(trees: &[Tree], folders_not_listed: &[NotRead], directories_left_alone: &[NotABuildTree], start: usize, options: &RunOptions, deadline: &Deadline, environment: &GuardEnvironment, scopes: &SourceScopes, pinned: &Pins) -> MechanismReport`
/// is the trees pass's report,
/// with one line for each folder of the base the listing could not read,
/// and one line for each directory of the base that holds nothing of Cargo's.
/// Why:
/// The trees behind such a folder are not judged and not counted,
/// so a person who reads the count alone reads a base the pass never finished as one it did,
/// and the line names the folder and why
/// (Medium 3 of the second-pass read of `0.1.5-alpha.25`).
/// A directory that is not a build tree is neither judged nor removed,
/// so the count does not mention it,
/// and the line that does is the only record a person has that the pass saw it and left it alone.
/// What the counts and the words of the reasons say is another reading's,
/// so the line stands on its own and changes neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treeReportWithTheFoldersNotListed(trees: Tree[], foldersNotListed: NotRead[], directoriesLeftAlone: NotABuildTree[], start: number, options: RunOptions, deadline: Deadline, env: GuardEnvironment, scopes: SourceScopes, pinned: Pins): MechanismReport
/// ```
pub(crate) fn tree_report_with_the_folders_not_listed(
    trees: &[Tree],
    folders_not_listed: &[NotRead],
    directories_left_alone: &[NotABuildTree],
    start: usize,
    options: &RunOptions,
    deadline: &Deadline,
    environment: &GuardEnvironment,
    scopes: &SourceScopes,
    pinned: &Pins,
) -> MechanismReport {
    // What: `retirement` is the nightlies this pass retires and the ones it would retire if no pin file had gone unread.
    // Why: a tree kept because a read the pass could not make switched retirement off is counted under a cause of its own, so a
    // person reading the counts does not take it for a tree whose workspace is there
    // (Low 5 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const retirement = retirement(trees, pinned);
    // ```
    let retirement: Retirement = crate::lean_run::retirement_of(trees, pinned);
    let retired: HashSet<String> = retirement.names.clone();
    let policy: IdlePolicy = IdlePolicy {
        idle_seconds: TREE_IDLE_SECONDS,
        unidentified_idle_seconds: UNIDENTIFIED_TREE_IDLE_SECONDS,
    };
    let earlier: &[Tree] = &trees[..start];
    let chosen: &[Tree] = &trees[start..];
    let mut log: Vec<String> = Vec::new();
    let collection = collect_idle_trees(
        chosen,
        earlier,
        scopes,
        &retired,
        &retirement.would_be_names,
        &policy,
        environment,
        crate::lean_clock::pass_now(),
        options.dry_run,
        deadline,
        &mut log,
    );
    let mut tally: TreeTally = TreeTally {
        judged: collection.judged,
        given: chosen.len(),
        kept_by_cause: counted_by_cause(&collection.outcomes),
        gone_lead_with_relative: collection.gone_lead_with_relative,
        ..TreeTally::default()
    };
    let mut skips: Vec<String> = Vec::new();
    let mut leftovers: Vec<String> = Vec::new();
    for outcome in &collection.outcomes {
        match &outcome.verdict {
            TreeVerdict::Removed {
                bytes: freed,
                ..
            } => {
                tally.removed += 1;
                tally.bytes += freed;
            }
            TreeVerdict::PartlyRemoved {
                bytes: freed,
                remaining,
                ..
            } => {
                tally.partly += 1;
                tally.partly_bytes += freed;
                leftovers.push(format!(
                    "  partly removed {}: {remaining}",
                    outcome.tree.display()
                ));
            }
            TreeVerdict::Keep(_) => {
                tally.kept += 1;
            }
            TreeVerdict::Skip(why) => {
                tally.skipped += 1;
                skips.push(format!("  skipped {}: {why}", outcome.tree.display()));
            }
        }
    }
    let verb: &str = if options.dry_run {
        "would remove"
    } else {
        "removed"
    };
    let mut lines: Vec<String> = vec![tally.line(verb)];
    // What: one line for each folder of the base the listing could not read, after the count it qualifies.
    // Why: the trees inside such a folder were neither judged nor counted, and a count that does not say so reads as the whole
    // base (Medium 3 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of foldersNotListed.slice(0, 25)) lines.push(`  a folder of the base could not be listed, so the trees inside it were not judged: ${folder.folder}: ${folder.why}`); if (foldersNotListed.length > 25) lines.push(`  and ${foldersNotListed.length - 25} more such folder(s)`);
    // ```
    for folder in folders_not_listed.iter().take(25) {
        lines.push(format!(
            "  a folder of the base could not be listed, so the trees inside it were not judged: {}: {}",
            folder.folder.display(),
            folder.why
        ));
    }
    if folders_not_listed.len() > 25 {
        lines.push(format!(
            "  and {} more such folder(s)",
            folders_not_listed.len() - 25
        ));
    }
    // What: one line for each directory of the base that holds nothing of Cargo's, after the folders the pass could not read.
    // Why: such a directory is not judged and not counted, so without this line a person never learns that the pass saw a
    // directory of their own and left it alone, which is the whole of what happens to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const left of directoriesLeftAlone.slice(0, 25)) lines.push(`  a directory of the base that is not a build tree is left alone, not judged and not removed: ${left.folder}: ${left.why}`); if (directoriesLeftAlone.length > 25) lines.push(`  and ${directoriesLeftAlone.length - 25} more such directory(ies)`);
    // ```
    for left in directories_left_alone.iter().take(25) {
        lines.push(format!(
            "  a directory of the base that is not a build tree is left alone, not judged and not removed: {}: {}",
            left.folder.display(),
            left.why
        ));
    }
    if directories_left_alone.len() > 25 {
        lines.push(format!(
            "  and {} more such directory(ies)",
            directories_left_alone.len() - 25
        ));
    }
    // What: one line says that no tree is retired under a toolchain while a pin file the pass could not read may name one.
    // Why: the trees of that toolchain are then judged by their own evidence alone, and a reader of the counts must see why
    // (High 1 of the alpha.22 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pinned.unreadReason() !== undefined) lines.push(`  no tree is judged on a retired toolchain: ${pinned.unreadReason()}`);
    // ```
    if let Some(why) = pinned.unread_reason() {
        lines.push(format!("  no tree is judged on a retired toolchain: {why}"));
    }
    // What: `kept_by_cause` is printed as one line, one phrase and count per kind, so a person can see why the rest stayed.
    // Why: a dry run that printed only `kept 14` left every kept tree unexplained (Low 4 of the alpha.20 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counted = tally.keptByCause.filter(([, count]) => count > 0).map(([cause, count]) => `${count} ${words(cause)}`);
    // ```
    // What: one line counts the trees judged on a gone absolute lead while the same files also listed relative prerequisites.
    // Why: a relative prerequisite names no lead here because the reader cannot resolve it, so such a tree reaches the seven-day bar
    // on evidence that may name a source that exists, and the owner decides from this number whether the bar should weigh them
    // (Medium 3 of the alpha.22 read).
    // The count is raised where the evidence decides, before the guards and before the lock, so a tree a real pass then skips is
    // counted too, and the line said only what happened to the trees that went or were kept, which read as a count of those
    // (Low 5 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (tally.judged > 0) lines.push(`  judged on a gone absolute lead while the same files also list relative prerequisites: ${tally.goneLeadWithRelative} tree(s) judged on that evidence, whether they went, were kept inside their period, or were skipped`);
    // ```
    if tally.judged > 0 {
        lines.push(format!(
            "  judged on a gone absolute lead while the same files also list relative prerequisites, which name no lead because the reader cannot resolve them: {} tree(s) judged on that evidence, whether they went, were kept inside their period, or were skipped; the seven-day bar reaches these and the twenty-one-day bar does not",
            tally.gone_lead_with_relative
        ));
    }
    if tally.kept > 0 {
        let mut counted: Vec<String> = Vec::new();
        for (cause, count) in &tally.kept_by_cause {
            if *count > 0 {
                counted.push(format!("{count} {}", cause.words()));
            }
        }
        lines.push(format!("  kept by reason: {}", counted.join("; ")));
    }
    // What: the tree each `--why-tree` path named, with the reason the pass kept it.
    // Why: a count says how many trees a reason kept, and a person asking about one tree needs that one tree's sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const asked of options.whyTrees) lines.push(whyLine(asked, outcomes, start, trees));
    // ```
    for asked in &options.why_trees {
        lines.push(why_kept(
            asked,
            &collection.outcomes,
            start,
            trees,
            options.dry_run,
        ));
    }
    if options.dry_run && tally.removed > 0 {
        // What: one sentence saying what a dry run cannot show.
        // Why: a real pass removes an origin before it judges the copies that sort after it, so a copy this dry run keeps can
        // read as abandoned in the pass that removes its origin (Medium 1 of the alpha.20 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push('  a dry run claims nothing, so it cannot show ...');
        // ```
        lines.push(String::from(
            "  a dry run removes nothing, so it cannot show what a real pass does after it removes an origin: a tree it keeps because another tree is still there can read as abandoned in the pass that removes that other tree",
        ));
    }
    if start > 0 {
        lines.push(format!(
            "  this pass started after {}, the tree the last run stopped at",
            trees[start - 1].path.display()
        ));
    }

    // What: `unfinished` says whether the pass judged fewer trees than its window holds, and `resume_after` is the place the next
    // pass starts after, which the collection answered.
    // Why: the pass judges the oldest write first and the position is a path, so the count of judged trees indexes no place in the
    // list; and a pass the deadline stopped before it judged one keeps the place it started at
    // (`lean_idle_trees.rs`, the end of `collect_idle_trees`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unfinished = collection.judged < chosen.length; const resumeAfter = collection.resumeAfter;
    // ```
    let unfinished: bool = collection.judged < chosen.len();
    let resume_after: Option<PathBuf> = collection.resume_after.clone();
    // What: a pass the deadline stopped before it judged one says which read of every tree it ended in, and that it judged nothing.
    // Why: the records of the base are the guard list a removal needs and the ages of its trees are the order it judges them in, and
    // neither read may be cut short by a pass that then decides a removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (collection.stoppedBeforeJudging !== undefined) lines.push(`  the deadline passed while this pass read ${collection.stoppedBeforeJudging.words()} of ${chosen.length} trees, so it judged nothing: ...`);
    // ```
    if let Some(cut) = collection.stopped_before_judging {
        lines.push(format!(
            "  the deadline passed while this pass read {} of {} trees, so it judged nothing: a removal needs the whole base's records as its guard and the whole window's ages as its order",
            cut.words(),
            chosen.len()
        ));
    } else if unfinished && let Some(last) = &collection.resume_after {
        lines.push(format!(
            "  the deadline passed after {} of {} trees, at {}; the next run continues after it",
            collection.judged,
            chosen.len(),
            last.display()
        ));
    }
    lines.extend(leftovers.into_iter().take(25));
    lines.extend(skips.into_iter().take(25));
    return MechanismReport {
        lines,
        resume_after,
    };
}
