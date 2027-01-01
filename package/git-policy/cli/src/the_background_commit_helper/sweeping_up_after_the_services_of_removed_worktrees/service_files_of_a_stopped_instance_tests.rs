//! Controls for the files an instance of the commit service keeps:
//! the note beside its socket,
//! the note and the socket file that say it has a service,
//! and the journal that remembers its batches.
//! The recorder is the manager of the service's own stop of its socket,
//! which an earlier release loaded.

use super::*;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::GITDIR_HEX_PREFIX;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::pushing_after_a_commit_and_pushing_by_hand::keeping_the_git_directories_the_service_was_woken_for::service_claim_watch::{
    ClaimWatch,
    WATCH_DIRECTORY,
};
use crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::service_commit_looking_for_what_landed::{
    LookForWhatLanded,
    looking_for_what_landed,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance_journal_entries::JournalAfterStop;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance_journal_entries::KeptJournal;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance_journal_entries::{
    A_LOST_ANSWER_MAY_READ_IT,
    LANDING_RECORD_DIRECTORY,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::note_path;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::note_worktree;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::record_worktree;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::{
    SOCKET_DIRECTORY,
    socket_path,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::{
    Machine,
    age_a_journal,
    machine,
    write_a_claim_watch_note,
};
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::{
    CLAIM_EXTENSION,
    CONCLUSION_COPY_EXTENSION,
    DONE_EXTENSION,
    OPEN_EXTENSION,
    SCRATCH_EXTENSION,
    START_EXTENSION,
    TEMPORARY_EXTENSION,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::journal_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
/// The text form of a batch intent,
/// which a control writes a stamp line after.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse_written_as_text::intent_text;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_own_worktree_gone_and_the_stop_of_its_socket::stop_own_socket_of_a_gone_worktree;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_unit_manager_recorder_test_support::Recorder;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_units_of_removed_worktrees::stop_units_of_gone_worktrees;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::time::Duration;
use std::time::SystemTime;

/// The journal folder of an instance as the unit's `--journal` names it,
/// made for a machine of the controls.
fn journal_folder(
    state: &std::path::Path,
    instance: &str,
) -> PathBuf {
    let wrapper_state: PathBuf = state.join(SERVICE_UNIT.current);
    let journal: PathBuf = journal_of(wrapper_state.as_path(), instance);
    std::fs::create_dir_all(&journal).expect("journal folder");
    return journal;
}

/// What:
///  The note an instance keeps maps its worktree to it,
///  and a note whose text hashes to no instance names nothing.
/// Why:
///   The note is what a stop reads to name the units of a worktree that is gone.
#[test]
fn the_note_written_at_provisioning_names_the_worktree_of_its_instance() {
    let machine: Machine = machine("files-note");
    let removed: PathBuf = machine.linked("removed", false);
    let instance: String = instance_of(removed.as_path());
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        removed.as_path(),
    )
    .expect("note written");
    assert!(note_path(machine.runtime.as_path(), instance.as_str()).exists());
    // Written again with the same text, it stays.
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        removed.as_path(),
    )
    .expect("note written again");
    remove(machine.root.as_path());
}

/// A note that cannot be written is a notice and never a failure:
/// the service then cannot be told apart later,
/// and nothing else changes.
#[test]
fn a_note_that_cannot_be_written_is_no_failure() {
    let root: PathBuf = fixture("files-note-refused");
    // The note lives in the folder the instance's own files are in, so a file where that folder belongs refuses it.
    let runtime: PathBuf = root.join("run");
    std::fs::create_dir_all(&runtime).expect("runtime directory");
    std::fs::write(runtime.join(SOCKET_DIRECTORY), b"not a folder")
        .expect("a file where the folder belongs");
    note_worktree(
        runtime.as_path(),
        "3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a",
        root.join("repository/.git").as_path(),
    );
    assert!(!note_path(runtime.as_path(), "3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a").exists());
    remove(root.as_path());
}

/// What:
///  A stopped instance's note and socket file go,
///  and so does its journal once every entry in it is the record of a batch that landed.
/// Why:
///   Nothing serves a worktree that is gone again,
/// and one state directory per removed worktree stayed for ever before this.
#[test]
fn the_sweep_takes_the_note_the_socket_file_and_the_journal_of_a_stopped_instance() {
    let machine: Machine = machine("files-sweep");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path()).expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    let journal: PathBuf = machine.aged_settled_journal_of(instance.as_str());
    let outcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(outcome.stopped, vec![instance.clone()]);
    assert!(
        !note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the note goes with the units"
    );
    assert!(
        !crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_path(
            machine.runtime.as_path(),
            instance.as_str()
        )
        .exists(),
        "the socket file goes with the units"
    );
    assert!(
        !journal.exists(),
        "the journal of a stopped instance is removed with its units"
    );
    assert!(
        outcome.journals_kept.is_empty(),
        "{:?}",
        outcome.journals_kept
    );
    remove(machine.root.as_path());
}

/// What:
///  A service that finds its own worktree gone stops its own socket,
///  and keeps its journal,
///  its note and its socket file,
///  so a record its own after-commit task writes after the stop is still there
///  and the sweep that follows the process's exit finds the instance.
/// Why:
///   The process that stops its own socket is one of its journal's writers:
/// the after-commit task writes the note that names a repository to look at and the plan of a push to try again,
///  on a thread of its own and from jobs of the blocking pool,
///  and both may write between the listing that says the journal holds nothing unresolved and the removal of the tree.
///  A journal removed there takes the durable record of a pending push with it,
///  or the record of a batch a client whose answer was lost still reads.
#[test]
fn the_service_keeps_its_own_journal_while_its_own_task_may_still_write_it() {
    let machine: Machine = machine("files-own");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path()).expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    let journal: PathBuf = machine.aged_settled_journal_of(instance.as_str());
    let mut recorder: Recorder = Recorder::default();
    let stopped: Option<PathBuf> =
        stop_own_socket_of_a_gone_worktree(&machine.folders(), instance.as_str(), &mut recorder)
            .expect("stopped");
    assert_eq!(stopped, Some(gone.clone()));
    assert!(
        journal.exists(),
        "a service never removes the journal its own writers may still write"
    );
    // The record the after-commit task writes after the socket was stopped,
    // which the removal that ran there took with the whole tree.
    let mut watch: ClaimWatch = ClaimWatch::restored(
        journal.join(WATCH_DIRECTORY).as_path(),
        Some(instance.as_str()),
    );
    watch.remember(gone.as_path());
    assert_eq!(
        watch.directories(),
        vec![gone],
        "the repository the service is still to look at is written down where a restart reads it"
    );
    assert!(
        note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the note stays, so the sweep that follows the process's exit finds the instance"
    );
    assert!(
        socket_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the socket file stays with the note"
    );
    remove(machine.root.as_path());
}

