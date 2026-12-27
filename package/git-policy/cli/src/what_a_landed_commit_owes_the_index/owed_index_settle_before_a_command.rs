//! What:
//!  Settles the worktree corrections and index entries a landed commit still owes.
//! Why:
//!  An ordinary commit,
//!  including the commit that concludes a merge,
//!  cherry-pick or revert,
//!  writes and removes no file on disk
//!  except corrections the wrapper made,
//!  and only while the file still holds exactly the bytes read for the correction.
//!  The wrapper's isolated merge has its own checkout step and record for a cut-off.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! settleOwedIndexUpdates(git, repository, gitDir, liveIndex);
//! updateTheWorktreeAfterALanding(git, repository, intent);
//! ```

use crate::what_a_landed_commit_owes_the_index::owed_index_entries::Entry;
use crate::what_a_landed_commit_owes_the_index::service_land_follow_index_reset_paths::derived_names;
use crate::what_a_landed_commit_owes_the_index::owed_index_entries::names_in;
use crate::what_a_landed_commit_owes_the_index::owed_index_entries::tree_entries;
use crate::what_a_landed_commit_owes_the_index::owed_index_entries::index_entries;
use crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::{
    Owed,
    records_and_unreadable,
};
use crate::what_a_landed_commit_owes_the_index::service_land_follow_index_reset::reset_entries;
use crate::what_a_landed_commit_owes_the_index::owed_index_update::settle;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::CorrectionDebt;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode;
use crate::waits_logs_names_and_checksums_used_everywhere::the_identity_of_a_file_on_disk::file_identity::identity_of;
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

/// Applies one correction debt only while the regular file still holds exactly its `before` bytes.
/// Permissions stay as they stood;
/// only the executable bits follow the correction's mode when they differ.
fn update_correction_debt(
    git: &GitContext,
    repository: &Path,
    debt: &CorrectionDebt,
) -> Result<bool, String> {
    let location: PathBuf = repository.join(os_from_path_bytes(debt.path.as_slice()));
    let Ok(metadata) = std::fs::symlink_metadata(location.as_path()) else {
        return Ok(false);
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Ok(false);
    }
    let current: Vec<u8> = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(location.as_path(), crate::waits_logs_names_and_checksums_used_everywhere::the_largest_fixed_file_the_wrapper_accepts::max_fixed_bytes::MAX_FIXED_BYTES as u64)
        .map_err(|error| format!("{} cannot be read: {error}", location.display()))?;
    let format = if debt.before_oid.len() == 64 {
        crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha256
    } else {
        crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha1
    };
    let digest: Vec<u8> =
        crate::reading_what_git_saved_on_disk::finding_the_git_folders::blob_name::blob_name(
            current.as_slice(),
            format,
        );
    let current_oid: String = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(digest.as_slice());
    if current_oid == debt.after_oid {
        return Ok(true);
    }
    if current_oid != debt.before_oid {
        return Ok(false);
    }
    let after: Vec<u8> = blob_bytes(git, repository, debt.after_oid.as_str())?;
    let identity = identity_of(&metadata);
    let replaced: bool = replace_worktree_file(location.as_path(), after.as_slice(), &identity)
        .map_err(|error| format!("{} cannot be written: {}", location.display(), error.0))?;
    if !replaced {
        return Ok(false);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode: u32 = metadata.permissions().mode() & 0o7777;
        let want_exec: bool = debt.git_mode.as_str() == "100755";
        let has_exec: bool = mode & 0o111 != 0;
        if want_exec != has_exec {
            let exec: u32 = if want_exec { 0o111 } else { 0 };
            let adjusted: u32 = (mode & !0o111) | exec;
            let _set: std::io::Result<()> = std::fs::set_permissions(
                location.as_path(),
                std::fs::Permissions::from_mode(adjusted),
            );
        }
    }
    return Ok(true);
}

/// Brings the paths an ordinary commit's corrections owe the checkout to their landed bytes.
pub(crate) fn update_the_worktree_after_a_landing(
    git: &GitContext,
    repository: &Path,
    intent: &Intent,
) -> Result<(), FailureCode> {
    if !matches!(crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::standing_before_a_service_write(repository), crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::WorktreeWriteStanding::Writable) {
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error(crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::unreadable_line(repository, "the mount state could not be read").as_str());
        return Err(FailureCode::Unavailable);
    }
    for debt in &intent.corrections {
        let _updated: bool = update_correction_debt(git, repository, debt)
            .map_err(|_| return FailureCode::Unavailable)?;
    }
    return Ok(());
}

/// What:
///  Settles one owed index update whose branch already holds the landing:
///  its corrections first,
///  then the index entries that still are the old commit's,
///  then the record itself.
/// Why:
///  A record that cannot be settled keeps its own debt and no other record's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleOne(git: Git, repository: string, gitDir: string, liveIndex: string, owed: Owed): void; // throws the reason
/// ```
fn settle_one(
    git: &GitContext,
    repository: &Path,
    git_dir: &Path,
    live_index: &Path,
    owed: &Owed,
) -> Result<(), String> {
    let names: Vec<Vec<u8>> = names_of(git, repository, owed)?;
    for debt in &owed.corrections {
        let _updated: bool = update_correction_debt(git, repository, debt)?;
    }
    if names.is_empty() {
        settle(git_dir, owed.seq);
        return Ok(());
    }
    let old_entries =
        tree_entries(git, repository, owed.old.as_str(), names.as_slice()).map_err(|code| {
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
    return Ok(());
}

/// What:
///  Settles every owed index update whose branch already holds the landing,
///  and answers how many it settled,
///  or the reasons of those it could not.
/// Why:
///  A record that cannot be read or written leaves the others their turn,
///  so one bad file keeps no other landing owed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleOwedIndexUpdates(git: Git, repository: string, gitDir: string, liveIndex: string): number; // throws the reasons
/// ```
pub(crate) fn settle_owed_index_updates(
    git: &GitContext,
    repository: &Path,
    git_dir: &Path,
    live_index: &Path,
) -> Result<usize, String> {
    match crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::standing_before_a_service_write(repository) {
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::WorktreeWriteStanding::Writable => {}
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::WorktreeWriteStanding::UnmountedClone { clone_dataset } => {
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log(crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::pending_line(repository, clone_dataset.as_str()).as_str());
            return Ok(0);
        }
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::WorktreeWriteStanding::Unreadable { reason } => {
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log(crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::unreadable_line(repository, reason.as_str()).as_str());
            return Ok(0);
        }
    }
    let (records, _unreadable): (Vec<Owed>, usize) = records_and_unreadable(git_dir);
    let mut settled: usize = 0;
    let mut reasons: Vec<String> = Vec::new();
    for owed in records {
        if owed.index != live_index || !branch_holds(git, repository, owed.new.as_str()) {
            continue;
        }
        match settle_one(git, repository, git_dir, live_index, &owed) {
            Ok(()) => settled += 1,
            Err(reason) => reasons.push(format!("batch {}: {reason}", owed.seq)),
        }
    }
    if reasons.is_empty() {
        return Ok(settled);
    }
    return Err(reasons.join("; "));
}

#[cfg(test)]
#[path = "owed_index_settle_before_a_command_tests.rs"]
mod tests;
