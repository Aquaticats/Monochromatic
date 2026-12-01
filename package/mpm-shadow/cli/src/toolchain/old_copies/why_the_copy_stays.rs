//! What:
//! Why an old copy is kept before any link is looked at:
//! the tool's install failed,
//! no finished managed copy exists,
//! the entry is a symbolic link,
//! or cargo's record puts the copy above the managed one.
//! Why:
//! A copy removed while it is the only working one costs the program,
//! and a copy removed while it is newer than the managed one runs a downgrade,
//! so each of these is answered before a link moves.
//! The last of them is the only branch whose sentence names a file and commands,
//! and those are the run's own scope's,
//! so that branch takes the run and not only its shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // old_copies/why_the_copy_stays.ts
//! export function whyTheCopyStays(scope: Scope, tool: LockedTool, candidate: Candidate, recorded?: RecordedInstall,
//!                                 managedVersion?: string, failed: [string, string][]): string | undefined;
//! ```

/// Imports `Ordering` from `std::cmp`,
/// which decides whether cargo's record puts the copy above the managed one.
use std::cmp::Ordering;

/// Imports the record of one install cargo made,
/// which is the only file that says which version an old copy is.
use super::super::cargo_record::RecordedInstall;
/// Imports `shell_word`,
/// which spells the tool id as one shell word.
use super::super::cargo_installs::shell_word;
/// Imports `LockedTool` from the lock's model.
use super::super::model::LockedTool;
/// Imports the entry named like a bin in the shared cargo bin directory.
use super::Candidate;
/// Imports the scope the run belongs to,
/// whose plan file and commands the sentence names.
use super::super::scope::{
    Scope,
    ScopeKind,
};
/// Imports the two builders of the command a remedy prints.
use super::super::the_command_a_remedy_prints::{
    the_command,
    the_command_in_a_checkout,
};
/// Imports `compare_versions` from `crate::version`.
use crate::version::compare_versions;

/// What:
/// The reason a copy is kept before any link is looked at,
/// or `None` when the managed copy is good enough to move links to,
/// including the steps a person takes when cargo's record says the copy is newer,
/// as one sentence the run prints.
/// Why:
/// The sentence names the plan the person edits and the commands that follow it,
/// so its words turn on the run's scope,
/// and `scope` is therefore the run itself rather than its shape:
/// the plan the sentence names,
/// the lock its steps move and the commands they are run with are that scope's own,
/// a machine-wide `install` prints this line too,
/// and `mpm update` pasted outside a checkout exits 2 instead of moving the lock
/// (M-2 of the second-pass read of `0.2.7-alpha.31`).
pub(super) fn why_the_copy_stays(
    scope: &Scope,
    tool: &LockedTool,
    candidate: &Candidate,
    recorded: Option<&RecordedInstall>,
    managed_version: Option<&str>,
    failed: &[(String, String)],
) -> Option<String> {
    if candidate.is_link {
        return Some(
            "it is a symbolic link, not a copy of the program, so it is left as it is (remove or re-point it by hand if it should go)"
                .to_string(),
        );
    }
    for (id, _) in failed {
        if *id == tool.declaration.id {
            return Some(format!(
                "the managed install of {id} failed in this run, so this may be the only working copy"
            ));
        }
    }
    let Some(version) = managed_version else {
        return Some(
            "there is no finished managed copy yet, so this may be the only working copy"
                .to_string(),
        );
    };
    if let Some(install) = recorded
        && compare_versions(&install.version, version) == Ordering::Greater
    {
        // What:
        // the file a person edits,
        // the commands that follow that edit,
        // and which of them removes the copy,
        // in the run's own scope.
        // Why:
        // The lock keeps an entry the plan pins,
        // so no command moves it past that pin until the plan asks for another version,
        // and no command but an install reaches the old copies;
        // and a machine-wide run searches no checkout,
        // so the copy itself goes in a checkout's own install.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const word = shellWord(tool.id);
        // const plan = scope.plan_file;
        // const steps = scope.kind === 'global'
        //   ? [`\`${theCommand('global', 'update', word)}\``, `\`${theCommand('global', 'install', '')}\``,
        //      `\`${theCommand('repo', 'install', '')}\` inside a checkout`]
        //   : [`\`${theCommandInACheckout('update', word)}\``, `\`${theCommandInACheckout('install', '')}\``];
        // ```
        let word: String = shell_word(&tool.declaration.id);
        let edit: String = format!(
            "set the request of {} in {} to {} if it still pins {version}",
            tool.declaration.id,
            scope.plan_file.display(),
            install.version
        );
        let steps: String = match scope.kind {
            ScopeKind::Repo => format!(
                "then run `{}` and `{}`: the install is the run that removes this copy",
                the_command_in_a_checkout("update", &word),
                the_command_in_a_checkout("install", "")
            ),
            ScopeKind::Global => format!(
                "then run `{}` and `{}`, and then `{}` inside a checkout, which is the run that removes this copy: \
                 a machine-wide install keeps it, because it does not search the checkouts",
                the_command(ScopeKind::Global, "update", &word),
                the_command(ScopeKind::Global, "install", ""),
                the_command(ScopeKind::Repo, "install", "")
            ),
        };
        return Some(format!(
            "cargo's record says it is {} {}, newer than the managed {version}; {edit}, {steps}",
            install.crate_name, install.version
        ));
    }
    return None;
}
