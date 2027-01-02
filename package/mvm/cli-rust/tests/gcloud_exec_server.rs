//! What:
//!     Runs the built Rust `mvm --backend gcloud exec` with `MVM_SERVER=1` against the Google tests' stand-ins,
//!     and checks what reaches the caller while the command runs,
//!     its input,
//!     the ending of the command on a client signal,
//!     and its status.
//! Why:
//!     With the switch on,
//!     exec must run in the account's server as list does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-exec-server.test.ts: run mvm exec with MVM_SERVER=1 over the stand-ins.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the signals, `/bin/sh` and the stand-in programs are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the shared sandbox,
/// stand-ins and program runner.
#[allow(dead_code)]
mod gcloud_exec_support;
/// Import the shared helpers this file uses.
use gcloud_exec_support::{
    BIN,
    NAME,
    Sandbox,
    TestServer,
    make_sandbox,
    node_on_path,
    open_kept_connection,
    ordinary_instance,
    program_command,
    start_server,
};
/// Import the filesystem calls that write the release and read the guest's files.
use std::fs;
/// Import the reading trait of the stream reader threads.
use std::io::Read;
/// Import `ExitStatusExt` to read the signal that ended the client.
use std::os::unix::process::ExitStatusExt as _;
/// Import the owned path type of the guest's files.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process types and stream choices of the spawned client.
use std::process::{
    Child,
    ExitStatus,
    Stdio,
};
/// Import the reference-counted buffer and mutex the reader threads fill.
use std::sync::{
    Arc,
    Mutex,
};
/// Import the thread handle and sleep of the waits.
use std::thread;
/// Import the time types that bound the waits.
use std::time::{
    Duration,
    Instant,
};

/// Environment variable that switches the server on in the built program.
const SERVER_SWITCH_ENV: &str = "MVM_SERVER";
/// Test-only environment variable that shortens the server's idle time.
const SERVER_IDLE_MS_ENV: &str = "MVM_TEST_SERVER_IDLE_MS";
/// Test-only environment variable that names the server build.
const SERVER_BUILD_ID_ENV: &str = "MVM_TEST_SERVER_BUILD_ID";

/// The environment of every exec client in this file.
fn server_environment() -> [(&'static str, &'static str); 3] {
    return [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "300"),
        (SERVER_BUILD_ID_ENV, "build-exec"),
    ];
}

/// The server's log file path inside one sandbox's runtime folder.
fn server_log_path(sandbox: &Sandbox) -> PathBuf {
    return sandbox
        .runtime
        .join("monochromatic-mvm")
        .join("mvm-server.log");
}

/// Start one exec client for this sandbox with its output and error piped.
fn start_exec_client(
    args: &[&str],
    sandbox: &Sandbox,
    server: &TestServer,
) -> Child {
    return program_command(
        Path::new(BIN),
        &[],
        args,
        sandbox,
        server,
        &server_environment(),
    )
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("the exec client must start");
}

/// Read one pipe into a shared buffer on a thread.
fn read_in_background<R: Read + Send + 'static>(
    mut pipe: R
) -> (Arc<Mutex<Vec<u8>>>, thread::JoinHandle<()>) {
    // What: the buffer both the reader thread and the test write and read.
    // Why:  the test looks at what arrived while the command still runs.
    let bytes: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
    let shared: Arc<Mutex<Vec<u8>>> = Arc::clone(&bytes);
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        let mut buffer: [u8; 4096] = [0; 4096];
        loop {
            match pipe.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => {
                    let mut held = match shared.lock() {
                        Ok(guard) => guard,
                        Err(poisoned) => poisoned.into_inner(),
                    };
                    held.extend_from_slice(&buffer[..count]);
                }
                Err(_) => break,
            }
        }
    });
    return (bytes, handle);
}

/// Read the text one shared reader buffer holds.
fn text_of(bytes: &Arc<Mutex<Vec<u8>>>) -> String {
    let held = match bytes.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    return String::from_utf8_lossy(held.as_slice()).into_owned();
}

