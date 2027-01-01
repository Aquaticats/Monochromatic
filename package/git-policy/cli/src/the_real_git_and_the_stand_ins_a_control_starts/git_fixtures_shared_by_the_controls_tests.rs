//! Controls for the unit-test fixtures:
//! where they live and that they go away however their test ends (issue 1809).

use super::*;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::{
    open_descriptors,
    set_soft_limit,
    TheDescriptorLimitThisProcessHad,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::QUIET_WINDOW;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::FIXTURE_ROOT_VARIABLE;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::restore_owner_access;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::settle_fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::system_temporary_directories;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::this_test_binary;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::runtime_directory_folders::room_a_runtime_name_needs;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::runtime_directory_folders::runtime_directory_parent;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::runtime_directory_folders::runtime_directory_under;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::STILL_WORKING_WINDOW;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::WAIT_LOOK_EVERY;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::WaitingFor;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until_for;
use std::path::PathBuf;
use std::process::Child;

/// A test thread that panics after creating a fixture leaves nothing behind.
#[test]
fn a_fixture_is_removed_when_its_test_thread_panics() {
    let (sender, receiver) = std::sync::mpsc::channel::<PathBuf>();
    let handle = std::thread::spawn(move || {
        let root: PathBuf = fixture("guard-panic");
        std::fs::write(root.join("file"), "content").expect("file");
        sender.send(root).expect("send the root");
        panic!("the test fails before it removes its fixture");
    });
    assert!(handle.join().is_err(), "the thread panics on purpose");
    let root: PathBuf = receiver.recv().expect("the root");
    assert!(!root.exists(), "{} was left behind", root.display());
}

/// A test thread that ends normally leaves nothing behind either,
/// with or without an explicit `remove`.
#[test]
fn a_fixture_is_removed_when_its_test_thread_ends() {
    let (sender, receiver) = std::sync::mpsc::channel::<PathBuf>();
    std::thread::spawn(move || {
        let kept: PathBuf = fixture("guard-ends");
        let removed: PathBuf = fixture("guard-removed");
        remove(removed.as_path());
        sender.send(kept).expect("send the root");
        sender.send(removed).expect("send the root");
    })
    .join()
    .expect("the thread ends normally");
    for root in receiver.try_iter() {
        assert!(!root.exists(), "{} was left behind", root.display());
    }
}

/// Settling keeps a tree on request,
/// removes it otherwise,
/// and accepts a tree that is already gone.
#[test]
fn settling_keeps_removes_and_accepts_a_tree_that_is_gone() {
    let root: PathBuf = fixture("settle");
    std::fs::write(root.join("file"), "content").expect("file");
    settle_fixture(root.as_path(), true);
    assert!(root.join("file").exists(), "a kept fixture stays");
    settle_fixture(root.as_path(), false);
    assert!(!root.exists(), "a settled fixture goes");
    settle_fixture(root.as_path(), false);
}

/// Fixtures are created beside the build output,
/// never in the system temporary directory,
/// and a run that moves the root keeps the moved root out of the system temporary directory too.
/// The root's last component is this process's own directory whichever root the run chose,
/// so the names under it that are not fixtures' own are the process's.
#[test]
fn the_fixture_root_is_not_the_system_temporary_directory() {
    let root: PathBuf = fixture_root();
    if let Some(requested) = std::env::var_os(FIXTURE_ROOT_VARIABLE) {
        assert_eq!(
            root.parent(),
            Some(std::path::Path::new(&requested)),
            "the selected fixture root must hold this process's fixtures"
        );
    } else {
        // The build output above `test-fixtures` is shared by every checkout that builds here, and a moved root cannot
        //  satisfy this assertion, which is why only this one is inside the arm without the variable.
        assert!(
            root.parent().is_some_and(|above| {
                return above.ends_with("test-fixtures");
            }),
            "{}",
            root.display()
        );
    }
    // The number may be followed by `-2` and so on, where an earlier process of this number left something.
    let own_name: String = format!("process-{}", std::process::id());
    assert!(
        root.file_name().is_some_and(|name| {
            let text: std::borrow::Cow<'_, str> = name.to_string_lossy();
            return text == own_name || text.starts_with(format!("{own_name}-").as_str());
        }),
        "{}",
        root.display()
    );
    // What the root resolves to, compared with each listed directory as what it resolves to: a root that is a link into a
    //  system temporary directory is in it, and so is a root named by a `TMPDIR` that is a link to it. The two shape
    //  assertions above stay on the path `fixture_root` returned, which is where the fixtures are made; a build output
    //  that is itself a link keeps its own answer here.
    let resolved: PathBuf = std::fs::canonicalize(&root).expect("the fixture root resolves");
    for directory in system_temporary_directories() {
        assert!(
            !resolved.starts_with(&directory),
            "{} is under the system temporary directory {}",
            resolved.display(),
            directory.display()
        );
    }
}

/// A process a test starts cannot write a core dump:
/// tests make services abort or kill them on purpose,
/// and every dump costs
///  the system's core-dump handler processor time and disk writes on a disk other sessions share (several hundred dumps of
///  `cli-git-service` from test runs on 2026-11-03).
/// The limit is the harness's,
/// set where fixtures are made;
/// the product sets none.
#[test]
fn a_process_a_test_starts_may_not_write_a_core_dump() {
    let _root: PathBuf = fixture("core-limit");
    let mut command: std::process::Command = std::process::Command::new("sh");
    command.args(["-c", "ulimit -c; ulimit -H -c"]);
    let output = output_of_within_bound(&mut command, PARENT_DEATH_PATIENCE).expect("sh runs");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout)
            .split_whitespace()
            .collect::<Vec<&str>>(),
        vec!["0", "0"]
    );
}

/// A wait whose event has already happened returns at once,
/// without looking at the run.
/// How long the call took cannot say that:
/// a thread the scheduler holds just before it makes a wait
///  that looked slow,
/// and one it holds just after a sleep makes one that slept look quick,
/// so the control reads the looks this thread took.
#[test]
fn a_wait_whose_event_has_happened_returns_at_once() {
    let before: u64 = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::run_progress::watchdog::looks_taken_by_this_thread();
    assert!(wait_until(&|| {
        return true;
    }));
    assert_eq!(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::run_progress::watchdog::looks_taken_by_this_thread(),
        before,
        "the wait looked at the run although its event had already happened"
    );
}

/// A wait whose event never happens and whose run shows nothing ends with the window,
/// and says it gave up because the run stopped moving.
#[test]
fn a_wait_gives_up_when_the_run_shows_nothing() {
    let window: std::time::Duration = std::time::Duration::from_millis(300);
    let began: std::time::Instant = std::time::Instant::now();
    let held: bool = wait_until_for(WaitingFor {
        window,
        done: &|| {
            return false;
        },
    });
    assert!(!held, "an event that never happened was reported as held");
    assert!(
        began.elapsed() >= window,
        "the wait ended before its window passed: {:?}",
        began.elapsed()
    );
}

/// How much of its window a wait is held for here:
/// two windows' worth of looks,
/// worked out from the window and the interval between looks.
/// Why:
///   The event is delivered by the wait's own predicate after this many looks,
/// so the control holds the worker working for longer than the window without depending on the clock:
/// a thread the scheduler holds only delays the looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const looksPastTheWindow = 2 * (windowMs / lookEveryMs);
/// ```
fn looks_past_the_window(window: std::time::Duration) -> usize {
    let per_window: u128 = window.as_millis() / WAIT_LOOK_EVERY.as_millis();
    return usize::try_from(per_window * 2).expect("a window that fits a count of looks");
}

