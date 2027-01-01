//! What:
//!  The paths a reset installs,
//! as the bytes `git reset` reads them:
//! a pathspec that names one path from the top of the worktree,
//! a NUL-separated list of them,
//! and the names that differ between two commits.
//! Why:
//!  A commit Git built in a scratch repository carries no list of changes,
//! so the entries come from the repository itself,
//! as bytes,
//! so a name that is not UTF-8,
//! a long list and a gitlink need no special case
//! (`service_land_follow_index_reset.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const input = pathspecInput(derivedNames(git, repository, old, new)); // :(top,literal)<path> per name, NUL-separated
//! ```

use crate::what_a_landed_commit_owes_the_index::service_land_follow_index_reset_git_questions::{
    classify,
    run,
    run_awaiting,
};
/// Parse the NUL-separated names the derived listing holds.
use crate::what_a_landed_commit_owes_the_index::owed_index_entries::names_in;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    FailureCode,
    is_zero_object,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
};
use std::path::Path;

/// A path in the form `reset` reads literally from the top of the repository.
pub(crate) fn literal(path: &[u8]) -> Vec<u8> {
    let mut spec: Vec<u8> = b":(top,literal)".to_vec();
    spec.extend_from_slice(path);
    return spec;
}

/// What:
///  Whether a byte is the NUL that separates the names of a pathspec list.
/// Why:
///  `pathspec_input` splits a NUL-separated list into names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isZeroByte = (byte: number) => byte === 0;
/// ```
fn is_zero_byte(byte: &u8) -> bool {
    return *byte == 0;
}

/// What:
///  Whether a name from a NUL-separated list is not empty.
/// Why:
///  Two NULs in a row leave an empty name that names nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNotEmptyName = (name: Uint8Array) => name.length > 0;
/// ```
fn is_not_empty_name(name: &&[u8]) -> bool {
    return !name.is_empty();
}

/// What:
///  A path as a pathspec that matches that path from the top of the worktree and nothing else.
/// Why:
///  `reset` is given one such spec per path the batch changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const topLiteralSpec = (path: string) => `:(top,literal)${path}`;
/// ```
pub(crate) fn top_literal_spec(path: &String) -> String {
    return format!(":(top,literal){path}");
}

/// The standard input of `reset --pathspec-from-file=- --pathspec-file-nul` for a list of NUL-separated names.
pub(crate) fn pathspec_input(names: &[u8]) -> Vec<u8> {
    let mut input: Vec<u8> = Vec::new();
    for name in names.split(is_zero_byte).filter(is_not_empty_name) {
        input.extend(literal(name));
        input.push(0);
    }
    return input;
}

/// The names (bytes,
/// NUL-separated) of the paths that differ between `old` and `new`.
pub(crate) fn derived_names(
    git: &GitContext,
    repository: &Path,
    old: &str,
    new: &str,
) -> Result<Vec<u8>, FailureCode> {
    let output: GitOutput = run(
        git,
        repository,
        &derived_names_arguments(old, new),
        None,
        None,
    )?;
    if !output.succeeded() {
        return Err(classify(&output));
    }
    return Ok(output.stdout);
}

/// What:
///  `derived_names` with its Git child awaited on the runtime.
/// Why:
///   A task of the runtime cannot enter it to wait for a child,
/// and the paths a batch changed are read when the index is updated from the landing.
/// The arguments and the failure a refused step stands for are the synchronous face's,
/// so the two read one list of names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = await derivedNamesAwaiting(git, repository, old, new);
/// ```
pub(crate) async fn derived_names_awaiting(
    git: &GitContext,
    repository: &Path,
    old: &str,
    new: &str,
) -> Result<Vec<u8>, FailureCode> {
    let output: GitOutput = run_awaiting(
        git,
        repository,
        &derived_names_arguments(old, new),
        None,
        None,
    )
    .await?;
    if !output.succeeded() {
        return Err(classify(&output));
    }
    return Ok(output.stdout);
}

