//! What:
//!  The built wrapper on a machine with no service manager at all,
//! and in a directory that belongs to no repository.
//! Why:
//!  The service is the only writer of a commit (`doc/planning/cli-git-resident-service.md`,
//! "Provisioning").
//! With no `XDG_RUNTIME_DIR` and no session bus the wrapper uses the account's standard runtime folder when
//! it is usable and otherwise makes the folder it needs under the home it was given
//!  and starts the service itself (`asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_route.rs`,
//!  and `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`),
//! so the commit lands on a machine where no manager exists:
//! real Git commits there,
//!  so this wrapper does.
//! The wrapper still lands a commit by no other way,
//! and the address it starts the service at is one under that runtime folder,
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
/// `PermissionsExt` adds `from_mode` to `std::fs::Permissions`,
/// so a fixture folder's mode is stated instead of following the run's mask.
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;
/// `Duration` is a stretch of time (sibling:
/// `Instant`,
/// a reading of the clock).
use std::time::Duration;

/// The switch a build made for tests takes the account's standard runtime folder from,
/// which no release build reads
/// (`src/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/session_runtime_directory_and_bus_address.rs`).
/// Why:
///  every command of this file removes `XDG_RUNTIME_DIR`,
///  so a test build that chose this machine's `/run/user/<uid>` would reach the account's running commit service;
///  naming a fixture folder here is how a control injects the standard folder instead.
const STANDARD_RUNTIME_DIRECTORY_SWITCH: &str =
    "CLI_GIT_TEST_ONLY_SESSION_STANDARD_RUNTIME_DIRECTORY";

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

/// What:
///  Runs one wrapped command under the ceiling its own `/usr/bin/timeout` line states.
/// Why:
///  `Command::output` waits with no end,
///  so a service that never answers would hold the test binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = outputOfWithinBound(command, seconds(Number(COMMIT_BOUND_SECONDS)));
/// ```
fn run_bounded(mut command: std::process::Command) -> Output {
    let ceiling: Duration = Duration::from_secs(
        COMMIT_BOUND_SECONDS
            .parse()
            .expect("the commit bound is a number of seconds"),
    );
    return output_of_within_bound(&mut command, ceiling).expect("the wrapped commit runs");
}