/// What:
///  A service whose own journal holds the record of a batch that did not land keeps that record,
/// the note and the socket file,
///  so the sweep names it to the person and nothing is removed on their behalf.
/// Why:
///   That record is the only place the request and the commit a person asked for are written together,
/// and the service that finds it cannot remove the journal it may still write.
#[test]
fn the_service_keeps_its_journal_and_the_files_that_name_it_when_a_batch_did_not_land() {
    let machine: Machine = machine("files-own-unlanded");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path()).expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    let journal: PathBuf = machine.aged_settled_journal_of(instance.as_str());
    let intent: PathBuf = journal.join(format!("7.{OPEN_EXTENSION}"));
    std::fs::write(&intent, b"seq=7\n").expect("a batch that did not land");
    let mut recorder: Recorder = Recorder::default();
    let stopped: Option<PathBuf> =
        stop_own_socket_of_a_gone_worktree(&machine.folders(), instance.as_str(), &mut recorder)
            .expect("stopped");
    assert_eq!(stopped, Some(gone));
    assert!(
        intent.exists(),
        "the record of a commit that has not landed is kept"
    );
    assert!(
        note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the note stays, so the sweep finds the instance and names it"
    );
    remove(machine.root.as_path());
}

/// What:
///  A journal that holds the record of a commit that has not landed stays,
///  with every file in it,
///  and the command is told which file kept it.
/// Why:
///   That record is the only place the request and the commit a person asked for are written together.
#[test]
fn a_journal_of_a_commit_that_has_not_landed_stays_and_is_named() {
    let machine: Machine = machine("files-unlanded");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path()).expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    let journal: PathBuf = machine.aged_settled_journal_of(instance.as_str());
    let intent: PathBuf = journal.join(format!("7.{OPEN_EXTENSION}"));
    std::fs::write(&intent, b"seq=7\n").expect("a batch that did not land");
    let outcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(outcome.stopped, vec![instance.clone()]);
    assert!(
        intent.exists(),
        "the record of a commit that has not landed is kept"
    );
    assert!(
        journal.join(format!("1.{DONE_EXTENSION}")).exists(),
        "a kept journal is kept whole"
    );
    assert_eq!(
        outcome.journals_kept.len(),
        1,
        "the command is told which journal stayed"
    );
    assert_eq!(outcome.journals_kept[0].0, instance);
    assert_eq!(
        outcome.journals_kept[0].1.entry,
        format!("7.{OPEN_EXTENSION}")
    );
    assert_eq!(
        outcome.journals_kept[0].1.reason,
        "the record of a commit that has not landed"
    );
    remove(machine.root.as_path());
}

/// What:
///  A journal of a landing the service was inside stays:
///  the step it holds is what tells a person the landing never ended.
#[test]
fn a_journal_of_a_landing_that_was_in_flight_stays() {
    let root: PathBuf = fixture("files-landing");
    let state: PathBuf = root.join("state");
    let journal: PathBuf = journal_folder(state.as_path(), "0000000000000000000000000000000c");
    let step: PathBuf = journal.join(LANDING_RECORD_DIRECTORY).join("step");
    std::fs::create_dir_all(step.parent().expect("the landing's record")).expect("landing record");
    std::fs::write(&step, b"promote").expect("the step of a landing");
    let kept: KeptJournal = match remove_journal_of_a_stopped_instance(
        Some(state.as_path()),
        "0000000000000000000000000000000c",
        true,
    ) {
        Some(JournalAfterStop::HoldsWork(kept)) => kept,
        other => panic!("a landing that was in flight keeps the journal and is named: {other:?}"),
    };
    assert_eq!(kept.entry, LANDING_RECORD_DIRECTORY);
    assert!(
        step.exists(),
        "the step of a landing that did not end is kept"
    );
    remove(root.as_path());
}

