//! What:
//!     Runs the built Rust `mvm shutdown` against a keep-alive HTTP stand-in for Google Cloud
//!     with and without an account server.
//! Why:
//!     `mvm shutdown` ends the account's server and says so in one line,
//!     says no server runs and succeeds when none does,
//!     refuses words that have no meaning for it,
//!     and a server with a command under way finishes it,
//!     takes no new one and ends while `mvm shutdown` names what it waits for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mvm-shutdown.test.ts: start a stand-in, run the built mvm shutdown and check the server's end.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-in server, the runtime folder and the process calls are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the JSON value type that builds the stand-in's answers.
use serde_json::Value;

/// Import the filesystem calls that make the sandbox and read its records.
use std::fs;

/// Import the TCP listener and stream types of the stand-in.
use std::net::{
    TcpListener,
    TcpStream,
};

/// Import the borrowed and owned path types of the sandbox and the built program.
use std::path::PathBuf;

/// Import the process builder that starts the built program,
/// the child it starts,
/// and its collected output.
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};

/// Import the shared stop flag and the recorded connections and requests.
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

/// Import the thread handle and sleep used by the stand-in and the waits.
use std::thread;

/// Import the duration and moment types of the stand-in's delay and the waits.
use std::time::{
    Duration,
    Instant,
};

/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// Import the shared helper that turns the logger's file sink off.
use file_sink_off::with_file_sink_off;

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Made-up project id the stand-in and the program read.
const PROJECT: &str = "blue-example-project";

/// Made-up zone the stand-in lists and the program searches.
const ZONE: &str = "us-central1-a";

/// Environment variable that switches the server on in the built program.
const SERVER_SWITCH_ENV: &str = "MVM_SERVER";

/// Test-only environment variable that shortens the server's idle time.
const SERVER_IDLE_MS_ENV: &str = "MVM_TEST_SERVER_IDLE_MS";

/// Test-only environment variable that makes one build's identity differ from another.
const SERVER_BUILD_ID_ENV: &str = "MVM_TEST_SERVER_BUILD_ID";

/// Folder name under the runtime folder that holds the server's log.
const SERVER_LOG_FOLDER: &str = "monochromatic-mvm";

/// File name of the server's log under that folder.
const SERVER_LOG_FILE: &str = "mvm-server.log";

/// The build identity the server and the shutdown call share in these cases.
const BUILD_ID: &str = "build-shutdown";

/// What the stand-in recorded about accepted connections and request lines.
struct ServerLog {
    /// Number of connections accepted since the last reset.
    connections: usize,
    /// Request targets seen since the last reset.
    requests: Vec<String>,
}

/// A running local HTTP stand-in that keeps connections open between requests.
struct TestServer {
    /// URL ending at the compute v1 path,
    /// handed to the program.
    api_url: String,
    /// Flag that stops the accept loop and its workers.
    stop: Arc<AtomicBool>,
    /// Handle of the accept loop thread.
    handle: Option<thread::JoinHandle<()>>,
    /// Recorded connections and requests.
    log: Arc<Mutex<ServerLog>>,
}

