//! What:
//!  The push record a command that moves a branch leaves,
//!  and the hand-off that wakes the service to run it with this command's programs.
//! Why:
//!  A merge,
//! a cherry-pick,
//! a revert,
//! an applied patch or a pull's merge adds commits that the next commit would otherwise be the first to push,
//! and the record of that push must outlive a command killed before its values travel
//! (`push_record_waiting_for_its_programs`).
//! The record is written into the queue before anything asks whether a service can be reached,
//! so a context with no route leaves the push on disk for the next wake,
//! and the values that push must run with go with the wake that follows the record.
//! The record names the command whose programs are coming,
//! so no round of the service claims it while that command lives:
//! a round that took it in that window would run the push with the service's own list,
//! or stop a push whose transport was chosen with the words that say its settings are gone
//! (`push_record_waiting_for_its_programs.rs`).
//! A branch whose name is not text has no record,
//! and the person is told that instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const record = pushRecordItem(repo, gitDir, 'refs/heads/main', tip, parent); enqueueWaitingForItsPrograms(workDir, record, thisProcess()); await wake({ pushPrograms: [[record.id, programsOfThisProcess()]] });
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::this_process;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_handoff::{
    ServiceHandoff,
    unqueued_branch_note,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_of_a_work_that_was_not_handed_over::not_handed_over;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue_waiting_for_its_programs;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::wake;
use std::io::Write;

/// What:
///  The push record of one landed commit of a worktree,
/// named by the item's own id:
/// the kind,
/// the commit,
/// the branch,
/// and whether this command chose a transport.
/// Why:
///  The hand-off names the record's id in the wake that carries the values the push must run with,
/// so the id is made here,
/// once,
/// and the record is enqueued from it,
/// and a record written here is written only for a branch whose name is text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pushRecordItem = (repository, gitDir, reference, tip, parent) => ({ kind: 'push', repository, gitDir, branchRef: reference, oid: tip, parent, created: nowIso(), tries: 0, transport: ofThisProcess().transport });
/// ```
pub(crate) fn push_record_item(
    repository: &std::path::Path,
    git_dir: &std::path::Path,
    reference: &str,
    tip: &str,
    parent: &str,
) -> WorkItem {
    // The command that moved the branch is what asks for this push, so its own environment answers whether a transport was
    //  chosen; the values themselves travel with the wake and are written nowhere (`push_record_waiting_for_its_programs`).
    return WorkItem {
        kind: WorkKind::Push,
        repository: repository.to_path_buf(),
        git_dir: git_dir.to_path_buf(),
        branch_ref: reference.to_string(),
        oid: tip.to_string(),
        parent: parent.to_string(),
        created: now_iso(),
        tries: 0,
        transport: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of_this_process()
            .transport,
    };
}

/// What:
///  Writes the push record for a branch tip that a command other than a commit moved,
/// before anything asks whether a service can be reached.
/// Why:
///   A merge,
/// a cherry-pick,
/// a revert,
/// an applied patch or a pull's merge adds commits that the next commit would otherwise be the first to push.
/// Only the push is left:
/// the review and the upkeep belong to a commit.
///   The record is a directory of this worktree's own Git directory,
/// so writing it needs no service,
/// no socket and no session bus,
/// and a context with no route to the service still leaves the push on disk for the next wake.
///   It names the command writing it,
/// because the programs its push must run with are still in this process,
/// and a round of the service that took the record before they travel would run the push without them.
///  A record whose command is gone waits for nothing:
/// the round claims it and the push runs as it would have,
///  so a command killed between the record and the wake loses the push nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writePushRecord({ repository, gitDir, reference, tip, parent })
/// ```
pub fn write_push_record(
    repository: &std::path::Path,
    git_dir: &std::path::Path,
    reference: &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName,
    tip: &str,
    parent: &str,
) -> Result<Option<String>, ClientFailure> {
    // A push record names its branch in text, and a spelling with replacement characters would push another branch, so a branch
    //  whose name is not text has none; `hand_over_push` tells the person that instead.
    let Some(name) = reference.text() else {
        return Ok(None);
    };
    let item: WorkItem = crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_record_of_a_moved_branch::push_record_item(
        repository, git_dir, name, tip, parent,
    );
    let id: String = item.id();
    enqueue_waiting_for_its_programs(
        work_directory(git_dir).as_path(),
        &item,
        this_process().as_str(),
    )
    .map_err(ClientFailure::WorkNotHandedOver)?;
    return Ok(Some(id));
}

/// What:
///  `write_push_record` for a caller that names its branch in text and reports a refusal in words of its own.
/// Why:
///   The settle of a merge writes the record before the merge's record goes,
///  and keeps that record where this one could not be written.
///
/// # Errors
///
/// The record could not be written;
/// the answer is the sentence that says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writePushRecord({ repository, gitDir, reference, tip, parent }); // throws the rendered failure
/// ```
pub(crate) fn write_push_record_or_why(
    repository: &std::path::Path,
    git_dir: &std::path::Path,
    branch_ref: &str,
    tip: &str,
    parent: &str,
) -> Result<(), String> {
    let name = crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(branch_ref);
    return match write_push_record(repository, git_dir, &name, tip, parent) {
        Ok(_record) => Ok(()),
        Err(failure) => Err(crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(&failure)),
    };
}

/// What:
///  `write_push_record` for a handoff,
/// and then the wake of the service.
/// Why:
///   The caller that already knows how to reach the service leaves both in one call;
/// a caller that may find no route writes the record with `write_push_record` and wakes only when it has one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await handOverPush(handoff, tip)
/// ```
pub fn hand_over_push(
    handoff: &ServiceHandoff,
    tip: &str,
    notices: &mut dyn Write,
) -> Result<(), ClientFailure> {
    if !handoff.reference.is_text() {
        let _said = writeln!(
            notices,
            "{}",
            unqueued_branch_note(handoff.reference.as_os_str(), tip)
        );
        return Ok(());
    }
    let record: Option<String> = write_push_record(
        handoff.repository.as_path(),
        handoff.git_dir.as_path(),
        &handoff.reference,
        tip,
        handoff.parent.as_str(),
    )?;
    // What: The programs of this command, and whether it chose the transport the push speaks through, go with the wake.
    // Why:  Nothing of them may be written (the two command lines can hold a password), and the push runs after this command has
    //  gone, so the message that announces the record is the last moment they can reach the service that runs it, which holds them
    //  in its memory alone (`push_record_waiting_for_its_programs`).
    let programs: Vec<(
        String,
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms,
    )> = match record {
        Some(id) => vec![(
            id,
            crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of_this_process(),
        )],
        None => Vec::new(),
    };
    return wake(
        &handoff.config,
        handoff.git_dir.as_path(),
        None,
        programs.as_slice(),
        notices,
    )
    .map_err(not_handed_over);
}