/// A wait outlives many windows while the run keeps working,
/// so a slow event is waited for however long it takes.
/// The worker stops only once the wait has looked at the run for two of its windows,
/// which is what the predicate counts:
/// the control cannot pass with a worker that finished before the wait began.
#[test]
fn a_wait_outlives_its_window_while_the_run_keeps_working() {
    let window: std::time::Duration = std::time::Duration::from_millis(200);
    let working: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let still_working: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::clone(&working);
    let worker = std::thread::spawn(move || {
        use std::io::Write as _;
        let mut sink: std::fs::File = std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/null")
            .expect("a sink");
        while still_working.load(std::sync::atomic::Ordering::SeqCst) {
            sink.write_all(&[b'x'; 4096]).expect("a write");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    });
    let looks: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let held_for: usize = looks_past_the_window(window);
    let stop_after = std::sync::atomic::AtomicBool::new(false);
    let began: std::time::Instant = std::time::Instant::now();
    let held: bool = wait_until_for(WaitingFor {
        window,
        done: &|| {
            if looks.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1 >= held_for {
                stop_after.store(true, std::sync::atomic::Ordering::SeqCst);
                working.store(false, std::sync::atomic::Ordering::SeqCst);
            }
            return stop_after.load(std::sync::atomic::Ordering::SeqCst);
        },
    });
    working.store(false, std::sync::atomic::Ordering::SeqCst);
    worker.join().expect("the worker ends");
    assert!(held, "an event the working run delivered was given up on");
    assert!(
        began.elapsed() >= window,
        "the wait ended inside its window: {:?}",
        began.elapsed()
    );
}

/// How long a control waits for two of its waits to give up before it fails the control.
/// Why:
///   A wait the run keeps alive never ends on its own,
/// so the control needs a bound of its own to report the finding instead of leaving its threads behind.
const GIVE_UP_PATIENCE: std::time::Duration = std::time::Duration::from_secs(30);

/// How many waits the control below starts at once.
const WAITS: usize = 2;

/// Two waits for events that never happen end with their own windows:
/// neither takes the other's readings of the run for the run's work.
#[test]
fn two_waits_do_not_keep_each_other_alive() {
    let window: std::time::Duration = std::time::Duration::from_millis(300);
    let stop: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (told, heard) = std::sync::mpsc::channel::<bool>();
    let mut waits: Vec<std::thread::JoinHandle<()>> = Vec::new();
    for _ in 0..WAITS {
        let given_up: std::sync::Arc<std::sync::atomic::AtomicBool> = std::sync::Arc::clone(&stop);
        let tell = told.clone();
        waits.push(std::thread::spawn(move || {
            let held: bool = wait_until_for(WaitingFor {
                window,
                done: &|| {
                    return given_up.load(std::sync::atomic::Ordering::SeqCst);
                },
            });
            let _sent = tell.send(held);
        }));
    }
    drop(told);
    let began: std::time::Instant = std::time::Instant::now();
    let mut answers: Vec<bool> = Vec::new();
    while answers.len() < WAITS && began.elapsed() < GIVE_UP_PATIENCE {
        if let Ok(held) = heard.recv_timeout(WAIT_LOOK_EVERY) {
            answers.push(held);
        }
    }
    // Ends a wait that the run kept alive, so the control reports its finding rather than leaving its threads behind.
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    for wait in waits {
        wait.join().expect("the waiting thread ends");
    }
    assert_eq!(
        answers,
        vec![false; WAITS],
        "{WAITS} waits for events that never happen kept each other alive for {:?} by counting each other's readings as the run's work",
        began.elapsed()
    );
}

/// The window a control's wait uses is shorter than the watchdog's,
/// so a control reports why it gave up before the run is ended.
#[test]
fn the_controls_window_is_below_the_watchdogs() {
    assert!(
        STILL_WORKING_WINDOW < QUIET_WINDOW,
        "{STILL_WORKING_WINDOW:?} is not below {QUIET_WINDOW:?}"
    );
}

/// What:
///  A wait whose own predicate does the work the event is made of is waited for,
///  and the watchdog still sees that work.
/// Why:
///   The registration that keeps a waiter's `/proc` reads from counting as work must not hide the work the predicate
/// itself does:
/// the controls that make a retry or a round inside the predicate do real disk work on the waiting thread,
/// and a registration that covered the predicate would hide the very `D` state and bytes `run_progress` reads as work.
/// This one writes 64 KiB at every call and delivers its event on the eighth,
/// which is several windows of a 300 ms window later,
/// so a wait that hid the writes gives up and a wait that sees them does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = waitUntilFor({ window: 300, done: () => { write(64 * 1024); sleep(40); return ++calls >= 8 } });
/// ```
#[test]
fn a_wait_whose_predicate_works_is_not_abandoned() {
    let window: std::time::Duration = std::time::Duration::from_millis(300);
    // The event is delivered after twice as many calls as a window holds looks, each of them doing real work on this thread.
    let calls_to_deliver: usize = 8;
    let calls: std::cell::Cell<usize> = std::cell::Cell::new(0);
    let began: std::time::Instant = std::time::Instant::now();
    let held: bool = wait_until_for(WaitingFor {
        window,
        done: &|| {
            use std::io::Write as _;
            let mut sink: std::fs::File = std::fs::OpenOptions::new()
                .write(true)
                .open("/dev/null")
                .expect("a sink");
            sink.write_all(&[b'w'; 64 * 1024])
                .expect("a write of the predicate's own");
            std::thread::sleep(std::time::Duration::from_millis(40));
            calls.set(calls.get() + 1);
            return calls.get() >= calls_to_deliver;
        },
    });
    assert!(
        held,
        "the wait gave up although its predicate was doing the work the event is made of"
    );
    assert!(
        calls.get() >= calls_to_deliver,
        "the event was delivered: {} calls",
        calls.get()
    );
    assert!(
        began.elapsed() >= window,
        "the event came later than the window: {:?}",
        began.elapsed()
    );
}

/// What:
///  A directory this user may not write inside a fixture does not outlive the test that made it,
///  whether the test returns or panics.
/// Why:
///   Issue 6282:
/// the fixtures of `rollback-read-only`,
/// `remove-old-read-only`,
/// `migrate-unreadable-dir` and `sync-unreadable-dir` stayed in the build tree of this package,
/// and a build-tree sweeper could not delete the trees they sat in.
/// A teardown that gives the permission back before it removes the tree is what the fix is,
/// so this control ends both ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a closed fixture directory goes when its test ends', ...)
/// ```
#[cfg(unix)]
#[test]
fn a_closed_fixture_directory_goes_when_its_test_returns_or_panics() {
    use std::os::unix::fs::PermissionsExt as _;
    let (sender, receiver) = std::sync::mpsc::channel::<PathBuf>();
    let handle = std::thread::spawn(move || {
        let root: PathBuf = fixture("closed-returning");
        let closed: PathBuf = root.join("checkout/ignored/closed");
        std::fs::create_dir_all(closed.join("inner")).expect("closed directories");
        std::fs::write(closed.join("inner").join("file"), "content").expect("file");
        std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o555)).expect("mode");
        std::fs::set_permissions(closed.join("inner"), std::fs::Permissions::from_mode(0o500))
            .expect("mode");
        sender.send(root).expect("send the root");
        panic!("the test fails with a read-only directory in its fixture");
    });
    assert!(handle.join().is_err(), "the thread panics on purpose");
    let root: PathBuf = receiver.recv().expect("the root");
    assert!(!root.exists(), "{} was left behind", root.display());
}

/// A fixture whose directories are closed to this user is removed by the teardown,
/// at every mode and depth the wrapper's controls use.
#[cfg(unix)]
#[test]
fn the_teardown_gives_the_owner_back_the_permission_and_removes_the_tree() {
    use std::os::unix::fs::PermissionsExt as _;
    let root: PathBuf = fixture("closed-modes");
    for (name, mode) in [
        ("searchable", 0o500),
        ("readable", 0o555),
        ("closed", 0o000),
    ] {
        let directory: PathBuf = root.join(name).join("below");
        std::fs::create_dir_all(&directory).expect("directory");
        std::fs::write(directory.join("file"), "content").expect("file");
        std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(mode)).expect("mode");
    }
    settle_fixture(root.as_path(), false);
    assert!(!root.exists(), "{} was left behind", root.display());
}

/// Giving the permission back changes the owner's three bits and nothing else,
/// and never follows a symbolic link out of the tree.
#[cfg(unix)]
#[test]
fn restoring_the_owner_access_keeps_group_and_other_bits_and_leaves_a_link_s_target_alone() {
    use std::os::unix::fs::PermissionsExt as _;
    let root: PathBuf = fixture("closed-bits");
    // Another fixture, so it is outside the tree whose directories are given their permission back.
    let outside: PathBuf = fixture("closed-bits-outside");
    std::fs::create_dir_all(&outside).expect("outside");
    std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o500)).expect("mode");
    let inside: PathBuf = root.join("inside");
    std::fs::create_dir_all(&inside).expect("inside");
    std::fs::set_permissions(&inside, std::fs::Permissions::from_mode(0o540)).expect("mode");
    std::os::unix::fs::symlink(&outside, root.join("to-outside")).expect("link");
    restore_owner_access(root.as_path());
    assert_eq!(
        std::fs::metadata(&inside)
            .expect("inside")
            .permissions()
            .mode()
            & 0o7777,
        0o740,
        "only this user's read, write and search were added"
    );
    assert_eq!(
        std::fs::metadata(&outside)
            .expect("outside")
            .permissions()
            .mode()
            & 0o7777,
        0o500,
        "a directory outside the tree a link names keeps its mode"
    );
}

