//! What:
//!  The service's serialized step:
//! land a batch of prepared commits on a branch,
//! and finish the batches a killed service left open.
//! Why:
//!  Everything that must happen one commit at a time happens here,
//! in a fixed order,
//! with one durable write:
//! the objects of the whole batch are written by one `fast-import`,
//! the intent is journaled,
//! the branch moves by one compare-and-swap,
//!  the index entries of the named paths are updated,
//! and the intent is marked done
//!  (`doc/planning/cli-git-resident-service.md`,
//! "The serialized step,
//! group commit,
//! FIFO and backpressure").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcomes = await landBatch(context, seq, requests);
//! ```
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::landing_commits::service_land_outcomes::Outcome;
use crate::the_background_commit_helper::landing_commits::service_land_outcomes::{
    IgnoreAnnouncements,
    any_landed,
};
#[cfg(test)]
use std::path::PathBuf;

use crate::the_background_commit_helper::landing_commits::service_built_checks::history_is_plain;
#[cfg(test)]
use crate::the_background_commit_helper::landing_commits::service_head::{
    follows_move,
    still_checked_out,
};
#[cfg(test)]
#[cfg(test)]
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_lock_without_a_wait::try_acquire;
use crate::the_background_commit_helper::landing_commits::service_land_batch_body::land_batch_body;
#[cfg(test)]
#[cfg(test)]
use crate::the_background_commit_helper::landing_commits::service_land_finish_after_the_move::follow_up;
use crate::the_background_commit_helper::landing_commits::service_land_settings::Settings;
use crate::the_background_commit_helper::landing_commits::service_scratch_ref_marker_of_a_batch::end_scratch_ref_record;
#[cfg(test)]
#[cfg(test)]
use crate::the_background_commit_helper::landing_commits::service_journal::Recovery;
#[cfg(test)]
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::OPEN_EXTENSION;
#[cfg(test)]
#[cfg(test)]
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
#[cfg(test)]
use crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::list_intents;
#[cfg(test)]
#[cfg(test)]
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
#[cfg(test)]
use std::path::Path;

