//! Controls for the mark of a merge installing in one worktree.

use super::*;
use super::super::merge_install_guard_waiting::{
    wait_for_an_install_before_the_round,
    wait_within,
};
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::Bail;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
use std::time::Instant;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::current_transaction_owner;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

/// An owner record for a process that runs,
/// which is this test.
fn live(transaction_id: &str) -> TransactionOwner {
    return current_transaction_owner(transaction_id, "2026-11-12T00:00:00.000Z")
        .expect("an owner record");
}

/// An owner record naming a process that is gone,
/// by this process's number with a birth identity no process has.
fn gone(transaction_id: &str) -> TransactionOwner {
    let mut owner: TransactionOwner =
        current_transaction_owner(transaction_id, "2026-11-12T00:00:00.000Z")
            .expect("an owner record");
    owner.owner_identity = String::from("linux:1");
    return owner;
}

/// The Git directory of a fixture:
/// the mark lives in a folder the wrapper makes beside the records.
fn git_dir(where_: &Path) -> PathBuf {
    std::fs::create_dir_all(where_.join(".git")).expect("a Git directory");
    return where_.join(".git");
}

/// What:
///  A command takes the mark,
///  and a second take names the process that holds it.
/// Why:
///   Two merges that arrive together must not both install:
/// the mark is one file,
/// taken with `O_EXCL`,
///  which one `open` decides.
#[test]
fn a_take_names_this_command_and_a_second_take_names_the_holder() {
    let root: PathBuf = fixture("merge-install-take");
    let git_dir: PathBuf = git_dir(root.as_path());
    let mine: TransactionOwner = live("11111111-0000-4000-8000-000000000001");
    let held: InstallGuard = match take_install_guard(git_dir.as_path(), &mine).expect("a take") {
        TakeOutcome::Took(found) => found,
        TakeOutcome::HeldBy(pid) => panic!("nothing held the worktree, and {pid} was named"),
    };
    assert!(held.path.exists());
    match take_install_guard(
        git_dir.as_path(),
        &live("22222222-0000-4000-8000-000000000002"),
    )
    .expect("a second take")
    {
        TakeOutcome::Took(_) => panic!("a second command took a mark another live merge holds"),
        TakeOutcome::HeldBy(pid) => assert_eq!(pid, i64::from(std::process::id())),
    }
    drop(held);
    assert!(
        !install_guard_path(git_dir.as_path()).exists(),
        "the mark goes when the command that took it ends"
    );
    assert!(matches!(
        take_install_guard(git_dir.as_path(), &mine).expect("a take after the first went"),
        TakeOutcome::Took(_)
    ));
    remove(root.as_path());
}

/// What:
///  A mark a killed merge left is taken,
///  because nothing runs behind it.
/// Why:
///   The mark's owner is the same owner record a merge's intent record carries,
/// so recovery's own liveness rule decides it;
///  a person is never asked to remove it.
#[test]
fn a_mark_a_dead_merge_left_is_taken_and_holds_nothing() {
    let root: PathBuf = fixture("merge-install-dead");
    let git_dir: PathBuf = git_dir(root.as_path());
    let path: PathBuf = install_guard_path(git_dir.as_path());
    std::fs::create_dir_all(path.parent().expect("a directory")).expect("the records directory");
    std::fs::write(
        path.as_path(),
        encode_transaction_owner(&gone("33333333-0000-4000-8000-000000000003")),
    )
    .expect("a dead merge's mark");
    assert!(
        a_dead_install_guard(git_dir.as_path()).expect("the question"),
        "the mark of a dead merge is one recovery must look at"
    );
    match take_install_guard(
        git_dir.as_path(),
        &live("44444444-0000-4000-8000-000000000004"),
    )
    .expect("a take")
    {
        TakeOutcome::Took(held) => assert_eq!(held.path, path),
        TakeOutcome::HeldBy(pid) => panic!("a dead merge's mark was read as live ({pid})"),
    }
    remove(root.as_path());
}

/// What:
///  A mark whose bytes are not an owner record refuses,
///  and stays where it is.
/// Why:
///   Guessing at it could let this command install beside a merge that still runs;
/// the words name the file,
///  and a person can remove it.
#[test]
fn a_malformed_mark_refuses_and_is_left_in_place() {
    let root: PathBuf = fixture("merge-install-malformed");
    let git_dir: PathBuf = git_dir(root.as_path());
    let path: PathBuf = install_guard_path(git_dir.as_path());
    std::fs::create_dir_all(path.parent().expect("a directory")).expect("the records directory");
    std::fs::write(path.as_path(), b"not a record\n").expect("a torn mark");
    let refused: RecoveryError = match take_install_guard(
        git_dir.as_path(),
        &live("55555555-0000-4000-8000-000000000005"),
    ) {
        Err(error) => error,
        Ok(_) => panic!("a torn mark was taken"),
    };
    assert!(refused.0.contains("malformed"), "{}", refused.0);
    assert!(
        refused.0.contains(path.to_string_lossy().as_ref()),
        "{}",
        refused.0
    );
    assert!(
        path.exists(),
        "the torn mark is kept for a person to look at"
    );
    assert!(
        a_dead_install_guard(git_dir.as_path()).is_err(),
        "the reader that decides whether recovery is needed refuses as well"
    );
    remove(root.as_path());
}