impl Drop for TestServer {
    /// Stop the accept loop and join its thread when the stand-in goes out of scope.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Build the instances answer with one running machine.
fn instances_body() -> String {
    let mut instance = serde_json::Map::new();
    instance.insert("name".to_owned(), Value::from("mvm-ms-01"));
    instance.insert("status".to_owned(), Value::from("RUNNING"));
    instance.insert(
        "machineType".to_owned(),
        Value::from(format!(
            "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{ZONE}/machineTypes/n4-standard-16"
        )),
    );
    instance.insert(
        "zone".to_owned(),
        Value::from(format!(
            "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{ZONE}"
        )),
    );
    let mut root = serde_json::Map::new();
    root.insert(
        "items".to_owned(),
        Value::Array(vec![Value::Object(instance)]),
    );
    return Value::Object(root).to_string();
}

/// Build the machine-types answer with the listed machine's size.
fn machine_types_body() -> String {
    let mut offered = serde_json::Map::new();
    offered.insert("name".to_owned(), Value::from("n4-standard-16"));
    offered.insert("zone".to_owned(), Value::from(ZONE));
    offered.insert("guestCpus".to_owned(), Value::from(16));
    offered.insert("memoryMb".to_owned(), Value::from(65536));
    let mut root = serde_json::Map::new();
    root.insert(
        "items".to_owned(),
        Value::Array(vec![Value::Object(offered)]),
    );
    return Value::Object(root).to_string();
}

/// Start a keep-alive stand-in answering zones,
/// instances and machine types,
/// each answer after `delay`.
fn start_server(delay: Duration) -> TestServer {
    let listener: TcpListener =
        TcpListener::bind("127.0.0.1:0").expect("the stand-in server must bind a free port");
    let port: u16 = listener
        .local_addr()
        .expect("the stand-in server must report its address")
        .port();
    listener
        .set_nonblocking(true)
        .expect("the stand-in listener must be non-blocking");
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let log: Arc<Mutex<ServerLog>> = Arc::new(Mutex::new(ServerLog {
        connections: 0,
        requests: Vec::new(),
    }));
    let worker_stop: Arc<AtomicBool> = Arc::clone(&stop);
    let worker_log: Arc<Mutex<ServerLog>> = Arc::clone(&log);
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        while !worker_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _address)) => {
                    {
                        let mut held = worker_log
                            .lock()
                            .unwrap_or_else(|error| return error.into_inner());
                        held.connections += 1;
                    }
                    let stop_for_connection: Arc<AtomicBool> = Arc::clone(&worker_stop);
                    let log_for_connection: Arc<Mutex<ServerLog>> = Arc::clone(&worker_log);
                    thread::spawn(move || {
                        handle_connection(stream, stop_for_connection, log_for_connection, delay);
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });
    return TestServer {
        api_url: format!("http://127.0.0.1:{port}/compute/v1"),
        stop,
        handle: Some(handle),
        log,
    };
}

/// Read requests from one connection and answer each one while keeping it open,
/// after `delay`.
fn handle_connection(
    mut stream: TcpStream,
    stop: Arc<AtomicBool>,
    log: Arc<Mutex<ServerLog>>,
    delay: Duration,
) {
    use std::io::{
        Read,
        Write,
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunk: [u8; 1024] = [0; 1024];
    loop {
        if stop.load(Ordering::SeqCst) {
            return;
        }
        let header_end: Option<usize> = buffer
            .windows(4)
            .position(|window| return window == b"\r\n\r\n");
        if header_end.is_none() {
            match stream.read(&mut chunk) {
                Ok(0) => return,
                Ok(count) => buffer.extend_from_slice(&chunk[..count]),
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock
                        || error.kind() == std::io::ErrorKind::TimedOut =>
                {
                    continue;
                }
                Err(_) => return,
            }
            continue;
        }
        let end: usize = header_end.unwrap_or(0) + 4;
        let head: Vec<u8> = buffer.drain(..end).collect();
        let text: String = String::from_utf8_lossy(head.as_slice()).into_owned();
        let target: String = text
            .lines()
            .next()
            .and_then(|line| return line.split_whitespace().nth(1))
            .unwrap_or("")
            .to_owned();
        {
            let mut held = log.lock().unwrap_or_else(|error| return error.into_inner());
            held.requests.push(target.clone());
        }
        let path: &str = target.split('?').next().unwrap_or("");
        let (status, body): (u16, String) = if path.ends_with("/machineTypes") {
            (200, machine_types_body())
        } else if path.contains("/instances") {
            (200, instances_body())
        } else {
            (404, String::from("{\"error\":{\"message\":\"not found\"}}"))
        };
        let response: String = format!(
            "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        thread::sleep(delay);
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    }
}

/// One case's disposable folders.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder the program and its server read.
    home: PathBuf,
    /// The provider-record folder with a fresh sweep stamp.
    records: PathBuf,
    /// The runtime folder holding the server's log and address.
    runtime: PathBuf,
}

/// Build a sandbox with an empty home,
/// a fresh sweep stamp and a private runtime folder.
fn make_sandbox(prefix: &str) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    fs::create_dir_all(records.as_path()).expect("the records folder must be creatable");
    fs::write(records.join("gcloud-gone-run-sweep-at").as_path(), "")
        .expect("the fresh sweep stamp must be writable");
    let runtime: PathBuf = root.path().join("runtime");
    fs::create_dir_all(runtime.as_path()).expect("the runtime folder must be creatable");
    return Sandbox {
        _root: root,
        home,
        records,
        runtime,
    };
}