/// What:
///  The folder a runtime directory stands in is the longest place this account offers that stays inside the room a
///  control asks for:
/// a limit of exactly its own length keeps that very place,
/// byte for byte,
/// and a limit one byte under it moves the folder to a shorter place.
/// Why:
///   A runtime directory of a fixed length leaves whatever is past its folder for its name,
/// and how much that is depends on this account and this process:
/// the gate's container leaves seven bytes under `$HOME/temp/agent` where eight were needed,
/// so the control that failed there passed here.
/// A folder chosen once and never shortened is that difference,
/// so the shortening is what this holds,
/// and the place that fits its limit to the byte is the half a `>` where `>=` belongs would refuse.
#[test]
fn the_folder_of_a_runtime_directory_is_shortened_until_the_room_a_name_needs_is_there() {
    let prefix: &str = "zc";
    let longest_place: PathBuf = runtime_directory_parent(prefix, usize::MAX);
    assert!(
        longest_place.is_dir(),
        "the longest place is made: {}",
        longest_place.display()
    );
    let room_it_takes: usize = longest_place.as_os_str().len();
    let exact: PathBuf = runtime_directory_parent(prefix, room_it_takes);
    assert_eq!(
        exact.as_os_str(),
        longest_place.as_os_str(),
        "a limit of {room_it_takes} bytes keeps {}, the folder that fills it to the byte",
        longest_place.display()
    );
    let one_byte_less: usize = room_it_takes - 1;
    let shorter: PathBuf = runtime_directory_parent(prefix, one_byte_less);
    assert!(
        shorter.is_dir(),
        "the shorter place is made: {}",
        shorter.display()
    );
    assert!(
        shorter.as_os_str().len() < room_it_takes,
        "one byte less of room than {} has moves the runtime directory to {}, which is not shorter",
        longest_place.display(),
        shorter.display()
    );
    // The folder it makes stays inside the room it is asked for, which is the contract both calls rest on: the first
    // fills its limit to the byte, and the second is held against its own limit here.
    assert_eq!(
        exact.as_os_str().len(),
        room_it_takes,
        "the folder that fits a limit of {room_it_takes} bytes is that long"
    );
    assert!(
        shorter.as_os_str().len() <= one_byte_less,
        "a limit of {one_byte_less} bytes is met by {}, which is {} bytes",
        shorter.display(),
        shorter.as_os_str().len()
    );
    for place in [&longest_place, &shorter] {
        std::fs::remove_dir(place.as_path()).expect("the place this control made");
    }
}

/// What:
///  A runtime directory is named for its tag where the room holds the tag and for a digest of it where it does not,
///  and it stands in the folder it was given.
/// Why:
///   The name is what the fixed length is spent on,
/// and a name shorter or longer than the room would put the directory off the boundary the controls are about:
/// a control of the longest runtime directory a socket path carries would pass a byte early or fail a byte late.
/// The two sides are read by the bytes each name is made of,
/// never by a length the two can share:
/// a tag that fills the room exactly is the tag's own bytes,
/// and one byte less of room is the leading bytes of its digest.
#[test]
fn a_runtime_directory_is_named_for_its_tag_or_for_a_digest_of_it() {
    let parent: PathBuf = runtime_directory_parent("zd", usize::MAX);
    // A tag longer than a digest, so the room can be the tag's own length and, one byte under it, the digest's.
    let tag: &str = "at-the-longest";
    for (room, the_room_holds_the_tag) in [
        (tag.len(), true),
        (tag.len() - 1, false),
        (room_a_runtime_name_needs(tag), false),
    ] {
        let length: usize = parent.as_os_str().len() + 1 + room;
        let runtime: PathBuf = runtime_directory_under(parent.as_path(), length, tag);
        assert_eq!(
            runtime.as_os_str().len(),
            length,
            "the directory is exactly as long as the control asks"
        );
        assert_eq!(
            runtime.parent(),
            Some(parent.as_path()),
            "the directory stands in the folder it was given"
        );
        let name: &OsStr = runtime.file_name().expect("a runtime directory has a name");
        assert_eq!(
            name.len(),
            room,
            "the name fills the room the folder was asked for: {}",
            runtime.display()
        );
        if the_room_holds_the_tag {
            assert_eq!(
                name,
                OsStr::new(tag),
                "a room of {room} bytes holds the tag, so the name is the tag's own bytes"
            );
        } else {
            let digest: String =
                crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::digest_of_bytes(
                    tag.as_bytes(),
                );
            assert_eq!(
                name.to_string_lossy().into_owned(),
                String::from(
                    digest
                        .get(..room)
                        .expect("the digest is longer than the room")
                ),
                "a room of {room} bytes does not hold the tag, so the name is the leading bytes of its digest"
            );
            assert_ne!(
                name,
                OsStr::new(tag),
                "a room that does not hold the tag does not name the directory for it"
            );
        }
    }
    std::fs::remove_dir_all(parent.as_path()).expect("the folder this control made");
}

/// What:
///  A runtime directory whose name has less room than the name needs is refused,
/// naming the folder and the room.
/// Why:
///   The alternative is a control that builds a name the length cannot hold,
/// which is what a truncated digest or a padded tag would be:
/// a directory off the boundary proves nothing about the boundary,
/// so the refusal has to be the answer rather than a name of the wrong length.
#[test]
#[should_panic(expected = "too little to name a control")]
fn a_runtime_directory_with_no_room_for_its_name_is_refused() {
    let parent: PathBuf = runtime_directory_parent("ze", usize::MAX);
    let tag: &str = "longest";
    let room: usize = room_a_runtime_name_needs(tag) - 1;
    let _runtime: PathBuf =
        runtime_directory_under(parent.as_path(), parent.as_os_str().len() + 1 + room, tag);
}

/// What:
///  A room no place this account offers can give is refused,
/// naming how much room was needed and every place tried.
/// Why:
///   The refusal is what a person reads when a control cannot run where they are,
/// and it has to say what to change rather than fail as a name that does not fit its own length.
#[test]
#[should_panic(
    expected = "no folder this account offers leaves room for a runtime directory's name"
)]
fn a_folder_with_room_for_no_runtime_directory_name_is_refused_naming_every_place() {
    // The shortest path a folder could have is the root, so nothing this account offers is this short.
    let no_place_is_this_short: usize = Path::new("/").as_os_str().len();
    let _parent: PathBuf = runtime_directory_parent("zn", no_place_is_this_short);
}

/// What:
///  The folder a runtime directory was to stand in goes away when the test thread that made it ends,
///  in the longest place this account offers and in the shorter one a tighter room moves it to.
/// Why:
///   The helper picks the folder from places this machine shares with other tests and with people,
/// and the room a name needs decides which of them it picks:
/// with a home directory of two hundred bytes the shortest is the session's runtime directory.
/// Before this control,
/// nineteen passing controls left `/r/temp/agent/ze1000007`,
/// `pr1000028` and `sa1000013` behind,
/// and the same under `$HOME/temp` and under `$XDG_RUNTIME_DIR`,
/// so a passing control littered a place it shares and a later run could meet what it left.
/// The folder is the owner of everything the helper puts in it,
/// which is why the thread that made it is what this control holds to.
#[test]
fn the_folder_a_runtime_directory_stands_in_goes_when_its_test_thread_ends() {
    let (sender, receiver) = std::sync::mpsc::channel::<Vec<PathBuf>>();
    std::thread::spawn(move || {
        let mut made: Vec<PathBuf> = Vec::new();
        let longest: PathBuf = runtime_directory_parent("zg", usize::MAX);
        made.push(longest.clone());
        // One byte less of room than the longest place takes moves the folder to the next place this account offers.
        made.push(runtime_directory_parent(
            "zg",
            longest.as_os_str().len() - 1,
        ));
        sender.send(made).expect("the folders this thread made");
    })
    .join()
    .expect("the thread ends");
    for folder in receiver.try_iter().flatten() {
        assert!(
            !folder.exists(),
            "{} was left behind in a place this machine shares",
            folder.display()
        );
    }
}

//region A descriptor limit is lowered in a child of the control's own, and nowhere else (issue 6492)

/// What:
///  A control that lowers the soft descriptor limit in the process the run holds is refused,
///  and the limit it would have lowered stays exactly as it was.
/// Why:
///   The limit belongs to the whole process,
///  and `cargo test` runs a crate's tests as threads of one process,
///  so lowering it here fails every other test of the run with `EMFILE` on its next open (issue 6492);
///  the refusal names the child helper to start instead,
///  so a control that forgot the child fails every time it runs and not now and then.
///  A control that removes the refusal makes this one fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = getrlimit('nofile'); const caught = callCatchingPanics(room, setSoftLimit);
/// expect(whatThePanicSaid(caught)).toContain('started_this_test_in_a_child');
/// expect(getrlimit('nofile')).toEqual(before);
/// ```
#[test]
fn lowering_the_soft_limit_outside_a_child_of_the_controls_own_is_refused() {
    let before: rustix::process::Rlimit =
        rustix::process::getrlimit(rustix::process::Resource::Nofile);
    // The room a child would leave itself, which must never reach this process.
    let room: u64 = u64::try_from(open_descriptors()).expect("a count of descriptors") + 1;
    let caught: std::thread::Result<TheDescriptorLimitThisProcessHad> =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::call_catching_panics::call_catching_panics(room, set_soft_limit);
    // What:     `expect_err` takes the panic out of the `Result` and answers it; a limit that came back instead means
    //           the refusal is gone.
    // Why:      the words of the refusal are the whole point: they name the helper that lowers the limit safely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const payload = expectedError(caught);
    // ```
    let said: String = what_a_panic_said(caught.expect_err(
        "the soft descriptor limit is refused in the process the run holds other tests in",
    ));
    assert!(
        said.contains("started_this_test_in_a_child"),
        "the refusal names the child helper to start instead: {said}"
    );
    assert_eq!(
        rustix::process::getrlimit(rustix::process::Resource::Nofile),
        before,
        "the refusal lowered nothing"
    );
}

