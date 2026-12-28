//! What:
//!  What a batch of landings owes,
//!  and takes before its branch moves:
//!  the record of its index update and the held push of every commit it would land.
//! Why:
//!  The service knows a commit landed before the wrapper does,
//!  so the push record is held here where nothing runs it,
//!  and a batch that does not land gives back exactly what it took.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await holdThePush(request, commit);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::CommitRequest;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;

/// What:
///  Takes everything a batch owes before its branch moves:
/// the record of the index update it will owe,
/// and the held push of every commit it would land.
/// Why:
///   One call for the landing,
/// so a kill after the branch move leaves both obligations and neither is forgotten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// whatABatchOwes(intent) // owed-index record, held pushes
/// ```
pub(crate) fn what_a_batch_owes(
    intent: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent,
    programs: &[Option<crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms>],
) {
    crate::what_a_landed_commit_owes_the_index::owed_index_update::write(
        &crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::of_intent(
            intent,
        ),
    );
    hold_the_pushes_of(intent);
    remember_the_programs_of(intent, programs);
}

/// What:
///  Holds the programs and transport settings of every request of `intent` against the push record its commit became.
/// Why:
///   Those values are never written (the owner's "Memory only",
/// `push_record_waiting_for_its_programs`),
/// and the push runs in a round of its own,
/// possibly after this landing's thread is gone:
/// the memory of this service is the only place both sides share.
/// The record's own id is the key,
/// so a push of another commit of the same branch never takes these values.
/// A batch a restart finishes has no request in memory and passes nothing,
/// and the record that already exists keeps the flag it was written with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rememberTheProgramsOf = (intent, programs) => intent.commits.forEach((commit, at) => { const held = programs[at]; if (held) remember(intent.gitDir, pushIdOf(intent, commit), held); });
/// ```
fn remember_the_programs_of(
    intent: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent,
    programs: &[Option<crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms>],
) {
    let Some(reference) = intent.reference.text() else {
        return;
    };
    for (at, commit) in intent.commits.iter().enumerate() {
        let Some(held) = programs.get(at).and_then(Option::as_ref) else {
            continue;
        };
        let item: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem = push_item_of(
            intent.repository.as_path(),
            intent.git_dir.as_path(),
            reference,
            commit.as_str(),
            intent.old.as_str(),
            false,
        );
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
            intent.git_dir.as_path(),
            item.id().as_str(),
            held.clone(),
        );
    }
}

/// What:
///  Gives back everything a batch that does not land owes.
/// Why:
///   One call for every path that removes the intent,
/// so a record or a held push of a batch that never landed survives nowhere,
///  and neither do the programs and transport settings held against those records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forgetWhatABatchOwes(intent)
/// ```
pub(crate) fn forget_what_a_batch_owes(
    intent: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent
) {
    crate::what_a_landed_commit_owes_the_index::owed_index_update::remove(
        intent.git_dir.as_path(),
        intent.seq,
    );
    forget_the_pushes_of(intent);
}

pub(crate) fn hold_the_pushes_of(
    intent: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent
) {
    // A push record names its branch in text, so a branch whose name is not text has none: it is said on the service's own
    //  error stream, and the commit itself is on the branch whatever happens to its push (`service_handoff.rs`).
    let Some(reference) = intent.reference.text() else {
        say_no_push_record_was_held(&intent.reference, intent.commits.as_slice());
        return;
    };
    for (at, commit) in intent.commits.iter().enumerate() {
        // The command that will decide this commit's checks is the one the request named, and the batch recorded it: a restart's
        //  hold says who will answer, so a later command can prove that one gone instead of saying nothing will ever answer.
        let holder: &str = intent.holders.get(at).map_or("", String::as_str);
        // Whether that command chose a transport is recorded with the batch, so a push a restart holds again knows that it must
        //  not run through the manager's transport when the values that chose it are gone (`push_without_its_transport`).
        let transport: bool = intent.transports.get(at).copied().unwrap_or(false);
        hold_one(
            intent.repository.as_path(),
            intent.git_dir.as_path(),
            reference,
            commit.as_str(),
            intent.old.as_str(),
            holder,
            transport,
        );
    }
}

/// What:
///  Writes the passed verdict beside every held push record of the intent's commits,
///  so a look or command after a kill finds the push ready to run.
/// Why:
///  A held commit's command ended without a gate;
///  the settlement that lands it knows the push goes out,
///  and a record left undecided would wait for a verdict that never comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// markThePushesPassed(intent) // recordPass for each commit's push record
/// ```
pub(crate) fn mark_the_pushes_passed(
    intent: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent
) {
    let Some(reference) = intent.reference.text() else {
        return;
    };
    let work_dir: std::path::PathBuf =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(intent.git_dir.as_path());
    for commit in &intent.commits {
        let item = push_item_of(
            intent.repository.as_path(),
            intent.git_dir.as_path(),
            reference,
            commit.as_str(),
            intent.old.as_str(),
            false,
        );
        let _passed = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::record_pass(
            work_dir.as_path(),
            item.id().as_str(),
        );
    }
}

