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
//! or nothing identifies its workspace and it has been idle longer),
//! it has been idle longer than the period for its case,
//! no other tree's workspace lies inside it,
//! every profile directory yields its build locks without waiting,
//! a scan of every process finds none using anything under it,
//! and its identity is the one judged.
//! The tree root is renamed into the trash while the locks are held,
//! the locks are released,
//! and the trash is deleted.
//! The mount points the reason for a removal rests on are asked of the kernel once more just before that rename,
//! so a file system that left since the rule asked keeps the tree (issue 6856).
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
    profile_without_a_lock_file,
    workspace_of,
};
/// The environment the guards read.
use crate::lean_guard::GuardEnvironment;
/// The run's deadline.
use crate::lean_identity::Deadline;
/// The reading of an entry the operating system says is not there.
use crate::lean_identity::missing;
/// The check that an entry's absence is confirmed,
/// both as the operating system answers it and as the mount table qualifies it.
use crate::lean_mounts::confirmed_gone;
/// Imports the names this file uses from `crate::lean_removal`.
use crate::lean_removal::{
    TRASH_DIRECTORY_NAME,
    allocated_bytes_of,
    empty_trash,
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
/// Imports the decision that a tree qualifies,
/// whether it was read at all,
/// and the reason a read the deadline stopped keeps it for.
use self::tree_qualification::{
    QualifiedRemoval,
    matters,
    qualifies,
    stopped_by_the_deadline,
};
/// Re-exports the guard list the records of the trees make.
pub use self::workspace_guards::ledger_roots;
/// Imports the record questions a pass asks of the guard list.
use self::workspace_guards::{
    holds_other_workspace,
    records_a_workspace_inside,
};
/// What:
/// `pub fn collect_idle_trees(...) -> TreeCollection` judges every tree it is given and removes the ones that qualify,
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
    would_be_retired: &HashSet<String>,
    policy: &IdlePolicy,
    environment: &GuardEnvironment,
    now: i64,
    dry_run: bool,
    deadline: &Deadline,
    log: &mut Vec<String>,
) -> TreeCollection {
    let mut collection: TreeCollection = TreeCollection::default();
    // The trees this pass does not judge are guards all the same, and so are the trees after the one it is reading,
    // so every ledger is read first.
    // Only the ledger is read here, never the dependency information:
    // a guard costs one small file read where identifying an unlabelled tree costs a walk over its dependency files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const roots = [...ledgerRoots(earlier, deadline), ...ledgerRoots(trees, deadline)];
    // ```
    let mut roots: Vec<(PathBuf, PathBuf)> = ledger_roots(earlier, deadline);
    roots.extend(ledger_roots(trees, deadline));
    // What: `reading_seconds` is the time the pass spent reading the recorded workspace of the trees it judged.
    // Why: it is the cold cost of a pass and the figure a reader compares against the run's deadline, and it is no longer one
    // phase of the pass but the sum of the reads it made (Medium 2 of the alpha.22 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let readingNanos = 0;
    // ```
    let mut reading_nanos: u128 = 0;
    // What: `read` is how many trees' recorded workspaces this pass read, which is the number the reading line shows.
    // Why: the line printed the trees the pass was given, and a pass the deadline stopped reads fewer than it was given,
    // so a reader dividing the list by the seconds was wrong about the cold cost
    // (Low 2 of the alpha.23 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let read = 0;
    // ```
    let mut read: usize = 0;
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
        let sweep = empty_trash(&trash, deadline);
        // What: the pass says what the sweep deleted, what it left and what it finished or could not finish.
        // Why: the lines are written once, in `lean_removal::emit_sweep`, so no one of the three passes goes silent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // emitSweep(sweep, trash, log);
        // ```
        crate::lean_removal::emit_sweep(&sweep, &trash, log);
    }
    for tree in trees {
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
            // What: `collection.judged += 1` counts the tree as judged, because it is gone and will not be judged again.
            // Why: left uncounted, the pass read as unfinished, printed that its deadline had passed when it had not, and recorded a
            // position the deadline never stopped it at
            // (Low 3 of the alpha.23 read).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // judged += 1;
            // ```
            collection.judged += 1;
            collection.outcomes.push(TreeOutcome {
                tree: tree.path.clone(),
                verdict: TreeVerdict::Keep(KeepReason {
                    cause: KeepCause::GoneBeforeJudged,
                    why: String::from("it was gone before this pass judged it"),
                }),
            });
            continue;
        }
        // What: `workspace_of(tree, scopes, deadline)` is read here and judged a few lines below, before the next tree is read.
        // Why: reading every tree before judging any of them meant a pass that spent its deadline reading judged nothing,
        // recorded no position, and made the next pass read the same trees again (Medium 2 of the alpha.22 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const began = performance.now();
        // const found = workspaceOf(tree, scopes, deadline);
        // readingNanos += performance.now() - began;
        // ```
        let began: std::time::Instant = std::time::Instant::now();
        let found: Workspace = workspace_of(tree, scopes, deadline);
        reading_nanos += began.elapsed().as_nanos();
        // What: `read += 1` counts one tree whose recorded workspace was read, whether or not it was then judged.
        // Why: it is the count of the trees the reading line reports, and the line is the figure a live pass's cold cost is measured
        // against (Low 2 of the alpha.23 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // read += 1;
        // ```
        read += 1;
        // What: `crate::failpoints::idle_tree_reads::a_tree_was_read()` counts this tree for a control's clock, when one armed it.
        // Why: a deadline that lands between two trees is the state this pass has to survive, and no test can make an `Instant` pass
        // between two reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // aTreeWasRead();
        // ```
        #[cfg(test)]
        crate::failpoints::idle_tree_reads::a_tree_was_read();
        // What: a read the deadline stopped keeps the tree under its own reason, which names the file, and the pass stops after it.
        // Why: the tree's files were not all weighed, so it can be neither removed nor judged on what was read, and the trees after
        // it are not read either; counting it as judged is what makes the next pass continue after it rather than at it
        // (Medium 2 of the alpha.22 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (deadline.passed() && 'unread' in found) { judged += 1; outcomes.push({ tree, verdict: { keep: unreadReason(found) } }); break; }
        // ```
        if deadline.passed() && matters(&found) {
            collection.judged += 1;
            collection.outcomes.push(TreeOutcome {
                tree: tree.path.clone(),
                verdict: TreeVerdict::Keep(
                    stopped_by_the_deadline(&found)
                        .expect("a workspace that was not read is kept for that reason"),
                ),
            });
            break;
        }
        let activity: i64 = match last_activity(&tree.path, deadline) {
            Ok(idle_for) => idle_for,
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
        // What: `toolchain_retired` is the same question `qualifies` asks first, kept here because the count below is only of
        // removals that rest on a lead.
        // Why: a tree under a retired toolchain is removed for that reason, whatever its leads list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const toolchainRetired = 'keyed' in tree.kind && retired.has(tree.kind.keyed);
        // ```
        let toolchain_retired: bool = match &tree.kind {
            crate::lean_build_trees::TreeKind::Keyed(name) => retired.contains(name),
            crate::lean_build_trees::TreeKind::Legacy => false,
        };
        // What: `gone_lead_with_relative` says the removal rests on a gone absolute lead while the same files also list relative
        // prerequisites.
        // Why: it is the asymmetry Medium 3 of the alpha.22 read names, and the pass counts it so an owner can decide from a number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const goneLeadWithRelative = 'lead' in found && found.lead.relativePrerequisites > 0 && confirmedGone(found.lead.source) && !toolchainRetired;
        // ```
        let gone_lead_with_relative: bool = matches!(
            &found,
            Workspace::Lead {
                source,
                lists_relative_prerequisites: true,
                ..
            } if confirmed_gone(source)
        ) && !toolchain_retired;
        let qualified: Result<QualifiedRemoval, KeepReason> =
            qualifies(tree, &found, retired, policy, now, activity);
        // What: `held_by_the_freeze` says this tree's toolchain is one no pin file this pass read names, so the retired arm would
        // have judged it if a pin file or a ledger had not gone unread.
        // Why: the tree is kept by its workspace's own reason, and a reader of the counts cannot tell that from a tree that would stay
        // whatever retirement did (Low 5 of the second-pass read of `0.1.5-alpha.25`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = 'keyed' in tree.kind && wouldBeRetired.has(tree.kind.keyed);
        // ```
        let held_by_the_freeze: Option<&str> = match &tree.kind {
            crate::lean_build_trees::TreeKind::Keyed(name) if would_be_retired.contains(name) => {
                Some(name)
            }
            _ => None,
        };
        // What: `judged_on_a_gone_lead` says this tree's own judgement came from the gone-lead arm, whether it goes or is kept inside
        // its period.
        // Why: the line says the trees were judged on that evidence, and counting only the removals left the kept ones out of the
        // number the owner weighs the bar from
        // (Low 1 of the alpha.23 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const judgedOnAGoneLead = goneLeadWithRelative && (qualified.ok !== undefined || qualified.keep.cause === 'within-its-period');
        // ```
        let judged_on_a_gone_lead: bool = gone_lead_with_relative
            && (qualified.is_ok()
                || matches!(
                    &qualified,
                    Err(KeepReason {
                        cause: KeepCause::WithinItsPeriod,
                        ..
                    })
                ));
        if judged_on_a_gone_lead {
            collection.gone_lead_with_relative += 1;
        }
        // What: `qualified_tree` is the reason the tree goes, the period that judged it, and the mount points that reason rests on.
        // Why: the removal asks the kernel about those mount points as its last act before the rename, and only the rule knows which
        // folders its own reason stands on (issue 6856).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let qualifiedTree: QualifiedRemoval
        // ```
        let qualified_tree: QualifiedRemoval = match qualified {
            Ok(answered) => answered,
            Err(why) => {
                // What: a tree the retired arm would have judged, kept only because a read the pass could not make switched
                // retirement off, is counted under a cause of its own.
                // Why: the tree stays inside its period whatever retirement does, and a tree kept by a live lead stays at any age,
                // so only the two reasons the retired arm would have overridden belong in that count
                // (Low 5 of the second-pass read of `0.1.5-alpha.25`).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const overridden = why.cause === 'workspace-present' || why.cause === 'prerequisite-present';
                // ```
                let overridden: bool = matches!(
                    why.cause,
                    KeepCause::WorkspacePresent | KeepCause::PrerequisitePresent
                );
                let kept: KeepReason = match (overridden, held_by_the_freeze) {
                    (true, Some(name)) => KeepReason {
                        cause: KeepCause::RetirementFrozen,
                        why: format!(
                            "{}; and its toolchain {name} is one no pin file this pass read names, so it would be retired if no pin file or ledger had gone unread",
                            why.why
                        ),
                    },
                    _ => why,
                };
                collection.outcomes.push(TreeOutcome {
                    tree: tree.path.clone(),
                    verdict: TreeVerdict::Keep(kept),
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
        if let Some(guarded) = records_a_workspace_inside(&found, &[trees, earlier], &tree.path) {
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
            // What: a dry run answers a tree whose profile directory holds no Cargo lock file exactly as a real pass does.
            // Why: a dry run took no lock, so it listed the tree as one it would remove, and every real pass skipped it
            // (Low 1 of the alpha.22 read).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const lockless = profileWithoutALockFile(tree.path);
            // if (lockless !== undefined) { outcomes.push({ tree, verdict: { skip: `${lockless}: ${NO_LOCK_FILE}` } }); continue; }
            // ```
            if let Some(lockless) = profile_without_a_lock_file(&tree.path) {
                collection.outcomes.push(TreeOutcome {
                    tree: tree.path.clone(),
                    verdict: TreeVerdict::Skip(format!(
                        "{}: {}",
                        lockless.display(),
                        crate::lean_guard::NO_LOCK_FILE
                    )),
                });
                continue;
            }
            let bytes: u64 = tree_bytes(&tree.path, deadline, allocated_bytes_of).bytes;
            emit(
                log,
                format!(
                    "would remove tree {} ({bytes} disk bytes): {}",
                    tree.path.display(),
                    qualified_tree.reason
                ),
            );
            collection.outcomes.push(TreeOutcome {
                tree: tree.path.clone(),
                verdict: TreeVerdict::Removed {
                    reason: qualified_tree.reason,
                    bytes,
                },
            });
            continue;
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
        let verdict: TreeVerdict = collect_one(
            tree,
            &qualified_tree.reason,
            &qualified_tree.mount_points,
            &trash,
            environment,
            now,
            qualified_tree.needed,
            deadline,
            log,
        );
        collection.outcomes.push(TreeOutcome {
            tree: tree.path.clone(),
            verdict,
        });
    }
    // What: the reading line is printed after the pass, because the reads are the pass rather than a phase of it.
    // Why: it is the figure a reader compares against the run's deadline, and a pass whose reads took the deadline must still
    // show what it spent (Medium 2 of the alpha.22 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emit(`read the recorded workspace of ${trees.length + earlier.length} trees in ${Math.floor(readingNanos / 1e9)} s`);
    // ```
    if !trees.is_empty() || !earlier.is_empty() {
        emit(
            log,
            format!(
                "read the recorded workspace of {read} trees in {} s",
                reading_nanos / 1_000_000_000
            ),
        );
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
