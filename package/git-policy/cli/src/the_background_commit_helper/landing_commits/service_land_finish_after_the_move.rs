//! What:
//!  What follows the branch move of a landing:
//! the conclusion state is removed,
//! then the index entries are updated,
//! the installed index is recorded in the journal while the lock is still held,
//! and a worktree that left the batch's branch leaves that index alone.
//! Why:
//!  Both steps are idempotent and are recorded apart,
//! so a restart never replays the index update over what another program staged after the lock was given up,
//! and the batch's own entry points (`service_land_finish.rs`)
//! and the restart that settles a batch (`service_land_finish_replay_gate.rs`) ask this one routine to finish it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const done = finishAfterMove(git, intent, lock, journal, followsMove) // true: every obligation of the batch is settled
//! ```

use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::autostash_carry::carry_stages;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::holding_the_lock_after_it_is_placed::{
    IndexLock,
    Record,
};
use crate::the_background_commit_helper::landing_commits::service_land_follow::{
    build_index,
    build_index_with,
};
use crate::the_background_commit_helper::landing_commits::index_stat_refreshed_before_the_lock::StatRefreshedBeforeTheLock;
use crate::the_background_commit_helper::landing_commits::service_land_copy::{
    PrivateCopy,
    put_the_live_times_back,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::IndexSplit;
use std::time::Instant;
use crate::what_a_landed_commit_owes_the_index::service_land_follow_index_reset::IndexPaths;
use crate::the_background_commit_helper::landing_commits::service_journal::mark_indexed;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::Path;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error;

/// The index entries a batch's intent names.
pub(crate) fn intent_paths(intent: &Intent) -> IndexPaths<'_> {
    return if intent.derived {
        IndexPaths::Derived {
            old: intent.old.as_str(),
        }
    } else {
        IndexPaths::Named(intent.paths.as_slice())
    };
}

/// What:
///  The record that the installed index is complete,
/// written to the batch's journal while the lock is still held.
/// Why:
///   A restart that finds this record never replays the index update over what another program staged after the lock was given up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordIndexed implements Record { record() { markIndexed(journal, intent.seq, intent.new); } }
/// ```
struct RecordIndexed<'a> {
    /// The directory of the batch's journal.
    journal: &'a Path,
    /// The batch whose index was installed.
    intent: &'a Intent,
}

impl Record for RecordIndexed<'_> {
    fn record(&self) -> std::io::Result<()> {
        return mark_indexed(self.journal, self.intent.seq, self.intent.new.as_str());
    }
}

/// Finishes what follows the branch move:
/// the conclusion state is removed,
/// then the index entries are updated.
/// Both are idempotent,
/// and they are recorded apart:
/// the installed index is recorded in the journal while the lock is still held
///  (`<batch>.indexed`),
/// so a restart never replays the index update over what another program staged after the lock was given up,
/// whether or not the conclusion state could be removed.
/// Whether both are done.
pub fn follow_up(
    git: &GitContext,
    repository: &Path,
    intent: &Intent,
    lock: IndexLock,
    journal: &Path,
) -> bool {
    return follow_up_with(
        git,
        repository,
        intent,
        lock,
        journal,
        None,
        &mut IndexSplit::default(),
    );
}