/// What:
///  The words a caught panic carries,
///  which is the literal `panic!` was given or the `String` of one it was given formatting arguments for.
/// Why:
///  `assert!` with a literal and no arguments panics with a `&str`,
///  so reading only a `String` would read a refusal that said nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAPanicSaid(payload: unknown): string { return typeof payload === 'string' ? payload : String(payload ?? ''); }
/// ```
fn what_a_panic_said(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(literal) = payload.downcast_ref::<&str>() {
        return String::from(*literal);
    }
    if let Some(owned) = payload.downcast_ref::<String>() {
        return owned.clone();
    }
    return String::new();
}

//endregion

//region A child of a test dies with the process that started it (the debt audit of 2026-11-25, item 5)

/// The variable that makes a run of this test the process whose child must die with it,
/// carrying the fixture directory.
const PARENT_DEATH_CHILD: &str = "CLI_GIT_TEST_SUPPORT_PARENT_DEATH_CHILD";

/// The variable that makes a run of this test the child of that process,
/// which is the one that must not outlive it.
const PARENT_DEATH_GRANDCHILD: &str = "CLI_GIT_TEST_SUPPORT_PARENT_DEATH_GRANDCHILD";

/// How long a waiting process here runs if nothing ends it,
/// far past the control.
const WAITING_PATIENCE: std::time::Duration = std::time::Duration::from_secs(600);

/// How long a wait here may take before the control fails,
/// so a child that never dies is a failure and not a hung run.
const PARENT_DEATH_PATIENCE: std::time::Duration = std::time::Duration::from_secs(60);

/// What:
///  Start this test binary on one of this control's two waiting modes.
/// Why:
///  Both the process that is killed and the child that must go with it are this test binary,
///  which is the shape a control's helper takes,
///  and it needs two variables so each level knows which one it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = spawnOwned(binary, ['--exact', thisTest], { env: { VARIABLE: root } })
/// ```
fn spawn_a_waiting_process(
    variable: &str,
    root: &std::path::Path,
) -> Child {
    // The waiting process answers nothing the parent reads: it records its own child through the fixture directory.
    let environment: [(&str, &std::ffi::OsStr); 1] = [(variable, root.as_os_str())];
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::started(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: "the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::tests::a_child_dies_with_the_test_process_that_started_it",
            environment: environment.as_slice(),
            standard_output: std::process::Stdio::null(),
            standard_error: std::process::Stdio::null(),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
}

/// Whether a process number still names a running process:
/// one that is gone,
/// or one that has ended and only waits to be collected,
/// is not running.
fn running(pid: i32) -> bool {
    let stat: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    // The state is the third field, after the number and the name the parentheses hold; `Z` is a process that has ended,
    //  and `X` one the kernel is taking down.
    let state: &str = stat
        .rsplit_once(") ")
        .map_or("", |(_name, rest)| return rest)
        .split(' ')
        .next()
        .unwrap_or("");
    return !matches!(state, "" | "Z" | "X");
}

/// What:
///  A child a test started through `spawn_owned` goes when the process that started it is killed outright,
///  which no guard of that process can arrange.
/// Why:
///   `ThreadFixtures::drop` is a guard,
///  and `SIGKILL`,
///  or `run_progress`'s `abort` when the run stops moving,
///  runs no guard at all;
///  the child then outlives the run it was started for,
///  which is the leak the gate reported for the forced-removal fixtures (issue 6471 and the debt audit of 2026-11-25).
///  The kernel's parent-death signal is the one thing that still runs,
///  so this control ends the middle process with `SIGKILL` and requires its child to be gone.
///  The child leads a process group of its own,
///  so nothing but that signal can end it here,
///  and a control that only worked through the group kill would fail this.
///  The child runs this test binary,
///  which carries no security module's profile on this machine and keeps the signal;
///  a stand-in whose `exec` enters a profile keeps none,
///  and the group kill is the only thing that ends it then
///  (the part "Why a profiled child keeps no parent-death signal" of
///  `doc/troubleshooting/git-policy-cli-unit-test-watchdog-judges-progress.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const middle = spawnOwned(binary, [helperTest]); const child = await readPid(middle);
/// process.kill(middle.pid, 'SIGKILL'); expect(await waitGone(child)).toBe(true)
/// ```
#[test]
fn a_child_dies_with_the_test_process_that_started_it() {
    if monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::helper_process_test_support::helper_directory(PARENT_DEATH_GRANDCHILD)
        .is_some()
    {
        // The child whose death is the assertion: it waits, and nothing but the kernel may end it.
        std::thread::sleep(WAITING_PATIENCE);
        return;
    }
    if let Some(directory) =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::helper_process_test_support::helper_directory(PARENT_DEATH_CHILD)
    {
        let environment: [(&str, &std::ffi::OsStr); 1] =
            [(PARENT_DEATH_GRANDCHILD, directory.as_os_str())];
        // The middle is killed outright, so this child is never waited on: the control is that it goes without one.
        #[allow(
            clippy::zombie_processes,
            reason = "the control ends the middle with SIGKILL, so its child is never reaped by it"
        )]
        let child: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::started(
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
                exact_test: "the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::tests::a_child_dies_with_the_test_process_that_started_it",
                environment: environment.as_slice(),
                standard_output: std::process::Stdio::null(),
                standard_error: std::process::Stdio::null(),
                ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
            },
        );
        std::fs::write(directory.join("child"), child.id().to_string())
            .expect("the child's number");
        std::thread::sleep(WAITING_PATIENCE);
        return;
    }
    let root: PathBuf = fixture("parent-death");
    let mut middle: Child = spawn_a_waiting_process(PARENT_DEATH_CHILD, &root);
    let recorded: PathBuf = root.join("child");
    let begun: std::time::Instant = std::time::Instant::now();
    while !recorded.exists() {
        assert!(
            begun.elapsed() < PARENT_DEATH_PATIENCE,
            "the middle process never recorded its child's number"
        );
        assert!(
            middle.try_wait().expect("the middle's status").is_none(),
            "the middle ended before it recorded its child"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let number: i32 = std::fs::read_to_string(recorded.as_path())
        .expect("the child's number")
        .trim()
        .parse()
        .expect("a process number");
    assert!(
        running(number),
        "the child runs before the middle is killed"
    );
    // SAFETY: `kill` takes a process number and a signal and reads no memory; this is the middle process this control started.
    let killed: libc::c_int = unsafe {
        libc::kill(
            libc::pid_t::try_from(middle.id()).expect("a middle pid fits"),
            libc::SIGKILL,
        )
    };
    assert_eq!(killed, 0, "the middle is killed");
    let _status: std::io::Result<std::process::ExitStatus> =
        wait_within(middle, PARENT_DEATH_PATIENCE);
    let watched_from: std::time::Instant = std::time::Instant::now();
    while running(number) {
        assert!(
            watched_from.elapsed() < PARENT_DEATH_PATIENCE,
            "the child {number} outlived the process that started it"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    remove(root.as_path());
}

/// What:
///  A removal that gives up says the fixture's path and every name it still holds,
///  each with what it is,
///  so the writer that put one there is named by the failure itself.
/// Why:
///   Issue 6568's failure said that a directory was not empty and named no entry,
///  so the writer took a round of measurement to find;
///  a control cannot be asked to keep its fixtures after a failure,
///  so the failure has to carry the names.
#[test]
fn a_refused_removal_names_what_the_fixture_still_holds() {
    let root: PathBuf = fixture("refused-removal-names");
    let held: PathBuf = root.join("held");
    std::fs::create_dir(held.as_path()).expect("a folder the removal was given");
    std::fs::write(held.join("a-record-left-behind"), "content").expect("a file");
    // A removal of a path that is not a folder refuses at once, whatever writes it, so this control costs no wait.
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        remove(held.join("a-record-left-behind").as_path());
    }));
    let failure: Box<dyn std::any::Any + Send> =
        refused.expect_err("a removal of a file is not a removal of a fixture");
    let words: String = match failure.downcast_ref::<String>() {
        Some(text) => text.clone(),
        None => panic!("the failure carries words"),
    };
    assert!(
        words.starts_with("remove only the fixture: "),
        "the failure says what was asked of it: {words}"
    );
    assert!(words.contains("still holds"), "{words}");
    assert!(
        words.contains("(file)"),
        "the name left behind is said with what it is: {words}"
    );
    assert!(
        words.contains("a-record-left-behind"),
        "the name left behind is in the failure: {words}"
    );
    remove(root.as_path());
}