/// What:
///  A journal that holds a record which was written whole and never published stays,
///  because that file can name a commit no branch shows;
///  a scratch record and a batch being landed keep it too.
/// Why:
///   Publishing renames a record into place,
/// so a kill between the write and the rename leaves the only copy under the temporary name.
#[test]
fn a_journal_of_a_record_no_branch_shows_stays() {
    let root: PathBuf = fixture("files-unpublished");
    let state: PathBuf = root.join("state");
    for (name, reason) in [
        (
            format!("3.{TEMPORARY_EXTENSION}"),
            "a record that was written and not published",
        ),
        (
            format!("4.{SCRATCH_EXTENSION}"),
            "the record of a batch whose objects a scratch reference may hold",
        ),
        (
            format!("5.{CLAIM_EXTENSION}"),
            "the record of a batch that was being landed",
        ),
        (
            format!("6.{START_EXTENSION}"),
            "the record of a batch that was being landed",
        ),
        (
            String::from("notes-from-a-later-release.txt"),
            "a file this release does not know",
        ),
    ] {
        let journal: PathBuf = journal_folder(state.as_path(), "0000000000000000000000000000000d");
        std::fs::write(journal.join(name.as_str()), b"seq=3\n").expect("a record");
        let kept: KeptJournal = match remove_journal_of_a_stopped_instance(
            Some(state.as_path()),
            "0000000000000000000000000000000d",
            true,
        ) {
            Some(JournalAfterStop::HoldsWork(kept)) => kept,
            other => panic!("{name} keeps the journal and is named: {other:?}"),
        };
        assert_eq!(kept.entry, name);
        assert_eq!(kept.reason, reason);
        assert!(journal.exists(), "{name} keeps the journal");
        std::fs::remove_dir_all(journal.as_path()).expect("the control's own journal");
    }
    remove(root.as_path());
}

/// The record of a batch that landed,
/// naming one request and the commit it became.
fn a_landed_batch(
    commit: &str,
    request: &str,
) -> Intent {
    return Intent {
        seq: 7,
        repository: PathBuf::from("/nowhere/repository"),
        common_dir: PathBuf::from("/nowhere/repository/.git"),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        old: "2".repeat(40),
        new: String::from(commit),
        ids: vec![String::from(request)],
        commits: vec![String::from(commit)],
        holders: vec![String::new()],
        paths: Vec::new(),
        derived: true,
        cleanup: None,
        index: PathBuf::from("/nowhere/repository/.git/index"),
        git_dir: PathBuf::from("/nowhere/repository/.git"),
        transports: Vec::new(),
        staging_index: None,
        captures: Vec::new(),
        corrections: Vec::new(),
    };
}

/// The commit the record of `request` names,
/// as the client of a commit whose answer was lost looks for it.
fn looking_up(
    journal: &std::path::Path,
    request: &str,
) -> Option<String> {
    let context: GitContext = git_context();
    return looking_for_what_landed(LookForWhatLanded {
        context: &context,
        cwd: journal,
        journal: Some(journal),
        id: request,
        wait: Duration::from_millis(200),
    });
}

/// What:
///  A journal whose only entries are the records of landed batches keeps those records while a client whose answer was lost may still read them,
///  and the look that turns such a client's failure into its commit finds it.
/// Why:
///   The finished record is the only place the identity of a request and the commit it became are written together,
/// so a cleanup that removes it first makes the same look report a commit that landed as a failure.
#[test]
fn a_landed_batch_a_lost_answer_may_still_read_keeps_the_journal() {
    let root: PathBuf = fixture("files-lost-answer");
    let state: PathBuf = root.join("state");
    let instance: &str = "0000000000000000000000000000000a";
    let request: &str = "0d1e2f3a-4b5c-6d7e-8f90-a1b2c3d4e5f6";
    let commit: String = "1".repeat(40);
    let journal: PathBuf = journal_folder(state.as_path(), instance);
    std::fs::write(
        journal.join(format!("7.{DONE_EXTENSION}")),
        intent_text(&a_landed_batch(commit.as_str(), request)),
    )
    .expect("a finished batch");
    assert_eq!(
        looking_up(journal.as_path(), request),
        Some(commit.clone()),
        "the record is what a client whose answer was lost reads"
    );
    assert_eq!(
        remove_journal_of_a_stopped_instance(Some(state.as_path()), instance, true),
        Some(JournalAfterStop::StillRead(KeptJournal {
            journal: journal.clone(),
            entry: String::from("7.done"),
            reason: String::from(A_LOST_ANSWER_MAY_READ_IT),
        })),
        "a landed record a client may still read keeps the journal, quietly",
    );
    assert!(
        journal.exists(),
        "the records of its landed batches stay while a client of the instance may still read them"
    );
    assert_eq!(
        looking_up(journal.as_path(), request),
        Some(commit),
        "the cleanup took the only record that tells a lost answer what its commit became"
    );
    remove(root.as_path());
}

