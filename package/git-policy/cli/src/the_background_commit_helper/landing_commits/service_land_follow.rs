//! What:
//!  What the service's landing does once the branch has moved:
//! the worktree's index entries of the commit's paths and the conclusion state a merge,
//! cherry-pick or revert leaves behind.
//! Why:
//!  A commit Git built in a scratch repository carries no list of changes,
//! and a conclusion's state files belong to the commit that concludes it.
//! Both steps are idempotent,
//! so the same code finishes a batch a killed service left open.
//!  The index entries come from the repository itself:
//! the paths that differ between the branch before and the commit,
//!  as bytes,
//! handed to `reset` on its standard input,
//! so a name that is not UTF-8,
//! a long list and a gitlink need no special case (`doc/planning/cli-git-resident-service.md`,
//! "Landing every command line").
//! Each step has two faces:
//! the synchronous one a caller on a thread asks (`reset_entries`),
//! and the awaited one a task of the runtime asks (`reset_entries_awaiting`,
//! `derived_names_awaiting`),
//! which awaits every Git child on the runtime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await resetEntriesAwaiting(git, repository, index, newCommit, paths); await removeConclusionState(git, repository, cleanup);
//! ```

use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_index_stat_refresh::{
    REFRESH_NAMES_ONE_PATH_IN,
    refresh_named_stat_data,
    refresh_stat_data,
};
/// The stat data learned before the lock was taken,
///  and what tells a rewrite of an index.
use crate::the_background_commit_helper::landing_commits::index_stat_refreshed_before_the_lock::{
    StatRefreshedBeforeTheLock,
    file_stamp,
    refresh_before_the_lock,
};
/// The times of each part of an index update.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::IndexSplit;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::conclusion_cleanup::reproduce_conclusion_cleanup;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::autostash_carry::carry_stash;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::holding_the_lock_after_it_is_placed::IndexLock;
use crate::the_background_commit_helper::landing_commits::service_land_copy::PrivateCopy;
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::wait_for_index_release_within;
use crate::waiting_your_turn_to_change_git_files::which_commands_write_the_index_and_what_came_of_a_wait::index_wait_outcome::IndexWait;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    Cleanup,
    FailureCode,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::RECONCILE_LOCK_CEILING;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::RefFormat;
use std::path::Path;

/// How many times the index update is tried again when the lock was gone by the time it was looked at:
/// the holder let go between Git's refusal and the look,
/// so the next try is expected to take the lock.
///  Measured on 2026-11-03 on this host,
/// on a copy of this repository's index (20,739 tracked files,
/// 2.9 MB),
/// with 20 runs each of `git status`,
/// `git add -A`,
/// `git reset -q` and `git update-index --refresh`:
/// Git held `index.lock` for at most 100 ms
///  (`add -A`;
/// medians 26 to 53 ms,
/// `status` at most 55 ms,
/// `reset` at most 71 ms,
/// `update-index` at most 77 ms).
/// Five tries of that hold cover five holds in a row.
/// A holder that is still there is waited for by `index_holder_wait.rs`
/// until that wait's own ceiling (`MERGE_LOCK_CEILING`),
///  and does not use these tries.
const INDEX_ATTEMPTS: usize = 5;

/// The pause between index tries when the lock was gone:
/// the longest hold measured for one of Git's own short commands (see `INDEX_ATTEMPTS`).
const INDEX_PAUSE: std::time::Duration = std::time::Duration::from_millis(100);

/// The entries a landing installs in the index and the reset that installs them,
/// kept in a file of their own to stay under the file-size limit.
#[path = "service_land_follow_index_reset.rs"]
pub mod index_reset;
use self::index_reset::reset_once;
use crate::the_background_commit_helper::landing_commits::service_land_follow::index_reset::IndexPaths;
/// The awaited derived names,
/// read by the control that compares both faces of the reset.
#[cfg(test)]
use crate::the_background_commit_helper::landing_commits::service_land_follow_index_reset_paths::derived_names_awaiting;

/// What:
///  Updates the index entries of the commit's paths to the commit `new`,
/// waiting while another program holds the index.
/// Why:
///   Only Git's own index lock can make this fail for a moment.
/// A holder is waited for by `index_holder_wait.rs` until `ceiling`,
/// which the caller of this function sets to `RECONCILE_LOCK_CEILING`,
/// and a holder whose PID file names a process that is gone ends the wait at once;
/// a lock that was gone by the time it was looked at is tried again a few times.
/// An empty list changes nothing,
/// because `reset` with no path would reset the whole index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await updateIndex(git, repository, index, newCommit, paths)
/// ```
pub fn update_index(
    git: &GitContext,
    repository: &Path,
    index: &Path,
    new: &str,
    paths: IndexPaths<'_>,
) -> Result<(), FailureCode> {
    return update_index_within(git, repository, index, RECONCILE_LOCK_CEILING, new, paths);
}

