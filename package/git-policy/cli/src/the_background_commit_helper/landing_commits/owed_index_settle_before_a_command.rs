//! What:
//!  Settles the worktree and index a landed commit still owes,
//!  before a later command reads either of them.
//! Why:
//!  A landing moves the branch before it installs the new index,
//!  and a policy correction reaches the worktree only after the commit landed.
//!  A command that starts in that window sees the old bytes in the checkout and index as changes of a person.
//!  The paths whose bytes still equal the commit before the landing are the landing's own leftovers,
//!  so this file sets them to the landed commit and leaves every other path alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await settleOwedIndexUpdates(git, repository, gitDir, liveIndex);
//! updateTheWorktreeAfterALanding(git, repository, intent);
//! ```

/// The entries one tree or index holds at a path.
use crate::the_background_commit_helper::landing_commits::owed_index_entries::Entry;
/// The listing of the paths a commit changed when the batch did not name them.
use crate::the_background_commit_helper::landing_commits::service_land_follow_index_reset_paths::derived_names;
/// The names one NUL-separated Git listing holds.
use crate::the_background_commit_helper::landing_commits::owed_index_entries::names_in;
/// Reading the entries of a tree at named paths.
use crate::the_background_commit_helper::landing_commits::owed_index_entries::tree_entries;
/// Reading the entries of one index at named paths.
use crate::the_background_commit_helper::landing_commits::owed_index_entries::index_entries;
/// Reading the object and mode a worktree path holds.
use crate::the_background_commit_helper::landing_commits::owed_index_repair_the_entries_it_reads::worktree_object;
/// The record of the index update a landed batch still owes.
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::{
    Owed,
    records_and_unreadable,
};
/// Setting index entries to a landed commit through Git's own reset.
use crate::the_background_commit_helper::landing_commits::service_land_follow::index_reset::reset_entries;
/// Marking an owed record as settled.
use crate::the_background_commit_helper::landing_commits::owed_index_update::settle;
/// The failure code of a Git step that did not succeed.
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode;
/// The intent of the batch whose worktree completion the landing updates.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
/// The Git runner.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// The Git context and one request.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
/// The identity a replacement checks before it writes.
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::identity_of;
/// The safe replacement of one worktree file.
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion::replace_worktree_file;
/// Exact path bytes as an operating-system path.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Whether the branch's head already holds a landed commit.
/// Why:
///   An owed record is written before the branch moves,
///  so only a commit the branch now holds may be settled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function branchHolds(git, repository, commit): boolean;
/// ```
fn branch_holds(
    git: &GitContext,
    repository: &Path,
    commit: &str,
) -> bool {
    let request: GitRequest =
        GitRequest::new(repository, &["merge-base", "--is-ancestor", commit, "HEAD"]);
    return matches!(run_git(git, &request), Ok(answer) if answer.succeeded());
}

/// What:
///  The paths one owed record names.
/// Why:
///   A record names its paths or derives them from the two branch values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = owed.derived ? derivedNames(old, new) : owed.paths;
/// ```
fn names_of(
    git: &GitContext,
    repository: &Path,
    owed: &Owed,
) -> Result<Vec<Vec<u8>>, String> {
    if !owed.derived {
        return Ok(owed.paths.clone());
    }
    let names: Vec<u8> = derived_names(git, repository, owed.old.as_str(), owed.new.as_str())
        .map_err(|code| format!("the paths of batch {} cannot be read ({code:?})", owed.seq))?;
    return Ok(names_in(names.as_slice()));
}

/// What:
///  The bytes of one blob in the repository.
/// Why:
///   The worktree takes the landed bytes exactly,
///  never through a filter of its old content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = await git(['cat-file', 'blob', oid]);
/// ```
fn blob_bytes(
    git: &GitContext,
    repository: &Path,
    oid: &str,
) -> Result<Vec<u8>, String> {
    let request: GitRequest = GitRequest::new(repository, &["cat-file", "blob", oid]);
    return match run_git(git, &request) {
        Ok(answer) if answer.succeeded() => Ok(answer.stdout),
        _ => Err(format!("the blob {oid} cannot be read")),
    };
}

/// What:
///  Replaces one worktree path that still holds `old` with the entry `new`.
/// Why:
///   A path whose bytes equal the commit before the landing holds nothing of a person,
///  so the landed bytes may replace it;
///  anything else stays as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function updateOnePath(git, repository, name, old, next): boolean;
/// ```
fn update_one_path(
    git: &GitContext,
    repository: &Path,
    name: &[u8],
    old: &Option<(String, String)>,
    next: &Option<(String, String)>,
) -> Result<bool, String> {
    let Some((old_mode, old_oid)) = old else {
        // A path the commit before did not hold is never taken as a landing leftover.
        return Ok(false);
    };
    let held: Option<(String, String)> = worktree_object(git, repository, name)
        .map_err(|code| format!("the worktree entry cannot be read ({code:?})"))?;
    if held.as_ref() != Some(&(old_mode.clone(), old_oid.clone())) {
        // The path differs from the commit before the landing, so it holds a person's work.
        return Ok(false);
    }
    let location: PathBuf = repository.join(os_from_path_bytes(name));
    let Some((new_mode, new_oid)) = next else {
        // The commit deleted the path, and the worktree still holds its old bytes.
        if std::fs::symlink_metadata(location.as_path()).is_ok() {
            std::fs::remove_file(location.as_path())
                .map_err(|error| format!("{} cannot be removed: {error}", location.display()))?;
        }
        return Ok(true);
    };
    let bytes: Vec<u8> = blob_bytes(git, repository, new_oid.as_str())?;
    if new_mode.as_str() == "120000" {
        // A link's blob is the target text, which no plain-file write may replace.
        let _removed: std::io::Result<()> = std::fs::remove_file(location.as_path());
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt as _;
            std::os::unix::fs::symlink(
                std::ffi::OsStr::from_bytes(bytes.as_slice()),
                location.as_path(),
            )
            .map_err(|error| format!("{} cannot be written: {error}", location.display()))?;
        }
        return Ok(true);
    }
    let Ok(metadata) = std::fs::symlink_metadata(location.as_path()) else {
        return Ok(false);
    };
    let identity = identity_of(&metadata);
    let replaced: bool = replace_worktree_file(location.as_path(), bytes.as_slice(), &identity)
        .map_err(|error| format!("{} cannot be written: {}", location.display(), error.0))?;
    if !replaced {
        return Ok(false);
    }
    #[cfg(unix)]
    if new_mode.as_str() == "100755" {
        use std::os::unix::fs::PermissionsExt as _;
        let _set: std::io::Result<()> =
            std::fs::set_permissions(location.as_path(), std::fs::Permissions::from_mode(0o755));
    }
    return Ok(true);
}

