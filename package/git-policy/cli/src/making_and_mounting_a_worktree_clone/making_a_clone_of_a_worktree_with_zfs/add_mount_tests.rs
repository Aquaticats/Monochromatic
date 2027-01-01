//! Controls for the mount's read:
//!  a plain fixture holds no clone's mount,
//!  and the wait's name for its bound is the protocol's own.

use super::{
    MOUNT_WAIT,
    the_mount_at,
    wait_for_the_mount_with,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::whether_the_pool_or_the_root_half_still_works::{
    THE_WAIT_CEILING,
    TheRequestsLiveness,
};
use std::time::{
    Duration,
    Instant,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::PathBuf;

#[test]
fn a_plain_folder_shows_no_clone_mount() {
    let root: PathBuf = fixture("mount-none");
    assert_eq!(
        the_mount_at(root.as_path(), "tank/clones/topic")
            .expect("a plain folder reads as no mount"),
        None
    );
    remove(root.as_path());
}

#[test]
fn the_bound_is_the_protocol_s_provisional_deadline() {
    assert_eq!(MOUNT_WAIT, crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::mount_request_wait::PROVISIONAL_MOUNT_REQUEST_DEADLINE);
    assert!(
        MOUNT_WAIT.as_millis() > 0,
        "a wait of no time would never see the handler's mount"
    );
}

#[test]
fn a_mount_after_the_deadline_cannot_finish_the_add() {
    let root = fixture("an-add-that-never-saw-the-mount");
    let clone = "tank/clones/topic";
    let last = "the slot shows no mount";
    let message = super::the_missing_mount_at_the_deadline(&root, clone, last, MOUNT_WAIT);
    remove(&root);
    assert!(message.contains(clone), "{message}");
    assert!(message.contains(last), "{message}");
    assert!(
        message.contains("journalctl --boot --identifier=monochromatic-git-policy-cli _UID=0"),
        "{message}"
    );
    assert!(
        message.contains("journalctl --boot --unit=reconcile-git-worktree-clone-mounts.service"),
        "{message}"
    );
    assert!(
        message.contains("a later mount does not finish the add"),
        "{message}"
    );
    assert!(message.contains("zfs: unresolved-requests:"), "{message}");
    #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
    {
        assert!(message.contains("zfs-unanswered-requests"), "{message}");
        assert!(
            message.contains("the next Git command in this repository"),
            "{message}"
        );
        assert!(message.contains("running commit server"), "{message}");
    }
    #[cfg(not(all(target_os = "linux", feature = "zfs-lost-event-nudge")))]
    assert!(
        !message.contains("the next Git command in this repository"),
        "{message}"
    );
}

/// What:
///  A stand-in pool file and process tree holding one chosen sequence of write groups.
/// Why:
///  The add's wait reads the same question as the receipt wait,
///  and a control states the answer without a real pool.
fn a_pool_with_txgs(
    name: &str,
    txgs: &str,
) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let kstat: PathBuf = root.join("kstat");
    let pool: PathBuf = kstat.join("tank");
    let proc: PathBuf = root.join("proc");
    std::fs::create_dir_all(pool.as_path()).expect("the stand-in pool folder is made");
    std::fs::create_dir_all(proc.as_path()).expect("the stand-in proc folder is made");
    std::fs::write(proc.join("uptime"), "100.00 0.00\n").expect("the stand-in uptime is written");
    std::fs::write(pool.join("txgs"), txgs).expect("the stand-in txgs is written");
    return (root, kstat, proc);
}

/// The txgs of a pool with one group syncing for three seconds.
fn a_syncing_txgs() -> &'static str {
    return "txg birth state ndirty nread nwritten reads writes otime qtime wtime stime\n\
        1 96000000000 S 0 0 0 0 0 1000000000 0 0 0\n";
}

/// The txgs of a healthy pool:
/// one open group four seconds old and quick committed groups.
fn a_healthy_txgs() -> &'static str {
    return "txg birth state ndirty nread nwritten reads writes otime qtime wtime stime\n\
        1 80000000000 C 0 0 0 0 0 5000000000 0 0 5000000\n\
        2 96000000000 O 0 0 0 0 0 0 0 0 0\n";
}

/// A wait's progress callback that records nothing.
fn waiting_without_a_word(_: Duration) {}

/// What:
///  The add's wait goes on past its bound while the clone's pool writes one group slowly,
///  and ends once a healthy pool's groups are quick.
/// Why:
///  The owner's report found the pool's slow rounds outlasting the 30 s bound;
///  the add's own wait must not report a missing mount while the pool is still writing.
#[test]
fn a_slow_write_group_extends_the_add_mount_wait() {
    let (root, kstat, proc) = a_pool_with_txgs("add-mount-round-open", a_syncing_txgs());
    let slot: PathBuf = root.join("slot");
    std::fs::create_dir_all(slot.as_path()).expect("the slot is made");
    let txgs: PathBuf = kstat.join("tank").join("txgs");
    let closer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(250));
        std::fs::write(txgs.as_path(), a_healthy_txgs()).expect("the healthy txgs is written");
    });
    let liveness: TheRequestsLiveness<'_> = TheRequestsLiveness {
        kstat_root: kstat.as_path(),
        proc_root: proc.as_path(),
        root_half_program: "/nonexistent-root-half",
        pool: String::from("tank"),
        ceiling: THE_WAIT_CEILING,
    };
    let started: Instant = Instant::now();
    let refused = wait_for_the_mount_with(
        slot.as_path(),
        "tank/clones/topic",
        waiting_without_a_word,
        &liveness,
        Duration::from_millis(100),
    )
    .expect_err("the slot never shows a mount, so the wait ends");
    let waited: Duration = started.elapsed();
    closer.join().expect("the round closer finishes");
    remove(root.as_path());
    assert!(
        waited >= Duration::from_millis(200),
        "the wait ended at {waited:?}, before the slow group ended"
    );
    assert!(
        refused.contains("The pool is not writing slowly")
            && refused.contains("the root half is not running"),
        "{refused}"
    );
}

/// What:
///  A healthy pool and no root pass end the add's wait at its bound with both states named.
/// Why:
///  The timeout report says why waiting stopped rather than only that the slot showed no mount;
///  a healthy pool's open group stays open for four seconds and must not extend the wait.
#[test]
fn a_healthy_pool_ends_the_add_mount_wait_with_its_words() {
    let (root, kstat, proc) = a_pool_with_txgs("add-mount-round-dead", a_healthy_txgs());
    let slot: PathBuf = root.join("slot");
    std::fs::create_dir_all(slot.as_path()).expect("the slot is made");
    let liveness: TheRequestsLiveness<'_> = TheRequestsLiveness {
        kstat_root: kstat.as_path(),
        proc_root: proc.as_path(),
        root_half_program: "/nonexistent-root-half",
        pool: String::from("tank"),
        ceiling: THE_WAIT_CEILING,
    };
    let started: Instant = Instant::now();
    let refused = wait_for_the_mount_with(
        slot.as_path(),
        "tank/clones/topic",
        waiting_without_a_word,
        &liveness,
        Duration::from_millis(80),
    )
    .expect_err("the slot never shows a mount, so the wait ends");
    let waited: Duration = started.elapsed();
    remove(root.as_path());
    assert!(
        waited >= Duration::from_millis(80),
        "the wait ended at {waited:?}, before its bound"
    );
    assert!(
        refused.contains("The pool is not writing slowly")
            && refused.contains("the root half is not running"),
        "{refused}"
    );
    assert!(refused.contains("tank/clones/topic"), "{refused}");
}
