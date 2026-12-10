//! What:
//!  The built executable's service mode (`monochromatic-git-policy-cli monochromatic-git-policy-cli service run`):
//! the invariants that the service is a mode of
//!  the wrapper and not a second program.
//! Why:
//!  The release ships one executable,
//! `monochromatic-git-policy-cli`,
//! and the commit service is a mode of it rather than a program of its own,
//! so a person's `git monochromatic-git-policy-cli service run` reaches the same code the service manager starts.
//!  A start with no socket from the manager and no named address must be refused and leave no server and no directory;
//! a
//!  `--git` that is the wrapper itself must be refused (owner:
//! "We should never invoke ourselves recursively.");
//! the words
//!  count only first,
//! so a global option of Git in front never selects the mode.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(run(wrapper, ['monochromatic-git-policy-cli', 'service', 'run', '--journal', dir]).code).toBe(3); expect(exists(dir)).toBe(false);
//! ```

use super::support::{
    hermetic,
    wrapped,
};
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_log::{
    kept_stderr_pipe,
    service_log,
};
use crate::support_fixture_service_start::{
    service_command,
    service_executable,
    short_runtime_directory,
};
use crate::support_running_a_command_and_reading_the_answer::repository;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest a control waits for a start to end:
/// far beyond what a refusal needs,
/// so only a hang reaches it.
const PATIENCE: Duration = Duration::from_secs(60);

/// How long a control waits before it takes an absent file to stay absent.
const SETTLE: Duration = Duration::from_millis(500);