/// A finished record's text as a release that stamps it writes it:
/// the batch's own lines and the reading of the clocks it was written by.
/// The key is spelled here and not read from the product,
/// because this control has to run on the release before records carried a reading.
fn stamped_record(
    batch: &Intent,
    written: &ClaimTime,
) -> String {
    return format!("{}stamp={}\n", intent_text(batch), written.encode());
}

/// Set the modification time of one fixture path,
/// so a control says what a wall clock that moved made a file look like without waiting for that time to pass.
fn set_time(
    path: &std::path::Path,
    when: SystemTime,
) {
    std::fs::File::open(path)
        .expect("a fixture path whose time is set")
        .set_modified(when)
        .expect("a fixture time");
}

/// What:
///  A finished record whose modification time is past the window,
///  because the wall clock stepped forward after it was written,
///  keeps the journal:
///  the reading it carries says it was written a moment ago,
///  and the client whose answer was lost still reads the commit it became.
/// Why:
///   A time sync,
/// a person or a machine that resumed from sleep moves the wall clock,
/// and the wait a client is inside is measured on the monotonic clock,
/// which does not count a suspended host's sleep,
/// so the cleanup judged by the modification time alone removed the only record
/// that turns that client's failure into the commit it landed.
#[test]
fn a_finished_record_a_wall_clock_step_ages_keeps_the_journal() {
    let root: PathBuf = fixture("files-wall-step");
    let state: PathBuf = root.join("state");
    let instance: &str = "0000000000000000000000000000000b";
    let request: &str = "2b3c4d5e-6f70-8192-a3b4-c5d6e7f80912";
    let commit: String = "3".repeat(40);
    let journal: PathBuf = journal_folder(state.as_path(), instance);
    let record: PathBuf = journal.join(format!("7.{DONE_EXTENSION}"));
    // The reading the record carries was taken a moment ago; the step is what its modification time shows.
    std::fs::write(
        &record,
        stamped_record(
            &a_landed_batch(commit.as_str(), request),
            &ClaimTime::read().rewound(Duration::from_secs(30)),
        ),
    )
    .expect("a finished batch");
    age_a_journal(journal.as_path());
    assert_eq!(
        looking_up(journal.as_path(), request),
        Some(commit.clone()),
        "the record is there for the look a lost answer makes"
    );
    assert_eq!(
        remove_journal_of_a_stopped_instance(Some(state.as_path()), instance, true),
        Some(JournalAfterStop::StillRead(KeptJournal {
            journal: journal.clone(),
            entry: String::from("7.done"),
            reason: String::from(A_LOST_ANSWER_MAY_READ_IT),
        })),
        "a record the monotonic clock says is a moment old keeps the journal however far the wall clock moved",
    );
    assert!(
        journal.exists(),
        "the records of its landed batches stay while a client of the instance may still read them"
    );
    assert_eq!(
        looking_up(journal.as_path(), request),
        Some(commit),
        "the cleanup took the only record that tells a lost answer what its commit became"
    );
    remove(root.as_path());
}

/// What:
///  A finished record of an earlier release carries no reading,
///  so it is judged by its modification time as every release before this one judged it:
///  one a moment old keeps the journal,
///  and one aged past the window is removed.
/// Why:
///   The reading a record carries is one more reason to keep it,
/// and a record that has none must be neither kept for ever nor removed at once.
/// The pair is the positive control of the reading:
/// the same aged times keep a journal whose record carries a reading a moment old.
#[test]
fn a_finished_record_of_an_earlier_release_is_judged_by_its_modification_time() {
    let root: PathBuf = fixture("files-no-reading");
    let state: PathBuf = root.join("state");
    let instance: &str = "0000000000000000000000000000000c";
    let journal: PathBuf = journal_folder(state.as_path(), instance);
    let record: PathBuf = journal.join(format!("7.{DONE_EXTENSION}"));
    std::fs::write(
        &record,
        intent_text(&a_landed_batch(
            "4".repeat(40).as_str(),
            "3c4d5e6f-7081-92a3-b4c5-d6e7f8091223",
        )),
    )
    .expect("a finished batch of an earlier release");
    assert_eq!(
        remove_journal_of_a_stopped_instance(Some(state.as_path()), instance, true),
        Some(JournalAfterStop::StillRead(KeptJournal {
            journal: journal.clone(),
            entry: String::from("7.done"),
            reason: String::from(A_LOST_ANSWER_MAY_READ_IT),
        })),
        "a record a moment old keeps the journal while a client may still look",
    );
    let long_ago: SystemTime = SystemTime::now()
        .checked_sub(
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::A_FINISHED_RECORD_IS_READ
                .saturating_add(Duration::from_secs(1)),
        )
        .expect("a fixture time after the epoch");
    set_time(journal.as_path(), long_ago);
    set_time(&record, long_ago);
    assert_eq!(
        remove_journal_of_a_stopped_instance(Some(state.as_path()), instance, true),
        Some(JournalAfterStop::Removed),
        "a record an earlier release wrote carries no reading, so its modification time is the only witness and it goes once that is past",
    );
    assert!(!journal.exists());
    remove(root.as_path());
}