/// What:
///  A command without `XDG_RUNTIME_DIR` uses the account's standard runtime folder and reaches the service
///  already started there,
///  starting no second service under the home.
/// Why:
///  This is issue 7253's first point at the built command:
///  a sandbox without the variable must reach the login session's service in `/run/user/<uid>`,
///  not start a second one that cannot judge the same work.
#[test]
fn a_command_without_the_variable_reaches_the_service_in_the_standard_folder() {
    let (fixture, repo) = edited("standard-runtime-folder-serves");
    let standard: PathBuf = crate::support_fixture_service_start::short_runtime_directory(&fixture);
    std::fs::set_permissions(standard.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the standard runtime folder is this account's alone");
    // The first commit names the standard folder through `XDG_RUNTIME_DIR`, so the service it starts listens
    // there, as a login session's service does.
    let mut first: std::process::Command = wrapped_commit(
        &fixture,
        &repo,
        &["commit", "--message=second", "--", "a.txt"],
    );
    first
        .env("XDG_RUNTIME_DIR", standard.as_path())
        .env_remove("DBUS_SESSION_BUS_ADDRESS");
    let first_output: Output = run_bounded(first);
    let first_stderr: String = String::from_utf8_lossy(&first_output.stderr).into_owned();
    assert_eq!(first_output.status.code(), Some(0), "{first_stderr}");
    assert_eq!(newest_subject(&fixture, &repo), "second", "{first_stderr}");
    // The second commit has no variable and names the standard folder through the test switch, as a sandbox
    // without the variable finds it.
    std::fs::write(repo.join("a.txt"), "base\nmore\nand more\n").expect("a second edit");
    let mut second: std::process::Command = wrapped_commit(
        &fixture,
        &repo,
        &["commit", "--message=third", "--", "a.txt"],
    );
    second
        .env_remove("XDG_RUNTIME_DIR")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env(STANDARD_RUNTIME_DIRECTORY_SWITCH, standard.as_path());
    let second_output: Output = run_bounded(second);
    let second_stderr: String = String::from_utf8_lossy(&second_output.stderr).into_owned();
    assert_eq!(second_output.status.code(), Some(0), "{second_stderr}");
    assert_eq!(newest_subject(&fixture, &repo), "third", "{second_stderr}");
    // One service, in the standard folder, served both commits; nothing started under the home.
    let log: PathBuf = super::service_starts::the_log_beside(standard.as_path(), repo.as_path());
    let written: String =
        std::fs::read_to_string(log.as_path()).expect("the service's output is beside its address");
    assert_eq!(
        written.matches("started release=").count(),
        1,
        "one service started and no second one: {written}"
    );
    let home_runtime: PathBuf = fixture.root.join("home").join(".run");
    assert!(
        !home_runtime.exists(),
        "no service folder was made under the home: {}",
        home_runtime.display()
    );
    let instance: String = instance_of(repo.join(".git").as_path());
    let address: Bind = socket_address_of(standard.as_path(), instance.as_str());
    assert!(
        the_address_is_there(&address),
        "the service's address under the standard folder answers: {address:?}"
    );
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::ask_to_retire(&address);
    let began = std::time::Instant::now();
    while the_address_is_there(&address) && began.elapsed() < std::time::Duration::from_secs(15) {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    remove_settled(&fixture);
}

/// What:
///  Without `XDG_RUNTIME_DIR`,
///  `service status` finds the service listening in the account's standard runtime folder,
///  and `service stop-units-of-removed-worktrees` looks there instead of refusing.
/// Why:
///  Both read the variable alone and said that a running service was not there,
///  while the commit path and `service stop` found it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run(['service', 'status'], { XDG_RUNTIME_DIR: undefined }).code).toBe(0);
/// ```
#[test]
fn status_and_stop_units_without_the_variable_look_in_the_standard_folder() {
    let (fixture, repo) = edited("standard-runtime-folder-asked");
    let standard: PathBuf = crate::support_fixture_service_start::short_runtime_directory(&fixture);
    std::fs::set_permissions(standard.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the standard runtime folder is this account's alone");
    let mut first: std::process::Command = wrapped_commit(
        &fixture,
        &repo,
        &["commit", "--message=second", "--", "a.txt"],
    );
    first
        .env("XDG_RUNTIME_DIR", standard.as_path())
        .env_remove("DBUS_SESSION_BUS_ADDRESS");
    let first_output: Output = run_bounded(first);
    let first_stderr: String = String::from_utf8_lossy(&first_output.stderr).into_owned();
    assert_eq!(first_output.status.code(), Some(0), "{first_stderr}");
    let asked = |words: &[&str]| -> Output {
        let mut command: std::process::Command = wrapped_commit(&fixture, &repo, words);
        command
            .env_remove("XDG_RUNTIME_DIR")
            .env_remove("DBUS_SESSION_BUS_ADDRESS")
            .env(STANDARD_RUNTIME_DIRECTORY_SWITCH, standard.as_path());
        return run_bounded(command);
    };
    let status: Output = asked(&["monochromatic-git-policy-cli", "service", "status"]);
    let said: String = String::from_utf8_lossy(&status.stdout).into_owned();
    assert!(
        status.status.code() == Some(0) && said.contains("is running and answers"),
        "status finds the service: {said}{}",
        String::from_utf8_lossy(&status.stderr)
    );
    let units: Output = asked(&[
        "monochromatic-git-policy-cli",
        "service",
        "stop-units-of-removed-worktrees",
    ]);
    let refusal: String = String::from_utf8_lossy(&units.stderr).into_owned();
    assert_eq!(
        units.status.code(),
        Some(0),
        "there is a folder to look at: {refusal}"
    );
    let instance: String = instance_of(repo.join(".git").as_path());
    let address: Bind = socket_address_of(standard.as_path(), instance.as_str());
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::ask_to_retire(&address);
    let began = std::time::Instant::now();
    while the_address_is_there(&address) && began.elapsed() < std::time::Duration::from_secs(15) {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    remove_settled(&fixture);
}

/// What:
///  A command without `XDG_RUNTIME_DIR` keeps `.run` under the home when the standard folder is missing or open
///  to others.
/// Why:
///  issue 7253 chooses the standard folder only when it is there and closed to others;
///  any other standard folder must leave the old fallback in place.
#[test]
fn a_command_without_the_variable_keeps_the_home_when_the_standard_folder_is_not_usable() {
    for (name, open_mode) in [
        ("standard-runtime-missing", None),
        ("standard-runtime-open", Some(0o755)),
    ] {
        let (fixture, repo) = edited(name);
        let standard: PathBuf = fixture.root.join("standard-runtime-folder");
        if let Some(mode) = open_mode {
            std::fs::create_dir(standard.as_path()).expect("a standard folder to open");
            std::fs::set_permissions(standard.as_path(), std::fs::Permissions::from_mode(mode))
                .expect("the open standard folder's mode");
        }
        let mut command: std::process::Command = wrapped_commit(
            &fixture,
            &repo,
            &["commit", "--message=second", "--", "a.txt"],
        );
        command
            .env_remove("XDG_RUNTIME_DIR")
            .env_remove("DBUS_SESSION_BUS_ADDRESS")
            .env(STANDARD_RUNTIME_DIRECTORY_SWITCH, standard.as_path());
        let output: Output = run_bounded(command);
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_eq!(output.status.code(), Some(0), "{stderr}");
        assert_eq!(newest_subject(&fixture, &repo), "second", "{stderr}");
        let home_runtime: PathBuf = fixture.root.join("home").join(".run");
        let instance: String = instance_of(repo.join(".git").as_path());
        let address: Bind = socket_address_of(home_runtime.as_path(), instance.as_str());
        assert!(
            the_address_is_there(&address),
            "the service listens under the home when the standard folder is {name}: {address:?}"
        );
        let log: PathBuf =
            super::service_starts::the_log_beside(home_runtime.as_path(), repo.as_path());
        let written: String = std::fs::read_to_string(log.as_path())
            .expect("the service's output is beside its address under the home");
        assert_eq!(
            written.matches("started release=").count(),
            1,
            "one service started under the home: {written}"
        );
        assert!(
            !standard.join("monochromatic-git-policy-cli").exists(),
            "nothing was put in the standard folder: {}",
            standard.display()
        );
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::ask_to_retire(&address);
        let began = std::time::Instant::now();
        while the_address_is_there(&address) && began.elapsed() < std::time::Duration::from_secs(15)
        {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        remove_settled(&fixture);
    }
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
