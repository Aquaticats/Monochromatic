//! What:
//! What a pass does with one tree the decision qualified:
//! answer it as one it would remove,
//! or take it under the protocol that locks it,
//! reads it again,
//! scans every process and claims it.
//! Why:
//! The two answers share the question of whether a profile directory can be locked at all,
//! and both have to stop at the deadline rather than decide on what they read so far:
//! a dry run says the same sentence as a real pass about a directory with no lock file
//! (Low 1 of the alpha.22 read),
//! and a walk the deadline stopped takes the tree back out of the pass's count,
//! because nothing was decided about it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Outcome = { verdict: TreeVerdict } | 'cut'
//! export function outcomeOf(tree: Tree, qualified: QualifiedRemoval, trash: string, env: GuardEnvironment, now: number, dryRun: boolean, deadline: Deadline, log: string[]): Outcome
//! ```

/// What the pass decided about one tree it judged.
use super::idle_policy_and_verdicts::TreeVerdict;
/// The removal of one qualified tree under the protocol.
use super::qualified_tree_removal::collect_one;
/// The decision's answer for a tree that qualifies.
use super::tree_qualification::QualifiedRemoval;
/// The tree being judged,
/// the walk over its profile directories,
/// the size of it and the rule bytes are counted by.
use crate::lean_build_trees::{
    Tree,
    WalkUnknown,
    profile_without_a_lock_file,
};
/// The environment the guards and the scan read.
use crate::lean_guard::GuardEnvironment;
/// The run's deadline.
use crate::lean_identity::Deadline;
/// The rule the tool counts disk bytes by.
use crate::lean_removal::allocated_bytes_of;
/// The streaming log line.
use crate::lean_run_report::emit;
/// The size of one tree.
use crate::lean_sizes::tree_bytes;
/// The borrowed and owned path types the trash and the profile directory are named by.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `pub(super) enum Outcome` is the pass's answer for one qualified tree:
/// the verdict it reports,
/// or that a walk the deadline stopped took the tree out of this pass's count.
/// Why:
/// The count is the position the next run continues from,
/// so a tree the pass only walked halfway may not be counted as judged,
/// and the pass may not go on after a walk the deadline ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { kind: 'verdict'; verdict: TreeVerdict } | { kind: 'cut' };
/// ```
pub(super) enum Outcome {
    /// What the pass did with the tree.
    Verdict(
        /// The tree's fate.
        TreeVerdict,
    ),
    /// A walk the deadline stopped,
    /// so the tree is not judged and the pass stops.
    Cut,
}

/// What:
/// `pub(super) fn outcome_of(tree, qualified, trash, environment, now, dry_run, deadline, log) -> Outcome` answers one qualified tree,
/// as a dry run that removes nothing or as a real pass that removes it.
/// Why:
/// A dry run cannot take the locks,
/// so it answers the question a real pass asks first:
/// whether every profile directory of the tree holds a Cargo lock file.
/// A tree with one that does not is skipped by both runs under the same sentence.
/// A real pass hands the tree to the protocol,
/// which holds the mount points its reason rests on,
/// takes the locks,
/// reads the tree again under them,
/// scans every process and claims it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function outcomeOf(tree, qualified, trash, env, now, dryRun, deadline, log): Outcome
/// ```
pub(super) fn outcome_of(
    tree: &Tree,
    qualified: &QualifiedRemoval,
    trash: &Path,
    environment: &GuardEnvironment,
    now: i64,
    dry_run: bool,
    deadline: &Deadline,
    log: &mut Vec<String>,
) -> Outcome {
    if dry_run {
        // What: `profile_without_a_lock_file` answers the directory with no lock file, a folder nothing could list, or a cut.
        // Why: a real pass cannot lock such a directory either, so both runs say the same sentence about it, and a cut decides nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lockless = profileWithoutALockFile(tree.path, deadline); if (lockless.kind === 'deadline-passed') return 'cut'; if (lockless.kind === 'folder-not-read') return { verdict: { skip: `${lockless.notRead.folder}: ${lockless.notRead.why}` } }; if (lockless.profile !== undefined) return { verdict: { skip: `${lockless.profile}: ${NO_LOCK_FILE}` } };
        // ```
        let lockless: Option<PathBuf> = match profile_without_a_lock_file(&tree.path, deadline) {
            Ok(missing_lock) => missing_lock,
            Err(WalkUnknown::DeadlinePassed) => return Outcome::Cut,
            // What: a folder nothing could list skips the tree, and the line names the folder and why, as a real pass does.
            // Why: a profile directory behind the failure is one no real pass can lock, so the tree is never removed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Err(FolderNotRead): return { verdict: { skip: `${notRead.folder}: ${notRead.why}` } };
            // ```
            Err(WalkUnknown::FolderNotRead(not_read)) => {
                return Outcome::Verdict(TreeVerdict::Skip(format!(
                    "{:?}: {}",
                    not_read.folder, not_read.why
                )));
            }
        };
        if let Some(without_a_lock) = lockless {
            return Outcome::Verdict(TreeVerdict::Skip(format!(
                "{}: {}",
                without_a_lock.display(),
                crate::lean_guard::NO_LOCK_FILE
            )));
        }
        let bytes: u64 = tree_bytes(&tree.path, deadline, allocated_bytes_of).bytes;
        emit(
            log,
            format!(
                "would remove tree {} ({bytes} disk bytes): {}",
                tree.path.display(),
                qualified.reason
            ),
        );
        return Outcome::Verdict(TreeVerdict::Removed {
            reason: qualified.reason.clone(),
            bytes,
        });
    }
    // What: `the_removal_of_a_qualified_tree_begins()` lets a control make the file system the tree's reason rests on leave at the
    // moment this removal starts.
    // Why: the window the finding of issue 6856 is about lies between the rule's question and the last look before the rename,
    // and no control can time an unmount into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theRemovalOfAQualifiedTreeBegins();
    // ```
    #[cfg(test)]
    crate::failpoints::idle_tree_reads::the_removal_of_a_qualified_tree_begins();
    return Outcome::Verdict(collect_one(
        tree,
        &qualified.reason,
        &qualified.mount_points,
        trash,
        environment,
        now,
        qualified.needed,
        deadline,
        log,
    ));
}
