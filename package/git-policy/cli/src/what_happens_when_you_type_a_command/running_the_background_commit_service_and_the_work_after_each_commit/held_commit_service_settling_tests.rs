use super::support_tests::*;
use super::*;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::time::Duration;
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
};

#[test]
fn the_fallback_pause_grows_and_has_an_upper_bound() {
    let mut service: HeldService = HeldService::at_start(&[]);
    let mut seen: Vec<Duration> = Vec::new();
    for _ in 0..12 {
        service.grow(false);
        seen.push(service.fallback);
    }
    assert_eq!(seen[0], HELD_LOCK_POLL_FIRST.saturating_mul(2));
    assert_eq!(
        *seen.last().expect("a pause"),
        HELD_LOCK_POLL_LARGEST_WITHOUT_WATCH
    );
}

#[test]
fn a_changed_lock_tries_the_settlement_again_and_several_records_land_in_order() {
    let (root, repo, context) = world("held-service-order");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    let first: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let _second: Held = hold_a_commit(&context, repo.as_path(), 2, SECOND, HELD_TWO, "held two");
    std::fs::write(lock.as_path(), "").expect("the lock");
    let (work_dir, push) = hold_push_of(&first);
    let base: String = head_of(repo.as_path());
    let (sender, mut receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let held: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(held.has_held, "both records wait for the lock");
    assert!(held.has_waiting, "both records wait for the lock");
    assert_eq!(head_of(repo.as_path()), base, "the branch has not moved");
    // A look at the unchanged state starts no settlement.
    let _ = hooks::take_events();
    let still: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert_eq!(
        started_settlements(),
        0,
        "an unchanged waiting record is not tried"
    );
    assert!(still.has_held);
    assert_eq!(head_of(repo.as_path()), base);
    std::fs::remove_file(lock.as_path()).expect("the lock goes");
    let settled: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(!settled.has_held, "nothing is held once both landed");
    assert_eq!(subjects(repo.as_path()), "base\nheld one\nheld two");
    let queued: Wake = receiver
        .try_recv()
        .expect("the service is woken for the landed commit's push");
    assert_eq!(queued.0, first.git_dir);
    assert!(
        is_pending(work_dir.as_path(), &push),
        "the landed commit's push goes out as after any landing"
    );
    hooks::clear();
    remove(root.as_path());
}

#[test]
fn one_held_commit_whose_push_is_owed_wakes_the_service_named_for_it() {
    let (root, repo, context) = world("held-service-one-push");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    let held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    std::fs::write(lock.as_path(), "").expect("the lock");
    let (work_dir, push) = hold_push_of(&held);
    let (sender, mut receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let waiting: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(waiting.has_waiting);
    std::fs::remove_file(lock.as_path()).expect("the lock goes");
    let landed: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(!landed.has_held);
    let queued: Wake = receiver
        .try_recv()
        .expect("the last held commit wakes its push before the look returns");
    assert_eq!(queued.0, held.git_dir);
    assert!(
        is_pending(work_dir.as_path(), &push),
        "one held commit's push goes out"
    );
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
    let (sender, _receiver): (UnboundedSender<Wake>, UnboundedReceiver<Wake>) =
        tokio::sync::mpsc::unbounded_channel();
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut counted: bool = false;
    let mut service: HeldService = HeldService::at_start(&[]);
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        let looked: HeldWait = service.look(
            &context,
            None,
            Some(repo.join(".git").as_path()),
            &sender,
            &busy,
            &mut counted,
        );
        assert!(looked.has_held, "a conflict stays held");
        assert!(!looked.has_waiting, "a conflict does not wait for a lock");
    });
    assert_eq!(entries.len(), 1, "the conflict is said once: {entries:?}");
    assert!(
        entries[0].message.contains("does not combine"),
        "{}",
        entries[0].message
    );
    let quiet = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        let looked: HeldWait = service.look(
            &context,
            None,
            Some(repo.join(".git").as_path()),
            &sender,
            &busy,
            &mut counted,
        );
        assert!(looked.has_held);
    });
    assert_eq!(
        quiet.len(),
        0,
        "an unchanged conflict is not tried again: {quiet:?}"
    );
    // The branch changes again: the settlement is tried again and says its new state once.
    std::fs::write(repo.join(SECOND), b"other two\n").expect("another branch change");
    git(repo.as_path(), &["add", "--", SECOND]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message", "other two"],
    );
    let again = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        let _looked: HeldWait = service.look(
            &context,
            None,
            Some(repo.join(".git").as_path()),
            &sender,
            &busy,
            &mut counted,
        );
    });
    assert_eq!(
        again.len(),
        1,
        "a moved branch tries the conflict again: {again:?}"
    );
    remove(root.as_path());
}