/// What:
///  The report of a fixture that still holds something names every entry,
///  with its kind and where it is,
///  and cuts a long list at its own bound rather than bury the first line.
/// Why:
///   The report is what a person reads when a teardown fails,
///  and a folder's own name alone does not say whether a writer made a folder or a record,
///  nor how deep it sits.
#[cfg(unix)]
#[test]
fn the_report_of_a_fixture_names_every_entry_with_what_it_is() {
    let root: PathBuf = fixture("report-of-a-fixture");
    std::fs::create_dir(root.join("a-folder").as_path()).expect("folder");
    std::fs::write(root.join("a-folder/a-nested-file"), "content").expect("file");
    std::fs::write(root.join("a-file"), "content").expect("file");
    std::os::unix::fs::symlink("a-file", root.join("a-link")).expect("link");
    for number in 0..41 {
        std::fs::write(root.join(format!("many-{number}")), "").expect("file");
    }
    let report: String =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::what_the_fixture_still_holds(
            root.as_path(),
        );
    assert!(report.contains("a-file (file)"), "{report}");
    assert!(report.contains("a-folder (directory)"), "{report}");
    assert!(report.contains("a-folder/a-nested-file (file)"), "{report}");
    assert!(report.contains("a-link (link)"), "{report}");
    assert!(
        report.ends_with(", and 5 more"),
        "a list past the bound says how many it left out: {report}"
    );
    remove(root.as_path());
}

//endregion

//region Why `/bin/sleep` outlived the parent-death signal here (the measurement of 2026-11-25, taken again)

// What:     `use` brings names from another module into this one; `OsStr` is borrowed operating-system text of raw
//           bytes, whose owned sibling is `OsString` and whose UTF-8 sibling is `str`.
// Why:      an environment value is bytes rather than text, so the requests below name it by `OsStr`.
//           `Path` is a borrowed path (siblings: `PathBuf`, owned, and `OsStr`, which is not a path); `Duration` is a
//           span and `Instant` a moment on the monotonic clock.
//
// In TS you'd write (pseudocode):
// ```ts
// import { OsStr, Path, Duration, Instant } from 'std';
// ```
use std::ffi::OsStr;
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// What:
///  `PDEATH_PROBE_TEST` is the module path libtest answers to for this probe,
///  which every run of this probe starts of this test binary is given.
///  Its sibling a reader might expect is `module_path!()`,
///  which names the crate's own first segment and so matches nothing under `--exact`.
/// Why:
///  The middle of each arm is this test binary running this one test,
///  so the probe needs that test's name as libtest prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST = 'the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::tests::measure_which_child_keeps_the_parent_death_signal';
/// ```
const PDEATH_PROBE_TEST: &str = "the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::tests::measure_which_child_keeps_the_parent_death_signal";

/// What:
///  The name of the variable that says what a run of this probe is:
///  `middle` for the process that starts one arm's child,
///  or `waits` for the child of the arm that runs this test binary.
/// Why:
///  The middle is this test binary re-started on this one test,
///  so a variable is the only thing that tells the roles apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROLE_VARIABLE = 'CLI_GIT_TEST_SUPPORT_PDEATH_PROBE_ROLE';
/// ```
const PDEATH_PROBE_ROLE: &str = "CLI_GIT_TEST_SUPPORT_PDEATH_PROBE_ROLE";

/// What:
///  The name of the variable that says which arm a middle process runs.
/// Why:
///  Every middle starts the same way and differs only in the program it starts,
///  so the arm's name is what each middle is told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_VARIABLE = 'CLI_GIT_TEST_SUPPORT_PDEATH_PROBE_ARM';
/// ```
const PDEATH_PROBE_ARM: &str = "CLI_GIT_TEST_SUPPORT_PDEATH_PROBE_ARM";

/// What:
///  The name of the variable that carries the fixture folder an arm's child writes its number into,
///  and that holds the arms' copies of two programs.
/// Why:
///  The middle is a process of its own with no memory shared with the probe,
///  so the folder it was given is how the child's number reaches the probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DIRECTORY_VARIABLE = 'CLI_GIT_TEST_SUPPORT_PDEATH_PROBE_DIRECTORY';
/// ```
const PDEATH_PROBE_DIRECTORY: &str = "CLI_GIT_TEST_SUPPORT_PDEATH_PROBE_DIRECTORY";

/// The role a middle process runs as.
const PDEATH_ROLE_MIDDLE: &str = "middle";

/// The role the child of the test-binary arm runs as:
/// it waits,
/// and nothing but the kernel may end it.
const PDEATH_ROLE_WAITS: &str = "waits";

/// What:
///  `PDEATH_WATCH` is how long the probe watches a child after the middle's death before it says the child outlived it.
///  Its siblings a reader might expect are the 10 ms and the 100 ms the first measurement reported,
///  which are shorter than this host takes to schedule one look under load.
/// Why:
///  A child that outlives the signal is still there long after it would have died,
///  and a window that is too short would report "gone" for a child that was merely not looked at yet;
///  two seconds is the window that measurement ended with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WATCH = 2000; // ms
/// ```
const PDEATH_WATCH: Duration = Duration::from_secs(2);

/// What:
///  `PDEATH_MOMENT` is how long the probe lets pass after reading a child's number before it reads that child's state.
///  Its sibling a reader might expect is no pause at all,
///  and a read then meets a child of the `tail` arm before it has opened the file it follows.
/// Why:
///  The state and the profile the probe prints are read once the arm's child has reached its own wait,
///  which is the moment the measurement is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOMENT = 200; // ms
/// ```
const PDEATH_MOMENT: Duration = Duration::from_millis(200);

/// How often a wait here looks again.
const PDEATH_LOOK_EVERY: Duration = Duration::from_millis(5);

/// What:
///  `PdeathArm` is one arm of the measurement:
///  the name the probe and the middle know it by,
///  the program the middle starts,
///  and that program's arguments.
///  Its siblings a reader might expect are one function per arm,
///  which would repeat the middle's whole start once per arm.
/// Why:
///  The probe and the middle must agree on what an arm is,
///  and both build the list from the same function,
///  so an arm's program path reaches the middle without being encoded into a variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PdeathArm = { name: string; program: string; arguments: readonly string[] };
/// ```
struct PdeathArm {
    /// What:
    ///  `name` is the text the probe and the middle share:
    ///  it names the arm and the file the arm's child writes its number into.
    ///  Its sibling is a position in the list,
    ///  which says nothing in a printed line.
    /// Why:
    ///  A failure names the arm in one word a reader can repeat at the command line.
    name: &'static str,
    /// What:
    ///  `program` is the path the middle starts.
    ///  Its siblings a reader might expect are a bare name,
    ///  which the `PATH` of whichever process started the middle would have to hold,
    ///  and `&'static str`,
    ///  which cannot name a copy under the fixture.
    /// Why:
    ///  Two arms start a copy of a program at a path of the fixture's own,
    ///  so the path is known here and never searched for.
    program: PathBuf,
    /// What:
    ///  `arguments` is what the arm's program is given.
    ///  Its sibling is `Vec<String>`,
    ///  which would own text that no arm changes.
    /// Why:
    ///  Every arm's arguments are literals of this file.
    arguments: &'static [&'static str],
    /// What:
    ///  `exact_test` is the one test this test binary runs for the arm,
    ///  when the arm runs this test binary.
    ///  Its sibling is `arguments`,
    ///  which cannot add the checks the shared child-test helper makes.
    /// Why:
    ///  One arm is this test binary running one named test,
    ///  so its command comes from the shared helper.
    exact_test: Option<&'static str>,
    /// What:
    ///  `forked_by` says which task of the middle starts the arm's child:
    ///  the test body the middle runs (`TheMiddleItself`),
    ///  or a thread of its own that ends at once (`AThreadThatEnds`).
    ///  Its sibling a reader might expect is a number of threads,
    ///  which would not say that one of them ends while the middle lives on.
    /// Why:
    ///  The parent-death signal belongs to the task that forked the child,
    ///  so an arm that ends the forking thread while the middle stays alive asks the same question
    ///  about a different death
    ///  (`doc/troubleshooting/pdeathsig-fires-when-the-parent-thread-ends.md`).
    forked_by: PdeathFork,
}

/// What:
///  `PdeathFork` is the two tasks of a middle that can start an arm's child.
///  Its siblings a reader might expect are one variant per program,
///  which says nothing about who forks.
/// Why:
///  The arms differ in what they start and in who starts it,
///  and the measurement needs both differences one at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PdeathFork = 'the-middle-itself' | 'a-thread-that-ends';
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
enum PdeathFork {
    /// The middle's own test thread forks the child and then waits.
    TheMiddleItself,
    /// A thread of the middle forks the child and ends at once,
    /// so the signal fires although the middle lives.
    AThreadThatEnds,
}