/// Wait until one shared reader buffer holds `needle`,
/// or the bound passes.
fn wait_for_text(
    bytes: &Arc<Mutex<Vec<u8>>>,
    needle: &str,
    bound: Duration,
) -> bool {
    let deadline: Instant = Instant::now() + bound;
    while Instant::now() < deadline {
        if text_of(bytes).contains(needle) {
            return true;
        }
        thread::sleep(Duration::from_millis(20));
    }
    return text_of(bytes).contains(needle);
}

/// Wait until one path exists,
/// or the bound passes.
fn wait_for_path(
    path: &Path,
    bound: Duration,
) -> bool {
    let deadline: Instant = Instant::now() + bound;
    while Instant::now() < deadline {
        if path.exists() {
            return true;
        }
        thread::sleep(Duration::from_millis(20));
    }
    return path.exists();
}

/// Wait until one child ends,
/// killing it when the bound passes.
fn wait_for_exit(
    child: &mut Child,
    bound: Duration,
) -> ExitStatus {
    let deadline: Instant = Instant::now() + bound;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status,
            Ok(None) => {}
            Err(error) => panic!("the client could not be waited for: {error}"),
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            panic!("the client did not end before the bound");
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// Output and errors written before the command ends reach the caller before it ends.
#[test]
fn output_and_errors_arrive_while_the_command_runs() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-server-stream-", node.as_path());
    open_kept_connection(&sandbox, &server, node.as_path());
    let guest: PathBuf = sandbox.state.join("guest");
    let release: PathBuf = guest.join("release");
    let command: &str = "printf 'out-one\\n'; printf 'err-one\\n' >&2; while [ ! -e release ]; do sleep 0.05; done; printf 'out-two\\n'; printf 'err-two\\n' >&2; exit 5";
    let args: [&str; 4] = ["exec", NAME, "--", command];
    let mut child: Child = start_exec_client(args.as_slice(), &sandbox, &server);
    let (stdout_bytes, stdout_reader) =
        read_in_background(child.stdout.take().expect("stdout must be piped"));
    let (stderr_bytes, stderr_reader) =
        read_in_background(child.stderr.take().expect("stderr must be piped"));
    let saw_stdout: bool = wait_for_text(&stdout_bytes, "out-one\n", Duration::from_secs(4));
    let saw_stderr: bool = wait_for_text(&stderr_bytes, "err-one\n", Duration::from_secs(4));
    fs::write(release.as_path(), "").expect("the release file must be writable");
    let status: ExitStatus = wait_for_exit(&mut child, Duration::from_secs(10));
    let _ = stdout_reader.join();
    let _ = stderr_reader.join();
    thread::sleep(Duration::from_millis(500));
    assert!(
        saw_stdout,
        "standard output must arrive before the command ends"
    );
    assert!(
        saw_stderr,
        "standard error must arrive before the command ends"
    );
    assert_eq!(status.code(), Some(5));
    assert_eq!(text_of(&stdout_bytes), "out-one\nout-two\n");
    assert_eq!(text_of(&stderr_bytes), "err-one\nerr-two\n");
}

/// The caller's input reaches the command that asks for it with `--stdin`.
#[test]
fn standard_input_reaches_the_command() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-server-stdin-", node.as_path());
    open_kept_connection(&sandbox, &server, node.as_path());
    let args: [&str; 5] = ["exec", "--stdin", NAME, "--", "cat"];
    let mut child: Child = start_exec_client(args.as_slice(), &sandbox, &server);
    let mut input = child.stdin.take().expect("stdin must be piped");
    use std::io::Write as _;
    let _ = input.write_all(b"hello from the caller\n");
    let _ = input.flush();
    let (stdout_bytes, stdout_reader) =
        read_in_background(child.stdout.take().expect("stdout must be piped"));
    let saw_input: bool = wait_for_text(
        &stdout_bytes,
        "hello from the caller\n",
        Duration::from_secs(4),
    );
    drop(input);
    let status: ExitStatus = wait_for_exit(&mut child, Duration::from_secs(10));
    let _ = stdout_reader.join();
    thread::sleep(Duration::from_millis(500));
    assert!(
        saw_input,
        "the command must echo the input while it reads it"
    );
    assert_eq!(status.code(), Some(0));
    assert_eq!(text_of(&stdout_bytes), "hello from the caller\n");
}