/// What:
///  A journal that holds the after-commit records of its instance keeps the journal
///  and names each of them for what it is.
/// Why:
///   The pushes a service kept are what a service of this worktree reads when it starts again,
/// so they are work a person may want,
/// and a notice that calls them a folder this release does not know tells them nothing about what they would lose.
/// The claim watch's own answers are in the controls below.
#[test]
fn a_journal_of_after_commit_work_stays_and_is_named_for_what_it_holds() {
    let root: PathBuf = fixture("files-after-commit");
    let state: PathBuf = root.join("state");
    let instance: &str = "0000000000000000000000000000000f";
    let journal: PathBuf = journal_folder(state.as_path(), instance);
    std::fs::create_dir_all(journal.join(PLAN_DIRECTORY))
        .expect("the folder of the pushes to try again");
    std::fs::write(
        journal.join(PLAN_DIRECTORY).join("a-record"),
        b"a push the service had left",
    )
    .expect("a record in it");
    let kept: KeptJournal =
        match remove_journal_of_a_stopped_instance(Some(state.as_path()), instance, true) {
            Some(JournalAfterStop::HoldsWork(kept)) => kept,
            other => panic!("the pushes keep the journal and are named: {other:?}"),
        };
    assert_eq!(kept.entry, PLAN_DIRECTORY);
    assert_eq!(
        kept.reason,
        "the pushes this service was still to try again, which a service of this worktree reads when it starts again"
    );
    assert!(journal.exists(), "a journal of a pending push stays");
    remove(root.as_path());
}

/// What:
///  A file in the claim watch that is not a note this release wrote keeps the journal and is named,
///  because nothing in it is discarded on a guess.
/// Why:
///   A note is the format words and one path's bytes in hexadecimal;
/// a name that holds anything else is no note this store wrote,
/// and a person who is told its name can decide about it.
#[test]
fn a_claim_watch_file_this_release_does_not_explain_keeps_the_journal() {
    let root: PathBuf = fixture("files-claim-watch-unexplained");
    let state: PathBuf = root.join("state");
    let instance: &str = "0000000000000000000000000000000f";
    let journal: PathBuf = journal_folder(state.as_path(), instance);
    std::fs::create_dir_all(journal.join(WATCH_DIRECTORY)).expect("a claim watch");
    std::fs::write(
        journal.join(WATCH_DIRECTORY).join("a-record"),
        b"a record of work the service had left",
    )
    .expect("a record in it");
    let kept: KeptJournal =
        match remove_journal_of_a_stopped_instance(Some(state.as_path()), instance, true) {
            Some(JournalAfterStop::HoldsWork(kept)) => kept,
            other => panic!(
                "a claim watch file this release does not explain keeps the journal: {other:?}"
            ),
        };
    assert_eq!(kept.entry, format!("{WATCH_DIRECTORY}/a-record"));
    assert_eq!(
        kept.reason,
        "a file in the claim watch that this release does not explain"
    );
    assert!(journal.exists(), "the journal stays");
    remove(root.as_path());
}

/// What:
///  A stopped instance whose journal holds the records of the batches that landed
///  and the repository its service remembered for its rules warm goes with its units.
/// Why:
///   The remembered repository names a repository and carries no record of a commit;
/// nothing in that journal is work a person may still want,
/// and before this every removal left such a folder behind and asked them to look at it
/// (issue 6322).
#[test]
fn the_journal_of_finished_batches_and_the_remembered_repository_goes_with_the_units() {
    let machine: Machine = machine("files-remembered-repository");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path()).expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    let journal: PathBuf = machine.settled_journal_of(instance.as_str());
    let remembered: String = String::from("/nowhere/a-repository\n");
    std::fs::write(
        journal.join(crate::the_background_commit_helper::landing_commits::service_rules_precompile::REMEMBERED_FILE),
        remembered.as_bytes(),
    )
    .expect("the repository the service remembered");
    std::fs::write(
        journal.join(format!(
            "{}{}",
            crate::the_background_commit_helper::landing_commits::service_rules_precompile::REMEMBERED_FILE,
            crate::the_background_commit_helper::landing_commits::service_rules_precompile::REMEMBERED_STAGING_ENDING
        )),
        remembered.as_bytes(),
    )
    .expect("the staging copy of the repository the service remembered");
    age_a_journal(journal.as_path());
    let outcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(outcome.stopped, vec![instance.clone()]);
    assert!(
        outcome.journals_kept.is_empty(),
        "nothing in it asks a person: {:?}",
        outcome.journals_kept
    );
    assert_eq!(
        outcome.journals_removed,
        vec![(instance, journal.clone())],
        "the command says which journal it removed and where it was"
    );
    assert!(
        !journal.exists(),
        "a journal of landed batches and the remembered repository carries no work"
    );
    remove(machine.root.as_path());
}

