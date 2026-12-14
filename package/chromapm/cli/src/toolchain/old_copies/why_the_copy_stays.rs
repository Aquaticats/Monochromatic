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
//! The last of them is the only branch whose sentence names commands,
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

/// Imports `shell_word`,
/// which spells the tool id as one shell word.
use super::super::cargo_installs::shell_word;
/// Imports the record of one install cargo made,
/// which is the only file that says which version an old copy is.
use super::super::cargo_record::RecordedInstall;
/// Imports `LockedTool` from the lock's model.
use super::super::model::LockedTool;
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
/// Imports the entry named like a bin in the shared cargo bin directory.
use super::Candidate;
/// Imports `compare_versions` from `crate::version`.
use crate::version::compare_versions;

/// What:
/// The reason a copy is kept before any link is looked at,
/// or `None` when the managed copy is good enough to move links to,
/// including the commands a person runs when cargo's record says the copy is newer,
/// as one sentence the run prints.
/// Why:
/// The sentence names commands and nothing else:
/// one raises the plan's request and one installs,
/// so its words turn on the run's scope,
/// and `scope` is therefore the run itself rather than its shape:
/// the lock its commands move and the scope word they carry are that scope's own,
/// a machine-wide `install` prints this line too,
/// and `chromapm update` pasted outside a checkout exits 2 instead of moving the lock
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
        // the commands that move the plan's request to the copy's version and install it,
        // in the run's own scope,
        // and which of them removes the copy.
        // Why:
        // The lock keeps an entry the plan pins,
        // so no command moves it past that pin until the plan asks for another version;
        // `update <tool id>@<version>` writes that request,
        // and no command but an install reaches the old copies;
        // and a machine-wide run searches no checkout,
        // so the copy itself goes in a checkout's own install.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const word = shellWord(tool.id);
        // const asked = `${word}@${install.version}`;
        // const steps = scope.kind === 'global'
        //   ? [`\`${theCommand('global', 'update', asked)}\``, `\`${theCommand('global', 'install', '')}\``,
        //      `\`${theCommand('repo', 'install', '')}\` inside a checkout`]
        //   : [`\`${theCommandInACheckout('update', asked)}\``, `\`${theCommandInACheckout('install', '')}\``];
        // ```
        let word: String = shell_word(&tool.declaration.id);
        // What: the tool id with the version the copy is, which is what `update` takes to raise the plan's request.
        // Why: the sentence's first step used to be an edit a person made by hand,
        //  and a command that writes the request is what lets the sentence name commands only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const asked = `${word}@${install.version}`;
        // ```
        let asked: String = format!("{word}@{}", install.version);
        let steps: String = match scope.kind {
            ScopeKind::Repo => format!(
                "run `{}` and `{}`: the install is the run that removes this copy",
                the_command_in_a_checkout("update", &asked),
                the_command_in_a_checkout("install", "")
            ),
            ScopeKind::Global => format!(
                "run `{}`, `{}`, and then `{}` inside a checkout, which is the run that removes this copy: \
                 a machine-wide install keeps it, because it does not search the checkouts",
                the_command(ScopeKind::Global, "update", &asked),
                the_command(ScopeKind::Global, "install", ""),
                the_command(ScopeKind::Repo, "install", "")
            ),
        };
        return Some(format!(
            "cargo's record says it is {} {}, newer than the managed {version}; {steps}",
            install.crate_name, install.version
        ));
    }
    return None;
}