/// What:
///  `the_pdeath_arms(root)` is every arm of the measurement,
///  in the order the probe takes them,
///  with the two copies the measurement compares against named under `root`.
/// Why:
///  The middle looks its arm up by name here,
///  so the probe and the middle cannot disagree about a program's path or its arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theArms(root: string): PdeathArm[]
/// ```
fn the_pdeath_arms(root: &Path) -> Vec<PdeathArm> {
    // What: `this_test_binary()` answers the file this test binary runs from; `expect` panics with its text if the
    //        question cannot be answered, where `unwrap` would say nothing useful.
    // Why: the first arm's child is this test binary itself, which is the shape every helper of a control takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binary = thisTestBinary();
    // ```
    let binary: PathBuf = this_test_binary().expect("this test binary's own path");
    // What: `vec![...]` builds a growable list (sibling: an array `[T; N]`, whose length is part of its type).
    // Why: the probe walks the arms in this order and reports one line group each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [ /* one entry per arm, below */ ];
    // ```
    return vec![
        PdeathArm {
            name: "this-test-binary",
            program: binary,
            arguments: &[],
            exact_test: Some(PDEATH_PROBE_TEST),
            forked_by: PdeathFork::TheMiddleItself,
        },
        PdeathArm {
            name: "tail",
            program: PathBuf::from("/usr/bin/tail"),
            arguments: &["-f", "/dev/null"],
            exact_test: None,
            forked_by: PdeathFork::TheMiddleItself,
        },
        PdeathArm {
            name: "sleep",
            program: PathBuf::from("/bin/sleep"),
            arguments: &["600"],
            exact_test: None,
            forked_by: PdeathFork::TheMiddleItself,
        },
        PdeathArm {
            name: "sh-exec-sleep",
            program: PathBuf::from("/bin/sh"),
            arguments: &["-c", "exec /bin/sleep 600"],
            exact_test: None,
            forked_by: PdeathFork::TheMiddleItself,
        },
        PdeathArm {
            name: "sleep-copy",
            program: root.join("sleep-copy"),
            arguments: &["600"],
            exact_test: None,
            forked_by: PdeathFork::TheMiddleItself,
        },
        PdeathArm {
            name: "tail-copy",
            program: root.join("tail-copy"),
            arguments: &["-f", "/dev/null"],
            exact_test: None,
            forked_by: PdeathFork::TheMiddleItself,
        },
        PdeathArm {
            name: "sleep-by-a-link",
            program: root.join("sleep-link"),
            arguments: &["600"],
            exact_test: None,
            forked_by: PdeathFork::TheMiddleItself,
        },
        PdeathArm {
            name: "sleep-copy-from-a-thread-that-ends",
            program: root.join("sleep-copy"),
            arguments: &["600"],
            exact_test: None,
            forked_by: PdeathFork::AThreadThatEnds,
        },
        PdeathArm {
            name: "sleep-from-a-thread-that-ends",
            program: PathBuf::from("/bin/sleep"),
            arguments: &["600"],
            exact_test: None,
            forked_by: PdeathFork::AThreadThatEnds,
        },
    ];
}

/// What:
///  Be the middle process of one arm:
///  start that arm's child with `spawn_owned`,
///  write the child's number where the probe reads it,
///  and wait for the probe's `SIGKILL`.
/// Why:
///   The parent-death signal belongs to the process that forked the child,
///  so the child must be started by a process of its own that the probe then kills;
///  a child started by the probe itself would not show the signal firing.
///  This function does not return:
///  the probe ends it,
///  which is the arm.
#[allow(
    clippy::zombie_processes,
    reason = "the probe ends this middle with `SIGKILL`, which runs no destructor, and whether the child goes with it is the measurement"
)]
fn be_the_middle(
    directory: &Path,
    arm_name: &str,
) {
    // What: `find` walks the list and answers the first entry the condition holds for, as `Option<PdeathArm>`; `expect`
    //       takes it out or panics with the text.
    // Why: a middle told an arm this file does not hold must fail here rather than start something else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arm = theArms(directory).find(a => a.name === armName)!;
    // ```
    // Why: a middle told an arm this file does not hold must fail here rather than start something else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arm = theArms(directory).find(a => a.name === armName)!;
    // ```
    let arm: PdeathArm = the_pdeath_arms(directory)
        .into_iter()
        .find(|one| return one.name == arm_name)
        .expect("the arm this middle was told to run is one of the measurement's arms");
    // What: the action in place for `SIGKILL` in this middle is what the child it forks starts from, and this reads it.
    // Why:  the candidate about the signal being cleared needs the state the `pre_exec` starts from and the state the child
    //       finds, and this arm's two files hold one each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inherited = theWordFor(theDispositionOf(SIGKILL));
    // ```
    let inherited: &str = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::signal_disposition_of_the_process::the_word_for(
        &monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::signal_disposition_of_the_process::the_disposition_of(libc::SIGKILL),
    );
    std::fs::write(
        directory.join(format!("{arm_name}-middle-facts")),
        format!(
            "disposition-of-SIGKILL-in-the-middle={inherited}\nprofile-of-the-middle={}\n",
            the_profile_of(std::process::id())
        ),
    )
    .expect("what this middle found reaches the probe through the fixture");
    if arm.forked_by == PdeathFork::TheMiddleItself {
        start_the_child_and_remember_its_number(directory, &arm);
        std::thread::sleep(WAITING_PATIENCE);
        return;
    }
    // What: `std::thread::spawn` starts a task of this process and answers a handle to what the task returns; here the
    //        handle is dropped, so the task ends and nothing waits for it.
    // Why:  The parent-death signal belongs to the task that forked the child, so a task that ends fires it while this
    //        middle lives on, which is the shape a control's worker thread has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // void (async () => { const child = startTheChild(); await writeFile(numberPath, String(child.pid)); })();
    // await sleep(FOREVER);
    // ```
    // What: `to_path_buf` makes the owned path a task of its own can hold; a borrowed `&Path` cannot outlive the frame.
    // Why:  the task holds the folder past this function's return.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owned = String(directory);
    // ```
    let owned: PathBuf = directory.to_path_buf();
    std::thread::spawn(move || {
        start_the_child_and_remember_its_number(owned.as_path(), &arm);
    });
    std::thread::sleep(WAITING_PATIENCE);
}

/// What:
///  Start one arm's child with `spawn_owned` and write its number where the probe reads it.
/// Why:
///  Both tasks of a middle start their arm the same way and differ only in whether the task lives on,
///  so the start is written once.
#[allow(
    clippy::zombie_processes,
    reason = "the probe ends this middle with `SIGKILL`, which runs no destructor, so nothing here reaps the arm's child and whether that child goes with the middle is the measurement"
)]
fn start_the_child_and_remember_its_number(
    directory: &Path,
    arm: &PdeathArm,
) {
    let child: Child = match arm.exact_test {
        Some(exact_test) => start_the_test_binary_arm(directory, arm.name, exact_test),
        None => start_the_arm_program(directory, arm),
    };
    // What: `child.id()` is the child's process number, as `u32`; `to_string()` makes the owned text a file holds.
    // Why: the probe cannot see this process's children, so the number has to reach it through the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(directory, `${arm.name}-child`), String(child.pid));
    // ```
    std::fs::write(
        directory.join(format!("{}-child", arm.name)),
        child.id().to_string(),
    )
    .expect("the child's number reaches the probe that started this middle");
}

/// What:
///  Starts one arm that runs this test binary on the named test.
/// Why:
///  One arm's child is this test binary,
///  and the shared helper builds and owns its command the way every other child of this test binary is started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheTestBinaryArm(directory: string, armName: string, exactTest: string): Child { return spawnOwned(testBinary(), exactTest); }
/// ```
fn start_the_test_binary_arm(
    directory: &Path,
    arm_name: &str,
    exact_test: &str,
) -> Child {
    let environment: [(&str, &OsStr); 3] = [
        (PDEATH_PROBE_ROLE, OsStr::new(PDEATH_ROLE_WAITS)),
        (PDEATH_PROBE_ARM, OsStr::new(arm_name)),
        (PDEATH_PROBE_DIRECTORY, directory.as_os_str()),
    ];
    let mut child: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::started(
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
                exact_test,
                ignored: true,
                environment: environment.as_slice(),
                standard_input: std::process::Stdio::null(),
                standard_output: std::process::Stdio::null(),
                standard_error: std::process::Stdio::null(),
                ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
            },
        );
    let facts: PathBuf = directory.join(format!("{arm_name}-child-facts"));
    let begun: Instant = Instant::now();
    while !facts.exists() {
        if let Some(status) = child.try_wait().expect("the test-binary child's status") {
            if status.success() {
                panic!(
                    "the child test {exact_test} ran no test: it ended with {status:?} before writing its facts"
                );
            }
            panic!("the child test {exact_test} failed with {status:?} before writing its facts");
        }
        assert!(
            begun.elapsed() < PARENT_DEATH_PATIENCE,
            "the child test {exact_test} wrote no facts within {PARENT_DEATH_PATIENCE:?}, so it ran no test"
        );
        std::thread::sleep(PDEATH_LOOK_EVERY);
    }
    return child;
}

/// What:
///  Starts one arm whose child is another program,
///  with the environment and streams the measurement needs.
/// Why:
///  These arms run `sleep`,
///  `tail` or a shell,
///  which the shared child-test helper does not start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheArmProgram(directory: string, arm: PdeathArm): Child { return spawnOwned(arm.program, arm.arguments); }
/// ```
fn start_the_arm_program(
    directory: &Path,
    arm: &PdeathArm,
) -> Child {
    // What: `Command::new(path)` describes a program to start (the equivalent of TS's `{ program, args }`).
    // Why: `spawn_owned` below takes one of these, and it is filled in from the arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf(arm.program);
    // ```
    let mut command: std::process::Command = std::process::Command::new(arm.program.as_path());
    command.args(arm.arguments);
    command.env(PDEATH_PROBE_ROLE, PDEATH_ROLE_WAITS);
    command.env(PDEATH_PROBE_ARM, arm.name);
    command.env(PDEATH_PROBE_DIRECTORY, directory.as_os_str());
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    return spawn_owned(&mut command).expect("the arm's child starts");
}

