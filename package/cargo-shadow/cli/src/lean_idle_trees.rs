//! What:
//! Mechanism C,
//! the collection of verified-idle trees in the host build base.
//! Why:
//! Worktrees created and discarded leave their build trees behind forever
//! (`doc/decision/cargo-build-dir-host-cache.md`,
//! "Throwaway worktree builds outlive their worktree").
//! A tree is removed only when all hold:
//! its workspace is gone (confirmed absent,
//! or it belongs to a retired toolchain,
//! or nothing identifies its workspace and it has been idle
//! longer),
//! it has been idle longer than the period for its case,
//! no other tree's workspace lies inside it,
//! every profile directory yields its build locks without waiting,
//! a scan of every process finds none using anything under it,
//! and its identity is the one judged.
//! The tree root is renamed into the trash while the locks are held,
//! the locks are released,
//! and the trash is deleted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function collectIdleTrees(base: string, policy: IdlePolicy, env: GuardEnvironment, now: number, dryRun: boolean): TreeOutcome[]
//! ```
//!
//! The collection's parts are one file each:
//! the idle periods and what a pass says it did (`idle_policy_and_verdicts.rs`),
//! the decision that a tree qualifies (`tree_qualification.rs`),
//! the records that guard other trees (`workspace_guards.rs`),
//! and the removal of one qualified tree (`qualified_tree_removal.rs`).

/// The streaming log line.
use crate::lean_run_report::emit;
/// The paths and sets it keeps.
use std::{
    collections::HashSet,
    path::PathBuf,
};

/// The tree readers.
use crate::lean_build_trees::{
    ActivityUnknown,
    SourceScopes,
    Tree,
    Workspace,
    last_activity,
    workspace_of,
};
/// The environment the guards read.
use crate::lean_guard::GuardEnvironment;
/// The run's deadline and the check that an entry's absence is confirmed.
use crate::lean_identity::{
    Deadline,
    missing,
};
/// Imports the names this file uses from `crate::lean_removal`.
use crate::lean_removal::{
    TRASH_DIRECTORY_NAME,
    allocated_bytes_of,
    empty_trash,
    modes_named,
};
/// Imports the names this file uses from `crate::lean_sizes`.
use crate::lean_sizes::tree_bytes;

/// The idle periods of mechanism C and what a pass says it did with each tree.
mod idle_policy_and_verdicts;
/// The removal of one qualified tree under the protocol.
mod qualified_tree_removal;
/// The decision that one tree qualifies for removal.
mod tree_qualification;
/// The records that guard another tree from being removed.
mod workspace_guards;

