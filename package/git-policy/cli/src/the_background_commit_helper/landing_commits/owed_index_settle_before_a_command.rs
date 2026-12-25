//! What:
//!  Settles the worktree and index bytes a landed commit still owes.
//! Why:
//!  An ordinary commit writes and removes no file on disk except corrections the wrapper made,
//!  and only while the file still holds exactly the bytes read for the correction.
//!  A merge or pull owes every path it brought in,
//!  deletions included,
//!  because the merge checked those paths unedited.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! settleOwedIndexUpdates(git, repository, gitDir, liveIndex);
//! updateTheWorktreeAfterALanding(git, repository, intent);
//! ```

use crate::the_background_commit_helper::landing_commits::owed_index_entries::Entry;
use crate::the_background_commit_helper::landing_commits::service_land_follow_index_reset_paths::derived_names;
use crate::the_background_commit_helper::landing_commits::owed_index_entries::names_in;
use crate::the_background_commit_helper::landing_commits::owed_index_entries::tree_entries;
use crate::the_background_commit_helper::landing_commits::owed_index_entries::index_entries;
use crate::the_background_commit_helper::landing_commits::owed_index_repair_the_entries_it_reads::worktree_object;
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::{
    Owed,
    records_and_unreadable,
};
use crate::the_background_commit_helper::landing_commits::service_land_follow::index_reset::reset_entries;
use crate::the_background_commit_helper::landing_commits::owed_index_update::settle;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::CorrectionDebt;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::identity_of;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion::replace_worktree_file;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes;
use std::path::{
    Path,
    PathBuf,
};

fn branch_holds(
    git: &GitContext,
    repository: &Path,
    commit: &str,
) -> bool {
    let request: GitRequest =
        GitRequest::new(repository, &["merge-base", "--is-ancestor", commit, "HEAD"]);
    return matches!(run_git(git, &request), Ok(answer) if answer.succeeded());
}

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

/// Writes `bytes` to a plain or executable file at `location`,
/// replacing only the entry whose identity is read now.
fn write_plain_file(
    location: &Path,
    bytes: &[u8],
    executable: bool,
) -> Result<bool, String> {
    let Ok(metadata) = std::fs::symlink_metadata(location) else {
        return Ok(false);
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        let _removed: std::io::Result<()> = std::fs::remove_file(location);
        std::fs::write(location, bytes)
            .map_err(|error| format!("{} cannot be written: {error}", location.display()))?;
    } else {
        let identity = identity_of(&metadata);
        let replaced: bool = replace_worktree_file(location, bytes, &identity)
            .map_err(|error| format!("{} cannot be written: {}", location.display(), error.0))?;
        if !replaced {
            return Ok(false);
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode: u32 = if executable { 0o755 } else { 0o644 };
        let _set: std::io::Result<()> =
            std::fs::set_permissions(location, std::fs::Permissions::from_mode(mode));
    }
    return Ok(true);
}

/// Replaces one worktree path that still holds `old` with the entry `new`.
fn update_one_path(
    git: &GitContext,
    repository: &Path,
    name: &[u8],
    old: &Option<(String, String)>,
    next: &Option<(String, String)>,
) -> Result<bool, String> {
    let Some((old_mode, old_oid)) = old else {
        return Ok(false);
    };
    let held: Option<(String, String)> = worktree_object(git, repository, name)
        .map_err(|code| format!("the worktree entry cannot be read ({code:?})"))?;
    if held.as_ref() != Some(&(old_mode.clone(), old_oid.clone())) {
        return Ok(false);
    }
    let location: PathBuf = repository.join(os_from_path_bytes(name));
    let Some((new_mode, new_oid)) = next else {
        if std::fs::symlink_metadata(location.as_path()).is_ok() {
            std::fs::remove_file(location.as_path())
                .map_err(|error| format!("{} cannot be removed: {error}", location.display()))?;
        }
        return Ok(true);
    };
    let bytes: Vec<u8> = blob_bytes(git, repository, new_oid.as_str())?;
    if new_mode.as_str() == "120000" {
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
    return write_plain_file(
        location.as_path(),
        bytes.as_slice(),
        new_mode.as_str() == "100755",
    );
}

/// Applies one correction debt only while the file still holds exactly its `before` bytes.
fn update_correction_debt(
    repository: &Path,
    debt: &CorrectionDebt,
) -> Result<bool, String> {
    let location: PathBuf = repository.join(os_from_path_bytes(debt.path.as_slice()));
    let current: Vec<u8> = match std::fs::symlink_metadata(location.as_path()) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            let target = std::fs::read_link(location.as_path())
                .map_err(|error| format!("{} cannot be read: {error}", location.display()))?;
            std::os::unix::ffi::OsStrExt::as_bytes(target.as_os_str()).to_vec()
        }
        Ok(metadata) if metadata.is_file() => std::fs::read(location.as_path())
            .map_err(|error| format!("{} cannot be read: {error}", location.display()))?,
        _ => return Ok(false),
    };
    if current == debt.after {
        return Ok(true);
    }
    if current != debt.before {
        return Ok(false);
    }
    return write_plain_file(
        location.as_path(),
        debt.after.as_slice(),
        debt.git_mode.as_str() == "100755",
    );
}

/// Brings the paths an ordinary commit's corrections owe the checkout to their landed bytes.
pub(crate) fn update_the_worktree_after_a_landing(
    git: &GitContext,
    repository: &Path,
    intent: &Intent,
) -> Result<(), FailureCode> {
    if !intent.merge_landing {
        for debt in &intent.corrections {
            let _updated: bool = update_correction_debt(repository, debt)
                .map_err(|_| return FailureCode::Unavailable)?;
        }
        return Ok(());
    }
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
    for name in &names {
        let old: Option<(String, String)> = old_entries.get(name).cloned();
        let next: Option<(String, String)> = new_entries.get(name).cloned();
        let _updated: bool = update_one_path(git, repository, name.as_slice(), &old, &next)
            .map_err(|_| return FailureCode::Unavailable)?;
    }
    return Ok(());
}

/// Settles every owed index update whose branch already holds the landing.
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
        if !owed.merge_landing {
            for debt in &owed.corrections {
                let _updated: bool = update_correction_debt(repository, debt)?;
            }
        } else if names.is_empty() {
            settle(git_dir, owed.seq);
            settled += 1;
            continue;
        } else {
            let old_entries = tree_entries(git, repository, owed.old.as_str(), names.as_slice())
                .map_err(|code| {
                    format!(
                        "the old tree of batch {} cannot be read ({code:?})",
                        owed.seq
                    )
                })?;
            let new_entries = tree_entries(git, repository, owed.new.as_str(), names.as_slice())
                .map_err(|code| {
                    format!(
                        "the new tree of batch {} cannot be read ({code:?})",
                        owed.seq
                    )
                })?;
            for name in &names {
                let old: Option<(String, String)> = old_entries.get(name).cloned();
                let next: Option<(String, String)> = new_entries.get(name).cloned();
                let _updated: bool =
                    update_one_path(git, repository, name.as_slice(), &old, &next)?;
            }
        }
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
        let live_entries =
            index_entries(git, repository, live_index, names.as_slice()).map_err(|code| {
                return format!(
                    "the live index of batch {} cannot be read ({code:?})",
                    owed.seq
                );
            })?;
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
            .map_err(|code| {
                return format!("the index of batch {} cannot be set ({code:?})", owed.seq);
            })?;
        }
        settle(git_dir, owed.seq);
        settled += 1;
    }
    return Ok(settled);
}

#[cfg(test)]
#[path = "owed_index_settle_before_a_command_tests.rs"]
mod tests;