/// What:
///  A child test name that matches no test is refused rather than reported as a waiting arm child.
/// Why:
///  The child test binary exits successfully when its exact filter matches nothing,
///  so starting the test-binary arm must fail with the words saying the child test ran no test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => startTheTestBinaryArm(root, 'missing-test', 'the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::tests::no_such_test')).toThrow(/ran no test/);
/// ```
#[test]
fn a_missing_child_test_name_is_refused() {
    // The missing name is one no test of this binary answers to.
    let missing: &'static str = "the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::tests::no_such_test";
    let root: PathBuf = fixture("pdeath-missing-child-test");
    let arm: PdeathArm = PdeathArm {
        name: "missing-test",
        program: PathBuf::new(),
        arguments: &[],
        exact_test: Some(missing),
        forked_by: PdeathFork::TheMiddleItself,
    };
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        start_the_child_and_remember_its_number(root.as_path(), &arm);
    }));
    let payload = outcome.expect_err("a missing child test name is refused");
    let message: String = what_a_panic_said(payload);
    assert!(
        message.contains(&format!("the child test {missing} ran no test")),
        "the refusal names the test that ran no test: {message}"
    );
    remove(root.as_path());
}

/// What:
///  Write down what a child of the measurement finds in its own process once its `exec` has finished:
///  the action in place for `SIGKILL` and the AppArmor profile it is confined by.
/// Why:
///   One candidate for the measurement is that the signal the `pre_exec` asked for is cleared before the child reaches its own
///  `main`,
///  and the crate's own reader of an action (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/signal_disposition_of_the_process.rs`) says what is in place there.
///  A child that runs this test binary is the only arm whose own code can answer that;
///  `sleep` and `tail` answer nothing of their own.
fn record_what_the_child_finds(directory: &Path) {
    let arm: String = std::env::var(PDEATH_PROBE_ARM).expect("the arm this child runs in");
    // What: `the_disposition_of` reads the action in place for one signal without changing it, and `the_word_for` names it.
    // Why:  that pair is the crate's single reader of an action, so this fact is read the way every control reads one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const disposition = theWordFor(theDispositionOf(SIGKILL));
    // ```
    let disposition: &str = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::signal_disposition_of_the_process::the_word_for(
        &monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::signal_disposition_of_the_process::the_disposition_of(libc::SIGKILL),
    );
    let facts: String = format!(
        "disposition-of-SIGKILL-after-the-exec={disposition}\nprofile-after-the-exec={}\n",
        the_profile_of(std::process::id())
    );
    std::fs::write(directory.join(format!("{arm}-child-facts")), facts)
        .expect("what the child found reaches the probe through the fixture");
}

/// What:
///  Say what a middle found in its own process,
///  and,
///  for an arm whose child is this test binary,
///  what that child found after its `exec`,
///  as the files they wrote hold it.
/// Why:
///  These reads are the answer to the candidate about the signal's action,
///  and a reader of the record needs both to see that neither changed.
///  Only the arm whose child is this test binary writes the second file:
///  `sleep` and `tail` say nothing of their own.
fn say_what_the_processes_found(
    root: &Path,
    arm_name: &str,
) {
    // What: `read_to_string` answers the whole file or the reason it could not, as `Result<String>`; `expect` here says
    //        this arm's middle must have written it.
    // Why:  a middle that wrote nothing is a defect of the probe rather than a fact about the arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = readFileSync(join(root, `${armName}-middle-facts`), 'utf8');
    // ```
    let middle_facts: String =
        std::fs::read_to_string(root.join(format!("{arm_name}-middle-facts")))
            .expect("this arm's middle wrote what it found");
    for line in middle_facts.lines() {
        println!("  {line}");
    }
    // The child's own file is there for the one arm whose child can write one.
    if let Ok(child_facts) = std::fs::read_to_string(root.join(format!("{arm_name}-child-facts"))) {
        for line in child_facts.lines() {
            println!("  {line}");
        }
    }
}

/// What:
///  The one line of a process's `/proc/<number>/status` that starts with `field`,
///  with its name and colon removed,
///  or empty text for a process that is gone.
/// Why:
///  The measurement says which state a child was in and how many threads its middle had,
///  and those are the kernel's own answers rather than anything this file remembered.
fn what_the_kernel_says_about(
    number: u32,
    field: &str,
) -> String {
    let status: String =
        std::fs::read_to_string(format!("/proc/{number}/status")).unwrap_or_default();
    // What: `lines` walks the text one line at a time.
    // Why: each fact this file reads is one line of that file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of status.split('\n')) { ... }
    // ```
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix(field) {
            return String::from(rest.trim_start_matches(':').trim());
        }
    }
    return String::new();
}

/// What:
///  The AppArmor profile a process's own task is confined by,
///  as `/proc/<number>/attr/current` words it,
///  or empty text for a process that is gone.
/// Why:
///   This is the per-process read that answers whether an exec of an arm entered a profile,
///  and it needs no privilege;
///  the profile list of the whole machine (`/sys/kernel/security/apparmor/profiles`) is root's alone.
fn the_profile_of(number: u32) -> String {
    return std::fs::read_to_string(format!("/proc/{number}/attr/current"))
        .unwrap_or_default()
        .trim()
        .to_string();
}

/// What:
///  Say what one path is:
///  what it resolves to,
///  and the device and inode of the file it names,
///  with its link count and size and permission bits.
/// Why:
///  One candidate for the measurement is that `/bin/sleep` is a different file than the path that was run,
///  and these are the facts that settle it.
fn say_what_a_path_is(path: &Path) {
    // What: `canonicalize` resolves every symbolic link on the way and answers the real path, or why it could not.
    // Why: `/bin` on this machine is a link, so the path a profile attaches to is the resolved one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = realpathSync(path);
    // ```
    let resolved: PathBuf = match std::fs::canonicalize(path) {
        Ok(target) => target,
        Err(error) => {
            println!("{}: could not be resolved ({error})", path.display());
            return;
        }
    };
    let facts: std::fs::Metadata = match std::fs::metadata(path) {
        Ok(facts) => facts,
        Err(error) => {
            println!("{}: could not be read ({error})", path.display());
            return;
        }
    };
    // What: `MetadataExt` adds the Unix fields a `Metadata` also holds (device, inode, link count, permission bits).
    // Why: two names that are the same file are one device and one inode, which is what that candidate is about.
    use std::os::unix::fs::MetadataExt as _;
    println!(
        "{} resolves to {}, device {}, inode {}, links {}, size {}, mode {:o}",
        path.display(),
        resolved.display(),
        facts.dev(),
        facts.ino(),
        facts.nlink(),
        facts.size(),
        facts.mode()
    );
}

/// What:
///  Say what the machine's AppArmor profile list answers,
///  and what the profile that attaches to the `sleep` path says.
/// Why:
///  One candidate is that a profile confines the exec of `/bin/sleep` and of no other arm,
///  and these two answers are what that candidate is settled with.
fn say_what_the_profiles_say() {
    match std::fs::read_to_string("/sys/kernel/security/apparmor/profiles") {
        Ok(listed) => println!(
            "the profile list holds {} loaded profiles",
            listed.lines().count()
        ),
        Err(error) => println!("the profile list could not be read: {error}"),
    }
    match std::fs::read_to_string("/etc/apparmor.d/sleep") {
        Ok(profile) => {
            // What: `lines` walks the profile text one line at a time.
            // Why: the two lines that matter are the one naming the profile's program path and the one attaching it.
            for line in profile.lines() {
                if line.starts_with("profile ") || line.starts_with("@{exec_path}") {
                    println!("the sleep profile says: {line}");
                }
            }
        }
        Err(error) => println!("the sleep profile could not be read: {error}"),
    }
}