/// `update_index` that gives up on a holder of the index lock after `ceiling`,
/// with the lock's code.
///
/// # Errors
///
/// As `update_index`.
pub fn update_index_within(
    git: &GitContext,
    repository: &Path,
    index: &Path,
    ceiling: std::time::Duration,
    new: &str,
    paths: IndexPaths<'_>,
) -> Result<(), FailureCode> {
    if matches!(paths, IndexPaths::Listed(listed) if listed.is_empty())
        || matches!(paths, IndexPaths::Named(named) if named.is_empty())
    {
        return Ok(());
    }
    // Tries that met no holder to wait for: a refusal with the lock already gone, or a failure that is not the lock's.
    let mut tries: usize = 0;
    // One ceiling for the whole update, not one per hold: a hold that ends and is taken again is waited for under this deadline, so
    //  no schedule of handoffs keeps the command waiting.
    let deadline: std::time::Instant = std::time::Instant::now() + ceiling;
    loop {
        let code: FailureCode = match reset_once(git, repository, new, paths, None) {
            Ok(()) => return Ok(()),
            Err(code) => code,
        };
        if code == FailureCode::IndexInUse {
            // The wait gets what is left of the one ceiling, so a hold that ends and is taken again cannot add a full wait.
            let left: std::time::Duration =
                deadline.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() {
                return Err(code);
            }
            match wait_for_index_release_within(
                index,
                "commit",
                left,
                Cadence::from_environment(
                    crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::NOTICE_INTERVAL_VARIABLE,
                ),
                &mut std::io::stderr(),
            ) {
                // The diagnostic of a wait that ended on an owner this table's numbers do not describe is already written.
                IndexWait::OwnerGone(_)
                | IndexWait::GaveUp(_)
                | IndexWait::HeldByAnotherCommand(_) => return Err(code),
                // A holder let go: the index is tried again at once, and a holder that comes next is waited for as well, under the
                //  same deadline.
                IndexWait::Released(_) => {
                    if std::time::Instant::now() >= deadline {
                        return Err(code);
                    }
                    continue;
                }
                IndexWait::NotHeld => {}
            }
        }
        tries += 1;
        if tries >= INDEX_ATTEMPTS {
            return Err(code);
        }
        std::thread::sleep(INDEX_PAUSE);
    }
}

/// What:
///  Builds the index the landing will install,
/// in a file of its own beside the real index:
/// a copy of the real index with the commit's paths reset to the commit and the worktree's stat data recorded.
/// Why:
///   The landing holds Git's `index.lock`,
/// so Git's own `reset` cannot take it;
/// the new index is made in another file and then moved into place by the lock's release,
/// which is how Git installs an index.
///  The stat data is refreshed for the index installed here and nowhere else:
/// a preparation never writes the real index
/// (`commit_index_stat_refresh.rs`),
/// and the commit after this one copies the index this landing installs.
///  The refresh itself,
/// which asks the file system about every tracked file,
/// is made before the lock is taken
/// (`index_stat_refreshed_before_the_lock.rs`);
/// this function makes it itself only for the settlements of a batch an earlier service left,
/// which hold the lock already.
///  The copy keeps the live index's times through every write of it,
/// so Git's own question about the stat data of an entry it has not read keeps the answer the live index gave
///  (`PrivateCopy::keep_the_live_times`).
///  A path whose entry the index the commit was staged through can vouch for records that index's stat data,
///  without the landing opening,
///  reading and hashing the file
///  (`index_reset_worktree_stat_carried.rs`),
///  and every other path keeps the proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const built = await buildIndex(git, repository, newCommit, paths, indexPath, seq)
/// ```
pub fn build_index(
    git: &GitContext,
    repository: &Path,
    new: &str,
    paths: IndexPaths<'_>,
    lock: &IndexLock,
    seq: u64,
    staging: Option<&Path>,
) -> Result<PrivateCopy, FailureCode> {
    let refreshed: StatRefreshedBeforeTheLock = refresh_before_the_lock(
        git,
        repository,
        lock.index(),
        named_paths(paths).as_slice(),
        seq,
    );
    return build_index_with(
        git,
        repository,
        new,
        paths,
        lock,
        seq,
        staging,
        &refreshed,
        &mut IndexSplit::default(),
    );
}