/// Waits for `child` to end within `PATIENCE`,
/// and gives its output;
/// a child still running then is killed,
/// reaped under the same bound,
/// and the control fails.
/// Why the pipes are taken before the wait:
///  the reap takes the child by value,
///  and the two pipes are what `wait_with_output` would have read,
///  which the crate's non-blocking reader gives after the child has ended (`what_the_pipe_holds`).
fn finished(mut child: Child) -> Output {
    // What: the child's two pipes, taken out of it so the reap below can own the child and these still hold its bytes.
    // Why:  a pipe a descendant of the child keeps open is read without waiting for its end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = child.stdout; const err = child.stderr;
    // ```
    let out: Option<std::process::ChildStdout> = child.stdout.take();
    let err: Option<std::process::ChildStderr> = child.stderr.take();
    let began: Instant = Instant::now();
    loop {
        // What: `try_wait` answers the child's status once it has ended, and reaps it in that moment.
        // Why:  the wait for the end is this control's own, and its bound is `PATIENCE`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = child.tryWait(); if (status !== undefined) return { status, stdout: whatThePipeHolds(out), stderr: whatThePipeHolds(err) };
        // ```
        if let Some(status) = child.try_wait().expect("the child's state") {
            let stdout: Vec<u8> = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(out);
            let stderr: Vec<u8> = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(err);
            return Output {
                status,
                stdout,
                stderr,
            };
        }
        if began.elapsed() >= PATIENCE {
            let _killed = child.kill();
            let _waited: std::io::Result<std::process::ExitStatus> = wait_within(child, PATIENCE);
            panic!("the start was still running after {PATIENCE:?}: a refusal ends at once");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A person types `git monochromatic-git-policy-cli service run`:
/// the manager passed no socket and no address is named,
/// so the start is refused with
///  the reason and the way forward,
/// exits without listening,
/// and creates nothing,
/// not even the journal directory.
#[test]
fn a_start_with_no_socket_and_no_address_is_refused_and_creates_nothing() {
    let fixture: Fixture = fixture("service-mode-no-socket");
    let journal: PathBuf = fixture.root.join("journal-not-made");
    for (label, listen_pid, listen_fds) in [
        ("no variables", None, None),
        ("a socket for another process", Some("1"), Some("1")),
        ("a count of none", Some("1"), Some("0")),
    ] {
        let mut command = wrapped(&fixture);
        command
            .args([
                "monochromatic-git-policy-cli",
                "service",
                "run",
                "--journal",
            ])
            .arg(&journal);
        if let (Some(pid), Some(fds)) = (listen_pid.as_ref(), listen_fds.as_ref()) {
            command.env("LISTEN_PID", pid).env("LISTEN_FDS", fds);
        }
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
        let output: Output = finished(spawn_owned(&mut command).expect("the wrapper starts"));
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_eq!(
            output.status.code(),
            Some(git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::EXIT_NOT_LISTENING),
            "{label}: {stderr}"
        );
        assert!(
            stderr.contains("started by the service manager") && stderr.contains("--path <socket>"),
            "{label}: {stderr}"
        );
        assert!(
            !journal.exists(),
            "{label}: a refused start left a directory"
        );
    }
    // Also without any option: the refusal names the manager, not a missing option.
    let refused: Child = spawn_owned(
        wrapped(&fixture)
            .args(["monochromatic-git-policy-cli", "service", "run"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    )
    .expect("the wrapper starts");
    let bare: Output = finished(refused);
    assert!(
        String::from_utf8_lossy(&bare.stderr).contains("started by the service manager"),
        "{}",
        String::from_utf8_lossy(&bare.stderr)
    );
    remove(&fixture);
}

/// The words select the mode only first:
/// behind a global option of Git they are an unknown management command,
/// which the
///  wrapper refuses with its usage,
/// and no server starts and no socket appears.
#[test]
fn the_words_behind_a_global_option_start_no_server() {
    let fixture: Fixture = fixture("service-mode-behind-option");
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    let socket: PathBuf = fixture.root.join("stray.sock");
    let refused: Child = spawn_owned(
        wrapped(&fixture)
            .arg("-C")
            .arg(&repo)
            .args([
                "monochromatic-git-policy-cli",
                "service",
                "run",
                "--journal",
            ])
            .arg(fixture.root.join("journal-not-made"))
            .arg("--path")
            .arg(&socket)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    )
    .expect("the wrapper starts");
    let output: Output = finished(refused);
    assert!(
        !output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("Usage: git monochromatic-git-policy-cli"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::thread::sleep(SETTLE);
    assert!(!socket.exists(), "a socket appeared");
    assert!(!fixture.root.join("journal-not-made").exists());
    remove(&fixture);
}

/// Starts the service mode with `--git` set to `git`,
/// on a path socket of the fixture,
/// and gives its end.
fn run_with_git(
    fixture: &Fixture,
    git: &Path,
    label: &str,
) -> (Output, PathBuf) {
    let socket: PathBuf = fixture.root.join(format!("{label}.sock"));
    let service: Child = spawn_owned(
        service_command()
            .arg("--journal")
            .arg(fixture.root.join(format!("journal-{label}")))
            .arg("--git")
            .arg(git)
            .arg("--path")
            .arg(&socket)
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped()),
    )
    .expect("the service mode starts");
    let output: Output = finished(service);
    return (output, socket);
}

/// A `--git` that is the wrapper (the built file,
/// the fixture's hard link of it,
/// the `git` link to it,
/// or a byte copy) is
///  refused at once with the way out,
/// and nothing listens.
#[test]
fn a_git_that_is_the_wrapper_is_refused() {
    let fixture: Fixture = fixture("service-mode-git-is-wrapper");
    let copy: PathBuf = fixture.root.join("copy-of-the-wrapper");
    std::fs::copy(service_executable(), &copy).expect("a byte copy of the executable");
    for (label, git) in [
        ("built", PathBuf::from(service_executable())),
        ("linked", fixture.wrapper.clone()),
        ("git-link", fixture.root.join("bin/git")),
        ("copy", copy),
    ] {
        let (output, socket) = run_with_git(&fixture, git.as_path(), label);
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_eq!(
            output.status.code(),
            Some(git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::EXIT_REFUSED),
            "{label}: {stderr}"
        );
        assert!(
            stderr.contains("would start monochromatic-git-policy-cli again")
                && stderr.contains("/usr/bin/git"),
            "{label}: {stderr}"
        );
        assert!(!socket.exists(), "{label}: a refused start listened");
    }
    remove(&fixture);
}

/// The control that the refusal can fail:
/// the same start with the real Git listens,
/// answers a connection and ends when told.
#[test]
fn the_same_start_with_the_real_git_listens() {
    let fixture: Fixture = fixture("service-mode-real-git");
    // The socket's name must fit `SUN_LEN`, which a fixture root under a deep checkout does not; the short directory is the one
    //  the fixture's own services put their sockets in.
    let runtime: PathBuf = short_runtime_directory(&fixture);
    let socket: PathBuf = runtime.join("real.sock");
    let (kept_log, when_the_copy_ends): (std::os::fd::OwnedFd, std::sync::mpsc::Receiver<()>) =
        kept_stderr_pipe(fixture.root.as_path()).expect("a pipe for the service's log");
    let mut command = service_command();
    hermetic(
        &mut command,
        &fixture,
        std::ffi::OsStr::new("/usr/bin:/bin"),
    );
    let mut child: Child = spawn_owned(
        command
            .arg("--journal")
            .arg(fixture.root.join("journal-real"))
            .args(["--git", "/usr/bin/git", "--path"])
            .arg(&socket)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            // The service says why it ended only on its own error stream, which a panic would lose with the fixture.
            .stderr(Stdio::from(kept_log)),
    )
    .expect("the service mode starts");
    let began: Instant = Instant::now();
    while std::os::unix::net::UnixStream::connect(&socket).is_err() {
        let ended: Option<std::process::ExitStatus> = child.try_wait().expect("state");
        if ended.is_some() {
            // The service's own end closed its stream, so the copy of it ends; the message waits for that instead of
            //  racing the thread that carries what it said.
            let _waited: Result<(), std::sync::mpsc::RecvTimeoutError> = when_the_copy_ends
                .recv_timeout(crate::support_fixture_service::SERVICE_LOG_END_BOUND);
        }
        assert!(
            ended.is_none(),
            "the service ended ({ended:?}) before it listened at {}; {}",
            socket.display(),
            service_log(fixture.root.as_path())
        );
        assert!(
            began.elapsed() < PATIENCE,
            "the service never listened at {}; {}",
            socket.display(),
            service_log(fixture.root.as_path())
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let _killed = child.kill();
    let _waited: std::io::Result<std::process::ExitStatus> = wait_within(child, PATIENCE);
    remove(&fixture);
    let _removed = std::fs::remove_dir_all(runtime.as_path());
}