/// The server log path of one sandbox.
fn server_log_path(sandbox: &Sandbox) -> PathBuf {
    return sandbox
        .runtime
        .join(SERVER_LOG_FOLDER)
        .join(SERVER_LOG_FILE);
}

/// Build the command that runs the built program with the caller's arguments.
fn program_command(
    sandbox: &Sandbox,
    api_url: &str,
    arguments: &[&str],
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(BIN);
    command.args(arguments);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("XDG_RUNTIME_DIR", sandbox.runtime.as_os_str());
    command.env("MVM_GCLOUD_PROJECT", PROJECT);
    command.env("MVM_GCLOUD_ZONES", ZONE);
    command.env("MVM_GCLOUD_COMPUTE_API_URL", api_url);
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MONOCHROMATIC_WARN", "false");
    command.env("MONOCHROMATIC_LOG_CONSOLE", "off");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return with_file_sink_off(command);
}

/// Run one listing and answer its status,
/// standard output and standard error.
fn run_list(
    sandbox: &Sandbox,
    api_url: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    return program_command(
        sandbox,
        api_url,
        &["--backend", "gcloud", "list"],
        extra_env,
    )
    .output()
    .expect("the built program must start");
}

/// Run `mvm shutdown` with the given environment and return its answer.
fn run_shutdown(
    sandbox: &Sandbox,
    api_url: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    return program_command(sandbox, api_url, &["shutdown"], extra_env)
        .output()
        .expect("the built program must start");
}

/// Assert that two runs printed the same status and bytes.
fn assert_same_answer(
    actual: &Output,
    expected: &Output,
    label: &str,
) {
    assert_eq!(
        (
            actual.status.code(),
            actual.stdout.as_slice(),
            actual.stderr.as_slice()
        ),
        (
            expected.status.code(),
            expected.stdout.as_slice(),
            expected.stderr.as_slice()
        ),
        "{label}: stdout={:?} stderr={:?} expected stdout={:?} stderr={:?}",
        String::from_utf8_lossy(actual.stdout.as_slice()),
        String::from_utf8_lossy(actual.stderr.as_slice()),
        String::from_utf8_lossy(expected.stdout.as_slice()),
        String::from_utf8_lossy(expected.stderr.as_slice()),
    );
}

/// Read the recorded connection and request counts and clear them for the next arm.
fn take_counts(log: &Arc<Mutex<ServerLog>>) -> (usize, Vec<String>) {
    let mut held = log.lock().unwrap_or_else(|error| return error.into_inner());
    let connections: usize = held.connections;
    let requests: Vec<String> = std::mem::take(&mut held.requests);
    held.connections = 0;
    return (connections, requests);
}

/// Whether the stand-in has already recorded one request.
fn stand_in_was_asked(log: &Arc<Mutex<ServerLog>>) -> bool {
    let held = log.lock().unwrap_or_else(|error| return error.into_inner());
    return !held.requests.is_empty();
}

/// Wait until the stand-in recorded a request,
/// up to twenty seconds.
fn wait_until_asked(log: &Arc<Mutex<ServerLog>>) {
    let deadline: Instant = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline && !stand_in_was_asked(log) {
        thread::sleep(Duration::from_millis(10));
    }
    assert!(
        stand_in_was_asked(log),
        "the in-flight command must reach the provider before shutdown asks the server to end"
    );
}

/// Every target the open files of `process` name.
#[cfg(target_os = "linux")]
fn open_files_of(process: u32) -> Vec<PathBuf> {
    let mut targets: Vec<PathBuf> = Vec::new();
    let Ok(entries) = fs::read_dir(format!("/proc/{process}/fd")) else {
        return targets;
    };
    for entry in entries.flatten() {
        if let Ok(target) = fs::read_link(entry.path()) {
            targets.push(target);
        }
    }
    return targets;
}