/// What:
///  `build_index` for a landing that refreshed the stat data before it took the lock,
///  noting in `split` what each part took.
/// Why:
///  Everything here runs while every other commit of the worktree waits,
///  so it asks the file system about no file the commit does not change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const built = await buildIndexWith(git, repository, newCommit, paths, lock, seq, staging, refreshed, split)
/// ```
///
/// # Errors
///
/// As `build_index`.
pub(crate) fn build_index_with(
    git: &GitContext,
    repository: &Path,
    new: &str,
    paths: IndexPaths<'_>,
    lock: &IndexLock,
    seq: u64,
    staging: Option<&Path>,
    refreshed: &StatRefreshedBeforeTheLock,
    split: &mut IndexSplit,
) -> Result<PrivateCopy, FailureCode> {
    // What: `Instant::now()` is a reading of the clock that only moves forward.
    // Why:  each part of the index update is timed, so a slow one says which it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let began = performance.now();
    // ```
    let mut began: std::time::Instant = std::time::Instant::now();
    let copy: PrivateCopy = PrivateCopy::make(lock, seq)?;
    split.copy += began.elapsed();
    began = std::time::Instant::now();
    let built: std::path::PathBuf = copy.path().to_path_buf();
    let empty: bool = matches!(paths, IndexPaths::Listed(listed) if listed.is_empty())
        || matches!(paths, IndexPaths::Named(named) if named.is_empty());
    let mut written: Vec<Vec<u8>> = Vec::new();
    // Whether the refreshed stat data is already in the copy.
    let mut applied: bool = false;
    if !empty {
        match reset_in_process(
            git,
            repository,
            new,
            paths,
            (lock, &copy),
            staging,
            refreshed,
        ) {
            Some(names) => {
                written = names;
                applied = true;
            }
            None => {
                reset_once(git, repository, new, paths, Some(built.as_path()))?;
                written = named_paths(paths);
            }
        }
    }
    split.reset += began.elapsed();
    began = std::time::Instant::now();
    if !applied && !refreshed.is_empty() {
        refresh_with_git(git, repository, written.as_slice(), &copy, refreshed);
    }
    put_the_live_times_back(&copy);
    split.stat += began.elapsed();
    return Ok(copy);
}

/// What:
///  Gives the copy the live index's times back,
/// whatever a step of the landing wrote into it,
/// and never fails the landing for it.
/// Why:
///   A copy installed as the live index must be as old as the stat data its entries describe,
/// or Git trusts a stat record whose file it would otherwise read again
///  (`PrivateCopy::keep_the_live_times`).
///  The times are a cache for the reader and never the landing's result,
/// so a file system that refuses them leaves the copy installed and says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copy.keepTheLiveTimes() // logged, never thrown
/// ```
pub(crate) fn put_the_live_times_back(copy: &PrivateCopy) {
    if let Err(error) = copy.keep_the_live_times() {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
            "serviceLand",
            format!(
                "the index {} keeps the time it was written at, so Git may trust stat data it would otherwise read again ({error})",
                copy.path().display()
            )
            .as_str(),
        );
    }
}

/// What:
///  Has Git record the stat data of the refreshed paths in a copy the landing could not write itself.
/// Why:
///  Where the in-process update declines,
/// Git writes the index,
/// and Git has to be asked again for the entries the refresh before the lock found stale.
/// It is asked about those paths alone,
/// so no file of the repository is walked under the lock
/// (Git refreshes the whole index where more than half of it is stale,
///  as it does elsewhere).
///  The paths the reset just wrote are left out of the question:
/// their entries hold the commit's own content.
///  A refresh that fails or is interrupted costs the landing its time and never its result:
/// stat data is a cache,
/// the copy is installed either way,
/// and the step is ended at its class's ceiling
/// (`transaction_git_step_rerun_and_end_rules.rs`).
///  The copy is as old as the live index while Git answers,
/// because a stat check compares the fields it reads only to the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await refreshWithGit({ git, repository, written, copy, refreshed })
/// ```
fn refresh_with_git(
    git: &GitContext,
    repository: &Path,
    written: &[Vec<u8>],
    copy: &PrivateCopy,
    refreshed: &StatRefreshedBeforeTheLock,
) {
    let mut paths: Vec<Vec<u8>> = refreshed.paths();
    paths.retain(|path| {
        return !written.contains(path);
    });
    put_the_live_times_back(copy);
    let untouched: Option<(u64, std::time::SystemTime)> = file_stamp(copy.path());
    let _kept: bool = if paths.len() * REFRESH_NAMES_ONE_PATH_IN <= refreshed.total() {
        refresh_named_stat_data(git, repository, copy.path(), paths.as_slice())
    } else {
        refresh_stat_data(git, repository, copy.path())
    };
    if file_stamp(copy.path()) != untouched {
        copy.set_flushed(false);
    }
}