/// Re-exports the idle periods and what a pass says it did with each tree.
pub use self::idle_policy_and_verdicts::{
    IdlePolicy,
    KEEP_CAUSES,
    KeepCause,
    KeepReason,
    TreeCollection,
    TreeOutcome,
    TreeVerdict,
};
/// Imports the removal of one qualified tree.
use self::qualified_tree_removal::collect_one;
/// Imports the decision that a tree qualifies.
use self::tree_qualification::qualifies;
/// Re-exports the guard list the records of the trees make.
pub use self::workspace_guards::ledger_roots;
/// Imports the record questions a pass asks of the guard list.
use self::workspace_guards::{
    holds_other_workspace,
    records_a_workspace_inside,
};
/// What:
/// `pub fn collect_idle_trees(...) -> TreeCollection`
/// judges every tree it is given and removes the ones that qualify,
/// holding the workspaces the trees it is not given record as guards.
/// Why:
/// It is mechanism C.
/// A dry run reports what would be removed with its size and removes nothing.
/// The deadline stops the judging,
/// and the count of judged trees is where the next run continues from.
/// The trees before the position this pass continues from are still trees of the base,
/// and a tree this pass judges may hold one of their workspaces:
/// the guard covers them too,
/// so resuming never loses the guard a pass from the front had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function collectIdleTrees(trees: Tree[], earlier: Tree[], scopes: SourceScopes, retired: Set<string>, policy: IdlePolicy, env: GuardEnvironment, now: number, dryRun: boolean, deadline: Deadline, log: string[]): TreeCollection
/// ```
pub fn collect_idle_trees(
    trees: &[Tree],
    earlier: &[Tree],
    scopes: &SourceScopes,
    retired: &HashSet<String>,
    policy: &IdlePolicy,
    environment: &GuardEnvironment,
    now: i64,
    dry_run: bool,
    deadline: &Deadline,
    log: &mut Vec<String>,
) -> TreeCollection {
    let mut collection: TreeCollection = TreeCollection::default();
    // The workspaces are read once for the whole list, before the deadline applies to the judging,
    // so the run says how long that took: it is a fixed cost of every pass, however small the bound is.
    let reading_began: std::time::Instant = std::time::Instant::now();
    // The trees this pass does not judge are guards all the same, so their records are read first:
    // a resumed pass starts in the middle of the list, and a tree before that position may record a workspace
    // inside a tree this pass would otherwise remove.
    let mut roots: Vec<(PathBuf, PathBuf)> = ledger_roots(earlier, deadline);
    // Read once and kept: the same answer decides whether a tree holds another tree's workspace,
    // and whether the tree itself qualifies.
    let mut workspaces: Vec<Workspace> = Vec::with_capacity(trees.len());
    for tree in trees {
        // What: `workspace_of(tree, scopes, deadline)` is handed the tree itself, so the ledger of a keyed folder can be checked
        // against the key its folder's name carries.
        // Why: A ledger written for another workspace is no record of this one, and believing it removed a live tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = workspaceOf(tree, scopes);
        // ```
        // What: `workspace_of(tree, scopes, deadline)` reads every dependency-information file of the tree, and answers that it could
        // not read one rather than deciding on the leads of the files it did read.
        // Why: the deadline is the read's bound on time, and a read it stopped keeps the tree (Medium 1 of the alpha.21 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = workspaceOf(tree, scopes, deadline);
        // ```
        let found: Workspace = workspace_of(tree, scopes, deadline);
        if let Workspace::Known(root) = &found {
            roots.push((tree.path.clone(), root.clone()));
        }
        workspaces.push(found);
    }
    if !trees.is_empty() || !earlier.is_empty() {
        emit(
            log,
            format!(
                "read the recorded workspace of {} trees in {} s",
                trees.len() + earlier.len(),
                reading_began.elapsed().as_secs()
            ),
        );
    }
    // What: `scopes.base().join(TRASH_DIRECTORY_NAME)` is the trash folder the claimed tree is moved into, which must be on the
    // same file system as the base.
    // Why: The claim is an atomic rename, and a rename across file systems is a copy that can be interrupted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trash = join(scopes.base, TRASH_DIRECTORY_NAME);
    // ```
    let trash: PathBuf = scopes.base().join(TRASH_DIRECTORY_NAME);
    if !dry_run {
        let sweep = empty_trash(&trash);
        // What: every entry the sweep deleted is named, and every entry it left because this tool never writes a name like that is
        // named with the reason.
        // Why: the sweep emptied the trash without a line, so an entry a person had been told would stay for them went silently
        // (Low 9 of the alpha.21 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const path of sweep.deleted) emit(`finished an earlier run's claim in ${path}`);
        // for (const path of sweep.left) emit(`left ${path} in ${trash}: its name is not one this tool's claims have`);
        // ```
        for path in &sweep.deleted {
            emit(log, format!("finished an earlier run's claim in {path}"));
        }
        for path in &sweep.left {
            emit(
                log,
                format!(
                    "left {path} in {}: its name is not one this tool's claims have, so it was not deleted",
                    trash.display()
                ),
            );
        }
        if !sweep.modes_added.is_empty() {
            emit(
                log,
                format!(
                    "finished an earlier run's deletion in {} ({} disk bytes){};",
                    trash.display(),
                    sweep.bytes,
                    modes_named(&sweep.modes_added)
                ),
            );
        }
        for failure in sweep.failures {
            emit(
                log,
                format!(
                    "could not finish an earlier run's deletion in {}: {failure}",
                    trash.display()
                ),
            );
        }
    }
    for (index, tree) in trees.iter().enumerate() {
        if deadline.passed() {
            break;
        }
        // What: `missing(&tree.path)` asks whether the tree is confirmed absent before its idleness is read.
        // Why: a tree that went between the listing and the judgement read as idle since the epoch, and a dry run said it
        // would remove a tree of nought bytes (Low C of the alpha.20 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (missing(tree.path)) { outcomes.push({ tree: tree.path, verdict: { keep: { cause: 'gone-before-judged' } } }); continue; }
        // ```
        if missing(&tree.path) {
            collection.outcomes.push(TreeOutcome {
                tree: tree.path.clone(),
                verdict: TreeVerdict::Keep(KeepReason {
                    cause: KeepCause::GoneBeforeJudged,
                    why: String::from("it was gone before this pass judged it"),
                }),
            });
            continue;
        }
        let activity: i64 = match last_activity(&tree.path, deadline) {
            Ok(read) => read,
            Err(ActivityUnknown::DeadlinePassed) => {
                // Its idleness was not read, so nothing was decided about it: the next run judges it first.
                break;
            }
            // What: a folder the activity read could not list keeps the tree, and the line names the folder and why.
            // Why: a write in a folder nobody could list may be the newest write of the tree, so nothing shows it idle
            // (Medium 1 of the alpha.22 read).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if ('folderNotRead' in activity) { outcomes.push({ tree, verdict: { keep: { cause: 'unread-information', why: `the folder ${folder} could not be listed, so its writes were not read: ${why}` } } }); continue; }
            // ```
            Err(ActivityUnknown::FolderNotRead(not_read)) => {
                collection.judged += 1;
                collection.outcomes.push(TreeOutcome {
                    tree: tree.path.clone(),
                    verdict: TreeVerdict::Keep(KeepReason {
                        cause: KeepCause::UnreadInformation,
                        why: format!(
                            "the folder {:?} could not be listed, so its writes were not read: {}",
                            not_read.folder, not_read.why
                        ),
                    }),
                });
                continue;
            }
        };
        collection.judged += 1;
        let (reason, needed): (String, i64) =
            match qualifies(tree, &workspaces[index], retired, policy, now, activity) {
                Ok(found) => found,
                Err(why) => {
                    collection.outcomes.push(TreeOutcome {
                        tree: tree.path.clone(),
                        verdict: TreeVerdict::Keep(why),
                    });
                    continue;
                }
            };
        if let Some(inside) = holds_other_workspace(&tree.path, &roots) {
            collection.outcomes.push(TreeOutcome {
                tree: tree.path.clone(),
                verdict: TreeVerdict::Keep(KeepReason {
                    cause: KeepCause::HoldsAWorkspace,
                    why: format!("the workspace of {} lies inside it", inside.display()),
                }),
            });
            continue;
        }
        // The record this tree holds may be what keeps another tree from being removed, so it stays while it does.
        if let Some(guarded) =
            records_a_workspace_inside(&workspaces[index], &[trees, earlier], &tree.path)
        {
            collection.outcomes.push(TreeOutcome {
                tree: tree.path.clone(),
                verdict: TreeVerdict::Keep(KeepReason {
                    cause: KeepCause::GuardsAnotherTree,
                    why: format!(
                        "the workspace it records lies inside {}, whose guard that record is",
                        guarded.display()
                    ),
                }),
            });
            continue;
        }
        if dry_run {
            let bytes: u64 = tree_bytes(&tree.path, deadline, allocated_bytes_of).bytes;
            emit(
                log,
                format!(
                    "would remove tree {} ({bytes} disk bytes): {reason}",
                    tree.path.display()
                ),
            );
            collection.outcomes.push(TreeOutcome {
                tree: tree.path.clone(),
                verdict: TreeVerdict::Removed {
                    reason,
                    bytes,
                },
            });
            continue;
        }
        let verdict: TreeVerdict = collect_one(
            tree,
            &reason,
            &trash,
            environment,
            now,
            needed,
            deadline,
            log,
        );
        collection.outcomes.push(TreeOutcome {
            tree: tree.path.clone(),
            verdict,
        });
    }
    let _ = std::fs::remove_dir(&trash);
    return collection;
}

/// The tests of the idle-tree collection.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_idle_trees_tests.rs"]
mod lean_idle_trees_tests;
