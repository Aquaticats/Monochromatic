//! Verifies the privilege drop,
//! the cleared environment,
//! the timeout kill,
//! and the failure variants of the user client against fake client scripts.

/// The search path the client gets.
use crate::bounded_command::SECURE_PATH;
/// Client under test.
use crate::user_client::{
    ClientError,
    UserClient,
    client_command,
};
/// Executable mode for the fake client.
use std::os::unix::fs::PermissionsExt;
/// Fixture paths.
use std::path::{
    Path,
    PathBuf,
};
/// Bounded waits.
use std::time::{
    Duration,
    Instant,
};

/// Our own uid and gid,
/// so the privilege drop is a no-op in an unprivileged test.
fn own_ids() -> (u32, u32) {
    // SAFETY: getuid and getgid have no preconditions.
    return unsafe { (libc::getuid(), libc::getgid()) };
}

/// Makes an empty scratch directory for one test.
fn scratch(name: &str) -> PathBuf {
    let directory = crate::test_scratch::scratch_root()
        .join(format!("wg-quicker-client-{name}-{}", std::process::id()));
    let _removed = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("make the scratch directory");
    return directory;
}

/// Writes an executable script and returns its path.
fn script(
    directory: &Path,
    body: &str,
) -> PathBuf {
    let path = directory.join("client");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("write the fake client");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
        .expect("make the fake client executable");
    return path;
}

/// A root watcher drops to the user through `setpriv`,
/// and an unprivileged one runs the client directly.
#[test]
fn root_drops_to_the_user_before_calling_the_bus() {
    let arguments = vec!["--user".to_string(), "call".to_string()];
    let (program, full) = client_command("busctl", 1000, 1001, &arguments, true);
    assert_eq!(program, "setpriv");
    assert_eq!(
        full,
        [
            "--reuid",
            "1000",
            "--regid",
            "1001",
            "--clear-groups",
            "--no-new-privs",
            "busctl",
            "--user",
            "call"
        ]
    );
    let (direct, plain) = client_command("busctl", 1000, 1001, &arguments, false);
    assert_eq!(direct, "busctl");
    assert_eq!(plain, arguments);
}

/// The client sees only `PATH` and the user's runtime directory of the watcher's environment.
#[test]
fn the_client_environment_is_cleared() {
    // The watcher's own environment must hold something that could leak.
    assert!(
        std::env::vars().count() > 2,
        "the test process has a nearly empty environment"
    );
    let directory = scratch("env");
    let recorded = directory.join("env.txt");
    let fake = script(
        &directory,
        &format!("/usr/bin/env > '{}'", recorded.display()),
    );
    let client = UserClient {
        program: fake.to_string_lossy().into_owned(),
        timeout: Duration::from_secs(5),
    };
    let (uid, gid) = own_ids();
    client.run(uid, gid, &[]).expect("the client succeeds");
    let text = std::fs::read_to_string(recorded).expect("read the recorded environment");
    assert!(
        text.lines()
            .any(|line| return line == format!("PATH={SECURE_PATH}")),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|line| return line == format!("XDG_RUNTIME_DIR=/run/user/{uid}")),
        "{text}"
    );
    for forbidden in ["HOME=", "CARGO", "NEXTEST", "USER=", "LD_"] {
        assert!(
            !text.lines().any(|line| return line.starts_with(forbidden)),
            "{forbidden} leaked into {text}"
        );
    }
}

/// A client that outlives its timeout is killed and reaped,
/// and the failure says it timed out.
#[test]
fn a_client_past_its_timeout_is_killed() {
    let directory = scratch("timeout");
    let pid_file = directory.join("pid");
    let fake = script(
        &directory,
        &format!("echo $$ > '{}'\nexec /usr/bin/sleep 30", pid_file.display()),
    );
    let client = UserClient {
        program: fake.to_string_lossy().into_owned(),
        timeout: Duration::from_millis(300),
    };
    let (uid, gid) = own_ids();
    let started = Instant::now();
    let error = client
        .run(uid, gid, &[])
        .expect_err("the client is too slow");
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "the run waited for the client"
    );
    assert!(matches!(error, ClientError::TimedOut(_)), "{error}");
    assert!(error.to_string().contains("was killed"));
    let pid = std::fs::read_to_string(pid_file).expect("the client recorded its pid");
    assert!(
        !Path::new("/proc").join(pid.trim()).exists(),
        "the client {} is still alive",
        pid.trim()
    );
}

/// A failing client reports its status and its message,
/// and a missing client is a start failure.
#[test]
fn failures_name_their_cause() {
    let directory = scratch("failure");
    let fake = script(&directory, "echo 'boom' >&2\nexit 3");
    let client = UserClient {
        program: fake.to_string_lossy().into_owned(),
        timeout: Duration::from_secs(5),
    };
    let (uid, gid) = own_ids();
    let error = client.run(uid, gid, &[]).expect_err("the client fails");
    assert!(matches!(error, ClientError::Failed(_)));
    assert!(error.to_string().contains("boom"));
    assert!(error.to_string().contains("exit status: 3"));
    let missing = UserClient::new("/nonexistent/busctl");
    let start_error = missing.run(uid, gid, &[]).expect_err("no such client");
    assert!(matches!(start_error, ClientError::NotStarted(_)));
}

