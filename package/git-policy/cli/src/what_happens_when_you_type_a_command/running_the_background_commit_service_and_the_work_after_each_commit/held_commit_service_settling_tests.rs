//! Controls for the service's settling of held commits:
//!  a lock that changed tries the settlement again,
//!  several records land in batch order,
//!  a conflict stays held and is said once until the branch changes,
//!  a record left by a kill lands once,
//!  and a service with no held record looks at nothing.
use super::*;
use crate::the_background_commit_helper::landing_commits::service_journal::{
    mark_done,
    write_intent,
    write_start,
};
use crate::the_background_commit_helper::landing_commits::service_land_start::witness_of;
use crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::Clearing;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    Held,
    Holding,
    hold,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};

/// The file the first held commit changes.
const FIRST: &str = "a.txt";

/// The file the second held commit changes.
const SECOND: &str = "b.txt";

/// What the held commit of `FIRST` writes.
const HELD_ONE: &str = "one\n";

/// What the held commit of `SECOND` writes.
const HELD_TWO: &str = "two\n";

/// A repository with one base commit and a journal,
/// and the Git context that runs Git in it.
fn world(name: &str) -> (PathBuf, PathBuf, LandContext) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(repo.as_path(), &["init", "--quiet", "--initial-branch=main"]);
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

fn head_of(repo: &Path) -> String {
    return git_text(repo, &["rev-parse", "HEAD"]).trim().to_string();
}

fn subjects(repo: &Path) -> String {
    return git_text(repo, &["log", "--reverse", "--format=%s", "HEAD"]);
}

/// A commit made on the branch and kept off it as a held batch of `seq`.
fn hold_a_commit(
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

/// A look over the service's worktree with an empty work channel.
fn look(
    service: &mut HeldService,
    context: &LandContext,
    repo: &Path,
) -> (HeldWait, UnboundedReceiver<Wake>) {
    let (sender, receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let held: HeldWait = service.look(
        context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    return (held, receiver);
}

#[test]
fn the_fallback_pause_grows_and_has_an_upper_bound() {
    let mut service: HeldService = HeldService::at_start(&[]);
    let mut seen: Vec<Duration> = Vec::new();
    for _ in 0..12 {
        service.grow();
        seen.push(service.fallback);
    }
    assert_eq!(seen[0], HELD_LOCK_POLL_FIRST.saturating_mul(2));
    assert_eq!(*seen.last().expect("a pause"), HELD_LOCK_POLL_LARGEST);
}

#[test]
fn a_changed_lock_tries_the_settlement_again_and_several_records_land_in_order() {
    let (root, repo, context) = world("held-service-order");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::write(lock.as_path(), "").expect("the lock");
    let first: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let _second: Held = hold_a_commit(&context, repo.as_path(), 2, SECOND, HELD_TWO, "held two");
    let work_dir: PathBuf = work_directory(first.git_dir.as_path());
    let push: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: repo.clone(),
        git_dir: first.git_dir.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: first.new.clone(),
        parent: first.old.clone(),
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
    let base: String = head_of(repo.as_path());
    let mut service: HeldService = HeldService::at_start(&[]);
    let (held, _receiver) = look(&mut service, &context, repo.as_path());
    assert!(held.has_held, "both records wait for the lock");
    assert_eq!(head_of(repo.as_path()), base, "the branch has not moved");
    // A look at the unchanged state tries nothing and changes nothing.
    let (still, _receiver) = look(&mut service, &context, repo.as_path());
    assert!(still.has_held);
    assert_eq!(head_of(repo.as_path()), base);
    std::fs::remove_file(lock.as_path()).expect("the lock goes");
    let (settled, mut receiver) = look(&mut service, &context, repo.as_path());
    assert!(!settled.has_held, "nothing is held once both landed");
    assert_eq!(subjects(repo.as_path()), "base\nheld one\nheld two\n");
    let queued: crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake =
        receiver.try_recv().expect("the service is woken for the landed commit's push");
    assert_eq!(queued.0, first.git_dir);
    let promoted: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
        work_dir.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
    )
    .join(push.id());
    assert!(promoted.exists(), "the landed commit's push goes out as after any landing");
    remove(root.as_path());
}

#[test]
fn a_conflict_is_said_once_until_the_branch_changes() {
    let (root, repo, context) = world("held-service-conflict");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    // Another session moved the branch on the same file.
    std::fs::write(repo.join(FIRST), b"other\n").expect("the other change");
    git(repo.as_path(), &["add", "--", FIRST]);
    git(repo.as_path(), &["commit", "--quiet", "--message", "other"]);
    let mut service: HeldService = HeldService::at_start(&[]);
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        let (looked, _receiver) = look(&mut service, &context, repo.as_path());
        assert!(looked.has_held, "a conflict stays held");
    });
    assert_eq!(entries.len(), 1, "the conflict is said once: {entries:?}");
    assert!(entries[0].message.contains("does not combine"), "{}", entries[0].message);
    let quiet = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        let (looked, _receiver) = look(&mut service, &context, repo.as_path());
        assert!(looked.has_held);
    });
    assert_eq!(quiet.len(), 0, "an unchanged conflict is not tried again: {quiet:?}");
    // The branch changes again: the settlement is tried again and says its new state once.
    std::fs::write(repo.join(SECOND), b"other two\n").expect("another branch change");
    git(repo.as_path(), &["add", "--", SECOND]);
    git(repo.as_path(), &["commit", "--quiet", "--message", "other two"]);
    let again = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        let (_looked, _receiver) = look(&mut service, &context, repo.as_path());
    });
    assert_eq!(again.len(), 1, "a moved branch tries the conflict again: {again:?}");
    remove(root.as_path());
}

