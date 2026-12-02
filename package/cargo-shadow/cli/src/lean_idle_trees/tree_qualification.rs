//! What:
//! The decision that one tree of the host build base qualifies for removal.
//! Why:
//! The decision is its own file so it can be read and tested alone,
//! apart from the removal it authorizes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function qualifies(tree: Tree, workspace: Workspace, retired: Set<string>, policy: IdlePolicy, now: number, activity: number): { ok: [string, number] } | { no: string }
//! ```
/// Imports the idle periods this decision applies and the kinds of reason a tree is kept for.
use super::idle_policy_and_verdicts::{
    IdlePolicy,
    KeepCause,
    KeepReason,
};
/// Imports the tree to judge,
/// its kind and what identifies the workspace it was built for.
use crate::lean_build_trees::{
    Tree,
    TreeKind,
    Workspace,
};
/// Imports the question whether an entry's absence is one a removal may rest on.
use crate::lean_mounts::{
    Absence,
    absence_of,
    mount_points_an_absence_rests_on,
};
/// Imports the set of names the retired toolchains are held in.
use std::collections::HashSet;
/// Imports the owned path type the mount points a reason rests on are kept in.
/// Why:
/// A qualified removal carries those mount points to the removal that asks the kernel about them once more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string
/// ```
use std::path::PathBuf;

/// What:
/// `pub(super) struct QualifiedRemoval` is one tree the rule qualified:
/// the reason a person reads,
/// the idle period that judged it,
/// and the mount points its reason rests on.
/// Why:
/// The rule is the only place that knows which folders its reason stands on,
/// and the removal asks the kernel about them once more just before it renames the tree,
/// because a file system can leave between the rule's question and that rename (issue 6856).
/// The list is empty for a reason that rests on no absence:
/// a retired toolchain goes whatever its workspace holds,
/// and a tree nothing identifies is judged on its age alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QualifiedRemoval = { reason: string; needed: number; mountPoints: string[] };
/// ```
pub(super) struct QualifiedRemoval {
    /// The reason a person reads.
    pub(super) reason: String,
    /// The idle period this tree was judged by,
    /// which the removal reads again under the locks.
    pub(super) needed: i64,
    /// The mount points the reason rests on,
    /// which the removal asks the kernel about as its last act before the rename.
    pub(super) mount_points: Vec<PathBuf>,
}
/// What:
/// `pub(super) fn matters(workspace: &Workspace) -> bool` says whether a tree's leads were not all weighed,
/// so that no removal and no other reason may be decided for it.
/// Why:
/// A read the pass's deadline stopped leaves the leads of a tree half weighed,
/// and a tree removed on half a reading is what Medium 1 of the alpha.21 read found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const matters = (workspace: Workspace): boolean => 'unread' in workspace || 'unreadFolder' in workspace;
/// ```
pub(super) fn matters(workspace: &Workspace) -> bool {
    return matches!(
        workspace,
        Workspace::Unread { .. } | Workspace::UnreadFolder { .. }
    );
}

/// What:
/// `pub(super) fn stopped_by_the_deadline(workspace: &Workspace) -> Option<KeepReason>` is the reason a tree whose dependency information
/// was not read whole is kept for,
/// and `None` for a workspace that was read.
/// Why:
/// The reason is written in one place,
/// so the decision and the pass's own answer for a read the deadline stopped cannot say two different things,
/// and both name the file or the folder and why it was not read
/// (Medium 2 and Medium 1 of the alpha.22 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stoppedByTheDeadline = (workspace: Workspace): KeepReason | undefined => 'unread' in workspace ? { cause: 'unread-information', why: `the dependency information in ${workspace.file} could not be read whole, so the leads of this tree were not all weighed: ${workspace.why}` } : 'unreadFolder' in workspace ? { cause: 'unread-information', why: `the folder ${workspace.folder} could not be listed, so the leads of this tree were not all weighed: ${workspace.why}` } : undefined;
/// ```
pub(super) fn stopped_by_the_deadline(workspace: &Workspace) -> Option<KeepReason> {
    return match workspace {
        Workspace::Unread {
            file,
            why,
        } => Some(KeepReason {
            cause: KeepCause::UnreadInformation,
            why: format!(
                "the dependency information in {file:?} could not be read whole, so the leads of this tree were not all weighed: {why}"
            ),
        }),
        Workspace::UnreadFolder {
            folder,
            why,
        } => Some(KeepReason {
            cause: KeepCause::UnreadInformation,
            why: format!(
                "the folder {folder:?} could not be listed, so the leads of this tree were not all weighed: {why}"
            ),
        }),
        _ => None,
    };
}

