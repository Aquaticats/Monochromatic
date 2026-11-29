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
/// Imports the check that an entry's absence is confirmed before its record counts as gone.
use crate::lean_identity::missing;
/// Imports the set of names the retired toolchains are held in.
use std::collections::HashSet;
/// What:
/// `pub(super) fn qualifies(tree: &Tree, workspace: &Workspace, retired: &HashSet<String>, policy: &IdlePolicy, now: i64, activity: i64) -> Result<(String, i64), KeepReason>`
/// decides from the facts whether a tree qualifies:
/// `Ok((reason, idle period that applied))` when it does,
/// `Err(why not, under the kind of reason it is)` when it does not.
/// Why:
/// The decision is separate from the removal so it can be read and tested alone,
/// and the workspace it was read once for the whole pass is handed in:
/// reading it again here would repeat the most expensive part of the pass for every tree it judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function qualifies(tree: Tree, workspace: Workspace, retired: Set<string>, policy: IdlePolicy, now: number, activity: number): { ok: string } | { no: KeepReason }
/// ```
pub(super) fn qualifies(
    tree: &Tree,
    workspace: &Workspace,
    retired: &HashSet<String>,
    policy: &IdlePolicy,
    now: i64,
    activity: i64,
) -> Result<(String, i64), KeepReason> {
    let idle: i64 = now - activity;
    let toolchain_retired: bool = match &tree.kind {
        TreeKind::Keyed(name) => retired.contains(name),
        TreeKind::Legacy => false,
    };
    let (needed, why): (i64, String) = match workspace {
        _ if toolchain_retired => (
            policy.idle_seconds,
            String::from("its toolchain is retired"),
        ),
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
            file,
            why,
        } => {
            return Err(KeepReason {
                cause: KeepCause::UnreadInformation,
                why: format!(
                    "the dependency information in {file:?} could not be read whole, so the leads of this tree were not all weighed: {why}"
                ),
            });
        }
        // What: a folder of the tree that could not be listed keeps the tree, and the reason names the folder and why.
        // Why: the files behind a listing that failed are files no lead was read for, and a removal is decided only by leads every
        // file of the tree was read for (Medium 1 of the alpha.22 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'unreadFolder': return { no: { cause: 'unread-information', why: `the folder ${folder} could not be listed, so the leads of this tree were not all weighed: ${why}` } };
        // ```
        Workspace::UnreadFolder {
            folder,
            why,
        } => {
            return Err(KeepReason {
                cause: KeepCause::UnreadInformation,
                why: format!(
                    "the folder {folder:?} could not be listed, so the leads of this tree were not all weighed: {why}"
                ),
            });
        }
        Workspace::Known(root) if !missing(root) => {
            return Err(KeepReason {
                cause: KeepCause::WorkspacePresent,
                why: format!(
                    "its workspace {} exists or cannot be shown to be gone",
                    root.display()
                ),
            });
        }
        Workspace::Known(root) => (
            policy.idle_seconds,
            format!("its workspace {} is gone", root.display()),
        ),
        Workspace::Lead {
            source,
            file,
        } if !missing(source) => {
            return Err(KeepReason {
                cause: KeepCause::PrerequisitePresent,
                why: format!(
                    "the prerequisite {source:?} that the dependency information in {file:?} lists exists or cannot be shown to be gone"
                ),
            });
        }
        Workspace::Lead {
            source,
            file,
        } => (
            policy.idle_seconds,
            format!(
                "the prerequisite {source:?} that the dependency information in {file:?} lists is gone (a lead, not proof)"
            ),
        ),
        Workspace::Unidentified => (
            policy.unidentified_idle_seconds,
            String::from("nothing identifies its workspace"),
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
    return Ok((
        format!("{why}; idle for {idle} s, longer than {needed} s"),
        needed,
    ));
}