/// What:
///  Two commands read the same dead mark and find its owner gone;
///  the first clears it and publishes its own live mark,
///  and the second clear of the dead record it judged earlier leaves that live mark standing,
///  so the second take names the first merge and publishes no mark of its own.
/// Why:
///   A removal by path deletes whatever stands there by then:
///   the second clearer removed the first clearer's live mark and took one of its own,
///   which let two merges install at once.
///   The one control drives the three steps itself,
///   with no race and no wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dead = deadOwner(); plant(dead); expect(await deadOwnerHere()).toEqual(dead); expect(await deadOwnerHere()).toEqual(dead);
/// await clear(gitDir, dead); const held = await take(gitDir, first); await clear(gitDir, dead);
/// expect(await holder(gitDir)).toEqual(first); expect(await take(gitDir, second)).toEqual({ heldBy: pid });
/// ```
#[test]
fn a_second_clear_of_a_dead_mark_leaves_the_live_mark_the_first_published() {
    let root: PathBuf = fixture("merge-install-dead-clear-race");
    let git_dir: PathBuf = git_dir(root.as_path());
    let path: PathBuf = install_guard_path(git_dir.as_path());
    let dead: TransactionOwner = gone("88888888-0000-4000-8000-000000000008");
    let first: TransactionOwner = live("99999999-0000-4000-8000-000000000009");
    let second: TransactionOwner = live("aaaaaaaa-0000-4000-8000-00000000000a");
    std::fs::create_dir_all(path.parent().expect("a directory")).expect("the records directory");
    std::fs::write(path.as_path(), encode_transaction_owner(&dead)).expect("a dead merge's mark");
    // Step 1: both commands read the dead mark and find its owner gone.
    assert_eq!(
        dead_install_guard_owner(git_dir.as_path()).expect("first reading"),
        Some(dead.clone())
    );
    assert_eq!(
        dead_install_guard_owner(git_dir.as_path()).expect("second reading"),
        Some(dead.clone())
    );
    // Step 2: the first clears the dead mark and publishes its own live one.
    clear_install_guard(git_dir.as_path(), &dead).expect("the first clear");
    let held: InstallGuard =
        match take_install_guard(git_dir.as_path(), &first).expect("first take") {
            TakeOutcome::Took(found) => found,
            TakeOutcome::HeldBy(pid) => panic!("the first merge was held by process {pid}"),
        };
    // Step 3: the second clears the record it judged dead, which is now the first's live mark.
    clear_install_guard(git_dir.as_path(), &dead).expect("the second clear");
    assert_eq!(
        install_guard_holder(git_dir.as_path()).expect("the mark's holder"),
        Some(first.clone()),
        "the first merge's live mark stands where it was"
    );
    match take_install_guard(git_dir.as_path(), &second).expect("second take") {
        TakeOutcome::Took(_) => {
            panic!("a second merge took the mark while the first live one stood")
        }
        TakeOutcome::HeldBy(pid) => assert_eq!(pid, i64::from(std::process::id())),
    }
    let names: Vec<String> = std::fs::read_dir(path.parent().expect("the records directory"))
        .expect("the records directory")
        .flatten()
        .map(|entry| return entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        vec![String::from(INSTALL_GUARD_FILE_NAME)],
        "nothing stays under a clearing name"
    );
    drop(held);
    assert!(
        !path.exists(),
        "the first guard's drop removes its own mark"
    );
    remove(root.as_path());
}

/// What:
///  A wait with no merge installing is one look and no notice.
/// Why:
///   Every merge that is not contending pays this,
/// so it must cost no line and no pause.
#[test]
fn the_wait_returns_at_once_when_no_merge_installs() {
    let root: PathBuf = fixture("merge-install-free");
    let git_dir: PathBuf = git_dir(root.as_path());
    let mut said: Vec<u8> = Vec::new();
    let began: Instant = Instant::now();
    let waited: GuardWait = wait_within(
        git_dir.as_path(),
        Duration::from_secs(30),
        Cadence::standard(),
        &mut said,
    )
    .expect("the wait");
    assert_eq!(waited, GuardWait::Free);
    assert!(
        said.is_empty(),
        "nothing is said when there is nothing to wait for"
    );
    assert!(
        began.elapsed() < Duration::from_secs(5),
        "a free worktree is one look"
    );
    remove(root.as_path());
}