/// What:
///  Take one arm of the measurement and say what it showed:
///  start a middle that starts the arm's child,
///  read that child's own state and profile,
///  kill the middle with `SIGKILL`,
///  and watch the child.
///  An arm whose child was forked by a thread that ends is reported before the kill as well,
///  because that arm's answer is decided before the middle dies.
/// Why:
///  Each arm differs only in the program the child runs and in which task of the middle starts it,
///  so one function taking the arm is what keeps the four recorded arms and the copies compared alike.
fn take_one_pdeath_arm(
    root: &Path,
    arm: &PdeathArm,
) {
    let arm_name: &str = arm.name;
    let number_path: PathBuf = root.join(format!("{arm_name}-child"));
    let environment: [(&str, &OsStr); 3] = [
        (PDEATH_PROBE_ROLE, OsStr::new(PDEATH_ROLE_MIDDLE)),
        (PDEATH_PROBE_ARM, OsStr::new(arm_name)),
        (PDEATH_PROBE_DIRECTORY, root.as_os_str()),
    ];
    let mut middle: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::started(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: PDEATH_PROBE_TEST,
            ignored: true,
            environment: environment.as_slice(),
            standard_output: std::process::Stdio::null(),
            standard_error: std::process::Stdio::inherit(),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
    let middle_number: u32 = middle.id();
    let begun: Instant = Instant::now();
    while !number_path.exists() {
        assert!(
            begun.elapsed() < PARENT_DEATH_PATIENCE,
            "the middle {middle_number} of the arm {arm_name} never recorded its child's number"
        );
        assert!(
            middle.try_wait().expect("the middle's status").is_none(),
            "the middle {middle_number} of the arm {arm_name} ended before it recorded its child"
        );
        std::thread::sleep(PDEATH_LOOK_EVERY);
    }
    let number: u32 = std::fs::read_to_string(number_path.as_path())
        .expect("the child's number reaches the probe through the fixture")
        .trim()
        .parse()
        .expect("a process number");
    std::thread::sleep(PDEATH_MOMENT);
    let ran_before: bool = running(i32::try_from(number).expect("a child's number fits"));
    let state_before: String = what_the_kernel_says_about(number, "State");
    let name_before: String = what_the_kernel_says_about(number, "Name");
    let profile_before: String = the_profile_of(number);
    let threads_of_the_middle: String = what_the_kernel_says_about(middle_number, "Threads");
    let middle_ran_before: bool = middle.try_wait().expect("the middle's status").is_none();
    // SAFETY: `kill` takes a process number and a signal and reads no memory; the number is the middle this control started.
    let killed: libc::c_int = unsafe {
        libc::kill(
            libc::pid_t::try_from(middle_number).expect("a middle pid fits"),
            libc::SIGKILL,
        )
    };
    assert_eq!(
        killed, 0,
        "the middle {middle_number} of the arm {arm_name} is killed"
    );
    let _status: std::io::Result<std::process::ExitStatus> =
        wait_within(middle, PARENT_DEATH_PATIENCE);
    let watched: Instant = Instant::now();
    while running(i32::try_from(number).expect("a child's number fits"))
        && watched.elapsed() < PDEATH_WATCH
    {
        std::thread::sleep(PDEATH_LOOK_EVERY);
    }
    let went_with_the_middle: bool =
        !running(i32::try_from(number).expect("a child's number fits"));
    let watched_for: u128 = watched.elapsed().as_micros();
    // A child that was already gone before the middle was killed was ended by what its forking thread did, and by
    //  nothing the middle's death sent: the printed line says which of the two the arm showed.
    let mut ending: String = if ran_before {
        String::from("gone within the watch of the middle's death")
    } else {
        String::from("gone before the middle was killed, so the middle's death sent it nothing")
    };
    if !went_with_the_middle {
        let parent_now: String = what_the_kernel_says_about(number, "PPid");
        let state_now: String = what_the_kernel_says_about(number, "State");
        // The number is the group leader the arm's child made with `process_group(0)`, and `own_group_of_number`
        //  refuses a number that names no group, so nothing is signalled that this run did not start.
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::own_group_of_number(number);
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::end_owned_groups();
        let ended: Instant = Instant::now();
        while running(i32::try_from(number).expect("a child's number fits"))
            && ended.elapsed() < PARENT_DEATH_PATIENCE
        {
            std::thread::sleep(PDEATH_LOOK_EVERY);
        }
        assert!(
            !running(i32::try_from(number).expect("a child's number fits")),
            "the child {number} of the arm {arm_name} went on a `SIGKILL` to the group it leads"
        );
        ending = format!(
            "still running in state {state_now}, reparented to {parent_now}, and a `SIGKILL` to the group it leads ended it in {} us",
            ended.elapsed().as_micros()
        );
    }
    println!("the arm {arm_name}:");
    match arm.forked_by {
        PdeathFork::TheMiddleItself => println!(
            "  the middle {middle_number} forked the child on its own test thread and kept {threads_of_the_middle} threads"
        ),
        PdeathFork::AThreadThatEnds => println!(
            "  the middle {middle_number} forked the child on a thread that ended, and {threads_of_the_middle} threads are left; the middle was running {middle_ran_before}"
        ),
    }
    println!(
        "  the child {number} ran as {name_before} under the profile `{profile_before}`, state {state_before}, running {ran_before} just before the middle was killed"
    );
    println!("  after the middle was killed: {ending}");
    println!("  the watch ran {watched_for} us");
    say_what_the_processes_found(root, arm_name);
}

/// What:
///  Take every arm of the parent-death measurement and say what each showed.
/// Why:
///   This is a measurement,
///  not a control:
///  it asserts only that it saw a child at all,
///  and prints the numbers a record quotes,
///  because what a child does here is the question and not a shape the code promises.
///  It is `#[ignore]`d so no run of this module takes it,
///  and the record quotes the command that does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const arm of theArms(root)) takeOneArm(root, arm.name)
/// ```
#[test]
#[ignore = "a measurement of why /bin/sleep outlived the parent-death signal, not a control: it prints what it saw"]
fn measure_which_child_keeps_the_parent_death_signal() {
    // The variable that carries the fixture folder is the one that says this process is a helper of a probe,
    //  which is the shape `helper_directory` reads (`PARENT_DEATH_CHILD` above is the same).
    if let Some(directory) =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::helper_process_test_support::helper_directory(PDEATH_PROBE_DIRECTORY)
    {
        let role: String =
            std::env::var(PDEATH_PROBE_ROLE).expect("the role this process was started as");
        if role == PDEATH_ROLE_WAITS {
            record_what_the_child_finds(directory.as_path());
            std::thread::sleep(WAITING_PATIENCE);
            return;
        }
        let arm: String = std::env::var(PDEATH_PROBE_ARM).expect("the arm this middle runs");
        be_the_middle(directory.as_path(), arm.as_str());
        return;
    }
    let root: PathBuf = fixture("parent-death-arms");
    // The same bytes under a path no profile attaches to, which is what tells the profile apart from the program.
    std::fs::copy("/bin/sleep", root.join("sleep-copy"))
        .expect("a copy of sleep under the fixture");
    std::fs::copy("/usr/bin/tail", root.join("tail-copy"))
        .expect("a copy of tail under the fixture");
    // What: `symlink` makes a second name for a file (sibling: `std::fs::copy`, which writes a second file).
    // Why:  an arm reached through a link at an unprofiled path asks whether the profile attaches to the file or to the name
    //       that was typed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync('/usr/bin/sleep', join(root, 'sleep-link'));
    // ```
    std::os::unix::fs::symlink("/usr/bin/sleep", root.join("sleep-link"))
        .expect("a link to sleep under the fixture");
    for path in ["/bin/sleep", "/usr/bin/sleep", "/usr/bin/tail", "/bin/sh"] {
        say_what_a_path_is(Path::new(path));
    }
    say_what_a_path_is(root.join("sleep-copy").as_path());
    say_what_the_profiles_say();
    for arm in the_pdeath_arms(root.as_path()) {
        take_one_pdeath_arm(root.as_path(), &arm);
    }
    remove(root.as_path());
}

//endregion

//region The cache a fixture's work records its facts in is a folder of that fixture (issue 6571)

/// What:
///  The cache place the variables of a fixture context name is a folder of the fixture,
///  and the facts about the real Git are recorded there.
/// Why:
///  The wrapper records `git version`'s text,
///  and where that Git's system configuration and attributes files are,
///  in a cache under `XDG_CACHE_HOME` or the home directory.
///  A control's work must use disposable fixtures and never the person's,
///  because such a cache is shared with every session and outlives the run,
///  and a control that read one would answer from the machine
///  (`AGENTS.md`'s THR and HOM).
///  A build whose fixture named no place wrote `git-system-attributes-<digest>` under the
///       person's home cache from a passing control's in-process service (issue 6571).
/// Gotcha:
///  The code this control starts is the landing's own:
///  a service's index reset reads its facts through `for_context`,
///  and that code records as it learns,
///  so a fixture that names no place writes the person's home cache here.
#[test]
fn the_cache_place_a_fixture_hands_its_work_is_a_folder_of_its_fixture() {
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    // What: the environment the landing's own in-process index reset reads its facts from.
    // Why: any other way of asking would prove a place this control's subject never uses.
    let environment: crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::ConversionEnvironment =
        crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::for_context(&context);
    let place: PathBuf =
        crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::git_version_cache::cache_directory(environment.variables.as_slice())
            .expect("a cache place for the variables a fixture hands its work");
    assert!(
        place.starts_with(fixture_root()),
        "the cache a control's work records in is a folder of its fixture, never the person's home cache: {}",
        place.display()
    );
    let learned: Vec<PathBuf> = std::fs::read_dir(place.as_path())
        .expect("the cache place")
        .map(|entry| {
            return entry.expect("an entry of the cache place").path();
        })
        .filter(|path| {
            let text: Option<&str> = path.file_name().and_then(|name| {
                return name.to_str();
            });
            return text.is_some_and(|entry_name| {
                return entry_name
                    .starts_with(crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::SYSTEM_ATTRIBUTES_KIND);
            });
        })
        .collect();
    assert_eq!(
        learned.len(),
        1,
        "learning where the system attributes file is records one entry of the fixture's place: {learned:?}"
    );
}

//endregion
