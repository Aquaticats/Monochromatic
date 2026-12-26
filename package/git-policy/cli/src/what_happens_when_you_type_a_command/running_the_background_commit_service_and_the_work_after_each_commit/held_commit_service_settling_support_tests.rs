//! Shared fixtures for the controls of the service's held commit settling.
use super::*;
pub(super) use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
pub(super) use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
pub(super) use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_queue_received_on_the_runtime::Received;
pub(super) use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::Job;
pub(super) use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
};
pub(super) use std::sync::Arc;
pub(super) use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
pub(super) use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
pub(super) use crate::the_background_commit_helper::landing_commits::service_journal::{
    mark_done,
    write_intent,
    write_start,
};
pub(super) use crate::the_background_commit_helper::landing_commits::service_land_start::witness_of;
pub(super) use crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference;
pub(super) use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
pub(super) use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
pub(super) use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text;
pub(super) use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
pub(super) use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks;
pub(super) use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
pub(super) use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    Held,
    Holding,
    hold,
};
pub(super) use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
pub(super) use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
pub(super) use std::cell::Cell;
pub(super) use std::path::{
    Path,
    PathBuf,
};
pub(super) use std::rc::Rc;
pub(super) use std::sync::atomic::AtomicBool;
pub(super) use std::time::Instant;

/// The file the first held commit changes.
pub(super) const FIRST: &str = "a.txt";

/// The file the second held commit changes.
pub(super) const SECOND: &str = "b.txt";

/// What the held commit of `FIRST` writes.
pub(super) const HELD_ONE: &str = "one\n";

/// What the held commit of `SECOND` writes.
pub(super) const HELD_TWO: &str = "two\n";

/// A repository with one base commit and a journal,
/// and the Git context that runs Git in it.
pub(super) fn world(name: &str) -> (PathBuf, PathBuf, LandContext) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("base.txt"), b"base\n").expect("the base file");
    git(repo.as_path(), &["add", "--", "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let git_dir: PathBuf = repo.join(".git");
    let journal: PathBuf = root.join("journal");
    std::fs::create_dir_all(journal.as_path()).expect("the journal");
    let context: LandContext = LandContext {
        git: GitContext {
            real_git: PathBuf::from("/usr/bin/git"),
            overlay: Vec::new(),
            global_prefix: Vec::new(),
            common_dir: Some(git_dir),
            step_record: crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord::nothing(),
        },
        journal,
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    return (root, repo, context);
}

pub(super) fn head_of(repo: &Path) -> String {
    return git_text(repo, &["rev-parse", "HEAD"]).trim().to_string();
}

pub(super) fn subjects(repo: &Path) -> String {
    return git_text(repo, &["log", "--reverse", "--format=%s", "HEAD"]);
}

/// A commit made on the branch and kept off it as a held batch of `seq`.
pub(super) fn hold_a_commit(
    context: &LandContext,
    repo: &Path,
    seq: u64,
    path: &str,
    content: &str,
    subject: &str,
) -> Held {
    let base: String = head_of(repo);
    std::fs::write(repo.join(path), content.as_bytes()).expect("the edit");
    git(repo, &["add", "--", path]);
    git(repo, &["commit", "--quiet", "--message", subject]);
    let commit: String = head_of(repo);
    git(
        repo,
        &[
            "update-ref",
            "--no-deref",
            kept_reference(seq).as_str(),
            commit.as_str(),
        ],
    );
    git(repo, &["reset", "--hard", "--quiet", base.as_str()]);
    std::fs::write(repo.join(path), content.as_bytes()).expect("the edit stays");
    let git_dir: PathBuf = repo.join(".git");
    let intent: Intent = Intent {
        seq,
        repository: repo.to_path_buf(),
        common_dir: git_dir.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        old: base.clone(),
        new: commit.clone(),
        ids: vec![format!("request-{seq}")],
        commits: vec![commit.clone()],
        holders: vec![String::new()],
        paths: vec![path.as_bytes().to_vec()],
        derived: false,
        cleanup: None,
        index: git_dir.join("index"),
        git_dir: git_dir.clone(),
        transports: Vec::new(),
        staging_index: None,
        corrections: Vec::new(),
    };
    write_intent(context.journal.as_path(), &intent).expect("the intent");
    write_start(
        context.journal.as_path(),
        seq,
        &witness_of(intent.index.as_path()).expect("the index file"),
    )
    .expect("the witness");
    let holding: Holding<'_> = Holding {
        journal: context.journal.as_path(),
        repository: repo,
        common_dir: git_dir.as_path(),
        git_dir: git_dir.as_path(),
        index: intent.index.as_path(),
        reference: &intent.reference,
        seq,
        intent: &intent,
        locks: vec![git_dir.join("refs/heads/main.lock")],
        reflog: b"commit: held".as_slice(),
    };
    return hold(holding).expect("the held record");
}

/// A held push record of the one commit of `held`.
pub(super) fn hold_push_of(held: &Held) -> (PathBuf, WorkItem) {
    let work_dir: PathBuf = work_directory(held.git_dir.as_path());
    let push: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: held.repository.clone(),
        git_dir: held.git_dir.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: held.new.clone(),
        parent: held.old.clone(),
        created: String::new(),
        tries: 0,
        transport: false,
    };
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(
        work_dir.as_path(),
        &push,
        "",
    )
    .expect("the held push record");
    return (work_dir, push);
}

/// The state directory of a promoted push item.
pub(super) fn is_pending(
    work_dir: &Path,
    push: &WorkItem,
) -> bool {
    return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
        work_dir,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
    )
    .join(push.id())
    .exists();
}

/// Counts the settlements started on this thread.
pub(super) fn count_settlements() -> Rc<Cell<usize>> {
    let count: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let raised: Rc<Cell<usize>> = Rc::clone(&count);
    hooks::set(
        "held-before-a-settlement-decides",
        Rc::new(move || raised.set(raised.get() + 1)),
    );
    return count;
}
