//! What:
//!  What a settlement owes after the branch of a held commit moved:
//!  the index lock the batch's entries are installed under,
//!  the index file the settlement itself sees,
//!  the install,
//!  and the conclusion state,
//!  the held push and the owed record that follow it.
//! Why:
//!   A held commit's landing gave Git's index lock up before it waited for the reference lock,
//!  and the person may have run commands since,
//!  so the witness it left describes an older file:
//!  taking the lock again and recording the index the settlement sees restores the landing's own guarantee
//!  instead of leaving the entries to the owed record
//!  (`owed_index_update.rs`),
//!  which a commit after a pathless index would otherwise be refused over.
//!  A lock another program holds is not waited for:
//!  the entries are left to that record and settle at the next command,
//!  so a kill between the move and the index update leaves nothing unsettled for good.
//!  It sits in a file of its own because the settlement was over the limit the repository linter enforces
//!  (`monochromatic-lint.config.jsonc`,
//!  `rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lock = indexLockOf(held, intent); const waits = finish(git, held, intent, lock);
//! ```

use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    forget,
};

use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// What:
///  Takes the index lock the batch's entries are installed under,
///  and records the index file the settlement itself sees.
/// Why:
///   A landing holds Git's index lock from the witness of the index file to the installation of the entries
///  (`service_land_batch_body.rs`),
///  so nothing can stage in that window and a replay discards nothing.
///  A held commit's landing gave that lock up before it waited for the reference lock,
///  and the person may have run commands since,
///  so the witness it left describes an older file:
///  taking the lock again and recording the index the settlement sees restores the landing's own guarantee
///  instead of leaving the entries to the owed record
///  (`owed_index_update.rs`),
///  which a commit after a pathless index would otherwise be refused over.
///  A lock another program holds is not waited for:
///  the entries are left to that record and settle at the next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lock = tryAcquire(index, seq); if (lock) await writeStart(witnessOf(index)); return lock
/// ```
pub(crate) fn index_lock_of(
    held: &Held,
    intent: &Intent,
) -> Option<crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::holding_the_lock_after_it_is_placed::IndexLock>{
    let lock: crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::holding_the_lock_after_it_is_placed::IndexLock =
        crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_lock_without_a_wait::try_acquire(
            intent.index.as_path(),
            intent.seq,
        )?;
    match crate::the_background_commit_helper::landing_commits::service_land_start::witness_of(
        intent.index.as_path(),
    ) {
        Ok(witness) => {
            if let Err(error) = crate::the_background_commit_helper::landing_commits::service_journal::write_start(
                held.journal.as_path(),
                intent.seq,
                &witness,
            ) {
                warn(format!(
                    "batch {} {}: the index file the settlement saw could not be recorded ({error}); the entries are left to the owed record",
                    intent.seq,
                    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                        intent.repository.as_path()
                    )
                ).as_str());
            }
        }
        Err(error) => warn(format!(
            "batch {} {}: the index file cannot be looked at ({error}); the entries are left to the owed record",
            intent.seq,
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                intent.repository.as_path()
            )
        ).as_str()),
    }
    return Some(lock);
}