/// What:
///  A stopped instance whose claim watch names only the removed worktree itself goes with its units.
/// Why:
///   A look at such a note lists the work directory of the repository it names,
/// which is inside the Git directory the removal deleted,
/// so the note leads a service to nothing and its only reader was the service of the worktree that is gone.
#[test]
fn the_journal_whose_claim_watch_names_only_the_removed_worktree_goes_with_the_units() {
    let machine: Machine = machine("files-claim-watch-gone");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path()).expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    let journal: PathBuf = machine.settled_journal_of(instance.as_str());
    write_a_claim_watch_note(journal.as_path(), gone.as_path());
    age_a_journal(journal.as_path());
    let outcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(outcome.stopped, vec![instance.clone()]);
    assert!(
        outcome.journals_kept.is_empty(),
        "nothing in it asks a person: {:?}",
        outcome.journals_kept
    );
    assert!(
        !journal.exists(),
        "a claim watch of the removed worktree leads a service to nothing"
    );
    remove(machine.root.as_path());
}

/// What:
///  A journal whose claim watch names a repository that still holds its work directory keeps the journal,
///  and the line names that repository and the note.
/// Why:
///   The note's only reader is a service of this instance,
/// and a service of this instance reads it when its worktree is back at that path (`service_claim_watch.rs`);
/// what it points at is that repository's own work directory,
/// which is still there,
/// so leaving the journal costs a folder and discards nothing.
#[test]
fn a_journal_whose_claim_watch_names_a_repository_that_is_still_there_is_kept_and_named() {
    let root: PathBuf = fixture("files-claim-watch-there");
    let state: PathBuf = root.join("state");
    let instance: &str = "0000000000000000000000000000000f";
    let journal: PathBuf = journal_folder(state.as_path(), instance);
    let alive: PathBuf = root.join("alive/.git");
    std::fs::create_dir_all(alive.join("monochromatic-git-policy-cli/work"))
        .expect("a repository with the work directory a look reads");
    write_a_claim_watch_note(journal.as_path(), alive.as_path());
    age_a_journal(journal.as_path());
    let kept: KeptJournal =
        match remove_journal_of_a_stopped_instance(Some(state.as_path()), instance, true) {
            Some(JournalAfterStop::HoldsWork(kept)) => kept,
            other => panic!(
                "a note of a repository that is there keeps the journal and is named: {other:?}"
            ),
        };
    assert_eq!(
        kept.entry,
        format!("{WATCH_DIRECTORY}/0123456789abcdef-0.watch")
    );
    assert!(
        kept.reason.contains(alive.display().to_string().as_str()),
        "the line names the repository the note names: {}",
        kept.reason
    );
    assert!(
        journal.exists(),
        "the journal stays while the repository the note names is there"
    );
    remove(root.as_path());
}

/// What:
///  A journal that holds a batch that did not land keeps the whole journal,
///  beside a remembered repository,
///  landed batches and a claim watch of the removed worktree that alone would have gone.
/// Why:
///   The record of a commit that has not landed is the only place the request and the commit are written together,
/// so it decides the journal however many entries beside it are the service's own.
#[test]
fn a_journal_of_a_batch_that_did_not_land_keeps_the_entries_the_removal_would_discard() {
    let machine: Machine = machine("files-unlanded-beside-discards");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path()).expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    let journal: PathBuf = machine.settled_journal_of(instance.as_str());
    std::fs::write(
        journal.join(crate::the_background_commit_helper::landing_commits::service_rules_precompile::REMEMBERED_FILE),
        b"/nowhere/a-repository\n",
    )
    .expect("the repository the service remembered");
    write_a_claim_watch_note(journal.as_path(), gone.as_path());
    let intent: PathBuf = journal.join(format!("7.{OPEN_EXTENSION}"));
    std::fs::write(intent.as_path(), b"seq=7\n").expect("a batch that did not land");
    age_a_journal(journal.as_path());
    let outcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(outcome.stopped, vec![instance.clone()]);
    assert!(
        outcome.journals_removed.is_empty(),
        "nothing is removed from a journal that holds work: {:?}",
        outcome.journals_removed
    );
    assert_eq!(
        outcome.journals_kept.len(),
        1,
        "the command is told which journal it kept"
    );
    assert_eq!(
        outcome.journals_kept[0].1.entry,
        format!("7.{OPEN_EXTENSION}")
    );
    assert!(
        intent.exists(),
        "the record of the commit that has not landed stays"
    );
    assert!(journal.exists(), "a journal that holds work is kept whole");
    remove(machine.root.as_path());
}