#[test]
fn a_record_a_kill_left_after_the_branch_moved_lands_once() {
    let (root, repo, context) = world("held-service-kill");
    let held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    git(
        repo.as_path(),
        &[
            "update-ref",
            "--no-deref",
            "refs/heads/main",
            held.new.as_str(),
            held.old.as_str(),
        ],
    );
    mark_done(context.journal.as_path(), 1).expect("the finished record");
    let mut service: HeldService = HeldService::at_start(&[]);
    let (looked, _receiver) = look(&mut service, &context, repo.as_path());
    assert!(!looked.has_held);
    assert_eq!(subjects(repo.as_path()), "base\nheld one\n");
    assert!(
        !crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::path_of(
            held.git_dir.as_path(),
            1
        )
        .exists(),
        "the record goes"
    );
    remove(root.as_path());
}

#[test]
fn a_service_without_a_held_record_looks_at_nothing() {
    let (root, _repo, context) = world("held-service-nothing");
    let empty: PathBuf = root.join("repo/.git");
    let (sender, mut receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        for _ in 0..5 {
            let held: HeldWait = service.look(&context, None, Some(empty.as_path()), &sender, &busy, &mut counted);
            assert!(!held.has_held);
            assert!(held.watch.is_none(), "no watch without a held record");
        }
    });
    assert_eq!(entries.len(), 0, "nothing is said: {entries:?}");
    assert_eq!(busy.load(Ordering::SeqCst), 0, "nothing counts the service busy");
    assert!(receiver.try_recv().is_err(), "no wake is sent");
    remove(root.as_path());
}

#[test]
fn two_settlements_of_one_record_at_once_land_it_once() {
    let (root, repo, context) = world("held-service-at-once");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let barrier: std::sync::Barrier = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        let service_side = scope.spawn(|| {
            let mut service: HeldService = HeldService::at_start(&[]);
            barrier.wait();
            let _ = look(&mut service, &context, repo.as_path());
        });
        let command_side = scope.spawn(|| {
            barrier.wait();
            let (records, _) = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(repo.join(".git").as_path());
            for held in records {
                let _ = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::one(
                    &context.git,
                    &held,
                    Clearing::Proved,
                );
            }
        });
        service_side.join().expect("the service side");
        command_side.join().expect("the command side");
    });
    assert_eq!(subjects(repo.as_path()), "base\nheld one\n");
    remove(root.as_path());
}