use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::{
    ConfigSnapshot,
    read_config_snapshot,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::Announcer;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    CommitRequest,
    FailureCode,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::LandTiming;
use std::time::Instant;

/// What:
///  Lands a batch of requests that share a repository,
/// a common git directory and a branch.
/// Why:
///   Requests whose paths changed on the branch since their base are sent back to be prepared again;
/// the others become one commit each,
/// in order,
/// on the branch,
/// with one journal write and one branch update for all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await landBatch(context, seq, requests) // one outcome per request, in order
/// ```
pub fn land_batch(
    context: &LandContext,
    seq: u64,
    requests: &[CommitRequest],
) -> Result<Vec<Outcome>, FailureCode> {
    return land_batch_announcing(context, seq, requests, &IgnoreAnnouncements);
}

/// `land_batch` with the earlier held commit of this branch that the caller found waiting ahead.
/// # Errors
/// As `land_batch`.
pub(crate) fn land_batch_with_held_ahead(
    context: &LandContext,
    seq: u64,
    requests: &[CommitRequest],
    held_ahead: Option<Vec<std::path::PathBuf>>,
) -> Result<Vec<Outcome>, FailureCode> {
    return land_batch_timed_with_held_ahead(
        context,
        seq,
        requests,
        &IgnoreAnnouncements,
        &mut LandTiming::default(),
        held_ahead,
    );
}

/// `land_batch`,
/// telling the clients of the batch what it waits for when another program holds the index.
pub fn land_batch_announcing(
    context: &LandContext,
    seq: u64,
    requests: &[CommitRequest],
    announce: &dyn Announcer,
) -> Result<Vec<Outcome>, FailureCode> {
    return land_batch_timed(context, seq, requests, announce, &mut LandTiming::default());
}

/// What:
///  `land_batch_announcing`,
/// leaving in `timing` the time each phase of the landing took.
/// Why:
///   The service's log line for each request states the wait for another program's hold on the index,
/// the objects,
/// the journal write,
/// the branch move and the index update;
/// `timing` is filled as the phases end,
/// so a landing that fails part way still reports the phases it reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await landBatchTimed(context, seq, requests, announce, timing)
/// ```
///
/// # Errors
///
/// The failure code of the landing,
/// as `land_batch_announcing`.
pub fn land_batch_timed(
    context: &LandContext,
    seq: u64,
    requests: &[CommitRequest],
    announce: &dyn Announcer,
    timing: &mut LandTiming,
) -> Result<Vec<Outcome>, FailureCode> {
    return land_batch_timed_with_held_ahead(context, seq, requests, announce, timing, None);
}

/// `land_batch_timed` with the earlier held commit of this branch that the caller found waiting ahead.
/// # Errors
/// As `land_batch_timed`.
pub(crate) fn land_batch_timed_with_held_ahead(
    context: &LandContext,
    seq: u64,
    requests: &[CommitRequest],
    announce: &dyn Announcer,
    timing: &mut LandTiming,
    held_ahead: Option<Vec<std::path::PathBuf>>,
) -> Result<Vec<Outcome>, FailureCode> {
    // What this landing remembers ends with the landing before it: the state the service's loop enters once carries the bytes of
    //  the commits it asked Git for, and a replace ref added to one of them between two landings changes what Git answers for that
    //  name (an amend then stands on the replaced commit's own parents where Git reads none). Emptying it here also bounds what a
    //  service holds to one landing's commits (`landing_state_carried_by_its_task.rs`).
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::forget_the_commits_read_by_an_earlier_landing();
    // A sentence some work between two landings left goes too: the first sentence stays, so it would stand for this landing's own.
    let _left_over: Option<String> = crate::waiting_your_turn_to_change_git_files::keeping_one_commit_on_the_wrappers_own_side_reference::the_answer_of_one_git_step_of_a_side_reference::take_ceiling_step();
    // The batch names the worktree it belongs to, and every Git of the landing reads and writes that repository: a Git
    //  directory beside its work tree, or one an environment variable sent elsewhere, is found in this process only when the
    //  landing names it (`repository_selection::of_paths`).
    let named: LandContext = match requests.first() {
        Some(first) => {
            context.for_the_repository(first.git_dir.as_path(), first.repository.as_path())
        }
        None => context.clone(),
    };
    let landing: &LandContext = &named;
    // The landing queues its own syncs and settles them when it ends: nothing is flushed while the person waits for a commit that
    //  is published, and what a landing that publishes nothing wrote is flushed before it returns (`service_durable.rs`). The
    //  index file follows `core.fsync` as native Git's index write does; a configuration that cannot be read is taken to name it.
    let config_began: Instant = Instant::now();
    let snapshot: Option<ConfigSnapshot> = match requests.first() {
        Some(first) => read_config_snapshot(&landing.git, first.repository.as_path()),
        None => None,
    };
    let hardens_index: bool = snapshot
        .as_ref()
        .and_then(ConfigSnapshot::hardens_index)
        .unwrap_or(true);
    // Native Git writes a commit's objects as loose objects and flushes none by default; the import of a small batch writes a
    //  temporary pack, flushes it and deletes it, so the flush is dropped unless the repository asks for flushed objects.
    let import_fsync: Option<String> = snapshot
        .as_ref()
        .and_then(ConfigSnapshot::import_fsync_value);
    let deferral = crate::waiting_your_turn_to_change_git_files::deciding_whether_a_commit_waits_for_the_disk::service_durable::begin(hardens_index);
    // The object store may answer the checks of a commit Git built only where Git shows the history the files say: the settings that
    //  change it (a shallow or graft file elsewhere, another replacement namespace, replacements switched off) are read here from
    //  the environment and configuration the landing's Git children run under, and a configuration that cannot be read counts as one.
    let plain_history: bool = match requests.first() {
        Some(first) => {
            history_is_plain(first.common_dir.as_path(), &landing.git, snapshot.as_ref())
        }
        None => false,
    };
    timing.reads_split.config = config_began.elapsed();
    let settings: Settings<'_> = Settings {
        import_fsync: import_fsync.as_deref(),
        plain_history,
        // The batch's side reference is a name the wrapper owns, so the landing writes it itself; a repository whose
        //  write Git would make differently (a reference store it flushes, a shared repository, a lock pid file this
        //  landing cannot read) keeps Git's own write, unchanged.
        side_reference: crate::the_background_commit_helper::landing_commits::side_reference_written_here::the_plan_of(snapshot.as_ref()),
    };
    let result: Result<Vec<Outcome>, FailureCode> = land_batch_body(
        landing, seq, requests, announce, timing, &settings, held_ahead,
    );
    // A step ended at its ceiling anywhere else in the landing: the clients are told which, and the commit the batch built, when it
    //  built one, is kept on a side ref. No open intent finishes a batch whose branch has not moved, so nothing lands later.
    if result == Err(FailureCode::StepTooSlow) {
        crate::the_background_commit_helper::landing_commits::service_land_git_steps_and_import_stream::keep_what_an_ended_step_built(
            landing, announce, requests, seq,
        );
    }
    // A batch whose own side reference did not keep the commit Git built is answered as not made, and the commit is on no branch: it is
    //  kept where a commit that did not land is kept, and the person is told where, because a commit no reference names is one
    //  `git gc --prune=now` takes (`keep_what_a_side_reference_write_left`).
    crate::the_background_commit_helper::landing_commits::the_commit_a_side_reference_did_not_keep::keep_what_a_side_reference_write_left(
        landing, announce, requests, seq,
    );
    // A batch whose own reference the write did not prove is landed as real Git would land it, and the person is told once what the
    //  missing reference exposed; a commit held behind a reference lock is kept on its kept name, because the batch's own reference
    //  is not there to hold it (`service_land_without_its_scratch_reference.rs`).
    crate::the_background_commit_helper::landing_commits::service_land_without_its_scratch_reference::say_what_it_cost_and_keep_a_held_commit(
        landing,
        announce,
        requests,
        seq,
        result.as_ref().ok().map(Vec::as_slice),
    );
    // A landing that ends before its intent is in the journal leaves its batch's objects on the scratch branch, and no restart
    //  can land them: only an intent lets a restart decide the batch from the branch, so a failed landing keeps the commit and
    //  removes the branch itself (`service_scratch_ref_of_a_dropped_batch.rs`). One that wrote its intent leaves it to the restart.
    // The record that names this batch's worktree (`service_scratch_ref_marker_of_a_batch.rs`) goes when the reference it names
    //  does, and stays beside a reference a failed landing had to leave where it is.
    end_scratch_ref_record(landing, requests, seq, result.as_ref().err());
    let published: bool = match result.as_ref() {
        Ok(outcomes) => any_landed(outcomes.as_slice()),
        Err(_failure) => false,
    };
    deferral.settle(published);
    // Every sync the landing made or handed to the background, with the time of each: the last thing the answer states about it.
    timing.syncs = crate::waiting_your_turn_to_change_git_files::deciding_whether_a_commit_waits_for_the_disk::service_durable::take_syncs();
    return result;
}