/// What:
///  A journal that a removal kept,
/// and whose note and socket file that removal forgot,
///  is found again by the sweep and cleared once nothing in it is work.
/// Why:
///   A removal that kept a journal removed the note and the socket file with it,
/// so a survey that read only those two files never saw the folder again,
/// and the journals of removed worktrees stayed and were named to a person at every removal (issue 6322).
/// The record of a landed batch names the Git directory,
/// which is the proof the survey maps the instance by.
#[test]
fn the_sweep_clears_a_journal_of_a_removed_worktree_that_no_note_or_socket_names() {
    let machine: Machine = machine("files-journal-only");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    let journal: PathBuf = machine.journal_of(instance.as_str());
    std::fs::write(
        journal.join(format!("1.{DONE_EXTENSION}")),
        format!(
            "seq=1\n{}{}\n",
            GITDIR_HEX_PREFIX,
            crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path(gone.as_path())
        ),
    )
    .expect("a landed batch that names the Git directory");
    std::fs::write(
        journal.join(crate::the_background_commit_helper::landing_commits::service_rules_precompile::REMEMBERED_FILE),
        b"/nowhere/a-repository\n",
    )
    .expect("the repository the service remembered");
    age_a_journal(journal.as_path());
    assert!(
        !note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the removal that kept it took the note"
    );
    let outcome = stop_units_of_gone_worktrees(&machine.folders());
    assert!(
        outcome.stopped.is_empty(),
        "no service is left to end: {:?}",
        outcome.stopped
    );
    assert!(
        outcome.failed.is_empty(),
        "and none is refused: {:?}",
        outcome.failed
    );
    assert_eq!(
        outcome.journals_removed,
        vec![(instance, journal.clone())],
        "the sweep finds the journal by its own folder and record"
    );
    assert!(!journal.exists());
    remove(machine.root.as_path());
}

/// What:
///  A journal that no note,
/// no socket file and no record names is left where it is,
///  and the survey counts it as a journal with no unit rather than as an instance it could not match.
/// Why:
///   The proof that a journal belongs to a worktree that is gone is a path that hashes to its instance;
/// without one nothing is stopped or removed on a guess.
///   No socket file and no note stands beside it,
/// so no unit of its instance can exist,
///  and the only thing left is a folder a person can look at and remove
///  (M1 of the alpha.46 commit,
/// push and LFS release pass).
#[test]
fn the_sweep_leaves_a_journal_it_cannot_map_to_a_worktree() {
    let machine: Machine = machine("files-journal-unmapped");
    let instance: &str = "0000000000000000000000000000000d";
    let journal: PathBuf = machine.settled_journal_of(instance);
    let outcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(
        outcome.survey.journals_without_units,
        vec![String::from(instance)],
        "the instance is counted, never touched"
    );
    assert!(
        outcome.survey.unmapped.is_empty(),
        "no unit stands beside it, so nothing of it could be matched to one"
    );
    assert!(outcome.journals_removed.is_empty());
    assert!(journal.exists(), "a journal nothing names stays");
    remove(machine.root.as_path());
}

/// What:
///  A journal is not removed while the service of its instance may still be running,
///  and the files that name the instance stay with it,
///  so a later sweep finishes the removal.
/// Why:
///   An address that answers is a service that is there,
/// so a listing that says the journal holds nothing unresolved and the deletion of it are two steps
///  with the service's own writes between them:
/// the deletion then takes a record the service published in between,
/// or makes its next write fail
/// (`service_is_gone_after_a_stop.rs`).
#[test]
fn a_service_that_may_still_run_keeps_the_journal_and_the_files_that_name_it() {
    let machine: Machine = machine("files-still-running");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path()).expect("note");
    // The service's address, which answers and which no note of this instance names.
    let _listening: std::os::unix::net::UnixListener = machine.listening_on(instance.as_str());
    let journal: PathBuf = machine.aged_settled_journal_of(instance.as_str());
    let outcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(
        outcome.failed.len(),
        1,
        "the sweep says it could not end the service it found: {:?}",
        outcome.stopped
    );
    assert_eq!(outcome.failed[0].0, instance);
    assert!(
        journal.exists(),
        "the journal stays while its service may still write to it"
    );
    assert!(
        note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the note stays, so a later sweep finds the instance again"
    );
    assert_eq!(
        outcome.journals_kept.len(),
        0,
        "nothing in the journal needs a person: only its service has to be gone"
    );
    remove(machine.root.as_path());
}

/// What:
///  The journal is removed once nothing of the service is there,
///  and the files that name the instance go with it.
/// Why:
///   A note that names no living process and an address that answers nothing are what make the deletion safe,
/// and either of them still being there must keep everything.
#[test]
fn the_journal_goes_once_nothing_of_the_service_is_there() {
    let machine: Machine = machine("files-service-gone");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path()).expect("note");
    // The socket file of a service killed at any instruction, which nothing listens at.
    machine.a_killed_services_socket_of(instance.as_str());
    // The note a killed service leaves: its number with another birth identity, in this boot,
    // which is the shape this release writes and the one the sweep proves before it ends anything.
    let note: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path(
        machine.runtime.join(SOCKET_DIRECTORY).as_path(),
        instance.as_str(),
    );
    std::fs::write(
        note.as_path(),
        format!(
            "1 {}\n",
            crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::identity_of_birth("linux:000000")
        ),
    )
    .expect("a killed service's note");
    let journal: PathBuf = machine.aged_settled_journal_of(instance.as_str());
    let outcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(outcome.stopped, vec![instance.clone()]);
    assert!(
        !journal.exists(),
        "a journal whose records are old and whose service is gone is removed"
    );
    assert!(
        !note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the note goes with it"
    );
    remove(machine.root.as_path());
}