/// What:
///  A wait over a live merge says what it waits for and who holds it,
///  and ends at its ceiling.
/// Why:
///   The owner's rule for every wait is one line naming the blocker,
/// and the command must not hang on a merge that stopped for good.
#[test]
fn the_wait_names_the_holder_and_ends_at_its_ceiling() {
    let root: PathBuf = fixture("merge-install-ceiling");
    let git_dir: PathBuf = git_dir(root.as_path());
    let held: InstallGuard = match take_install_guard(
        git_dir.as_path(),
        &live("66666666-0000-4000-8000-000000000006"),
    )
    .expect("a take")
    {
        TakeOutcome::Took(found) => found,
        TakeOutcome::HeldBy(pid) => panic!("nothing held the worktree, and {pid} was named"),
    };
    let mut said: Vec<u8> = Vec::new();
    let waited: GuardWait = wait_within(
        git_dir.as_path(),
        Duration::from_millis(400),
        Cadence::from_interval(Duration::from_millis(50)),
        &mut said,
    )
    .expect("the wait");
    assert!(matches!(waited, GuardWait::StillHeld(_)), "{waited:?}");
    let text: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert!(text.contains("still waiting for the merge that"), "{text}");
    assert!(
        text.contains(format!("process {}", std::process::id()).as_str()),
        "the line names the holder: {text}"
    );
    assert!(
        text.contains("one merge installs in a worktree at a time"),
        "the line says what it waits for: {text}"
    );
    assert!(
        text.contains("saves itself on a ref of its own"),
        "the line says what becomes of this merge: {text}"
    );
    assert!(
        held.path.exists(),
        "the holder's mark is not a waiter's to remove"
    );
    drop(held);
    remove(root.as_path());
}

/// What:
///  A wait ends as soon as the mark goes,
///  which is what a merge that installed leaves.
/// Why:
///   The wait is what a second merge makes instead of installing,
/// so it must end on the release and not at a pause or the ceiling.
#[test]
fn the_wait_returns_as_soon_as_the_mark_goes() {
    let root: PathBuf = fixture("merge-install-released");
    let git_dir: PathBuf = git_dir(root.as_path());
    let path: PathBuf = install_guard_path(git_dir.as_path());
    let held: InstallGuard = match take_install_guard(
        git_dir.as_path(),
        &live("77777777-0000-4000-8000-000000000007"),
    )
    .expect("a take")
    {
        TakeOutcome::Took(found) => found,
        TakeOutcome::HeldBy(pid) => panic!("nothing held the worktree, and {pid} was named"),
    };
    let releaser: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        std::fs::remove_file(path.as_path()).expect("the holder's release");
    });
    let mut said: Vec<u8> = Vec::new();
    let waited: GuardWait = wait_within(
        git_dir.as_path(),
        Duration::from_secs(30),
        Cadence::standard(),
        &mut said,
    )
    .expect("the wait");
    releaser.join().expect("the release");
    assert!(
        matches!(waited, GuardWait::Released(_)),
        "the wait ends on the release, not at the ceiling: {waited:?}"
    );
    drop(held);
    remove(root.as_path());
}

/// What:
///  A round waits before it reads the branch,
///  and a release during that wait makes the round start again.
/// Why:
///  A merge that waited for another install must compute its merge on the branch that install left,
///  so the release is `Bail::Again` and not a round on the old head.
#[test]
fn a_release_during_the_rounds_wait_asks_for_another_round() {
    let root: PathBuf = fixture("merge-install-round-wait");
    let git_dir: PathBuf = git_dir(root.as_path());
    let held: InstallGuard = match take_install_guard(
        git_dir.as_path(),
        &live("88888888-0000-4000-8000-000000000008"),
    )
    .expect("a take")
    {
        TakeOutcome::Took(found) => found,
        TakeOutcome::HeldBy(pid) => panic!("nothing held the worktree, and {pid} was named"),
    };
    let path: PathBuf = install_guard_path(git_dir.as_path());
    let releaser: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        std::fs::remove_file(path.as_path()).expect("the holder's release");
    });
    let waited: Result<(), Bail> = wait_for_an_install_before_the_round(git_dir.as_path());
    releaser.join().expect("the release");
    match waited {
        Err(Bail::Again(reason)) => assert!(
            reason.contains("finished its install"),
            "the wait names what released it: {reason}"
        ),
        Ok(()) => panic!("a release during the wait did not send the round again"),
        Err(_) => panic!("a release during the wait was not another round"),
    }
    drop(held);
    remove(root.as_path());
}