/// What:
/// `pub(super) fn qualifies(tree: &Tree, workspace: &Workspace, retired: &HashSet<String>, policy: &IdlePolicy, now: i64, activity: i64) -> Result<QualifiedRemoval, KeepReason>`
/// decides from the facts whether a tree qualifies:
/// `Ok(reason, idle period that applied, and the mount points the reason rests on)` when it does,
/// `Err(why not, under the kind of reason it is)` when it does not.
/// Why:
/// The decision is separate from the removal so it can be read and tested alone,
/// and the workspace it was read once for the whole pass is handed in:
/// reading it again here would repeat the most expensive part of the pass for every tree it judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function qualifies(tree: Tree, workspace: Workspace, retired: Set<string>, policy: IdlePolicy, now: number, activity: number): QualifiedRemoval | KeepReason
/// ```
pub(super) fn qualifies(
    tree: &Tree,
    workspace: &Workspace,
    retired: &HashSet<String>,
    policy: &IdlePolicy,
    now: i64,
    activity: i64,
) -> Result<QualifiedRemoval, KeepReason> {
    let idle: i64 = now - activity;
    let toolchain_retired: bool = match &tree.kind {
        TreeKind::Keyed(name) => retired.contains(name),
        TreeKind::Legacy => false,
    };
    let (needed, why, mount_points): (i64, String, Vec<PathBuf>) = match workspace {
        // What: a tree whose ledger is there and could not be read is kept, and the reason names the ledger and why.
        // Why: the folder's own name proves it was made for some workspace, and a ledger nothing could read is no evidence that the
        // workspace is gone, so one gone prerequisite must not decide the removal of a live workspace's cache
        // (Medium 4 of the alpha.23 read).
        // It is asked before the retired-toolchain arm too, because a toolchain nothing pins does not decide a tree the pass could
        // not judge: the arm after it removed such a tree on a retirement while the record said this one was asked first
        // (Medium 2 of the second-pass read of `0.1.5-alpha.24`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ('unreadLedger' in workspace) return { no: { cause: 'unread-information', why: `the ledger ${file} that names the workspace of this folder could not be read: ${why}` } };
        // ```
        Workspace::UnreadLedger {
            file,
            why,
        } => {
            return Err(KeepReason {
                cause: KeepCause::UnreadInformation,
                why: format!(
                    "the ledger {file:?} that names the workspace it was made for could not be read, so this tree was not judged: {why}"
                ),
            });
        }
        // What: the reason says whether the workspace the tree records still exists, when it is known.
        // Why: a dry run showed a live workspace's tree and a gone one's in the same words, so a person could not tell which of the
        // removals the retired arm makes are of workspaces that are still there
        // (Low 4 of the alpha.23 read).
        // Silence read as "the workspace is gone" for a tree whose workspace is gone and for one nothing names, so the line says
        // which of the three states it is in
        // (Low 4 of the second-pass read of `0.1.5-alpha.24`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (toolchainRetired) return [policy.idleSeconds, `its toolchain is retired${workspaceState(workspace)}`];
        // ```
        _ if toolchain_retired => {
            let state: String = match workspace {
                Workspace::Known(root) => match absence_of(root) {
                    Absence::Gone => format!(" and its workspace {} is gone", root.display()),
                    Absence::Present => format!(" and its workspace {} exists", root.display()),
                    not_confirmed @ Absence::MaybeNotMounted {
                        ..
                    } => format!(
                        " and its workspace {} is not confirmed gone: {}",
                        root.display(),
                        not_confirmed.why_not_confirmed().unwrap_or_default()
                    ),
                },
                Workspace::Lead {
                    source,
                    ..
                } => match absence_of(source) {
                    Absence::Gone => format!(
                        " and the prerequisite {source:?} its dependency information lists is gone"
                    ),
                    Absence::Present => format!(
                        " and the prerequisite {source:?} its dependency information lists is there"
                    ),
                    not_confirmed @ Absence::MaybeNotMounted {
                        ..
                    } => format!(
                        " and the prerequisite {source:?} its dependency information lists is not confirmed gone: {}",
                        not_confirmed.why_not_confirmed().unwrap_or_default()
                    ),
                },
                Workspace::Unidentified => String::from(" and nothing names its workspace"),
                _ => String::from(" and its workspace is unknown"),
            };
            (
                policy.idle_seconds,
                format!("its toolchain is retired{state}"),
                Vec::new(),
            )
        }
        // What: a tree whose dependency information could not be read whole is kept, and the reason names the file and why.
        // Why: its leads are what would decide a removal, and a file the reader did not read may name a source that exists
        // (Medium 1 of the alpha.21 read).
        // The retired toolchain above is judged first:
        // a tree under a toolchain nothing pins cannot be built again whatever its leads name,
        // so its own retirement is the stronger reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'unread': return { no: { cause: 'unread-information', why: `the dependency information in ${file} could not be read whole: ${why}` } };
        // ```
        Workspace::Unread {
            ..
        }
        | Workspace::UnreadFolder {
            ..
        } => {
            let Some(reason) = stopped_by_the_deadline(workspace) else {
                panic!("a workspace that was not read whole is kept for that reason");
            };
            return Err(reason);
        }
        Workspace::Known(root) if !matches!(absence_of(root), Absence::Gone) => {
            let absence: Absence = absence_of(root);
            return Err(KeepReason {
                cause: KeepCause::WorkspacePresent,
                why: match absence.why_not_confirmed() {
                    Some(why) => format!(
                        "its workspace {} exists or cannot be shown to be gone: {why}",
                        root.display()
                    ),
                    None => format!(
                        "its workspace {} exists or cannot be shown to be gone",
                        root.display()
                    ),
                },
            });
        }
        Workspace::Known(root) => (
            policy.idle_seconds,
            format!("its workspace {} is gone", root.display()),
            mount_points_an_absence_rests_on(root),
        ),
        Workspace::Lead {
            source,
            file,
            ..
        } if !matches!(absence_of(source), Absence::Gone) => {
            let absence: Absence = absence_of(source);
            return Err(KeepReason {
                cause: KeepCause::PrerequisitePresent,
                why: match absence.why_not_confirmed() {
                    Some(why) => format!(
                        "the prerequisite {source:?} that the dependency information in {file:?} lists exists or cannot be shown to be gone: {why}"
                    ),
                    None => format!(
                        "the prerequisite {source:?} that the dependency information in {file:?} lists exists or cannot be shown to be gone"
                    ),
                },
            });
        }
        Workspace::Lead {
            source,
            file,
            ..
        } => (
            policy.idle_seconds,
            format!(
                "the prerequisite {source:?} that the dependency information in {file:?} lists is gone (a lead, not proof)"
            ),
            mount_points_an_absence_rests_on(source),
        ),
        Workspace::Unidentified => (
            policy.unidentified_idle_seconds,
            String::from("nothing identifies its workspace"),
            Vec::new(),
        ),
    };
    if idle <= needed {
        // What: the cause a tree inside its period is counted under says which of the two bars judged it:
        // one whose workspace or toolchain names it, and one nothing identifies.
        // Why: a reader of the count took trees nothing identifies for abandoned ones while both were counted as
        // "what identifies it is gone" (Low 6 of the alpha.21 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cause = workspace.kind === 'unidentified' ? 'unidentified-within-its-period' : 'within-its-period';
        // ```
        let cause: KeepCause = match workspace {
            Workspace::Unidentified => KeepCause::UnidentifiedWithinItsPeriod,
            _ => KeepCause::WithinItsPeriod,
        };

        return Err(KeepReason {
            cause,
            why: format!("idle for {idle} s, within the {needed} s period ({why})"),
        });
    }
    return Ok(QualifiedRemoval {
        reason: format!("{why}; idle for {idle} s, longer than {needed} s"),
        needed,
        mount_points,
    });
}