/// A journal that is not there is nothing left of it,
/// and a state directory the caller does not know removes nothing.
#[test]
fn a_missing_journal_and_an_unknown_state_directory_remove_nothing() {
    let root: PathBuf = fixture("files-missing");
    let state: PathBuf = root.join("state");
    std::fs::create_dir_all(&state).expect("state directory");
    assert_eq!(
        remove_journal_of_a_stopped_instance(
            Some(state.as_path()),
            "0000000000000000000000000000000e",
            true
        ),
        Some(JournalAfterStop::Removed)
    );
    let journal: PathBuf = journal_folder(state.as_path(), "0000000000000000000000000000000f");
    std::fs::write(journal.join(format!("1.{DONE_EXTENSION}")), b"seq=1\n")
        .expect("a finished batch");
    age_a_journal(journal.as_path());
    assert_eq!(
        remove_journal_of_a_stopped_instance(None, "0000000000000000000000000000000f", true),
        None
    );
    assert!(
        journal.exists(),
        "an unknown state directory keeps the journal"
    );
    remove(root.as_path());
}

/// What:
///  A batch's copy of the conclusion state it removed goes with the journal of a stopped instance,
///  and the journal is not named to the person for it.
/// Why:
///   The copy is made from the worktree's own scratch state before the branch moves (`conclusion_state_copy.rs`),
/// and the service removes it with the batch;
/// a landing whose cleanup did not run left it behind,
/// and a stopped instance belongs to a worktree whose files are gone,
/// so the copy is a copy of nothing a person still has.
/// A folder this release did not know kept the journal and told the person to look at it and remove it by hand
/// (a reported case,
/// 2026-11-11T22:37:25-05:00).
#[test]
fn the_copy_of_a_batchs_conclusion_state_goes_with_the_journal_of_a_stopped_instance() {
    let machine: Machine = machine("files-conclusion-copy");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path()).expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    let journal: PathBuf = machine.aged_settled_journal_of(instance.as_str());
    let copy: PathBuf = journal.join(format!("1.{CONCLUSION_COPY_EXTENSION}"));
    std::fs::create_dir_all(copy.join("conclusion").as_path())
        .expect("the copy of the conclusion state");
    std::fs::write(copy.join("conclusion/MERGE_HEAD"), b"a commit\n")
        .expect("a copy of the state file");
    std::fs::create_dir_all(copy.join("shadow").as_path()).expect("the copy of the shadow's state");
    std::fs::write(copy.join("shadow/MERGE_MSG"), b"a message\n")
        .expect("a copy of the shadow's state file");
    // The copy was made by a landing that has long ended, so the journal is as old as the records beside it.
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::age_a_journal(journal.as_path());
    let outcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(outcome.stopped, vec![instance.clone()]);
    assert!(
        outcome.journals_kept.is_empty(),
        "the copy is the service's own, so nothing keeps the journal: {:?}",
        outcome.journals_kept
    );
    assert!(
        !journal.exists(),
        "the journal goes with the copy of the conclusion state it made"
    );
    remove(machine.root.as_path());
}

/// A note that is a named pipe is written over rather than waited on,
/// at the bound:
/// opening a named pipe for reading waits for a writer that may never come,
/// and every commit of the worktree writes this note when its units are missing (issue 6415).
#[test]
fn a_note_that_is_a_named_pipe_is_written_over_at_once() {
    let root: PathBuf = fixture("instance-note-named-pipe");
    let runtime: PathBuf = root.join("runtime");
    let instance: &str = "0123456789abcdef";
    let note: PathBuf = note_path(runtime.as_path(), instance);
    std::fs::create_dir_all(note.parent().expect("the note's folder")).expect("the notes folder");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        note.as_path(),
        0o600,
    )
    .expect("a named pipe where the note goes");
    let git_dir: PathBuf = root.join("worktree/.git");
    let over_runtime: PathBuf = runtime.clone();
    let over_git_dir: PathBuf = git_dir.clone();
    let answered =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within(move || {
            return record_worktree(over_runtime.as_path(), instance, over_git_dir.as_path())
                .map_err(|error| return error.to_string());
        });
    let Some(recorded) = answered else {
        panic!("a note that is a named pipe held the commit")
    };
    assert_eq!(recorded, Ok(()), "the note is replaced where a pipe stood");
    assert_eq!(
        std::fs::read_to_string(note.as_path()).expect("the note"),
        format!(
            "{}{}\n",
            crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::GITDIR_HEX_PREFIX,
            crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path(git_dir.as_path())
        )
    );
    remove(root.as_path());
}