/// What:
///  Installs the batch's index entries under a lock the settlement holds,
///  and answers whether they still wait.
/// Why:
///  This is the landing's own step after the branch moved,
///  with the one difference a held commit forces:
///  the lock,
/// and the witness written under it,
/// are the settlement's,
///  so the entries are installed whatever another command did to the index while the lock stood.
///  Nothing is installed for a worktree that left the branch,
///  whose index describes another branch,
///  and the conclusion state is removed in every case
///  (`service_land_finish.rs`,
/// `finish_after_move`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (stillCheckedOut) await followUp(intent, lock) else { drop(lock); await cleanupDone(intent) }
/// ```
fn install_entries(
    git: &GitContext,
    held: &Held,
    intent: &Intent,
    lock: crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::holding_the_lock_after_it_is_placed::IndexLock,
) -> bool {
    let own_index: bool = intent.index == intent.git_dir.join("index");
    let ours: Result<bool, crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode> =
        crate::the_background_commit_helper::landing_commits::service_head::still_checked_out(
            git,
            intent.repository.as_path(),
            intent.git_dir.as_path(),
            intent.common_dir.as_path(),
            &intent.reference,
        );
    let installed: bool = match ours {
        Ok(false) if own_index => {
            drop(lock);
            crate::the_background_commit_helper::landing_commits::service_land_follow::cleanup_done(
                git,
                intent.repository.as_path(),
                intent,
                held.journal.as_path(),
            )
        }
        Err(code) => {
            drop(lock);
            service_error_line(format!(
                "batch {} {} stays open: the head of the worktree cannot be read ({code:?}), so the index is left as it is",
                intent.seq,
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                    intent.repository.as_path()
                )
            ).as_str());
            false
        }
        Ok(_) => {
            // Only the paths whose live index entry still holds what the commit was made from are set to the new commit:
            //  staging another program did while the reference lock stood stays as the person has it.
            match crate::the_background_commit_helper::landing_commits::held_commit_settle_the_entries_still_ours::narrow_to_unchanged(
                git,
                intent,
            ) {
                Ok((narrowed, skipped)) => {
                    if !skipped.is_empty() {
                        log(format!(
                            "batch {} {}: the index entries another program staged since the commit was made stay as they are: {}",
                            intent.seq,
                            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                                intent.repository.as_path()
                            ),
                            crate::the_background_commit_helper::landing_commits::held_commit_settle_the_entries_still_ours::paths_named(skipped.as_slice())
                        ).as_str());
                    }
                    crate::the_background_commit_helper::landing_commits::service_land_finish_after_the_move::follow_up(
                        git,
                        intent.repository.as_path(),
                        &narrowed,
                        lock,
                        held.journal.as_path(),
                    )
                }
                Err(code) => {
                    drop(lock);
                    service_error_line(format!(
                        "batch {} {} stays open: the entries of the index cannot be read ({code:?}), so the index is left as it is",
                        intent.seq,
                        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                            intent.repository.as_path()
                        )
                    ).as_str());
                    return true;
                }
            }
        }
    };
    if installed {
        crate::what_a_landed_commit_owes_the_index::owed_index_update::settle(
            intent.git_dir.as_path(),
            intent.seq,
        );
        crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::remove_start(
            held.journal.as_path(),
            intent.seq,
        );
    }
    return !installed;
}

/// What:
///  Finishes what the batch owes after its branch moved,
///  and answers whether its index entries still wait.
/// Why:
///   The index update,
/// the conclusion state and the held push are the landing's own steps after a move
///  (`service_land_finish.rs`),
///  and they are settled here the way a restart settles them when the settlement could not take the index lock,
///  so a kill between the move and the index update leaves nothing unsettled for good.
///  Whether the entries wait is the owed record's own answer:
///  it goes when they are installed and stays when they are not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await holdThePushes(intent); if (lock) return installEntries(intent, lock); if (await settle(intent) === 'done') await markDone(seq)
/// ```
pub(crate) fn finish(
    git: &GitContext,
    held: &Held,
    intent: &Intent,
    lock: Option<crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::holding_the_lock_after_it_is_placed::IndexLock>,
) -> bool {
    crate::the_background_commit_helper::landing_commits::service_server_land_group_owed_pushes::hold_the_pushes_of(intent);
    crate::the_background_commit_helper::landing_commits::service_server_land_group_owed_pushes::mark_the_pushes_passed(intent);
    crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::removing_a_stale_index_lock::remove_stale(intent.index.as_path(), intent.seq);
    let waits: bool = match lock {
        Some(held_lock) => install_entries(git, held, intent, held_lock),
        None => {
            if crate::the_background_commit_helper::landing_commits::service_land_finish_replay_gate::settle(
                git,
                intent,
                held.journal.as_path(),
            ) == crate::the_background_commit_helper::landing_commits::service_land_finish_replay_gate::Settled::Done
            {
                let _marked =
                    crate::the_background_commit_helper::landing_commits::service_journal::mark_done(held.journal.as_path(), intent.seq);
            }
            crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::path_of(
                held.git_dir.as_path(),
                held.seq,
            )
            .exists()
        }
    };
    if !waits {
        let _marked =
            crate::the_background_commit_helper::landing_commits::service_journal::mark_done(
                held.journal.as_path(),
                intent.seq,
            );
    }
    return waits;
}

/// What:
///  Takes a batch whose branch the settlement found already moved,
///  and removes its record.
/// Why:
///   A kill between the branch move and the removal of the record leaves exactly this,
///  and the index update is what is still owed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// finish(held, { ...intent, new: current }, lock); rm(record)
/// ```
pub(crate) fn finish_a_moved_branch(
    git: &GitContext,
    held: &Held,
    intent: &Intent,
    current: &str,
    lock: Option<crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::holding_the_lock_after_it_is_placed::IndexLock>,
) -> Settled {
    let mut moved: Intent = intent.clone();
    moved.new = current.to_string();
    let waits: bool = finish(git, held, &moved, lock);
    forget(held.git_dir.as_path(), held.seq);
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("held-after-forget");
    return if waits {
        Settled::LandedTheIndexWaits {
            commit: current.to_string(),
        }
    } else {
        Settled::Landed {
            commit: current.to_string(),
        }
    };
}