/// What:
///  The paths a list or a name list resets,
/// with nothing for a list derived from the branch.
/// Why:
///  Git's own `reset` runs when the in-process update declined,
/// and a list or a name list is its own pathspecs;
/// a derived list is Git's to work out,
/// and the copy is then asked about as a whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = paths.listed ?? paths.named ?? []
/// ```
fn named_paths(paths: IndexPaths<'_>) -> Vec<Vec<u8>> {
    let listed: &[String] = match paths {
        IndexPaths::Listed(listed) => listed,
        IndexPaths::Named(named) => return named.to_vec(),
        IndexPaths::Derived {
            ..
        } => return Vec::new(),
    };
    let mut names: Vec<Vec<u8>> = Vec::with_capacity(listed.len());
    for name in listed {
        names.push(name.as_bytes().to_vec());
    }
    return names;
}

/// The names the private copy (made from the live index while `lock` is held) was reset at without starting Git,
/// or nothing when Git's own command has to run.
#[cfg(target_os = "linux")]
fn reset_in_process(
    git: &GitContext,
    repository: &Path,
    new: &str,
    paths: IndexPaths<'_>,
    (lock, copy): (&IndexLock, &PrivateCopy),
    staging: Option<&Path>,
    refreshed: &StatRefreshedBeforeTheLock,
) -> Option<Vec<Vec<u8>>> {
    return crate::the_background_commit_helper::landing_commits::index_reset_file::reset_index_file(
        git, repository, new, paths, lock, copy, staging, refreshed,
    );
}

/// Without the in-process update on this platform,
/// Git's own command always runs.
#[cfg(not(target_os = "linux"))]
fn reset_in_process(
    _git: &GitContext,
    _repository: &Path,
    _new: &str,
    _paths: IndexPaths<'_>,
    _landing: (&IndexLock, &PrivateCopy),
    _staging: Option<&Path>,
    _refreshed: &StatRefreshedBeforeTheLock,
) -> Option<Vec<Vec<u8>>> {
    return None;
}

pub(crate) fn cleanup_done(
    git: &GitContext,
    repository: &Path,
    intent: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent,
    journal: &Path,
) -> bool {
    let Some(cleanup) = intent.cleanup.as_ref() else {
        return true;
    };
    // The client's own scratch directory is the service's to remove when that client is gone, so the copy the landing kept in
    //  the journal is what the comparison reads once it is: a cleanup that failed once would otherwise remove nothing and answer
    //  success, and the next commit would conclude the same merge again.
    let kept: std::path::PathBuf =
        crate::the_background_commit_helper::landing_commits::conclusion_state_copy::path_of(
            journal, intent.seq,
        );
    let surviving: Option<&Path> = kept.exists().then_some(kept.as_path());
    return remove_conclusion_state(git, repository, cleanup, surviving);
}

/// What:
///  Removes the conclusion state real Git removed in the scratch repository,
/// from the worktree's Git directory.
/// Why:
///   Each entry goes only while it still holds the bytes copied when the commit was prepared,
/// so a later command's merge state is never removed;
/// after a first run nothing matches any more,
/// so a second run changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await removeConclusionState(git, repository, cleanup)
/// ```
pub fn remove_conclusion_state(
    git: &GitContext,
    repository: &Path,
    cleanup: &Cleanup,
    surviving: Option<&Path>,
) -> bool {
    // The scratch directory is the client's, and the service removes it when that client is gone; the copy the landing kept in its
    //  journal is what the comparison reads then, and without either nothing can be compared, so nothing is removed.
    let compared: &Path = if cleanup.scratch.exists() {
        cleanup.scratch.as_path()
    } else {
        match surviving {
            Some(kept) if kept.exists() => kept,
            _ => {
                warn(
                    "serviceLandFollow",
                    format!(
                        "the conclusion state of {} was left as it is: the directory it was compared against, {}, is gone and no copy of it was kept",
                        cleanup.git_dir.display(),
                        cleanup.scratch.display()
                    )
                    .as_str(),
                );
                return false;
            }
        }
    };
    let format: RefFormat = if cleanup.reftable {
        RefFormat::Reftable
    } else {
        RefFormat::Files
    };
    let shadow: std::path::PathBuf = compared.join("shadow");
    // The stash Git stored in the scratch repository when its apply conflicted is stored in the repository before the cleanup
    //  removes the pseudoref that named it; if that fails the state stays, so the cleanup runs again.
    if !carry_stash(git, repository, cleanup) {
        return false;
    }
    return match reproduce_conclusion_cleanup(
        git,
        repository,
        cleanup.git_dir.as_path(),
        shadow.as_path(),
        compared,
        format,
    ) {
        Ok(()) => true,
        Err(error) => {
            warn(
                "serviceLandFollow",
                format!("removing the conclusion state failed: {}", error.0).as_str(),
            );
            false
        }
    };
}

/// Controls for the landing's follow-up stay out of the release executable.
#[cfg(test)]
#[path = "service_land_follow_tests.rs"]
mod tests;

/// Controls for the awaited steps of the follow-up stay out of the release executable.
#[cfg(test)]
#[path = "service_land_follow_awaiting_tests.rs"]
mod awaiting_tests;
