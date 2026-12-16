//! What:
//! The decision that one tree of the host build base qualifies for removal:
//! the half that needs no walk over what the tree holds,
//! the age a walk proves,
//! and the pass's own call that puts the two together.
//! Why:
//! The decision is its own file so it can be read and tested alone,
//! apart from the removal it authorizes.
//! Its two halves are apart because their costs are:
//! a workspace that is still there is one `stat`,
//! and the idleness of a tree is a walk over every unit it holds,
//! which a pass over fifty thousand trees cannot pay twice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function apartFromIdleness(tree: Tree, workspace: Workspace, retired: Set<string>, policy: IdlePolicy): [string, number, string[]] | KeepReason
//! function judgeIdleness(apart: [string, number, string[]], now: number, activity: number, workspace: Workspace): QualifiedRemoval | KeepReason
//! function decide(tree: Tree, workspace: Workspace, retired: Set<string>, policy: IdlePolicy, now: number, hint: number | undefined, deadline: Deadline): (QualifiedRemoval | KeepReason) | ActivityUnknown
//! ```
/// Imports the idle periods this decision applies and the kinds of reason a tree is kept for.
use super::idle_policy_and_verdicts::{
    IdlePolicy,
    KeepCause,
    KeepReason,
};
/// Imports the tree to judge,
/// its kind,
/// what identifies the workspace it was built for,
/// the walk over its units and the answer that walk gives when it did not finish.
use crate::lean_build_trees::{
    ActivityUnknown,
    Tree,
    TreeKind,
    Workspace,
    last_activity,
};
/// Imports the run's deadline.
use crate::lean_identity::Deadline;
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
/// `pub(super) fn apart_from_idleness(tree: &Tree, workspace: &Workspace, retired: &HashSet<String>, policy: &IdlePolicy) -> Result<(String, i64, Vec<PathBuf>), KeepReason>`
/// decides everything about a tree except its idleness:
/// `Ok(reason, idle period that applies, and the mount points the reason rests on)` when only idleness is left to check,
/// `Err(why it is kept whatever its age)` when the tree stays at any age.
/// Why:
/// The answer "its workspace is still there" is a `stat` of one path,
/// and the answer "it has written nothing for seven days" is a walk over every unit of the tree:
/// most trees of a base are kept because their workspace is alive,
/// so the cheap half is asked first and the walk is paid only for the trees the cheap half leaves open.
/// It is also the half the hint is weighed against,
/// because the idle period that applies comes from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function apartFromIdleness(tree: Tree, workspace: Workspace, retired: Set<string>, policy: IdlePolicy): [string, number, string[]] | KeepReason
/// ```
pub(super) fn apart_from_idleness(
    tree: &Tree,
    workspace: &Workspace,
    retired: &HashSet<String>,
    policy: &IdlePolicy,
) -> Result<(String, i64, Vec<PathBuf>), KeepReason> {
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
    return Ok((why, needed, mount_points));
}

/// What:
/// `fn the_cause_a_tree_inside_its_period_is_counted_under(workspace: &Workspace) -> KeepCause` names which of the two bars judged a tree
/// that stays.
/// Why:
/// A reader of the count took trees nothing identifies for abandoned ones while both were counted as
/// "what identifies it is gone" (Low 6 of the alpha.21 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const causeInsideThePeriod = (workspace: Workspace): KeepCause => workspace.kind === 'unidentified' ? 'unidentified-within-its-period' : 'within-its-period';
/// ```
fn the_cause_a_tree_inside_its_period_is_counted_under(workspace: &Workspace) -> KeepCause {
    return match workspace {
        Workspace::Unidentified => KeepCause::UnidentifiedWithinItsPeriod,
        _ => KeepCause::WithinItsPeriod,
    };
}

/// What:
/// `pub(super) fn judge_idleness(apart: (String, i64, Vec<PathBuf>), now: i64, activity: i64, workspace: &Workspace) -> Result<QualifiedRemoval, KeepReason>`
/// weighs the newest write the walk over the tree found against the period that applies.
/// Why:
/// The comparison and the two sentences it can answer sit in one place,
/// so the keep and the removal read alike,
/// and the walk's answer is the only one they rest on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judgeIdleness = (apart: [string, number, string[]], now: number, activity: number, workspace: Workspace): QualifiedRemoval | KeepReason => { const [why, needed, mountPoints] = apart; const idle = now - activity; if (idle <= needed) return { cause: causeInsideThePeriod(workspace), why: `idle for ${idle} s, within the ${needed} s period (${why})` }; return { reason: `${why}; idle for ${idle} s, longer than ${needed} s`, needed, mountPoints }; };
/// ```
pub(super) fn judge_idleness(
    apart: (String, i64, Vec<PathBuf>),
    now: i64,
    activity: i64,
    workspace: &Workspace,
) -> Result<QualifiedRemoval, KeepReason> {
    let (why, needed, mount_points) = apart;
    let idle: i64 = now - activity;
    if idle <= needed {
        return Err(KeepReason {
            cause: the_cause_a_tree_inside_its_period_is_counted_under(workspace),
            why: format!("idle for {idle} s, within the {needed} s period ({why})"),
        });
    }
    return Ok(QualifiedRemoval {
        reason: format!("{why}; idle for {idle} s, longer than {needed} s"),
        needed,
        mount_points,
    });
}