/// The process whose open files name `file`.
#[cfg(target_os = "linux")]
fn process_holding_file(file: &std::path::Path) -> Option<u32> {
    let Ok(entries) = fs::read_dir("/proc") else {
        return None;
    };
    for entry in entries.flatten() {
        let name: std::ffi::OsString = entry.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        let Ok(process) = text.parse::<u32>() else {
            continue;
        };
        if open_files_of(process)
            .iter()
            .any(|target| return target == file)
        {
            return Some(process);
        }
    }
    return None;
}

/// Wait until no process names `file` among its open files,
/// up to five seconds.
#[cfg(target_os = "linux")]
fn wait_until_no_process_holds(file: &std::path::Path) {
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if process_holding_file(file).is_none() {
            return;
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        process_holding_file(file).is_none(),
        "the server must end and close its log within five seconds"
    );
}

/// Wait until one server process is gone,
/// up to five seconds.
#[cfg(target_os = "linux")]
fn wait_until_process_gone(process: u32) {
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if !std::path::Path::new(format!("/proc/{process}").as_str()).exists() {
            return;
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        !std::path::Path::new(format!("/proc/{process}").as_str()).exists(),
        "the server process {process} must end within five seconds"
    );
}

/// Assert that one answer is exactly one line holding the words a reader expects.
fn assert_one_line(
    output: &Output,
    required: &[&str],
) -> String {
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let trimmed: &str = stdout.trim();
    assert!(
        !trimmed.is_empty() && !trimmed.contains('\n'),
        "the answer must be one non-empty line: {stdout:?}"
    );
    for word in required {
        assert!(
            trimmed.contains(word),
            "the answer must say {word:?}: {trimmed:?}"
        );
    }
    return trimmed.to_owned();
}

/// `mvm shutdown` refuses a backend word in words and starts no server.
#[test]
fn shutdown_refuses_a_backend_word_in_words() {
    let server: TestServer = start_server(Duration::ZERO);
    let sandbox: Sandbox = make_sandbox("mvm-shutdown-backend-");
    let output: Output = program_command(
        &sandbox,
        server.api_url.as_str(),
        &["--backend", "gcloud", "shutdown"],
        &[],
    )
    .output()
    .expect("the built program must start");
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        output.status.code(),
        Some(1),
        "a backend word beside shutdown must end status one: stderr={stderr:?}"
    );
    assert!(
        stderr.contains("--backend has no meaning for shutdown"),
        "the refusal must say the word has no meaning for shutdown: {stderr:?}"
    );
    assert!(
        output.stdout.is_empty(),
        "the refusal must print nothing on standard output"
    );
    assert!(
        !server_log_path(&sandbox).exists(),
        "the refused call must start no server"
    );
}