/// Send one signal to the client after its guest command started and answer its status.
fn signal_the_client_after_its_guest_started(signal: i32) -> (ExitStatus, bool) {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-server-signal-", node.as_path());
    open_kept_connection(&sandbox, &server, node.as_path());
    let command: &str = "printf started > started; while [ ! -e hold-release ]; do sleep 0.05; done; printf done > done";
    let args: [&str; 4] = ["exec", NAME, "--", command];
    let mut child: Child = program_command(
        Path::new(BIN),
        &[],
        args.as_slice(),
        &sandbox,
        &server,
        &server_environment(),
    )
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("the exec client must start");
    let started: PathBuf = sandbox.state.join("guest").join("started");
    assert!(
        wait_for_path(started.as_path(), Duration::from_secs(30)),
        "the guest command must start before the signal"
    );
    let result = unsafe { libc::kill(child.id() as i32, signal) };
    assert_eq!(result, 0, "the signal must reach the started client");
    let status: ExitStatus = wait_for_exit(&mut child, Duration::from_secs(10));
    thread::sleep(Duration::from_millis(900));
    let done: bool = sandbox.state.join("guest").join("done").exists();
    thread::sleep(Duration::from_millis(500));
    return (status, done);
}

/// Ctrl-C on the client ends the command in the server and the client by SIGINT.
#[test]
fn ctrl_c_of_the_client_ends_the_command() {
    let (status, done) = signal_the_client_after_its_guest_started(libc::SIGINT);
    assert_eq!(status.signal(), Some(libc::SIGINT));
    assert!(!done, "the guest command must not finish after Ctrl-C");
}

/// SIGTERM on the client ends the command in the server and the client by SIGTERM.
#[test]
fn sigterm_of_the_client_ends_the_command() {
    let (status, done) = signal_the_client_after_its_guest_started(libc::SIGTERM);
    assert_eq!(status.signal(), Some(libc::SIGTERM));
    assert!(!done, "the guest command must not finish after SIGTERM");
}

/// A client that is simply gone ends its command in the server.
#[test]
fn a_client_that_is_gone_ends_the_command() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-server-gone-", node.as_path());
    open_kept_connection(&sandbox, &server, node.as_path());
    let command: &str = "printf started > started; while [ ! -e hold-release ]; do sleep 0.05; done; printf done > done";
    let args: [&str; 4] = ["exec", NAME, "--", command];
    let mut child: Child = program_command(
        Path::new(BIN),
        &[],
        args.as_slice(),
        &sandbox,
        &server,
        &server_environment(),
    )
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("the exec client must start");
    let guest: PathBuf = sandbox.state.join("guest");
    assert!(
        wait_for_path(guest.join("started").as_path(), Duration::from_secs(30)),
        "the guest command must start before the client is killed"
    );
    let result = unsafe { libc::kill(child.id() as i32, libc::SIGKILL) };
    assert_eq!(result, 0, "the kill must reach the started client");
    let status: ExitStatus = wait_for_exit(&mut child, Duration::from_secs(10));
    assert_eq!(status.signal(), Some(libc::SIGKILL));
    thread::sleep(Duration::from_millis(500));
    fs::write(guest.join("hold-release").as_path(), "").expect("the release file must be writable");
    thread::sleep(Duration::from_millis(500));
    assert!(
        !guest.join("done").exists(),
        "the guest command must not finish after its client is gone"
    );
}

/// The status and both streams are the command's answer given by the server.
#[test]
fn the_status_and_streams_are_the_commands_through_the_server() {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-server-status-", node.as_path());
    open_kept_connection(&sandbox, &server, node.as_path());
    let args: [&str; 4] = [
        "exec",
        NAME,
        "--",
        "printf 'out\\n'; printf 'err\\n' >&2; exit 7",
    ];
    let output = program_command(
        Path::new(BIN),
        &[],
        args.as_slice(),
        &sandbox,
        &server,
        &server_environment(),
    )
    .output()
    .expect("the exec client must start");
    let log_exists: bool = server_log_path(&sandbox).exists();
    thread::sleep(Duration::from_millis(500));
    assert!(
        log_exists,
        "the exec command must be answered by the server"
    );
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(output.stdout.as_slice(), b"out\n");
    assert_eq!(output.stderr.as_slice(), b"err\n");
}