/// Controls for objects that can be read before the branch names them stay out of the release executable.
#[cfg(test)]
#[path = "service_land_object_order_tests.rs"]
mod object_order_tests;

/// Landing controls stay out of the release executable.
#[cfg(test)]
#[path = "service_land_tests.rs"]
mod tests;

/// Controls for the adoption of the batches an earlier release's service left open,
/// which land real batches with the fixtures above.
#[cfg(test)]
#[path = "earlier_service_journal_adopted_tests.rs"]
mod adoption_tests;

/// Controls for settling the batches an earlier release's service left open when the person asks.
#[cfg(test)]
#[path = "earlier_batches_settled_on_request_tests.rs"]
mod settle_request_tests;

/// Controls for a replay over the index the landing saw stay out of the release executable.
#[cfg(test)]
#[path = "service_land_witness_tests.rs"]
mod witness_tests;

/// Controls for a service whose branch write does not return stay out of the release executable.
#[cfg(test)]
#[path = "service_land_hung_write_tests.rs"]
mod hung_write_tests;

/// Controls for the note a landing writes for the next service,
/// held on the thread that writes it,
/// stay out of the release executable.
#[cfg(test)]
#[path = "service_land_watch_note_tests.rs"]
mod watch_note_tests;

/// Controls for the worktree's head around a landing stay out of the release executable.
#[cfg(test)]
#[path = "service_land_head_tests.rs"]
mod head_tests;

/// Controls for the flushes of the Git children of a landing stay out of the release executable.
#[cfg(test)]
#[path = "service_land_fsync_tests.rs"]
mod fsync_tests;

/// Controls for the checks of a commit Git built stay out of the release executable.
#[cfg(test)]
#[path = "service_land_built_tests.rs"]
mod built_tests;

/// Controls for a write of one of the landing's own side references whose wait ends before the write does
/// stay out of the release executable.
#[cfg(test)]
#[path = "service_land_side_reference_write_tests.rs"]
mod side_reference_write_tests;

/// Controls for a batch whose own scratch reference the write did not prove stay out of the release executable:
/// it lands as real Git lands a commit,
/// and the person is told once what the missing reference exposed.
#[cfg(test)]
#[path = "service_land_without_its_scratch_reference_tests.rs"]
mod without_its_scratch_reference_tests;

/// Controls for the push a landed commit leaves before its client is answered stay out of the release executable.
#[cfg(test)]
#[path = "service_land_owed_push_tests.rs"]
mod owed_push_tests;

/// Controls for the index update a landed batch owes stay out of the release executable.
#[cfg(test)]
#[path = "service_land_owed_index_tests.rs"]
mod owed_index_tests;

/// Controls for the restart decisions when a Git question about the branch fails stay out of the release executable.
#[cfg(test)]
#[path = "service_land_finish_git_failure_tests.rs"]
mod finish_git_failure_tests;

/// Controls for a restart that replays a batch whose intent names an index a power cut left empty,
/// torn or absent;
/// they stay out of the release executable.
#[cfg(test)]
#[path = "service_land_finish_replay_of_a_damaged_staging_index_tests.rs"]
mod finish_replay_of_a_damaged_staging_index_tests;

/// Controls for a restart that settles a held batch and then decides about it stay out of the release executable.
#[cfg(test)]
#[path = "service_land_finish_held_settlement_tests.rs"]
mod finish_held_settlement_tests;

/// Controls for the stat data of the index a landing installs stay out of the release executable.
#[cfg(test)]
#[path = "service_land_index_stat_tests.rs"]
mod index_stat_tests;

/// Controls for a commit whose client is gone before it lands stay out of the release executable.
#[cfg(test)]
#[path = "service_land_client_gone_tests.rs"]
mod client_gone_tests;