/// What:
///  Whether a merge,
///  a cherry-pick or a revert state file still stands in the worktree's Git directory.
/// Why:
///  Unmerged entries belong to that open operation and are not the landing's to clear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// conclusionStateLeft(repository)
/// ```
fn conclusion_state_left(repository: &Path) -> bool {
    let dot_git: std::path::PathBuf = repository.join(".git");
    let git_dir: std::path::PathBuf = match std::fs::read_to_string(dot_git.as_path()) {
        Ok(pointer) => match pointer.trim().strip_prefix("gitdir: ") {
            Some(target) if !target.is_empty() => {
                let named: std::path::PathBuf = std::path::PathBuf::from(target);
                if named.is_absolute() {
                    named
                } else {
                    repository.join(named)
                }
            }
            _ => dot_git,
        },
        Err(_) => dot_git,
    };
    for name in [
        "MERGE_HEAD",
        "MERGE_MSG",
        "MERGE_MODE",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "sequencer",
    ] {
        if git_dir.join(name).exists() {
            return true;
        }
    }
    return false;
}

/// What:
///  The names a derived update resets:
///  those the two commits differ on,
///  and every path the index still holds unmerged.
/// Why:
///  A conflict resolved to what the old tree held is not in the difference,
///  so its unmerged entries would outlive the commit that concluded it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// derivedNamesWithUnmerged(git, repository, old, new, index)
/// ```
pub(crate) fn derived_names_with_unmerged(
    git: &GitContext,
    repository: &Path,
    old: &str,
    new: &str,
    index: Option<&Path>,
) -> Result<Vec<u8>, FailureCode> {
    let derived: Vec<u8> = derived_names(git, repository, old, new)?;
    if conclusion_state_left(repository) {
        return Ok(derived);
    }
    let unmerged: GitOutput = run(
        git,
        repository,
        &["ls-files", "--unmerged", "-z", "--full-name"],
        None,
        index,
    )?;
    if !unmerged.succeeded() {
        return Err(classify(&unmerged));
    }
    return Ok(names_with_unmerged(
        derived.as_slice(),
        unmerged.stdout.as_slice(),
    ));
}

/// What:
///  `derived_names_with_unmerged` with its Git children awaited on the runtime.
/// Why:
///   The landing's task waits on the runtime for each Git child it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await derivedNamesWithUnmergedAwaiting(git, repository, old, new, index)
/// ```
pub(crate) async fn derived_names_with_unmerged_awaiting(
    git: &GitContext,
    repository: &Path,
    old: &str,
    new: &str,
    index: Option<&Path>,
) -> Result<Vec<u8>, FailureCode> {
    let derived: Vec<u8> = derived_names_awaiting(git, repository, old, new).await?;
    if conclusion_state_left(repository) {
        return Ok(derived);
    }
    let unmerged: GitOutput = run_awaiting(
        git,
        repository,
        &["ls-files", "--unmerged", "-z", "--full-name"],
        None,
        index,
    )
    .await?;
    if !unmerged.succeeded() {
        return Err(classify(&unmerged));
    }
    return Ok(names_with_unmerged(
        derived.as_slice(),
        unmerged.stdout.as_slice(),
    ));
}

/// What:
///  The derived names joined with the unmerged paths,
///  each once,
///  as the NUL-separated bytes a path list takes.
/// Why:
///  A path listed twice would reset twice,
///  and the unmerged listing repeats a path for each stage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namesWithUnmerged(derived, unmerged)
/// ```
fn names_with_unmerged(
    derived: &[u8],
    unmerged: &[u8],
) -> Vec<u8> {
    let mut names: Vec<Vec<u8>> = names_in(derived);
    for record in unmerged.split(is_zero_byte) {
        let Some(tab) = record.iter().position(is_tab_byte) else {
            continue;
        };
        let path: &[u8] = &record[tab + 1..];
        let mut known: bool = false;
        for name in &names {
            if name.as_slice() == path {
                known = true;
            }
        }
        if !path.is_empty() && !known {
            names.push(path.to_vec());
        }
    }
    let mut listing: Vec<u8> = Vec::new();
    for name in names {
        listing.extend_from_slice(name.as_slice());
        listing.push(0);
    }
    return listing;
}

/// Whether one byte is the tab that separates an unmerged listing record's fields from its path.
fn is_tab_byte(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// The arguments of the question `derived_names` asks Git.
fn derived_names_arguments<'a>(
    old: &'a str,
    new: &'a str,
) -> Vec<&'a str> {
    let mut arguments: Vec<&str> = vec!["diff-tree", "-r", "--name-only", "-z", "--no-renames"];
    if is_zero_object(old) {
        // A branch that did not exist: the commit is a root commit, and `--root` lists everything it holds.
        arguments.push("--root");
        arguments.push(new);
    } else {
        arguments.push(old);
        arguments.push(new);
    }
    return arguments;
}
