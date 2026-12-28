use super::support_tests::*;
use super::*;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_watch_and_push::{
    HELD_LOCK_POLL_FIRST,
    HELD_LOCK_POLL_LARGEST_WITHOUT_WATCH,
    HELD_LOCK_POLL_LARGEST_WITH_WATCH,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks;
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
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

/// What:
///  The walk over the open batches keeps a later held commit behind an earlier one that waits for a lock on its own side reference,
///  and lands both in the order they were made once the lock goes.
/// Why:
///  Settling each held record alone lets the later commit land first,
///  and when both touch the same lines the earlier one then never lands.
#[test]
fn the_walk_over_open_batches_keeps_held_commits_in_order() {
    let (root, repo, context) = world("held-walk-order-kept");
    let _one: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let _two: Held = hold_a_commit(&context, repo.as_path(), 2, SECOND, HELD_TWO, "held two");
    let lock: PathBuf = repo
        .join(".git")
        .join(format!(
            "{}.lock",
            crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference(1)
        ));
    let file: std::fs::File = std::fs::File::create(lock.as_path())
        .expect("the earlier commit's own side reference lock");
    file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    let walk = |land_context: &crate::the_background_commit_helper::landing_commits::service_land_context::LandContext,
                repo_path: &std::path::Path| {
        let _reports = crate::the_background_commit_helper::settling_the_batches_an_earlier_service_left_open::service_server_land_group_the_batches_left_open::settle_open_batches(
            land_context,
            None,
            Some(repo_path.join(".git").as_path()),
        );
    };
    walk(&context, repo.as_path());
    assert_eq!(
        subjects(repo.as_path()),
        "base",
        "the later held commit does not pass the earlier one"
    );
    std::fs::remove_file(lock.as_path()).expect("the lock goes");
    walk(&context, repo.as_path());
    assert_eq!(
        subjects(repo.as_path()),
        "base\nheld one\nheld two",
        "both land in the order they were made"
    );
    remove(root.as_path());
}

/// What:
///  The walk over the open batches releases the push of every held commit it lands.
/// Why:
///  The command that made a held commit ended,
///  so only the settlement can make its push runnable;
///  left held,
///  the push waits for the next push of the branch.
#[test]
fn the_walk_over_open_batches_releases_the_push_of_a_commit_it_lands() {
    let (root, repo, context) = world("held-walk-release-push");
    let held: Held = hold_a_commit(&context, repo.as_path(), 1, FIRST, HELD_ONE, "held one");
    let (work_dir, push) = hold_push_of(&held);
    let _reports = crate::the_background_commit_helper::settling_the_batches_an_earlier_service_left_open::service_server_land_group_the_batches_left_open::settle_open_batches(
        &context,
        None,
        Some(repo.join(".git").as_path()),
    );
    assert_eq!(subjects(repo.as_path()), "base\nheld one");
    assert!(
        is_pending(work_dir.as_path(), &push),
        "the landed commit's held push is released so it runs"
    );
    remove(root.as_path());
}

/// What:
///  A service killed after the held record went and before the push was released
///  leaves the push held;
///  the next look releases it and wakes the service.
/// Why:
///  The branch holds the commit,
///  so the push owes it;
///  the record the settlement forgot must not be the only thing that could release it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// killAt('held-after-forget'); service.look(); service.look(); expect(isPending(push)).toBe(true)
/// ```
#[test]
fn a_push_left_held_after_the_record_went_is_released_by_the_next_look() {
    let (root, repo, context) = world("held-service-push-after-forget");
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
    assert!(waiting.has_waiting, "the held commit waits for the lock");
    hooks::set(
        "held-after-forget",
        std::rc::Rc::new(|| panic!("the service ended after forgetting the record")),
    );
    std::fs::remove_file(lock.as_path()).expect("the lock goes");
    let killed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return service.look(
            &context,
            None,
            Some(repo.join(".git").as_path()),
            &sender,
            &busy,
            &mut counted,
        );
    }));
    hooks::clear();
    assert!(
        killed.is_err(),
        "the look ended after the record was forgotten"
    );
    assert_eq!(
        subjects(repo.as_path()),
        "base\nheld one",
        "the held commit landed before the record went"
    );
    assert!(
        !crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::path_of(repo.join(".git").as_path(), held.seq).exists(),
        "the held record is gone"
    );
    assert!(
        !is_pending(work_dir.as_path(), &push),
        "the push record is still held after the kill"
    );
    let next: HeldWait = service.look(
        &context,
        None,
        Some(repo.join(".git").as_path()),
        &sender,
        &busy,
        &mut counted,
    );
    assert!(!next.has_held, "no held record stands now");
    assert!(
        is_pending(work_dir.as_path(), &push),
        "the next look releases the held push"
    );
    let queued: Wake = receiver
        .try_recv()
        .expect("the next look wakes the service for the released push");
    assert_eq!(queued.0, held.git_dir);
    remove(root.as_path());
}