/// With no server running `mvm shutdown` says so and succeeds.
#[test]
fn shutdown_without_a_server_says_so_and_succeeds() {
    let server: TestServer = start_server(Duration::ZERO);
    let sandbox: Sandbox = make_sandbox("mvm-shutdown-none-");
    let output: Output = run_shutdown(&sandbox, server.api_url.as_str(), &[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "shutdown with no server must succeed: stderr={:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(
        output.stderr.is_empty(),
        "shutdown with no server writes nothing on standard error"
    );
    let _line: String = assert_one_line(&output, &["no server"]);
    assert!(
        !server_log_path(&sandbox).exists(),
        "shutdown with no server must start no server"
    );
}

/// A running server ends,
/// and `mvm shutdown` says so in one line.
#[test]
fn shutdown_ends_a_running_server_and_says_so_in_one_line() {
    let server: TestServer = start_server(Duration::ZERO);
    let sandbox: Sandbox = make_sandbox("mvm-shutdown-ends-");
    let baseline: Output = run_list(&sandbox, server.api_url.as_str(), &[]);
    let _ = take_counts(&server.log);
    let env: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "3000"),
        (SERVER_BUILD_ID_ENV, BUILD_ID),
    ];
    let first: Output = run_list(&sandbox, server.api_url.as_str(), &env);
    assert_same_answer(&first, &baseline, "the server's answer before shutdown");
    let log_path: PathBuf = server_log_path(&sandbox);
    assert!(
        log_path.exists(),
        "the first call must start a server with its log at {}",
        log_path.display()
    );
    #[cfg(target_os = "linux")]
    let server_process: u32 = process_holding_file(log_path.as_path())
        .expect("the started server must hold its own log open");
    let output: Output = run_shutdown(&sandbox, server.api_url.as_str(), &env);
    assert_eq!(
        output.status.code(),
        Some(0),
        "shutdown of a running server must succeed: stderr={:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(
        output.stderr.is_empty(),
        "shutdown of a running server writes nothing on standard error"
    );
    let _line: String = assert_one_line(
        &output,
        &["server ends", "takes no new command", "waits for"],
    );
    #[cfg(target_os = "linux")]
    wait_until_process_gone(server_process);
    let _ = take_counts(&server.log);
    let next: Output = run_list(&sandbox, server.api_url.as_str(), &env);
    assert_same_answer(&next, &baseline, "the answer after the server ended");
    let (connections_after, _requests): (usize, Vec<String>) = take_counts(&server.log);
    assert!(
        connections_after > 0,
        "the command after the server ended must start a new server with its own provider connection"
    );
    let cleanup: Output = run_shutdown(&sandbox, server.api_url.as_str(), &env);
    assert_eq!(
        cleanup.status.code(),
        Some(0),
        "the server started after the first shutdown must end cleanly: stderr={:?}",
        String::from_utf8_lossy(cleanup.stderr.as_slice())
    );
    #[cfg(target_os = "linux")]
    wait_until_no_process_holds(log_path.as_path());
}

/// A server with a command under way finishes it,
/// takes no new one and then ends,
/// and `mvm shutdown` says what it waits for.
#[test]
fn shutdown_waits_for_a_running_command_and_the_server_takes_no_new_one() {
    let server: TestServer = start_server(Duration::from_millis(1200));
    let sandbox: Sandbox = make_sandbox("mvm-shutdown-busy-");
    let baseline: Output = run_list(&sandbox, server.api_url.as_str(), &[]);
    let _ = take_counts(&server.log);
    let env: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "5000"),
        (SERVER_BUILD_ID_ENV, BUILD_ID),
    ];
    let mut in_flight: Child = program_command(
        &sandbox,
        server.api_url.as_str(),
        &["--backend", "gcloud", "list"],
        &env,
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("the in-flight client must start");
    wait_until_asked(&server.log);
    let log_path: PathBuf = server_log_path(&sandbox);
    assert!(
        log_path.exists(),
        "the in-flight call must have started the server"
    );
    #[cfg(target_os = "linux")]
    let old_server: u32 = process_holding_file(log_path.as_path())
        .expect("the started server must hold its own log open");
    let output: Output = run_shutdown(&sandbox, server.api_url.as_str(), &env);
    assert_eq!(
        output.status.code(),
        Some(0),
        "shutdown of a busy server must succeed: stderr={:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let _line: String = assert_one_line(
        &output,
        &["waits for", "command", "takes no new command"],
    );
    let _ = take_counts(&server.log);
    let second: Output = run_list(&sandbox, server.api_url.as_str(), &env);
    assert_same_answer(
        &second,
        &baseline,
        "a new command after the end request starts a new server",
    );
    let (connections_after, requests_after): (usize, Vec<String>) =
        take_counts(&server.log);
    assert!(
        connections_after > 0,
        "the old server takes no new command, so the new command starts a new server with its own provider connection: requests={requests_after:?}"
    );
    let finished: Output = in_flight
        .wait_with_output()
        .expect("the in-flight command must be waited for");
    assert_same_answer(&finished, &baseline, "the in-flight command's answer");
    #[cfg(target_os = "linux")]
    wait_until_process_gone(old_server);
    let cleanup: Output = run_shutdown(&sandbox, server.api_url.as_str(), &env);
    assert_eq!(
        cleanup.status.code(),
        Some(0),
        "the new server must end cleanly: stderr={:?}",
        String::from_utf8_lossy(cleanup.stderr.as_slice())
    );
    #[cfg(target_os = "linux")]
    wait_until_no_process_holds(log_path.as_path());
}