/// What:
///  Updates the worktree paths whose bytes still equal the commit before a landing.
/// Why:
///   A policy correction is committed in the index the landing installs,
///  and its worktree copy must follow without touching a person's own edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await updateWorktreePaths(git, repository, oldEntries, newEntries, names);
/// ```
fn update_worktree_paths(
    git: &GitContext,
    repository: &Path,
    old_entries: &std::collections::BTreeMap<Vec<u8>, Entry>,
    new_entries: &std::collections::BTreeMap<Vec<u8>, Entry>,
    names: &[Vec<u8>],
) -> Result<(), String> {
    for name in names {
        let old: Option<(String, String)> = old_entries.get(name).cloned();
        let next: Option<(String, String)> = new_entries.get(name).cloned();
        let _updated: bool = update_one_path(git, repository, name.as_slice(), &old, &next)?;
    }
    return Ok(());
}

/// What:
///  Brings one landed batch's old paths in the worktree to its landed bytes.
/// Why:
///   The service calls this before it answers the client,
///  so a commit that landed leaves no stale path behind even if the client is killed before it reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = updateTheWorktreeAfterALanding(git, repository, intent);
/// ```
pub(crate) fn update_the_worktree_after_a_landing(
    git: &GitContext,
    repository: &Path,
    intent: &Intent,
) -> Result<(), FailureCode> {
    let names: Vec<Vec<u8>> = if intent.derived {
        let listed: Vec<u8> =
            derived_names(git, repository, intent.old.as_str(), intent.new.as_str())?;
        names_in(listed.as_slice())
    } else {
        intent.paths.clone()
    };
    let old_entries = tree_entries(git, repository, intent.old.as_str(), names.as_slice())
        .map_err(|_| return FailureCode::Unavailable)?;
    let new_entries = tree_entries(git, repository, intent.new.as_str(), names.as_slice())
        .map_err(|_| return FailureCode::Unavailable)?;
    update_worktree_paths(
        git,
        repository,
        &old_entries,
        &new_entries,
        names.as_slice(),
    )
    .map_err(|_| return FailureCode::Unavailable)?;
    return Ok(());
}

/// What:
///  Settles every owed index update whose branch already holds the landing.
/// Why:
///   The next command reads the index and worktree before it changes anything,
///  and must not mistake the landing's old bytes for a person's uncommitted work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const count = settleOwedIndexUpdates(git, repository, gitDir, liveIndex);
/// ```
pub(crate) fn settle_owed_index_updates(
    git: &GitContext,
    repository: &Path,
    git_dir: &Path,
    live_index: &Path,
) -> Result<usize, String> {
    let (records, _unreadable): (Vec<Owed>, usize) = records_and_unreadable(git_dir);
    let mut settled: usize = 0;
    for owed in records {
        if owed.index != live_index {
            continue;
        }
        if !branch_holds(git, repository, owed.new.as_str()) {
            continue;
        }
        let names: Vec<Vec<u8>> = names_of(git, repository, &owed)?;
        if names.is_empty() {
            settle(git_dir, owed.seq);
            settled += 1;
            continue;
        }
        let old_entries = tree_entries(git, repository, owed.old.as_str(), names.as_slice())
            .map_err(|code| {
                return format!(
                    "the old tree of batch {} cannot be read ({code:?})",
                    owed.seq
                );
            })?;
        let new_entries = tree_entries(git, repository, owed.new.as_str(), names.as_slice())
            .map_err(|code| {
                return format!(
                    "the new tree of batch {} cannot be read ({code:?})",
                    owed.seq
                );
            })?;
        let live_entries =
            index_entries(git, repository, live_index, names.as_slice()).map_err(|code| {
                return format!(
                    "the live index of batch {} cannot be read ({code:?})",
                    owed.seq
                );
            })?;
        update_worktree_paths(
            git,
            repository,
            &old_entries,
            &new_entries,
            names.as_slice(),
        )?;
        let mut reset_names: Vec<Vec<u8>> = Vec::new();
        for name in &names {
            let old: Option<&Entry> = old_entries.get(name);
            let held: Option<&Entry> = live_entries.get(name);
            if held == old {
                reset_names.push(name.clone());
            }
        }
        if !reset_names.is_empty() {
            reset_entries(
                git,
                repository,
                Some(live_index),
                owed.new.as_str(),
                reset_names.as_slice(),
            )
            .map_err(|code| format!("the index of batch {} cannot be set ({code:?})", owed.seq))?;
        }
        settle(git_dir, owed.seq);
        settled += 1;
    }
    return Ok(settled);
}

/// Controls for settling an owed index update before a command stay out of the release executable.
#[cfg(test)]
#[path = "owed_index_settle_before_a_command_tests.rs"]
mod tests;