/// What:
///  `follow_up` with the stat data a landing learned before it took the lock,
///  noting in `split` what each part took.
///  `None` is a settlement of a batch an earlier service left,
///  whose caller holds the lock already,
///  so the refresh is made here.
/// Why:
///  A slow index update says which part it was,
///  and a client waiting on this landing is told that the index is being updated,
///  not the last Git command the landing ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = followUpWith(git, repository, intent, lock, journal, refreshed, split)
/// ```
fn follow_up_with(
    git: &GitContext,
    repository: &Path,
    intent: &Intent,
    lock: IndexLock,
    journal: &Path,
    refreshed: Option<&StatRefreshedBeforeTheLock>,
    split: &mut IndexSplit,
) -> bool {
    // What: `enter` writes down what the landing is inside, and the record goes when `_step` is dropped.
    // Why:  a waiting client is told this, which is true for as long as the record stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using step = git.stepRecord.enter(`the update of the index in ${repository}`);
    // ```
    match crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::standing_before_a_service_write(repository) {
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::WorktreeWriteStanding::Writable => {}
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::WorktreeWriteStanding::UnmountedClone { clone_dataset } => {
            error(crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::pending_line(repository, clone_dataset.as_str()).as_str());
            return false;
        }
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::WorktreeWriteStanding::Unreadable { reason } => {
            error(crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::unreadable_line(repository, reason.as_str()).as_str());
            return false;
        }
    }
    let _step = git
        .step_record
        .enter(format!("the update of the index in {}", repository.display()).as_str());
    let mut began: Instant = Instant::now();
    let cleaned: bool =
        crate::the_background_commit_helper::landing_commits::service_land_follow::cleanup_done(
            git, repository, intent, journal,
        );
    split.cleanup += began.elapsed();
    if crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::fails("build-index") {
        return false;
    }
    // The new index is built beside the real one and installed by the release of the lock the landing holds.
    let made: Result<PrivateCopy, FailureCode> = match refreshed {
        Some(known) => build_index_with(
            git,
            repository,
            intent.new.as_str(),
            intent_paths(intent),
            &lock,
            intent.seq,
            intent.staging_index.as_deref(),
            known,
            split,
        ),
        None => build_index(
            git,
            repository,
            intent.new.as_str(),
            intent_paths(intent),
            &lock,
            intent.seq,
            intent.staging_index.as_deref(),
        ),
    };
    let Ok(built) = made else {
        return false;
    };
    began = Instant::now();
    // The files a conflicted autostash apply left unmerged are unmerged in the index the landing installs.
    if let Some(cleanup) = intent.cleanup.as_ref() {
        // Git's `update-index` may write the copy, and does not flush it.
        built.set_flushed(false);
        if !carry_stages(git, repository, cleanup, built.path()) {
            // The private copy goes with `built`, which is dropped here.
            return false;
        }
    }
    // Every writer of the copy is done, so it takes the live index's times for the last time before it is installed:
    // an index newer than the stat data it holds hides a same-second edit from Git (`PrivateCopy::keep_the_live_times`).
    put_the_live_times_back(&built);
    split.carry += began.elapsed();
    began = Instant::now();
    let recorded: RecordIndexed<'_> = RecordIndexed {
        journal,
        intent,
    };
    let installed: bool = lock
        .release_flushed_with_record(built.path(), built.is_flushed(), &recorded)
        .is_ok();
    split.install += began.elapsed();
    began = Instant::now();
    let worktree_updated: bool = installed
        && crate::what_a_landed_commit_owes_the_index::owed_index_settle_before_a_command::update_the_worktree_after_a_landing(
            git,
            repository,
            intent,
        )
        .is_ok();
    if installed && worktree_updated {
        // The index and worktree hold the commit now, so nothing is owed any more; the record goes by a rename, so a kill here
        //  leaves either an owed record or none, never a settled obligation that still looks owed.
        crate::what_a_landed_commit_owes_the_index::owed_index_update::settle(
            intent.git_dir.as_path(),
            intent.seq,
        );
    }
    split.owed += began.elapsed();
    return installed && cleaned;
}

/// What:
///  Settles a batch whose branch has moved,
/// while its caller holds the index lock:
/// whether the worktree's head still follows the move decides if the index is updated,
/// and the conclusion state is removed in every case.
/// Whether the batch is done.
/// Why:
///   A worktree that left the batch's branch has a default index that describes another branch,
/// so that index is not updated;
///  an index kept in another file (`GIT_INDEX_FILE`) belongs to no branch and is still finished.
/// A head that cannot be read decides nothing:
/// the lock is given up,
/// the index is not touched,
/// and the batch stays open for a restart to settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = await finishAfterMove(git, intent, lock, journal, followsMove)
/// ```
pub(crate) fn finish_after_move(
    git: &GitContext,
    intent: &Intent,
    lock: IndexLock,
    journal: &Path,
    follows_move: Result<bool, FailureCode>,
    refreshed: &StatRefreshedBeforeTheLock,
    split: &mut IndexSplit,
) -> bool {
    let repository: &Path = intent.repository.as_path();
    let own_index: bool = intent.index == intent.git_dir.join("index");
    return match follows_move {
        Ok(false) if own_index => {
            drop(lock);
            crate::the_background_commit_helper::landing_commits::service_land_follow::cleanup_done(
                git, repository, intent, journal,
            )
        }
        Ok(_) => follow_up_with(
            git,
            repository,
            intent,
            lock,
            journal,
            Some(refreshed),
            split,
        ),
        Err(code) => {
            drop(lock);
            error(format!(
                "batch {} {} stays open: the head of the worktree cannot be read ({code:?}), so the index is left as it is",
                intent.seq,
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(repository)
            ).as_str());
            false
        }
    };
}