/// What:
/// `pub(super) fn hint_within_its_period(workspace: &Workspace, why: &str, needed: i64, now: i64, hint: i64) -> Option<KeepReason>` is the
/// reason a tree whose own directories were last written within its idle period is kept for,
/// and `None` when the hint proves nothing.
/// Why:
/// The hint is a lower bound of the tree's newest write,
/// because every time read for it is a time of something inside the tree,
/// so a hint younger than the period proves the tree is not old enough and the walk over its units is not needed to know it.
/// The sentence says what was read rather than calling it idleness,
/// because the newest write may be younger than the newest directory of the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hintWithinItsPeriod = (workspace: Workspace, why: string, needed: number, now: number, hint: number): KeepReason | undefined => { const age = now - hint; if (age > needed) return undefined; return { cause: causeInsideThePeriod(workspace), why: `the newest write among its own directories was ${age} s ago, within the ${needed} s period (${why})` }; };
/// ```
pub(super) fn hint_within_its_period(
    workspace: &Workspace,
    why: &str,
    needed: i64,
    now: i64,
    hint: i64,
) -> Option<KeepReason> {
    let age: i64 = now.saturating_sub(hint);
    if age > needed {
        return None;
    }
    return Some(KeepReason {
        cause: the_cause_a_tree_inside_its_period_is_counted_under(workspace),
        why: format!(
            "the newest write among its own directories was {age} s ago, within the {needed} s period ({why})"
        ),
    });
}

/// What:
/// `pub(super) fn decide(tree, workspace, retired, policy, now, hint, deadline) -> Result<Result<QualifiedRemoval, KeepReason>, ActivityUnknown>`
/// is the pass's own decision for one tree:
/// the outer answer says whether the walk its answer may rest on was cut,
/// and the inner one is the decision.
/// Why:
/// The two answers a walk can give are not decisions:
/// a deadline that passed leaves the tree for the next pass,
/// and a folder nothing could list keeps it under its own reason.
/// Keeping them outside the decision is what makes it impossible to read a cut walk as "not idle enough".
/// The hint is weighed first,
/// so a tree whose own directories are younger than its period is kept without the walk over every unit it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decide(tree: Tree, workspace: Workspace, retired: Set<string>, policy: IdlePolicy, now: number, hint: number | undefined, deadline: Deadline): (QualifiedRemoval | KeepReason) | ActivityUnknown
/// ```
pub(super) fn decide(
    tree: &Tree,
    workspace: &Workspace,
    retired: &HashSet<String>,
    policy: &IdlePolicy,
    now: i64,
    hint: Option<i64>,
    deadline: &Deadline,
) -> Result<Result<QualifiedRemoval, KeepReason>, ActivityUnknown> {
    // What: `apart_from_idleness` answers whether the tree is kept whatever its age, and the period the walk would weigh.
    // Why: a tree whose workspace is there is kept from one `stat`, so neither the hint nor the walk is asked about it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const apart = apartFromIdleness(tree, workspace, retired, policy); if (apart.kind === 'keep') return apart;
    // ```
    let (why, needed, mount_points): (String, i64, Vec<PathBuf>) =
        match apart_from_idleness(tree, workspace, retired, policy) {
            Ok(apart) => apart,
            Err(keep) => return Ok(Err(keep)),
        };
    // What: `hint.and_then(..)` answers the keep a tree whose own directories were last written within its period is kept for.
    // Why: the hint is a lower bound of the newest write, so the walk cannot find the tree old enough when the hint says it is young.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const young = hint === undefined ? undefined : hintWithinItsPeriod(workspace, why, needed, now, hint); if (young !== undefined) return young;
    // ```
    if let Some(keep) = hint.and_then(|read| {
        return hint_within_its_period(workspace, &why, needed, now, read);
    }) {
        return Ok(Err(keep));
    }
    // What: `last_activity(&tree.path, deadline)` is the walk over every unit the tree holds, which is the only proof of idleness.
    // Why: a cut leaves the decision to the next pass, and a folder nothing could list keeps the tree under that reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const activity = lastActivity(tree.path, deadline); if (activity.kind !== 'read') return activity;
    // ```
    let activity: i64 = last_activity(&tree.path, deadline)?;
    return Ok(judge_idleness(
        (why, needed, mount_points),
        now,
        activity,
        workspace,
    ));
}
