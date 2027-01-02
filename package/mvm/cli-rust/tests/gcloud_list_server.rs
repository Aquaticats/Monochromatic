//! What:
//!     Runs the built Rust `mvm --backend gcloud list` over a keep-alive HTTP stand-in for Google Cloud,
//!     with and without the server switch,
//!     and counts the connections the stand-in accepts.
//! Why:
//!     The first call must start one server,
//!     the second must be answered by that same server without opening a new provider connection,
//!     both must print the bytes and status of the client-only answer,
//!     a newer build must get a new server,
//!     and a server must end after its idle time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-list-server.test.ts: start a keep-alive stand-in, run the built mvm with MVM_SERVER=1 twice, and count connections.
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

/// Import the filesystem calls that make the sandbox and its stamp.
use std::fs;

/// Import the TCP listener and stream types of the stand-in.
use std::net::{
    TcpListener,
    TcpStream,
};

/// Import the path types of the sandbox and the built program.
use std::path::{
    Path,
    PathBuf,
};

/// Import the process builder that starts the built program.
use std::process::{
    Command,
    Output,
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

/// Import the thread handle and sleep used by the stand-in.
use std::thread;

/// Import the duration type of the stand-in's accept wait and the test's idle wait.
use std::time::Duration;

/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// Import the shared helper that turns the logger's file sink off.
use file_sink_off::with_file_sink_off;

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Made-up project id the stand-in and both arms read.
const PROJECT: &str = "blue-example-project";

/// Made-up zone the stand-in lists and both arms search.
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
/// instances and machine types.
fn start_server() -> TestServer {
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
                        handle_connection(stream, stop_for_connection, log_for_connection);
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

/// Read requests from one connection and answer each one while keeping it open.
fn handle_connection(
    mut stream: TcpStream,
    stop: Arc<AtomicBool>,
    log: Arc<Mutex<ServerLog>>,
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
            (
                404,
                String::from("{\"error\":{\"message\":\"not found\"}}"),
            )
        };
        let response: String = format!(
            "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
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

/// Build the command that runs the built program for one listing.
fn program_command(
    sandbox: &Sandbox,
    api_url: &str,
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(BIN);
    command.args(["--backend", "gcloud", "list"]);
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
fn run(sandbox: &Sandbox, api_url: &str, extra_env: &[(&str, &str)]) -> Output {
    return program_command(sandbox, api_url, extra_env)
        .output()
        .expect("the built program must start");
}

/// Assert that two runs printed the same status and bytes.
fn assert_same_answer(actual: &Output, expected: &Output, label: &str) {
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

/// The first call starts one server,
/// the second is answered by that same server,
/// no provider connection is opened for the second call,
/// and both answers match the client-only answer byte for byte.
#[test]
fn second_call_is_answered_by_one_server_without_a_new_provider_connection() {
    let server: TestServer = start_server();
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-one-");
    let baseline: Output = run(&sandbox, server.api_url.as_str(), &[]);
    let (baseline_connections, _baseline_requests): (usize, Vec<String>) =
        take_counts(&server.log);
    assert!(
        baseline_connections > 0,
        "the client-only answer must open a provider connection"
    );
    let env: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1500"),
        (SERVER_BUILD_ID_ENV, "build-one"),
    ];
    let first: Output = run(&sandbox, server.api_url.as_str(), &env);
    assert_same_answer(&first, &baseline, "the first server answer");
    assert!(
        server_log_path(&sandbox).exists(),
        "the first call must start a server with its log at {}",
        server_log_path(&sandbox).display()
    );
    let (first_connections, _first_requests): (usize, Vec<String>) = take_counts(&server.log);
    assert!(
        first_connections > 0,
        "the first call's new server must open its own provider connection"
    );
    let second: Output = run(&sandbox, server.api_url.as_str(), &env);
    assert_same_answer(&second, &baseline, "the second server answer");
    let (second_connections, second_requests): (usize, Vec<String>) = take_counts(&server.log);
    assert_eq!(
        second_connections, 0,
        "the second call must reuse the server's provider connection, not open a new one: requests={second_requests:?}"
    );
    assert!(
        !second_requests.is_empty(),
        "the second call must still ask the provider over the kept connection"
    );
    let mut fallback_command = program_command(
        &sandbox,
        server.api_url.as_str(),
        &[(SERVER_SWITCH_ENV, "1")],
    );
    fallback_command.env_remove("XDG_RUNTIME_DIR");
    let fallback: Output = fallback_command
        .output()
        .expect("the built program must start without a runtime folder");
    assert_same_answer(&fallback, &baseline, "the client-only fallback");
    let _ = take_counts(&server.log);
    thread::sleep(Duration::from_millis(1700));
}

/// A server ends after its idle time,
/// so a call after that time gets a new server and a new provider connection.
#[test]
fn an_idle_server_ends_and_the_next_call_starts_a_new_one() {
    let server: TestServer = start_server();
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-idle-");
    let baseline: Output = run(&sandbox, server.api_url.as_str(), &[]);
    let _ = take_counts(&server.log);
    let env: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "200"),
        (SERVER_BUILD_ID_ENV, "build-idle"),
    ];
    let first: Output = run(&sandbox, server.api_url.as_str(), &env);
    assert_same_answer(&first, &baseline, "the first idle-test answer");
    assert!(
        server_log_path(&sandbox).exists(),
        "the first call must have started a server"
    );
    let _ = take_counts(&server.log);
    thread::sleep(Duration::from_millis(700));
    let second: Output = run(&sandbox, server.api_url.as_str(), &env);
    assert_same_answer(&second, &baseline, "the answer after the idle end");
    let (connections_after_idle, _requests): (usize, Vec<String>) = take_counts(&server.log);
    assert!(
        connections_after_idle > 0,
        "the call after the idle end must reach a newly started server with a new provider connection"
    );
    thread::sleep(Duration::from_millis(500));
}

/// A client of a newer build gets a new server,
/// whose answer matches the client-only answer.
#[test]
fn a_newer_build_gets_its_own_server() {
    let server: TestServer = start_server();
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-build-");
    let baseline: Output = run(&sandbox, server.api_url.as_str(), &[]);
    let _ = take_counts(&server.log);
    let old_env: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1500"),
        (SERVER_BUILD_ID_ENV, "build-old"),
    ];
    let new_env: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1500"),
        (SERVER_BUILD_ID_ENV, "build-new"),
    ];
    let first: Output = run(&sandbox, server.api_url.as_str(), &old_env);
    assert_same_answer(&first, &baseline, "the old build's answer");
    assert!(
        server_log_path(&sandbox).exists(),
        "the old build's call must have started a server"
    );
    let _ = take_counts(&server.log);
    let second: Output = run(&sandbox, server.api_url.as_str(), &new_env);
    assert_same_answer(&second, &baseline, "the new build's answer");
    let (new_build_connections, _requests): (usize, Vec<String>) = take_counts(&server.log);
    assert!(
        new_build_connections > 0,
        "the new build must get a new server with its own provider connection"
    );
    let _ = take_counts(&server.log);
    let third: Output = run(&sandbox, server.api_url.as_str(), &new_env);
    assert_same_answer(&third, &baseline, "the new build's second answer");
    let (kept_connections, _requests): (usize, Vec<String>) = take_counts(&server.log);
    assert_eq!(
        kept_connections, 0,
        "the new build's second call must use the new build's server"
    );
    thread::sleep(Duration::from_millis(1700));
}
