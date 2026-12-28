//! What:
//!  Controls for the look at Git processes that may still be writing an index lock.
//! Why:
//!  The look runs the same code in tests and in the release,
//!  and real processes show that a Git in another repository keeps nothing,
//!  while a stopped Git in this repository keeps its lock with its descriptor closed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const here = startGitNamedSleeper(repo); expect(noLiveGitWriterInRepository(repoIndex, lockTime)).toBe(false);
//! ```

use super::*;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git as fixture_git;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::time::Duration;

/// Kill a child this control started and wait for it under the crate's bound.
fn stop_and_reap(mut child: std::process::Child) {
    child.kill().expect("the child ends");
    wait_within(child, FIXTURE_GIT_BOUND).expect("reaped");
}

/// A process the kernel names `git` that works in `cwd`.
/// Why:
///  A copy of `/bin/sh` named `git` has Git's command name and holds no descriptor of the repository,
///  and it blocks reading a pipe this control keeps open,
/// so it stays alive until the control ends it.
///  A copy of `/usr/bin/sleep` named `git` would not run on Ubuntu 26.04,
///  where `sleep` is a multicall uutils binary that refuses a program name it does not know.
fn start_git_named_sleeper(cwd: &Path) -> std::process::Child {
    let executable: PathBuf = cwd.join("git");
    std::fs::copy("/bin/sh", &executable).expect("a copy named git");
    let mut command: std::process::Command = std::process::Command::new(&executable);
    command
        .args(["-c", "read _"])
        .current_dir(cwd)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let child = spawn_owned(&mut command).expect("a process named git");
    drop(command);
    return child;
}

/// A Git in another repository does not keep this repository's lock,
/// while a stopped Git working in this repository keeps it with its descriptor closed.
#[test]
fn a_git_in_this_repository_keeps_the_lock_and_one_elsewhere_does_not() {
    let root: PathBuf = fixture("writer-look-repositories");
    let here: PathBuf = repository(root.as_path(), "here");
    let elsewhere: PathBuf = repository(root.as_path(), "elsewhere");
    let here_index: PathBuf = here.join(".git/index");
    let elsewhere_process = start_git_named_sleeper(elsewhere.as_path());
    let stop_time: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_millis() as i64;
    std::thread::sleep(Duration::from_millis(50));
    let earlier_lock_time: i64 = stop_time + 50;
    assert!(
        no_live_git_writer_in_repository(here_index.as_path(), earlier_lock_time),
        "a Git working in another repository does not keep this repository's lock"
    );
    let here_process = start_git_named_sleeper(here.as_path());
    std::thread::sleep(Duration::from_millis(50));
    // The lock of this look is made once the process runs, however long its start and the look before it took:
    //  a process that starts after a lock was made cannot be the one that holds it.
    let held_lock_time: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_millis() as i64;
    assert!(
        !no_live_git_writer_in_repository(here_index.as_path(), held_lock_time),
        "the Git working in this repository keeps the lock"
    );
    // SAFETY: the signal goes to a child this control started, named by its returned handle.
    let _stopped = unsafe { libc::kill(here_process.id() as i32, libc::SIGSTOP) };
    assert!(
        !no_live_git_writer_in_repository(here_index.as_path(), held_lock_time),
        "the stopped Git in this repository still keeps the lock"
    );
    // SAFETY: resume before reaping the child.
    let _resumed = unsafe { libc::kill(here_process.id() as i32, libc::SIGCONT) };
    stop_and_reap(here_process);
    stop_and_reap(elsewhere_process);
    assert!(
        no_live_git_writer_in_repository(here_index.as_path(), held_lock_time),
        "with no Git working in the repository the look reports none"
    );
    remove(root.as_path());
}

