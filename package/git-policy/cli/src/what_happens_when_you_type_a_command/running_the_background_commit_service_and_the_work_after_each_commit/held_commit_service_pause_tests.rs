//! Controls for the service's pause and busy count of held commits.
use super::*;
use super::support_tests::*;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::the_background_commit_helper::landing_commits::service_journal::mark_done;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_queue_received_on_the_runtime::Received;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::Job;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_tasks::HeldTasks;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
};
#[test]
fn a_conflict_alone_does_not_count_busy_or_wake_by_the_pause() {
    let (root, repo, context) = world("held-service-conflict-idle");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    std::fs::write(repo.join(FIRST), b"other\n").expect("the other change");
    git(repo.as_path(), &["add", "--", FIRST]);
    git(repo.as_path(), &["commit", "--quiet", "--message", "other"]);
    let (sender, mut receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let looked: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(looked.has_held);
    assert!(!looked.has_waiting);
    assert_eq!(
        busy.load(Ordering::SeqCst),
        0,
        "a conflict keeps no service alive"
    );
    assert!(receiver.try_recv().is_err());
    remove(root.as_path());
}

/// What:
///  A branch that moves right after a try that conflicts:
///  the next look tries the commit again,
///  and it lands.
/// Why:
///  What was tried is noted after the try,
///  so a branch read only then would count as tried although no try saw it,
///  and the commit would stay held until something else changes.
///  Two settlements at once make this moment:
///  a command and the service both settle when a lock goes.
/// In TS you'd write (pseudocode):
/// ```ts
/// hold(); conflict(); at('held-after-a-settlement-answered', () => moveBranchBack()); look(); look(); expect(subjects()).toContain('held one');
/// ```
#[test]
fn a_branch_that_moves_right_after_a_conflict_is_tried_again() {
    let (root, repo, context) = world("held-service-moved-after-conflict");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let base: String = head_of(repo.as_path());
    std::fs::write(repo.join(FIRST), b"other\n").expect("the other change");
    git(repo.as_path(), &["add", "--", FIRST]);
    git(repo.as_path(), &["commit", "--quiet", "--message", "other"]);
    let (sender, _receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let moved: PathBuf = repo.clone();
    hooks::set(
        "held-after-a-settlement-answered",
        std::rc::Rc::new(move || {
            git(
                moved.as_path(),
                &["update-ref", "refs/heads/main", base.as_str()],
            );
        }),
    );
    let first: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    hooks::clear();
    assert!(first.has_held, "the conflict keeps the commit held");
    let _second: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert_eq!(
        subjects(repo.as_path()),
        "base\nheld one",
        "the branch that moved after the try is tried"
    );
    remove(root.as_path());
}

#[test]
fn a_waiting_record_counts_busy_and_the_pause_tries_it_again_unchanged() {
    let (root, repo, context) = world("held-service-waiting-busy");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    std::fs::write(lock.as_path(), "").expect("the lock");
    let (sender, _work_receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let (_queue_sender, mut receiver): (UnboundedSender<Job>, UnboundedReceiver<Job>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let _ = hooks::take_events();
    let git_dir: PathBuf = repo.join(".git");
    let mut tasks: HeldTasks<'_> = HeldTasks::start(
        &context,
        None,
        Some(git_dir.as_path()),
        &sender,
        &busy,
        &Vec::new(),
    );
    assert_eq!(started_settlements(), 0, "a standing lock is not settled");
    assert_eq!(busy.load(Ordering::SeqCst), 1);
    let arrived: Received<Job> = tasks.receive(&mut receiver, Duration::from_secs(10));
    assert!(
        matches!(arrived, Received::Item(Job::Activity)),
        "the pause wakes a waiting record"
    );
    assert_eq!(
        started_settlements(),
        0,
        "the pause itself starts no settlement"
    );
    tasks.look();
    assert_eq!(
        started_settlements(),
        1,
        "the look after the pause tries a lock again whose holder nobody knows"
    );
    assert_eq!(busy.load(Ordering::SeqCst), 1);
    hooks::clear();
    remove(root.as_path());
}

#[test]
fn other_lock_files_in_the_common_directory_start_no_settlement() {
    let (root, repo, context) = world("held-service-noise-locks");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    std::fs::write(lock.as_path(), "").expect("the lock");
    let git_dir: PathBuf = repo.join(".git");
    let (sender, _work_receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let (_queue_sender, mut receiver): (UnboundedSender<Job>, UnboundedReceiver<Job>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let _ = hooks::take_events();
    let mut tasks: HeldTasks<'_> = HeldTasks::start(
        &context,
        None,
        Some(git_dir.as_path()),
        &sender,
        &busy,
        &Vec::new(),
    );
    let mut tried: usize = started_settlements();
    assert_eq!(tried, 0);
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stopper: Arc<AtomicBool> = Arc::clone(&stop);
    let noise_dir: PathBuf = git_dir.clone();
    let noise = std::thread::spawn(move || {
        let quiet: PathBuf = noise_dir.join("other-session.lock");
        while !stopper.load(Ordering::SeqCst) {
            let _ = std::fs::write(quiet.as_path(), b"");
            let _ = std::fs::remove_file(quiet.as_path());
            std::thread::sleep(Duration::from_millis(5));
        }
    });
    let began: Instant = Instant::now();
    while began.elapsed() < Duration::from_millis(450) {
        if let Received::Item(Job::Activity) = tasks.receive(&mut receiver, Duration::from_secs(10))
        {
            tasks.look();
            tried += started_settlements();
        }
    }
    stop.store(true, Ordering::SeqCst);
    noise.join().expect("the noise thread");
    tried += started_settlements();
    assert!(
        tried <= 5,
        "only the pause schedule starts settlements while another session makes and removes locks, got {tried}"
    );
    hooks::clear();
    remove(root.as_path());
}

#[test]
fn a_waiting_record_lands_when_the_lock_goes_without_waiting_for_the_pause() {
    let (root, repo, context) = world("held-service-lock-goes");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    let _held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    std::fs::write(lock.as_path(), "").expect("the lock");
    let (sender, _receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let first: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(first.has_waiting);
    std::fs::remove_file(lock.as_path()).expect("the lock goes");
    let _ = hooks::take_events();
    let landed: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(!landed.has_held);
    assert_eq!(started_settlements(), 1, "the lock's going settles at once");
    assert_eq!(subjects(repo.as_path()), "base\nheld one");
    hooks::clear();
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
    let (sender, _receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let looked: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(!looked.has_held);
    assert_eq!(subjects(repo.as_path()), "base\nheld one");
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
            let held: HeldWait = service.look(
                &context,
                None,
                Some(empty.as_path()),
                &sender,
                &busy,
                &mut counted,
            );
            assert!(!held.has_held);
            assert!(held.watch.is_none(), "no watch without a held record");
        }
    });
    assert_eq!(entries.len(), 0, "nothing is said: {entries:?}");
    assert_eq!(
        busy.load(Ordering::SeqCst),
        0,
        "nothing counts the service busy"
    );
    assert!(receiver.try_recv().is_err(), "no wake is sent");
    remove(root.as_path());
}

/// What:
///  A lock that goes between the two records of one look:
///  the later commit does not land in that look,
///  and the next look lands both in the order they were made.
/// Why:
///  The earlier commit was passed by while the lock stood,
///  so landing the later one in the same look would turn their order round,
///  which a whole run of the suite met on 2026-12-26.
///  A later commit of the same file holds the earlier one's change too,
///  so the earlier one would then count as already there and be missing from the history.
/// In TS you'd write (pseudocode):
/// ```ts
/// hold('one'); hold('two'); lock(); at('held-one-more-record-is-looked-at', secondTime(unlock)); look(); expect(subjects()).toBe('base'); look(); expect(subjects()).toBe('base\none\ntwo');
/// ```
#[test]
fn a_lock_that_goes_between_two_records_keeps_their_order() {
    let (root, repo, context) = world("held-service-order-kept");
    let _one: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let _two: Held = hold_a_commit(&context, repo.as_path(), 2, SECOND, HELD_TWO, "held two");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::write(lock.as_path(), "").expect("the lock");
    let (sender, _receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let met: std::cell::Cell<usize> = std::cell::Cell::new(0);
    let gone: PathBuf = lock.clone();
    hooks::set(
        "held-one-more-record-is-looked-at",
        std::rc::Rc::new(move || {
            met.set(met.get() + 1);
            if met.get() == 2 {
                std::fs::remove_file(gone.as_path()).expect("the lock goes");
            }
        }),
    );
    let first: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    hooks::clear();
    assert!(!lock.exists(), "the lock went between the two records");
    assert_eq!(
        subjects(repo.as_path()),
        "base",
        "the later commit does not pass the earlier one"
    );
    assert!(first.has_waiting, "both wait for the next look");
    let _second: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert_eq!(
        subjects(repo.as_path()),
        "base\nheld one\nheld two",
        "both land in the order they were made"
    );
    remove(root.as_path());
}

/// What:
///  The same for a typed command,
///  which settles every held commit of its worktree.
/// Why:
///  A command and the service settle by the same rule,
///  and either may meet the moment a lock goes.
/// In TS you'd write (pseudocode):
/// ```ts
/// at('held-one-more-record-is-settled', secondTime(unlock)); all(); expect(subjects()).toBe('base'); all(); expect(subjects()).toBe('base\none\ntwo');
/// ```
#[test]
fn a_command_that_meets_a_lock_going_keeps_the_order_too() {
    let (root, repo, context) = world("held-command-order-kept");
    let _one: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let _two: Held = hold_a_commit(&context, repo.as_path(), 2, SECOND, HELD_TWO, "held two");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::write(lock.as_path(), "").expect("the lock");
    let met: std::cell::Cell<usize> = std::cell::Cell::new(0);
    let gone: PathBuf = lock.clone();
    hooks::set(
        "held-one-more-record-is-settled",
        std::rc::Rc::new(move || {
            met.set(met.get() + 1);
            if met.get() == 2 {
                std::fs::remove_file(gone.as_path()).expect("the lock goes");
            }
        }),
    );
    let git_dir: PathBuf = repo.join(".git");
    let (first, _damaged) = all(&context.git, git_dir.as_path(), Clearing::Never);
    hooks::clear();
    assert!(
        first
            .iter()
            .all(|(_held, outcome)| return matches!(outcome, Settled::WaitsForLocks(_))),
        "both wait: {first:?}"
    );
    assert_eq!(
        subjects(repo.as_path()),
        "base",
        "the later commit does not pass the earlier one"
    );
    let (_second, _damaged_too) = all(&context.git, git_dir.as_path(), Clearing::Never);
    assert_eq!(
        subjects(repo.as_path()),
        "base\nheld one\nheld two",
        "both land in the order they were made"
    );
    remove(root.as_path());
}

/// What:
///  Another program takes the index lock after the readiness look:
///  the settlement waits for that lock and leaves the branch where it is,
///  and once the lock is gone the branch and the index move together.
/// Why:
///  A branch that moved alone leaves the index at the older state,
///  so `git status` shows the person their own commit as a staged change back
///  (`MM`),
///  until their next commit.
///  `git status` itself takes that lock for a moment.
/// In TS you'd write (pseudocode):
/// ```ts
/// at('held-after-readiness', takeIndexLock); expect(one()).toBe(waits); expect(subjects()).toBe('base'); release(); one(); expect(status()).toBe('');
/// ```
#[test]
fn an_index_lock_taken_after_the_look_moves_neither_the_branch_nor_the_index() {
    let (root, repo, context) = world("held-settle-index-lock-taken");
    let held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let index_lock: PathBuf = repo.join(".git/index.lock");
    let taken: PathBuf = index_lock.clone();
    hooks::set(
        "held-after-readiness",
        std::rc::Rc::new(move || {
            std::fs::write(taken.as_path(), b"another program").expect("the index lock");
        }),
    );
    let waits: Settled = one(&context.git, &held, Clearing::Proved);
    hooks::clear();
    assert_eq!(waits, Settled::WaitsForLocks(vec![index_lock.clone()]));
    assert_eq!(
        subjects(repo.as_path()),
        "base",
        "the branch does not move without the index"
    );
    std::fs::remove_file(index_lock.as_path()).expect("the lock goes");
    let landed: Settled = one(&context.git, &held, Clearing::Proved);
    assert!(
        matches!(landed, Settled::Landed { .. }),
        "the branch and the index moved: {landed:?}"
    );
    assert_eq!(subjects(repo.as_path()), "base\nheld one");
    assert_eq!(
        git_text(repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "nothing is staged and nothing differs"
    );
    remove(root.as_path());
}
