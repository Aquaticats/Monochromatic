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
        return Err(KeepReason {
            cause: KeepCause::WithinItsPeriod,
            why: format!("idle for {idle} s, within the {needed} s period ({why})"),
        });
    }
    return Ok((
        format!("{why}; idle for {idle} s, longer than {needed} s"),
        needed,
    ));
}
