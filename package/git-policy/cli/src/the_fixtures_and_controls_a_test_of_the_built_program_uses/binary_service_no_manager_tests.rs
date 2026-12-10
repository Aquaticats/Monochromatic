//! What:
//!  The built wrapper on a machine with no service manager at all,
//! and in a directory that belongs to no repository.
//! Why:
//!  The service is the only writer of a commit (`doc/planning/cli-git-resident-service.md`,
//! "Provisioning").
//! With no `XDG_RUNTIME_DIR` and no session bus the wrapper makes the folder it needs under the home it was given
//!  and starts the service itself (`asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_route.rs`,
//!  and `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`),
//! so the commit lands on a machine where no manager exists:
//! real Git commits there,
//!  so this wrapper does.
//! The wrapper still lands a commit by no other way,
//! and the address it starts the service at is one under the home,
//!  never beside the worktree.
//! Outside a repository there is no worktree to send a commit for,
//! and the person is told what native Git tells them there.

use super::commit::{
    COMMIT_BOUND_SECONDS,
    git_text,
    remove_settled,
    wrapped_commit,
};
/// The full pipe nobody drains,
/// the bytes it still holds and the bounded wait for a command given one.
use super::support_a_full_standard_error::{
    PipeNobodyDrains,
    pending_bytes,
    started_on_a_full_pipe,
    wait_bounded,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_direct,
    stderr_of,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::{
    socket_address_of,
    the_address_is_there,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use std::ffi::OsStr;
/// The descriptor whose waiting bytes a control counts.
use std::os::fd::AsRawFd;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;
/// `Duration` is a stretch of time (sibling:
/// `Instant`,
/// a reading of the clock).
use std::time::Duration;

/// A repository with one committed file and an edit of it waiting for a commit.
fn edited(name: &str) -> (Fixture, PathBuf) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(&fixture, &repo, &["add", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    std::fs::write(repo.join("a.txt"), "base\nmore\n").expect("edit");
    return (fixture, repo);
}

/// The subject of the newest commit.
fn newest_subject(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return git_text(fixture, repo, &["log", "-1", "--format=%s"])
        .trim()
        .to_string();
}

/// What:
///  A commit run with no runtime directory and no session bus makes the folder it needs under its home,
///  starts the service itself,
///  and lands.
/// Why:
///   This is the state the round ends:
///  on `main` this control read exit 1 and "this commit was not made",
///  with the account's way to a manager as its remedy.
///  A machine with no login session sets no `XDG_RUNTIME_DIR` (a container,
///  a service's own child,
///  a cron job),
///  and real Git commits there,
///  so this wrapper does.
///  The address is the one under the home the command was given,
///  and never one beside the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const committed = wrappedCommit(fixture, repo, 'commit --message=second -- a.txt').envWithout('XDG_RUNTIME_DIR').run();
/// expect(committed.status).toBe(0); expect(addressIsThere(addressUnder(home))).toBe(true);
/// ```
#[test]
fn a_commit_with_no_service_manager_starts_the_service_itself_and_lands() {
    let (fixture, repo) = edited("no-manager-plain");
    let mut command = wrapped_commit(
        &fixture,
        &repo,
        &["commit", "--message=second", "--", "a.txt"],
    );
    command
        .env_remove("XDG_RUNTIME_DIR")
        .env_remove("DBUS_SESSION_BUS_ADDRESS");
    // What: the wrapped commit, run under the ceiling its own `/usr/bin/timeout` line states
    //       (`COMMIT_BOUND_SECONDS`).
    // Why:  a commit whose started service never answers fails this control by name instead of holding the test binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = outputOfWithinBound(command, seconds(Number(COMMIT_BOUND_SECONDS)));
    // ```
    let ceiling: Duration = Duration::from_secs(
        COMMIT_BOUND_SECONDS
            .parse()
            .expect("the commit bound is a number of seconds"),
    );
    let output: Output =
        output_of_within_bound(&mut command, ceiling).expect("the wrapped commit runs");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert_eq!(
        newest_subject(&fixture, &repo),
        "second",
        "the commit was made: {stderr}"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["diff", "--name-only"]).trim(),
        "",
        "the edit went into the commit"
    );
    // What: The service listens under the home the command was given, in the folder that stands in for a session's.
    // Why:  A folder named anywhere else would be one this account does not certainly own, and the home is the one place it
    //       has that survives a reboot.
    let home: PathBuf = fixture.root.join("home");
    // What: the folder this design makes under the home when the session names no runtime directory.
    // Why:  The name is the design's own and no module of the release code exists for it before this round, so the control
    //       spells it: what is checked is that the service stands in a folder of that name below the home, and a control that
    //       imported the constant could not say it found one.
    let runtime: PathBuf = home.join(".run");
    let instance: String = instance_of(repo.join(".git").as_path());
    let address: Bind = socket_address_of(runtime.as_path(), instance.as_str());
    assert!(
        the_address_is_there(&address),
        "the address under the home answers: {address:?}"
    );
    let log: PathBuf = super::service_starts::the_log_beside(runtime.as_path(), repo.as_path());
    let written: String =
        std::fs::read_to_string(log.as_path()).expect("the service's output is beside its address");
    assert_eq!(
        written.matches("started release=").count(),
        1,
        "one service started: {written}"
    );
    for internal in ["XDG_RUNTIME_DIR", "socket", "D-Bus", "dbus"] {
        assert!(
            !stderr.contains(internal),
            "no internal term ({internal}) reaches the person: {stderr}"
        );
    }
    assert!(
        !repo.join(".git/index.lock").exists(),
        "no lock is left behind"
    );
    // The service this command started is the control's to end, and it ends the way the product ends one.
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::ask_to_retire(&address);
    let began = std::time::Instant::now();
    while the_address_is_there(&address) && began.elapsed() < std::time::Duration::from_secs(15) {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    remove_settled(&fixture);
}

/// A commit run outside any repository ends with Git's own words and status for it,
/// as native `git commit` does.
#[test]
fn a_commit_outside_a_repository_says_what_native_git_says() {
    let fixture: Fixture = fixture("no-manager-outside");
    let plain: PathBuf = fixture.root.join("plain");
    std::fs::create_dir_all(&plain).expect("a directory that belongs to no repository");
    let wrapped: Observed = observe(
        &mut wrapped_commit(&fixture, &plain, &["commit", "--message=x"]),
        b"",
    );
    let native: Observed = run_direct(&fixture, &plain, &["commit", "--message=x"]);
    assert_eq!(native.code, Some(128), "{}", stderr_of(&native));
    assert_eq!(wrapped.code, native.code, "{}", stderr_of(&wrapped));
    assert_eq!(
        stderr_of(&wrapped),
        stderr_of(&native),
        "the same words as native Git"
    );
    assert!(wrapped.stdout.is_empty());
    remove_settled(&fixture);
}

/// What:
///  A commit run outside any repository,
///  whose standard error is a full pipe nobody drains,
///  returns with Git's own status and writes nothing.
/// Why:
///   Git's own words for that refusal are the commit's last note,
///  and they used to be written on the commit's own thread:
///  a reader that stopped draining held the command there for ever (issue 6421).
///  The words go to the thread that writes standard error,
///  so the command returns,
///  and the pipe still holds every byte this control put in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('outside', () => { const { child, pipe } = startedOnAFullPipe(wrappedCommit(plain, commit)); expect(waitBounded(child)).toBe(128); expect(pendingBytes(pipe)).toBe(pipe.capacity) })
/// ```
#[test]
fn a_commit_outside_a_repository_returns_with_its_standard_error_full() {
    let fixture: Fixture = fixture("no-manager-outside-stalled");
    let plain: PathBuf = fixture.root.join("plain");
    std::fs::create_dir_all(&plain).expect("a directory that belongs to no repository");
    let mut command: std::process::Command =
        wrapped_commit(&fixture, &plain, &["commit", "--message=x"]);
    let (child, pipe): (std::process::Child, PipeNobodyDrains) =
        started_on_a_full_pipe(&mut command);
    // The commit's own bound is `COMMIT_BOUND_SECONDS` (120 s), and a `SIGKILL`ed command is reaped
    //  in a grace past it, so a control that reached this bound fails with what it waited for.
    let status: std::process::ExitStatus =
        wait_bounded(child, std::time::Duration::from_secs(150), "the commit");
    assert_eq!(
        status.code(),
        Some(128),
        "the command returned with Git's own status for a directory that belongs to no repository"
    );
    assert_eq!(
        pending_bytes(pipe.read_end.as_raw_fd()),
        pipe.capacity,
        "the pipe was read by nobody, so every byte this control put in it is still there"
    );
    remove_settled(&fixture);
}