/// What:
///  Says that a batch's commits have no push record,
///  and why.
/// Why:
///   A push record spells its branch in text,
/// and a spelling with replacement characters would push another branch,
///  so nothing is queued and the reason is said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sayNoPushRecordWasHeld(refName, commits)
/// ```
fn say_no_push_record_was_held(
    reference: &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName,
    commits: &[String],
) {
    log(format!(
        "no push record was held for {} of {}: a push record names its branch in text, and this name is not text",
        commits.join(", "),
        reference.spoken()
    ).as_str());
}

/// The push record of one landed commit of a worktree,
/// named by the item's own id:
/// the kind,
/// the commit and the digest of the branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item = { kind: 'push', repository, gitDir, branchRef: reference, oid: commit, parent, created: nowIso(), tries: 0 };
/// ```
fn push_item_of(
    repository: &std::path::Path,
    git_dir: &std::path::Path,
    reference: &str,
    commit: &str,
    parent: &str,
    transport: bool,
) -> crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem{
    return crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem {
        kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Push,
        repository: repository.to_path_buf(),
        git_dir: git_dir.to_path_buf(),
        branch_ref: reference.to_string(),
        oid: commit.to_string(),
        parent: parent.to_string(),
        created: crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
        tries: 0,
        transport,
    };
}

/// Forgets the pushes of a batch that does not land,
/// under the name this release writes and under the name a release before it wrote,
/// and the programs and transport settings held against each of them.
pub(crate) fn forget_the_pushes_of(
    intent: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent
) {
    // A branch whose name is not text held no record (`hold_the_pushes_of`), so there is none to forget.
    let Some(reference) = intent.reference.text() else {
        return;
    };
    let work_dir: std::path::PathBuf =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(intent.git_dir.as_path());
    for commit in &intent.commits {
        let item: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem = push_item_of(
            intent.repository.as_path(),
            intent.git_dir.as_path(),
            reference,
            commit.as_str(),
            intent.old.as_str(),
            false,
        );
        for name in [item.id(), item.id_before_the_branch()] {
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::forget_held(
                work_dir.as_path(),
                name.as_str(),
            );
            // What: The values of that record go with it, because nothing can run it now.
            // Why:  They live in this service's memory alone, and one of them can hold a password, so a record a batch gave back
            //  keeps none of them (`push_record_waiting_for_its_programs`).
            crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget(
                intent.git_dir.as_path(),
                name.as_str(),
            );
        }
    }
}

/// Holds one push record for a commit a batch lands,
/// naming the command that will decide the commit's checks.
///
/// The holder is the request's own,
/// recorded with the batch:
/// the answer loop writes it into the same record with the item's own words once the branch has moved (`hold_the_push`),
/// and a batch a restart finishes names the command the request named,
/// because no process table of the restart can tell which command owes the gate.
fn hold_one(
    repository: &std::path::Path,
    git_dir: &std::path::Path,
    reference: &str,
    commit: &str,
    parent: &str,
    holder: &str,
    transport: bool,
) {
    let item: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem =
        push_item_of(repository, git_dir, reference, commit, parent, transport);
    let work_dir: std::path::PathBuf = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(git_dir);
    if let Err(reason) = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(work_dir.as_path(), &item, holder)
    {
        error(format!(
            "the push of the landed commit {commit} {} could not be held for its gate ({reason})",
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(repository)
        ).as_str());
    }
}

/// What:
///  Holds the push record of a commit this service landed,
/// where nothing runs it until the wrapper's post-commit gate approves it.
/// Why:
///   The wrapper writes its own record after the answer,
/// so a wrapper killed between the two would lose the push
///  (`doc/planning/cli-git-commit-and-landing-route-findings-on-main.md`,
/// finding 3 of the first review).
/// The service knows the commit landed,
/// and a held record runs nothing:
/// only the wrapper's promotion lets the queue see it,
/// so a blocking gate still keeps the commit local.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await holdThePush(request, commit);
/// ```
pub(crate) fn hold_the_push(
    request: &CommitRequest,
    commit: &str,
) {
    // The same rule the batch's own records follow: a push record names its branch in text, and a name that is not text has
    //  none, because a spelling with replacement characters would push another branch.
    let Some(reference) = request.reference.text() else {
        say_no_push_record_was_held(&request.reference, &[String::from(commit)]);
        return;
    };
    let item: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem {
            kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Push,
            repository: request.repository.clone(),
            git_dir: request.git_dir.clone(),
            branch_ref: reference.to_string(),
            oid: commit.to_string(),
            parent: request.base.clone(),
            created: crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
            tries: 0,
            // The command that asked for this commit is the one whose push this record is, so it is the one whose transport
            //  choice the record remembers.
            transport: match request.programs.as_ref() {
                Some(programs) => programs.transport,
                None => false,
            },
        };
    let work_dir: std::path::PathBuf =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(request.git_dir.as_path());
    // The record this batch already held names no command; naming this request's command here is what lets a later command
    //  tell a wait that has a command behind it from one whose command is gone (`transaction_owner.rs`).
    let named: bool =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::record_verdict(
            work_dir.as_path(),
            item.id().as_str(),
            request.holder.as_str(),
            crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::Verdict::Undecided,
            "",
        );
    if named {
        return;
    }
    if let Err(reason) =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(work_dir.as_path(), &item, request.holder.as_str())
    {
        error(format!(
            "the push of the landed commit {commit} {} could not be held for its gate ({reason})",
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                request.repository.as_path()
            )
        ).as_str());
    }
}