/// The look stops at its deadline and reports no live writer,
/// while the same process table just before the deadline names the Git.
#[test]
fn the_look_stops_at_its_deadline_and_reports_no_live_writer() {
    let root: PathBuf = fixture("writer-look-deadline");
    let here: PathBuf = repository(root.as_path(), "here");
    let here_index: PathBuf = here.join(".git/index");
    let here_process = start_git_named_sleeper(here.as_path());
    std::thread::sleep(Duration::from_millis(50));
    let lock_time: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_millis() as i64
        + 50;
    let found: Option<i64> = live_git_writer_within(
        Path::new("/proc"),
        here_index.as_path(),
        lock_time,
        std::time::Instant::now() + Duration::from_secs(2),
    );
    assert_eq!(
        found,
        Some(i64::from(here_process.id())),
        "the control finds the Git in this repository"
    );
    let cut: Option<i64> = live_git_writer_within(
        Path::new("/proc"),
        here_index.as_path(),
        lock_time,
        std::time::Instant::now(),
    );
    assert_eq!(
        cut, None,
        "a walk whose deadline is past stops and reports none"
    );
    stop_and_reap(here_process);
    remove(root.as_path());
}

/// A Git of a linked worktree below the main checkout does not keep the main checkout's lock,
/// and a Git of the main checkout does not keep the linked worktree's lock;
/// each keeps only the lock of the index its own `.git` resolves to.
#[test]
fn a_git_of_a_linked_worktree_keeps_only_its_own_index() {
    let root: PathBuf = fixture("writer-look-linked-worktree");
    let main: PathBuf = repository(root.as_path(), "main");
    let worktrees: PathBuf = main.join(".claude/worktrees");
    std::fs::create_dir_all(worktrees.as_path()).expect("worktrees folder");
    let linked: PathBuf = worktrees.join("linked");
    let linked_text: String = linked.to_string_lossy().into_owned();
    fixture_git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked_text.as_str(),
            "-b",
            "linked-branch",
        ],
    );
    let linked_git_dir: String = String::from_utf8_lossy(
        fixture_git(linked.as_path(), &["rev-parse", "--absolute-git-dir"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_owned();
    let main_index: PathBuf = main.join(".git/index");
    let linked_index: PathBuf = PathBuf::from(linked_git_dir).join("index");

    let linked_process = start_git_named_sleeper(linked.as_path());
    std::thread::sleep(Duration::from_millis(80));
    let linked_lock_time: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_millis() as i64;
    // SAFETY: the signal goes to a child this control started, named by its returned handle.
    let _stopped = unsafe { libc::kill(linked_process.id() as i32, libc::SIGSTOP) };
    assert!(
        no_live_git_writer_in_repository(main_index.as_path(), linked_lock_time),
        "a stopped Git in a linked worktree below the main checkout does not keep the main checkout's lock"
    );
    assert!(
        !no_live_git_writer_in_repository(linked_index.as_path(), linked_lock_time),
        "the stopped Git in the linked worktree keeps that worktree's own lock"
    );
    // SAFETY: resume before reaping the child.
    let _resumed = unsafe { libc::kill(linked_process.id() as i32, libc::SIGCONT) };
    stop_and_reap(linked_process);

    let main_process = start_git_named_sleeper(main.as_path());
    std::thread::sleep(Duration::from_millis(80));
    let main_lock_time: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_millis() as i64;
    // SAFETY: the signal goes to a child this control started, named by its returned handle.
    let _main_stopped = unsafe { libc::kill(main_process.id() as i32, libc::SIGSTOP) };
    assert!(
        no_live_git_writer_in_repository(linked_index.as_path(), main_lock_time),
        "a stopped Git in the main checkout does not keep a linked worktree's lock"
    );
    assert!(
        !no_live_git_writer_in_repository(main_index.as_path(), main_lock_time),
        "the stopped Git in the main checkout keeps the main checkout's own lock"
    );
    // SAFETY: resume before reaping the child.
    let _main_resumed = unsafe { libc::kill(main_process.id() as i32, libc::SIGCONT) };
    stop_and_reap(main_process);
    remove(root.as_path());
}

/// A planted fault:
/// this test fails so the push check's red run names it.
#[test]
fn a_planted_fault_fails_the_wrapper_library_suite() {
    panic!("planted fault: the wrapper library suite reports this test red");
}
