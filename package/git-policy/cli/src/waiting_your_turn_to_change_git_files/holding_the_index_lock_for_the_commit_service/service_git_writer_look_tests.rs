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
///  A copy of `sleep` named `git` has Git's command name and holds no descriptor of the repository.
fn start_git_named_sleeper(cwd: &Path) -> std::process::Child {
    let executable: PathBuf = cwd.join("git");
    std::fs::copy("/bin/sleep", &executable).expect("a copy named git");
    let mut command: std::process::Command = std::process::Command::new(&executable);
    command
        .arg("120")
        .current_dir(cwd)
        .stdin(std::process::Stdio::null())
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
    let lock_time: i64 = stop_time + 50;
    assert!(
        no_live_git_writer_in_repository(here_index.as_path(), lock_time),
        "a Git working in another repository does not keep this repository's lock"
    );
    let here_process = start_git_named_sleeper(here.as_path());
    std::thread::sleep(Duration::from_millis(50));
    assert!(
        !no_live_git_writer_in_repository(here_index.as_path(), lock_time),
        "the Git working in this repository keeps the lock"
    );
    // SAFETY: the signal goes to a child this control started, named by its returned handle.
    let _stopped = unsafe { libc::kill(here_process.id() as i32, libc::SIGSTOP) };
    assert!(
        !no_live_git_writer_in_repository(here_index.as_path(), lock_time),
        "the stopped Git in this repository still keeps the lock"
    );
    // SAFETY: resume before reaping the child.
    let _resumed = unsafe { libc::kill(here_process.id() as i32, libc::SIGCONT) };
    stop_and_reap(here_process);
    stop_and_reap(elsewhere_process);
    assert!(
        no_live_git_writer_in_repository(here_index.as_path(), lock_time),
        "with no Git working in the repository the look reports none"
    );
    remove(root.as_path());
}