/// What the client printed is returned,
/// which is how the id of a notification is read.
#[test]
fn the_output_of_the_client_is_returned() {
    let directory = scratch("output");
    let fake = script(&directory, "echo 'u 42'");
    let client = UserClient {
        program: fake.to_string_lossy().into_owned(),
        timeout: Duration::from_secs(5),
    };
    let (uid, gid) = own_ids();
    assert_eq!(
        client.run(uid, gid, &[]).expect("the client succeeds"),
        "u 42\n"
    );
}

/// A client that writes more than a pipe holds is read while it runs.
/// Reading after the exit left it blocked on the full pipe until the timeout killed it:
/// the unit list of a manager with thousands of scopes is hundreds of kilobytes.
/// The default keeps the first 64 KiB,
/// and a larger limit keeps everything.
#[test]
fn output_larger_than_a_pipe_is_read_while_the_client_runs() {
    let directory = scratch("large-output");
    let fake = script(&directory, "head -c 300000 /dev/zero | tr '\\0' 'a'");
    let client = UserClient {
        program: fake.to_string_lossy().into_owned(),
        timeout: Duration::from_secs(10),
    };
    let (uid, gid) = own_ids();
    let started = Instant::now();
    let default = client
        .run(uid, gid, &[])
        .expect("a large output is not a failure");
    assert_eq!(default.len(), 65_536);
    let whole = client
        .run_limited(uid, gid, &[], 1_000_000)
        .expect("the larger limit keeps everything");
    assert_eq!(whole.len(), 300_000);
    assert!(
        started.elapsed() < Duration::from_secs(8),
        "the client waited for its timeout"
    );
}

/// A failing client that writes a large message on standard error does not hang either,
/// and the message is cut.
#[test]
fn a_failing_client_with_a_large_error_message_is_not_left_blocked() {
    let directory = scratch("large-error");
    let fake = script(
        &directory,
        "head -c 300000 /dev/zero | tr '\\0' 'e' >&2\nexit 3",
    );
    let client = UserClient {
        program: fake.to_string_lossy().into_owned(),
        timeout: Duration::from_secs(10),
    };
    let (uid, gid) = own_ids();
    let started = Instant::now();
    let error = client.run(uid, gid, &[]).expect_err("the client fails");
    assert!(
        matches!(&error, ClientError::Failed(text) if text.contains("exited with") && text.len() < 70_000),
        "{} bytes",
        error.to_string().len()
    );
    assert!(started.elapsed() < Duration::from_secs(8));
}

/// A reader that cannot be started for the error stream kills the client at once.
/// Without a reader a client that writes much to its error stream blocks on the full pipe until the timeout kills it,
/// so the failure would arrive after the whole timeout and not at once;
/// the first reader starts normally,
/// so the check also shows the output reader is not left behind.
#[test]
fn an_error_reader_that_cannot_start_ends_the_client_at_once() {
    let directory = scratch("reader-fails");
    let pid_file = directory.join("pid");
    let fake = script(
        &directory,
        &format!(
            "echo $$ > '{}'\nhead -c 300000 /dev/zero | tr '\\0' 'e' >&2\nexec /usr/bin/sleep 30",
            pid_file.display()
        ),
    );
    let client = UserClient {
        program: fake.to_string_lossy().into_owned(),
        timeout: Duration::from_secs(20),
    };
    let (uid, gid) = own_ids();
    let calls = std::cell::Cell::new(0_u32);
    let starter = |stream: Box<dyn std::io::Read + Send>, limit: u64| {
        calls.set(calls.get() + 1);
        if calls.get() == 2 {
            // Wait until the client is running and has written its pid, so the check below has a process to look for.
            for _ in 0..200 {
                if pid_file.exists() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            return Err(std::io::Error::other("no thread for the error reader"));
        }
        return crate::user_client::start_reader(stream, limit);
    };
    let started = Instant::now();
    let error = client
        .run_with_readers(uid, gid, &[], 65_536, &starter)
        .expect_err("the error reader cannot start");
    assert!(
        matches!(&error, ClientError::Failed(text) if text.contains("the error output of") && text.contains("could not start")),
        "{error}"
    );
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "the failure waited for the timeout"
    );
    let pid = std::fs::read_to_string(&pid_file).expect("the client wrote its pid");
    assert!(
        !Path::new(&format!("/proc/{}", pid.trim())).exists(),
        "the client {} was left running or unreaped",
        pid.trim()
    );
}

/// A process the client left behind holding a pipe write end does not stall the
/// manager call past the client timeout, and the output already written is kept.
#[test]
fn a_pipe_held_open_by_a_grandchild_does_not_stall_the_client() {
    let directory = scratch("held-pipe");
    let pid_file = directory.join("grandchild.pid");
    let fake = script(
        &directory,
        &format!(
            "sleep 5 & echo $! > '{}'; echo 'u 42'",
            pid_file.display()
        ),
    );
    let client = UserClient {
        program: fake.to_string_lossy().into_owned(),
        timeout: Duration::from_millis(500),
    };
    let (uid, gid) = own_ids();
    let started = Instant::now();
    let result = client.run(uid, gid, &[]);
    let pid_text = std::fs::read_to_string(&pid_file).expect("the grandchild wrote its pid");
    if let Ok(pid) = pid_text.trim().parse::<i32>() {
        // SAFETY: the fixture wrote the pid of the process it started.
        let _killed = unsafe { libc::kill(pid, libc::SIGKILL) };
    }
    let elapsed = started.elapsed();
    let _removed = std::fs::remove_dir_all(&directory);
    assert!(
        elapsed < Duration::from_secs(2),
        "the client call waited {elapsed:?} for the pipe holder"
    );
    assert_eq!(result.expect("the client succeeded"), "u 42\n");
}
