//! What:
//!     Runs the built Rust `mvm --backend gcloud list` over a keep-alive HTTP stand-in for Google Cloud,
//!     with and without the server switch,
//!     and counts the connections the stand-in accepts.
//! Why:
//!     The first call must start one server,
//!     the second must be answered by that same server without opening a new provider connection,
//!     both must print the bytes and status of the client-only answer,
//!     a newer build must get a new server,
//!     a server must end after its idle time,
//!     a client that goes away must leave the server and another command alone,
//!     the server must keep no folder or open file of a client once its command ended,
//!     five clients listing together must cause one listing at the provider,
//!     a second listing must ask for no new token while a token is valid,
//!     a refused token must be asked for anew once,
//!     callers with different accounts or credential files must never share a token,
//!     and a listing that begins after a change must not answer from before it.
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

/// Import the address builder,
/// the connect call and the connection type of the connection library.
/// What:
///     `address_for` builds the server's address from a program name and runtime folder,
///     `connect` answers once the server accepts or fails within its bound,
///     and `Connection` is one conversation with the server.
/// Why:
///     The raw client starts the server itself,
/// talks to it and leaves before the word to go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addressFor, connect, type Connection } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::{
    Connection,
    address_for,
    connect,
};

/// Import the connection library's bounded message codecs.
/// What:
///     `read_message` reads one list of byte fields and `write_message` writes one.
///     Their sibling `send_open_files` passes descriptors outside this format.
/// Why:
///     The raw client sends a request and reads the server's first word over the one message format the server speaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage, writeMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::messages::{
    read_message,
    write_message,
};

/// Import the build exchange of the server-life library.
/// What:
///     `Build` names a build by its protocol number and identity,
///     `BuildAnswer` is the server's `same`,
///     `give-way` or `full` answer,
///     and `send_build` and `receive_answer` speak the exchange.
/// Why:
///     A raw client of the built server must announce the build the server expects before it is handed to the server's handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Build, type BuildAnswer, receiveAnswer, sendBuild } from 'monochromatic-server-life';
/// ```
use monochromatic_server_life::the_build_a_client_and_a_server_compare::{
    Build,
    BuildAnswer,
    receive_answer,
    send_build,
};

/// Import the view of an open file as a borrowed descriptor.
/// What:
///     `AsFd::as_fd` lends a file's open descriptor to a call that keeps it only for that call.
///     Its sibling `IntoRawFd` gives the descriptor away.
/// Why:
///     The raw client passes the two files the server may write its answer into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a FileHandle is already the descriptor a call takes.
/// ```
use std::os::fd::AsFd;

/// Import the JSON value type that builds the stand-in's answers.
use serde_json::Value;

/// Import the filesystem calls that make the sandbox and its stamp.
use std::fs;

/// Import the TCP listener and stream types of the stand-in.
use std::net::{
    TcpListener,
    TcpStream,
};

/// Import the process-group call that puts one client in a group of its own
/// and the signal number a wait answers.
use std::os::unix::process::{
    CommandExt,
    ExitStatusExt,
};

/// Import the permission-bit setter that marks a stand-in script executable.
/// What:
///     `PermissionsExt::from_mode` builds permission bits from an octal mode.
///     Its sibling `set_readonly` only removes write permission.
/// Why:
///     The kernel starts a stand-in `gcloud` script only when its mode allows execution.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: chmodSync(path, 0o700).
/// ```
use std::os::unix::fs::PermissionsExt as _;

/// Import the borrowed path type the server's log and the stand-in's call log are read by.
use std::path::Path;

/// Import the owned path type of the sandbox and the built program.
use std::path::PathBuf;

/// Import the process builder that starts the built program,
/// the child it starts,
/// and the stream choice of a client that writes into a file.
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};

/// Import the shared stop flag and the recorded connections and requests.
use std::sync::{
    Arc,
    Barrier,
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

/// Test-only environment variable that shortens the client's wait for the server.
const SERVER_WAIT_MS_ENV: &str = "MVM_TEST_SERVER_WAIT_MS";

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
    /// Authorization header values seen since the last reset.
    authorizations: Vec<String>,
    /// Number of requests answered with 401 since the last reset.
    unauthorized: usize,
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
    /// Machine names the instances answer currently lists.
    machine_names: Arc<Mutex<Vec<String>>>,
    /// Authorization header value the stand-in accepts,
    /// or nothing to accept every token.
    accepted_authorization: Arc<Mutex<Option<String>>>,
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

/// Build the instances answer with one running machine per name.
fn instances_body(machine_names: &[String]) -> String {
    // What: one provider instance record per name, in name order.
    // Why:  every caller filters and prints these same records.
    let mut items: Vec<Value> = Vec::with_capacity(machine_names.len());
    for machine_name in machine_names {
        let mut instance = serde_json::Map::new();
        instance.insert("name".to_owned(), Value::from(machine_name.as_str()));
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
        items.push(Value::Object(instance));
    }
    let mut root = serde_json::Map::new();
    root.insert("items".to_owned(), Value::Array(items));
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
        authorizations: Vec::new(),
        unauthorized: 0,
    }));
    let machine_names: Arc<Mutex<Vec<String>>> =
        Arc::new(Mutex::new(vec![String::from("mvm-ms-01")]));
    let accepted_authorization: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let worker_stop: Arc<AtomicBool> = Arc::clone(&stop);
    let worker_log: Arc<Mutex<ServerLog>> = Arc::clone(&log);
    let worker_machine_names: Arc<Mutex<Vec<String>>> = Arc::clone(&machine_names);
    let worker_accepted_authorization: Arc<Mutex<Option<String>>> =
        Arc::clone(&accepted_authorization);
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
                    let machine_names_for_connection: Arc<Mutex<Vec<String>>> =
                        Arc::clone(&worker_machine_names);
                    let accepted_for_connection: Arc<Mutex<Option<String>>> =
                        Arc::clone(&worker_accepted_authorization);
                    thread::spawn(move || {
                        handle_connection(
                            stream,
                            stop_for_connection,
                            log_for_connection,
                            machine_names_for_connection,
                            accepted_for_connection,
                            delay,
                        );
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
        machine_names,
        accepted_authorization,
    };
}

/// Read requests from one connection and answer each one while keeping it open,
/// after `delay`.
fn handle_connection(
    mut stream: TcpStream,
    stop: Arc<AtomicBool>,
    log: Arc<Mutex<ServerLog>>,
    machine_names: Arc<Mutex<Vec<String>>>,
    accepted_authorization: Arc<Mutex<Option<String>>>,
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
        let authorization: String = text
            .lines()
            .find(|line| {
                return line.to_ascii_lowercase().starts_with("authorization:");
            })
            .and_then(|line| return line.split_once(':'))
            .map(|(_name, value)| return value.trim().to_owned())
            .unwrap_or_default();
        {
            let mut held = log.lock().unwrap_or_else(|error| return error.into_inner());
            held.requests.push(target.clone());
            held.authorizations.push(authorization.clone());
        }
        let required: Option<String> = accepted_authorization
            .lock()
            .unwrap_or_else(|error| return error.into_inner())
            .clone();
        if let Some(expected) = required
            && authorization != expected
        {
            {
                let mut held = log.lock().unwrap_or_else(|error| return error.into_inner());
                held.unauthorized += 1;
            }
            let body: String = String::from(
                "{\"error\":{\"message\":\"the stand-in refused this token\",\"status\":\"UNAUTHENTICATED\"}}",
            );
            let response: String = format!(
                "HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            thread::sleep(delay);
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
            continue;
        }
        let path: &str = target.split('?').next().unwrap_or("");
        let listed_names: Vec<String> = machine_names
            .lock()
            .unwrap_or_else(|error| return error.into_inner())
            .clone();
        let (status, body): (u16, String) = if path.ends_with("/machineTypes") {
            (200, machine_types_body())
        } else if path.contains("/instances") {
            (200, instances_body(listed_names.as_slice()))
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

/// The first field the server sends when it is ready to run a command.
/// What:
///     `ready` says the server will run nothing until the client sends its word to go,
///     and mirrors the crate's own `READY_WORD` for this raw client.
/// Why:
///     The raw client reads this word before it leaves without sending a word to go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READY_WORD = Buffer.from('ready');
/// ```
const READY_WORD: &[u8] = b"ready";

/// Build the fields of one listing request:
/// the command word,
/// the words,
/// the environment pairs and the working folder.
/// What:
///     `request_fields` spells the shape the server's `decode_request` reads,
///     with one count before each list.
/// Why:
///     The raw client sends the same request the built client sends without calling the crate's private encoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const requestFields = (words: string[], env: [string, string][], folder: string): Uint8Array[] => [Buffer.from('command'), Buffer.from(String(words.length)), ...words.map((w) => Buffer.from(w)), Buffer.from(String(env.length)), ...env.flatMap(([n, v]) => [Buffer.from(n), Buffer.from(v)]), Buffer.from('1'), Buffer.from(folder)];
/// ```
fn request_fields(
    words: &[&str],
    environment: &[(&str, &str)],
    folder: &str,
) -> Vec<Vec<u8>> {
    let mut fields: Vec<Vec<u8>> = Vec::new();
    fields.push(b"command".to_vec());
    fields.push(words.len().to_string().into_bytes());
    for word in words {
        fields.push(word.as_bytes().to_vec());
    }
    fields.push(environment.len().to_string().into_bytes());
    for (name, value) in environment {
        fields.push(name.as_bytes().to_vec());
        fields.push(value.as_bytes().to_vec());
    }
    fields.push(b"1".to_vec());
    fields.push(folder.as_bytes().to_vec());
    return fields;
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
fn run(
    sandbox: &Sandbox,
    api_url: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    return program_command(sandbox, api_url, extra_env)
        .output()
        .expect("the built program must start");
}

/// Start one `mvm` server of the sandbox's runtime folder and wait until it answers.
fn start_mvm_server(
    sandbox: &Sandbox,
    build_id: &str,
) -> Child {
    let mut command: Command = with_file_sink_off(Command::new(BIN));
    command.arg("--internal-mvm-server");
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("XDG_RUNTIME_DIR", sandbox.runtime.as_os_str());
    command.env(SERVER_IDLE_MS_ENV, "1500");
    command.env(SERVER_BUILD_ID_ENV, build_id);
    command.env("MONOCHROMATIC_WARN", "false");
    command.env("MONOCHROMATIC_LOG_CONSOLE", "off");
    command.stdout(Stdio::null());
    command.stderr(Stdio::null());
    let mut child: Child = command.spawn().expect("the server must start");
    let address =
        address_for("mvm", sandbox.runtime.as_path()).expect("the server address must be built");
    let deadline: std::time::Instant = std::time::Instant::now() + Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        if connect(&address, Duration::from_millis(100)).is_ok() {
            return child;
        }
        thread::sleep(Duration::from_millis(20));
    }
    let _ = child.kill();
    let _ = child.wait();
    panic!("the server must answer before the deadline");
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

/// The first call starts one server,
/// the second is answered by that same server,
/// no provider connection is opened for the second call,
/// and both answers match the client-only answer byte for byte.
#[test]
fn second_call_is_answered_by_one_server_without_a_new_provider_connection() {
    let server: TestServer = start_server(Duration::ZERO);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-one-");
    let baseline: Output = run(&sandbox, server.api_url.as_str(), &[]);
    let (baseline_connections, _baseline_requests): (usize, Vec<String>) = take_counts(&server.log);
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
    let server: TestServer = start_server(Duration::ZERO);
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
    let server: TestServer = start_server(Duration::ZERO);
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
    let (new_build_connections, _new_build_requests): (usize, Vec<String>) =
        take_counts(&server.log);
    assert!(
        new_build_connections > 0,
        "the new build must get a new server with its own provider connection"
    );
    let _ = take_counts(&server.log);
    let third: Output = run(&sandbox, server.api_url.as_str(), &new_env);
    assert_same_answer(&third, &baseline, "the new build's second answer");
    let (kept_connections, _kept_requests): (usize, Vec<String>) = take_counts(&server.log);
    assert_eq!(
        kept_connections, 0,
        "the new build's second call must use the new build's server"
    );
    thread::sleep(Duration::from_millis(1700));
}

/// A listing slower than the client's wait bound is printed once by the server and never answered again by the client.
#[test]
fn a_listing_slower_than_the_wait_bound_is_printed_once() {
    let server: TestServer = start_server(Duration::from_millis(600));
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-slow-");
    let baseline: Output = run(&sandbox, server.api_url.as_str(), &[]);
    let _ = take_counts(&server.log);
    let env: [(&str, &str); 4] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1500"),
        (SERVER_BUILD_ID_ENV, "build-slow"),
        (SERVER_WAIT_MS_ENV, "200"),
    ];
    let answer: Output = run(&sandbox, server.api_url.as_str(), &env);
    assert_same_answer(&answer, &baseline, "a listing slower than the wait bound");
    let _ = take_counts(&server.log);
    thread::sleep(Duration::from_millis(1700));
}

/// A client that leaves after the server says it is ready leaves the provider unasked:
/// the server runs nothing before the client's word to go.
#[test]
fn a_client_that_leaves_after_ready_leaves_the_provider_unasked() {
    let server: TestServer = start_server(Duration::ZERO);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-ready-");
    let build_id: &str = "build-ready-leaves";
    let mut mvm_server: Child = start_mvm_server(&sandbox, build_id);
    let address =
        address_for("mvm", sandbox.runtime.as_path()).expect("the server address must be built");
    let mut connection: Connection = connect(&address, Duration::from_secs(10))
        .expect("the raw client must connect to the started server");
    connection
        .set_read_limit(Duration::from_secs(10))
        .expect("the raw client must bound its reads");
    let build: Build = Build {
        protocol: 1,
        identity: build_id.as_bytes().to_vec(),
    };
    send_build(&mut connection, &build).expect("the raw client must send its build");
    let build_answer: Option<BuildAnswer> =
        receive_answer(&mut connection).expect("the raw client must read the build answer");
    assert_eq!(
        build_answer,
        Some(BuildAnswer::Same),
        "the raw client must be of the server's build"
    );
    let output_file = fs::File::create(sandbox._root.path().join("client-output"))
        .expect("the client's output file must be creatable");
    let error_file = fs::File::create(sandbox._root.path().join("client-error"))
        .expect("the client's error file must be creatable");
    connection
        .send_open_files(&[output_file.as_fd(), error_file.as_fd()])
        .expect("the raw client must send its open files");
    let folder: &str = sandbox
        ._root
        .path()
        .to_str()
        .expect("the sandbox path must be UTF-8 text");
    let environment: [(&str, &str); 8] = [
        (
            "HOME",
            sandbox
                .home
                .to_str()
                .expect("the home path must be UTF-8 text"),
        ),
        (
            "XDG_RUNTIME_DIR",
            sandbox
                .runtime
                .to_str()
                .expect("the runtime path must be UTF-8 text"),
        ),
        ("MVM_GCLOUD_PROJECT", PROJECT),
        ("MVM_GCLOUD_ZONES", ZONE),
        ("MVM_GCLOUD_COMPUTE_API_URL", server.api_url.as_str()),
        (
            "MVM_PROVIDER_RECORDS_DIR",
            sandbox
                .records
                .to_str()
                .expect("the records path must be UTF-8 text"),
        ),
        ("MONOCHROMATIC_WARN", "false"),
        ("MONOCHROMATIC_LOG_CONSOLE", "off"),
    ];
    let request: Vec<Vec<u8>> =
        request_fields(&["--backend", "gcloud", "list"], &environment, folder);
    let borrowed: Vec<&[u8]> = request
        .iter()
        .map(|field| return field.as_slice())
        .collect();
    write_message(&mut connection, borrowed.as_slice())
        .expect("the raw client must send its request");
    let first: Vec<Vec<u8>> = read_message(&mut connection)
        .expect("the raw client must read the server's first word")
        .expect("the server must send its first word");
    connection.finish();
    let deadline: std::time::Instant = std::time::Instant::now() + Duration::from_secs(2);
    while std::time::Instant::now() < deadline && !stand_in_was_asked(&server.log) {
        thread::sleep(Duration::from_millis(20));
    }
    let (connections, requests): (usize, Vec<String>) = take_counts(&server.log);
    assert_eq!(
        connections, 0,
        "the provider must be asked by nobody while the client sends no word to go: requests={requests:?}"
    );
    assert_eq!(
        first.len(),
        1,
        "the server must send one first field: {first:?}"
    );
    assert_eq!(
        first[0].as_slice(),
        READY_WORD,
        "the server must say it is ready before anything runs"
    );
    let _ = mvm_server.kill();
    let _ = mvm_server.wait();
}

/// A server killed after it took a command leaves one sentence naming `mvm list` and a nonzero status.
#[test]
fn a_server_killed_after_taking_a_command_prints_one_sentence_and_ends_nonzero() {
    let server: TestServer = start_server(Duration::from_millis(800));
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-killed-");
    let build_id: &str = "build-killed";
    let mut mvm_server: Child = start_mvm_server(&sandbox, build_id);
    let env: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1500"),
        (SERVER_BUILD_ID_ENV, build_id),
    ];
    let mut client: Child = program_command(&sandbox, server.api_url.as_str(), &env)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the client must start");
    let deadline: std::time::Instant = std::time::Instant::now() + Duration::from_secs(20);
    while std::time::Instant::now() < deadline && !stand_in_was_asked(&server.log) {
        thread::sleep(Duration::from_millis(10));
    }
    if !stand_in_was_asked(&server.log) {
        let _ = mvm_server.kill();
        let _ = mvm_server.wait();
        let _ = client.kill();
        let _ = client.wait();
        panic!("the taken command must reach the provider before the server is killed");
    }
    mvm_server
        .kill()
        .expect("the started server must be killed");
    let _ended = mvm_server
        .wait()
        .expect("the killed server must be waited for");
    let answer: Output = client
        .wait_with_output()
        .expect("the client must be waited for");
    assert_ne!(
        answer.status.code(),
        Some(0),
        "a client whose server died after taking the command must end nonzero"
    );
    let stderr: String = String::from_utf8_lossy(answer.stderr.as_slice()).into_owned();
    assert_eq!(
        stderr.lines().count(),
        1,
        "the client must print one sentence: {stderr:?}"
    );
    assert!(
        stderr.contains("mvm list"),
        "the sentence must say how to look with mvm list: {stderr:?}"
    );
    let (connections, requests): (usize, Vec<String>) = take_counts(&server.log);
    assert_eq!(
        connections, 1,
        "the client must never run the taken command itself: requests={requests:?}"
    );
}

/// Whether the stand-in has already recorded one request.
fn stand_in_was_asked(log: &Arc<Mutex<ServerLog>>) -> bool {
    let held = log.lock().unwrap_or_else(|error| return error.into_inner());
    return !held.requests.is_empty();
}

/// A client that presses Ctrl-C or whose terminal closes ends only its own command:
/// the server it started keeps running and answers the next command over the connection it kept.
#[test]
fn a_client_that_ends_by_a_signal_leaves_the_server_and_another_command_alone() {
    let server: TestServer = start_server(Duration::from_millis(200));
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-leaves-");
    let baseline: Output = run(&sandbox, server.api_url.as_str(), &[]);
    let _ = take_counts(&server.log);
    let env: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1500"),
        (SERVER_BUILD_ID_ENV, "build-leaves"),
    ];
    let mut command: Command = program_command(&sandbox, server.api_url.as_str(), &env);
    command.process_group(0);
    command.stdout(Stdio::piped());
    command.stderr(Stdio::null());
    let mut interrupted: Child = command.spawn().expect("the interrupted client must start");
    let deadline: std::time::Instant = std::time::Instant::now() + Duration::from_secs(20);
    while std::time::Instant::now() < deadline && !stand_in_was_asked(&server.log) {
        thread::sleep(Duration::from_millis(10));
    }
    assert!(
        stand_in_was_asked(&server.log),
        "the interrupted client's command must reach the provider before the signal"
    );
    let group = rustix::process::Pid::from_raw(interrupted.id() as i32)
        .expect("the client's process number must fit the process group type");
    rustix::process::kill_process_group(group, rustix::process::Signal::INT)
        .expect("the signal must reach the client's own group");
    let ended = interrupted
        .wait()
        .expect("the interrupted client must be waited for");
    assert_eq!(
        ended.signal(),
        Some(rustix::process::Signal::INT.as_raw()),
        "the client must end by the interrupt it was sent"
    );
    thread::sleep(Duration::from_millis(700));
    let _ = take_counts(&server.log);
    let after: Output = run(&sandbox, server.api_url.as_str(), &env);
    assert_same_answer(
        &after,
        &baseline,
        "the answer after a client ended by a signal",
    );
    let (connections_after, requests_after): (usize, Vec<String>) = take_counts(&server.log);
    assert_eq!(
        connections_after, 0,
        "the next command must be answered by the server the interrupted client started: requests={requests_after:?}"
    );
    assert!(
        !requests_after.is_empty(),
        "the next command must still ask the provider over the kept connection"
    );
    thread::sleep(Duration::from_millis(1700));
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
fn process_holding_file(file: &Path) -> Option<u32> {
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

/// Wait until the server no longer names `file` among its open files,
/// up to five seconds.
#[cfg(target_os = "linux")]
fn wait_until_the_server_closes(
    process: u32,
    file: &Path,
) {
    let deadline: std::time::Instant = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        if !open_files_of(process)
            .iter()
            .any(|target| return target == file)
        {
            return;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// The server keeps no folder and no open file of a client after its command ended,
/// and answers the next command from that command's own environment.
#[cfg(target_os = "linux")]
#[test]
fn the_server_holds_no_folder_or_open_file_of_a_client_after_its_command_ends() {
    let server: TestServer = start_server(Duration::ZERO);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-holds-");
    let baseline: Output = run(&sandbox, server.api_url.as_str(), &[]);
    let _ = take_counts(&server.log);
    let env: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1500"),
        (SERVER_BUILD_ID_ENV, "build-holds"),
    ];
    let first: Output = run(&sandbox, server.api_url.as_str(), &env);
    assert_same_answer(&first, &baseline, "the first answer");
    let log_path: PathBuf = server_log_path(&sandbox);
    let server_process: u32 = process_holding_file(log_path.as_path())
        .expect("the started server must hold its own log open");
    let working_directory: PathBuf = fs::read_link(format!("/proc/{server_process}/cwd"))
        .expect("the server's working folder must be readable");
    assert_eq!(
        working_directory,
        PathBuf::from("/"),
        "the server must stand in no client's folder"
    );
    let client_output: PathBuf = sandbox._root.path().join("client-output");
    let output_file: fs::File = fs::File::create(client_output.as_path())
        .expect("the client's own output file must be creatable");
    let second: Output = program_command(&sandbox, server.api_url.as_str(), &env)
        .stdout(Stdio::from(output_file))
        .output()
        .expect("the built program must start");
    assert_eq!(
        second.status.code(),
        baseline.status.code(),
        "the answer written into the client's own file must end as the baseline does"
    );
    assert_eq!(
        second.stderr, baseline.stderr,
        "the answer written into the client's own file must report the same errors as the baseline"
    );
    assert_eq!(
        fs::read(client_output.as_path()).expect("the client's file must be readable"),
        baseline.stdout,
        "the server must write the answer into the file the client opened"
    );
    wait_until_the_server_closes(server_process, client_output.as_path());
    let held: Vec<PathBuf> = open_files_of(server_process);
    assert!(
        !held.contains(&client_output),
        "the server must hold no file of the client after its command ended: {held:?}"
    );
    let other_project: &str = "green-example-project";
    let other_env: [(&str, &str); 4] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1500"),
        (SERVER_BUILD_ID_ENV, "build-holds"),
        ("MVM_GCLOUD_PROJECT", other_project),
    ];
    let _ = take_counts(&server.log);
    let third: Output = run(&sandbox, server.api_url.as_str(), &other_env);
    assert_same_answer(
        &third,
        &baseline,
        "the answer of the client that names another project",
    );
    let (connections, requests): (usize, Vec<String>) = take_counts(&server.log);
    assert_eq!(
        connections, 0,
        "the third command must be answered by the same server"
    );
    assert!(
        requests
            .iter()
            .any(|target| return target.contains(other_project)),
        "the server must ask the provider for the third client's own project: requests={requests:?}"
    );
    assert!(
        !requests
            .iter()
            .any(|target| return target.contains(PROJECT)),
        "the server must not use the project of a client whose command ended: requests={requests:?}"
    );
    thread::sleep(Duration::from_millis(1700));
}

/// One stand-in gcloud configuration folder and its stand-in token command.
/// What:
///     `GcloudStandIn` names the configuration folder,
///     the folder holding the stand-in `gcloud`,
///     and the file that records its calls.
///     Its sibling is `write_gcloud_stand_in`,
/// which creates the files this stand-in describes.
/// Why:
///     A test counts token asks at the stand-in of Google and gives each caller its own sign-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudStandIn = { config: string; bin: string; calls: string };
/// ```
struct GcloudStandIn {
    /// The gcloud configuration folder `CLOUDSDK_CONFIG` names.
    config: PathBuf,
    /// The folder first on `PATH` holding the stand-in `gcloud`.
    bin: PathBuf,
    /// The file the stand-in writes one line per call to.
    calls: PathBuf,
}

/// Write one stand-in gcloud configuration folder and token script.
/// What:
///     `write_gcloud_stand_in` writes a configuration file carrying one account,
///     a stand-in `gcloud` that prints a new made-up token on each `auth print-access-token` call,
///     and a call log file.
///     Its sibling is the stand-in struct `GcloudStandIn`.
/// Why:
///     Every test of sign-ins and tokens counts real starts of the stand-in token command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeStandIn = (sandbox, label, account) => { mkdirSync(...); writeFileSync(...); chmodSync(..., 0o700); return { config, bin, calls }; };
/// ```
fn write_gcloud_stand_in(
    sandbox: &Sandbox,
    label: &str,
    account: &str,
) -> GcloudStandIn {
    // What: the folder holding this stand-in's files.
    // Why:  two callers need two separate credential files in one sandbox.
    let root: PathBuf = sandbox._root.path().join(format!("gcloud-{label}"));
    // What: the gcloud configuration folder.
    // Why:  the token database and active configuration stand under it.
    let config: PathBuf = root.join("config");
    fs::create_dir_all(config.join("configurations").as_path())
        .expect("the gcloud configurations folder must be creatable");
    fs::write(config.join("active_config").as_path(), "default\n")
        .expect("the active config must be writable");
    fs::write(
        config
            .join("configurations")
            .join("config_default")
            .as_path(),
        format!("[core]\nproject = {PROJECT}\naccount = {account}\n"),
    )
    .expect("the gcloud configuration file must be writable");
    // What: the folder first on PATH of callers using this stand-in.
    // Why:  it holds the stand-in `gcloud` and nothing else of ours.
    let bin: PathBuf = root.join("bin");
    fs::create_dir_all(bin.as_path()).expect("the stand-in bin folder must be creatable");
    // What: the file recording every call of the stand-in `gcloud`.
    // Why:  the test counts token asks from its lines.
    let calls: PathBuf = root.join("gcloud-calls");
    // What: the file holding the count of tokens the stand-in printed.
    // Why:  each ask prints a token with a different made-up suffix.
    let counter: PathBuf = root.join("token-count");
    let script: PathBuf = bin.join("gcloud");
    fs::write(
        script.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nif [ \"$1\" = \"auth\" ] && [ \"$2\" = \"print-access-token\" ]; then\n  n=0\n  if [ -f '{}' ]; then\n    n=$(cat '{}')\n  fi\n  n=$((n + 1))\n  printf '%s\\n' \"$n\" > '{}'\n  printf 'stand-in-token-{}-%s\\n' \"$n\"\n  exit 0\nfi\nexit 1\n",
            calls.display(),
            counter.display(),
            counter.display(),
            counter.display(),
            label,
        ),
    )
    .expect("the stand-in gcloud must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the stand-in gcloud must be executable");
    return GcloudStandIn {
        config,
        bin,
        calls,
    };
}

/// Read the non-empty lines of one text file,
/// or none when it does not exist.
/// What:
///     `lines_of` reads the file and splits its non-empty lines.
///     Its sibling `server_log_text` reads a whole log as one text.
/// Why:
///     A test counts the calls its stand-in recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesOf = (path) => existsSync(path) ? readFileSync(path, 'utf8').split('\n').filter(Boolean) : [];
/// ```
fn lines_of(path: &Path) -> Vec<String> {
    let text: String = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(_) => return Vec::new(),
    };
    return text
        .lines()
        .filter(|line| return !line.is_empty())
        .map(|line| return line.to_owned())
        .collect();
}

/// Read every authorization header the stand-in recorded.
/// What:
///     `recorded_authorizations` clones the authorization list under its lock.
///     Its sibling `unauthorized_count` reads the number of 401 answers.
/// Why:
///     A test checks which token a listing sent to the stand-in of Google.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordedAuthorizations = (log) => [...log.authorizations];
/// ```
fn recorded_authorizations(log: &Arc<Mutex<ServerLog>>) -> Vec<String> {
    let held = log.lock().unwrap_or_else(|error| return error.into_inner());
    return held.authorizations.clone();
}

/// Read the number of requests the stand-in answered with 401.
/// What:
///     `unauthorized_count` reads the 401 counter under its lock.
///     Its sibling `recorded_authorizations` reads the sent token headers.
/// Why:
///     A test proves one refused token caused one renewal and no more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unauthorizedCount = (log) => log.unauthorized;
/// ```
fn unauthorized_count(log: &Arc<Mutex<ServerLog>>) -> usize {
    let held = log.lock().unwrap_or_else(|error| return error.into_inner());
    return held.unauthorized;
}

/// Wait until the stand-in recorded at least `count` requests,
/// up to twenty seconds.
/// What:
///     `wait_for_requests` polls the recorded request count with a deadline.
///     Its sibling `stand_in_was_asked` checks for one request.
/// Why:
///     A test starts a second client only while the first listing is under way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitForRequests = (log, count) => { while (log.requests.length < count) sleep(10); };
/// ```
fn wait_for_requests(
    log: &Arc<Mutex<ServerLog>>,
    count: usize,
) {
    let deadline: std::time::Instant = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        let held = log.lock().unwrap_or_else(|error| return error.into_inner());
        if held.requests.len() >= count {
            return;
        }
        drop(held);
        assert!(
            std::time::Instant::now() < deadline,
            "the stand-in must receive {count} requests before the deadline"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

/// Read the server's log file as one text,
/// or the empty text when it does not exist yet.
/// What:
///     `server_log_text` reads the file the server's standard error goes to.
///     Its sibling `lines_of` reads non-empty lines of a call log.
/// Why:
///     A test proves no token reaches the server's log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serverLogText = (sandbox) => existsSync(log) ? readFileSync(log, 'utf8') : '';
/// ```
fn server_log_text(sandbox: &Sandbox) -> String {
    return fs::read_to_string(server_log_path(sandbox).as_path()).unwrap_or_default();
}

/// Start one listing child with captured output.
/// What:
///     `spawn_listing` builds the program command and starts it with piped streams.
///     Its sibling `run` waits for a whole answer at once.
/// Why:
///     The change and going-away tests start a second client while the first runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spawnListing = (sandbox, apiUrl, env) => spawn(BIN, ['--backend', 'gcloud', 'list'], { env, stdio: 'pipe' });
/// ```
fn spawn_listing(
    sandbox: &Sandbox,
    api_url: &str,
    extra_env: &[(&str, &str)],
) -> Child {
    let mut command: Command = program_command(sandbox, api_url, extra_env);
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    return command.spawn().expect("the built program must start");
}

/// Five clients that list at the same moment cause one listing at the provider
/// and get the same answer.
#[test]
fn five_clients_at_the_same_moment_cause_one_listing_and_get_one_answer() {
    let server: TestServer = start_server(Duration::from_millis(300));
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-together-");
    let baseline: Output = run(&sandbox, server.api_url.as_str(), &[]);
    let _: (usize, Vec<String>) = take_counts(&server.log);
    let env: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1000"),
        (SERVER_BUILD_ID_ENV, "build-together"),
    ];
    let outputs: Vec<Output> = thread::scope(|scope| {
        let barrier: Arc<Barrier> = Arc::new(Barrier::new(6));
        let mut handles = Vec::new();
        let sandbox_ref: &Sandbox = &sandbox;
        let api_url: &str = server.api_url.as_str();
        let env_ref: &[(&str, &str)] = env.as_slice();
        for _ in 0..5 {
            let start: Arc<Barrier> = Arc::clone(&barrier);
            handles.push(scope.spawn(move || {
                start.wait();
                return spawn_listing(sandbox_ref, api_url, env_ref)
                    .wait_with_output()
                    .expect("the client answer must be readable");
            }));
        }
        barrier.wait();
        let mut outputs: Vec<Output> = Vec::new();
        for handle in handles {
            outputs.push(handle.join().expect("the client thread must not panic"));
        }
        return outputs;
    });
    for output in outputs.as_slice() {
        assert_same_answer(output, &baseline, "one of five clients together");
    }
    let (_connections, requests): (usize, Vec<String>) = take_counts(&server.log);
    let instances: usize = requests
        .iter()
        .filter(|target| return target.contains("/instances"))
        .count();
    let types: usize = requests
        .iter()
        .filter(|target| return target.contains("/machineTypes"))
        .count();
    assert_eq!(
        instances, 1,
        "five clients at the same moment must cause one instances listing: requests={requests:?}"
    );
    assert_eq!(
        types, 1,
        "five clients at the same moment must cause one machine-types listing: requests={requests:?}"
    );
    thread::sleep(Duration::from_millis(1200));
}

/// Five callers with different environments,
/// working folders and words share one provider reading,
/// and each gets its own right answer.
#[test]
fn five_callers_that_differ_in_environment_folder_and_words_share_one_reading() {
    let server: TestServer = start_server(Duration::from_millis(300));
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-different-");
    {
        // What: the two machines the stand-in lists for every caller.
        // Why:  each prefix word must pick its own machine out of this list.
        let mut names = server
            .machine_names
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        *names = vec![String::from("mvm-a-01"), String::from("mvm-b-01")];
    }
    // What: the option words of every distinct answer.
    // Why:  the plain listing, the a prefix and the b prefix print different rows.
    let answer_words: [&[&str]; 3] = [&[], &["--prefix", "a"], &["--prefix", "b"]];
    // What: the client-only answer for each distinct word list.
    // Why:  every caller's server answer must equal the answer without a server.
    let mut expected: Vec<Output> = Vec::new();
    for words in answer_words {
        let mut command: Command = program_command(&sandbox, server.api_url.as_str(), &[]);
        command.args(words.iter().copied());
        expected.push(
            command
                .output()
                .expect("the client-only answer must be readable"),
        );
    }
    let plain_text: String = String::from_utf8_lossy(expected[0].stdout.as_slice()).into_owned();
    let a_text: String = String::from_utf8_lossy(expected[1].stdout.as_slice()).into_owned();
    let b_text: String = String::from_utf8_lossy(expected[2].stdout.as_slice()).into_owned();
    assert!(
        plain_text.contains("a-01") && plain_text.contains("b-01"),
        "the plain listing must show both machines: {plain_text}"
    );
    assert!(
        a_text.contains("a-01") && !a_text.contains("b-01"),
        "the a prefix must show only the a machine: {a_text}"
    );
    assert!(
        b_text.contains("b-01") && !b_text.contains("a-01"),
        "the b prefix must show only the b machine: {b_text}"
    );
    let _: (usize, Vec<String>) = take_counts(&server.log);
    let env_base: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1000"),
        (SERVER_BUILD_ID_ENV, "build-different"),
    ];
    // What: the working folders of the five callers.
    // Why:  two callers never share one working folder.
    let mut folders: Vec<PathBuf> = Vec::new();
    for index in 0..5 {
        let folder: PathBuf = sandbox._root.path().join(format!("caller-{index}"));
        fs::create_dir_all(folder.as_path()).expect("the caller folder must be creatable");
        folders.push(folder);
    }
    // What: the option words of each of the five callers.
    // Why:  the callers name the plain listing and both prefix filters.
    let caller_words: [&[&str]; 5] = [
        &[],
        &["--prefix", "a"],
        &["--prefix", "b"],
        &["--prefix", "a"],
        &[],
    ];
    // What: each caller's index in the answer baselines.
    // Why:  each caller's answer is compared with its own words' client-only answer.
    let expected_index: [usize; 5] = [0, 1, 2, 1, 0];
    let outputs: Vec<Output> = thread::scope(|scope| {
        let barrier: Arc<Barrier> = Arc::new(Barrier::new(6));
        let mut handles = Vec::new();
        for (index, folder) in folders.iter().enumerate() {
            let start: Arc<Barrier> = Arc::clone(&barrier);
            let sandbox_ref: &Sandbox = &sandbox;
            let api_url: &str = server.api_url.as_str();
            let words: &[&str] = caller_words[index];
            handles.push(scope.spawn(move || {
                // What: this caller's own environment values.
                // Why:  two callers never share an invocation or session name.
                let invocation: String = format!("caller-{index}");
                let session: String = format!("session-{index}");
                let mut extra: Vec<(&str, &str)> = env_base.to_vec();
                extra.push(("INVOCATION_ID", invocation.as_str()));
                extra.push(("MVM_TEST_SESSION", session.as_str()));
                let mut command: Command = program_command(sandbox_ref, api_url, extra.as_slice());
                command.args(words.iter().copied());
                command.current_dir(folder.as_path());
                start.wait();
                return command
                    .output()
                    .expect("the server answer must be readable");
            }));
        }
        barrier.wait();
        let mut outputs: Vec<Output> = Vec::new();
        for handle in handles {
            outputs.push(handle.join().expect("the client thread must not panic"));
        }
        return outputs;
    });
    for (index, output) in outputs.iter().enumerate() {
        assert_same_answer(
            output,
            &expected[expected_index[index]],
            "one of five callers that differ in environment, folder and words",
        );
    }
    let (_connections, requests): (usize, Vec<String>) = take_counts(&server.log);
    let instances: usize = requests
        .iter()
        .filter(|target| return target.contains("/instances"))
        .count();
    let types: usize = requests
        .iter()
        .filter(|target| return target.contains("/machineTypes"))
        .count();
    assert_eq!(
        instances, 1,
        "five callers that differ only in environment, folder and words must cause one instances reading: requests={requests:?}"
    );
    assert_eq!(
        types, 1,
        "five callers that differ only in environment, folder and words must cause one machine-types reading: requests={requests:?}"
    );
    thread::sleep(Duration::from_millis(1200));
}

/// A second listing within the life of an access token asks for no new token.
#[test]
fn a_second_listing_within_a_token_life_asks_for_no_new_token() {
    let server: TestServer = start_server(Duration::ZERO);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-token-");
    let stand_in: GcloudStandIn =
        write_gcloud_stand_in(&sandbox, "one", "account-one@example.invalid");
    let config_text: String = stand_in.config.to_string_lossy().into_owned();
    let path_text: String = format!("{}:/usr/bin:/bin", stand_in.bin.display());
    let env: [(&str, &str); 5] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1000"),
        (SERVER_BUILD_ID_ENV, "build-token"),
        ("CLOUDSDK_CONFIG", config_text.as_str()),
        ("PATH", path_text.as_str()),
    ];
    let first: Output = run(&sandbox, server.api_url.as_str(), &env);
    assert_eq!(
        first.status.code(),
        Some(0),
        "the first listing must succeed: stderr={}",
        String::from_utf8_lossy(first.stderr.as_slice())
    );
    let second: Output = run(&sandbox, server.api_url.as_str(), &env);
    assert_same_answer(&second, &first, "the second listing in one token's life");
    let calls: Vec<String> = lines_of(&stand_in.calls);
    assert_eq!(
        calls.len(),
        1,
        "two listings within one token's life must ask gcloud for one token: calls={calls:?}"
    );
    let authorizations: Vec<String> = recorded_authorizations(&server.log);
    assert!(
        !authorizations.is_empty(),
        "the listings must reach the stand-in"
    );
    for authorization in authorizations.as_slice() {
        assert_eq!(
            authorization.as_str(),
            "Bearer stand-in-token-one-1",
            "both listings must send the token asked for once"
        );
    }
    let token: &str = "stand-in-token-one-1";
    assert!(
        !server_log_text(&sandbox).contains(token),
        "no token may reach the server log"
    );
    assert!(
        !String::from_utf8_lossy(first.stdout.as_slice()).contains(token)
            && !String::from_utf8_lossy(first.stderr.as_slice()).contains(token)
            && !String::from_utf8_lossy(second.stdout.as_slice()).contains(token)
            && !String::from_utf8_lossy(second.stderr.as_slice()).contains(token),
        "no token may reach the client's output"
    );
    thread::sleep(Duration::from_millis(1200));
}

/// A token the provider refuses is asked for anew once,
/// and the renewed token is then kept.
#[test]
fn a_refused_token_is_asked_for_anew_once_and_the_renewed_token_is_kept() {
    let server: TestServer = start_server(Duration::ZERO);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-renew-");
    let stand_in: GcloudStandIn =
        write_gcloud_stand_in(&sandbox, "renew", "account-renew@example.invalid");
    {
        let mut accepted = server
            .accepted_authorization
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        *accepted = Some(String::from("Bearer stand-in-token-renew-2"));
    }
    let config_text: String = stand_in.config.to_string_lossy().into_owned();
    let path_text: String = format!("{}:/usr/bin:/bin", stand_in.bin.display());
    let env: [(&str, &str); 5] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1000"),
        (SERVER_BUILD_ID_ENV, "build-renew"),
        ("CLOUDSDK_CONFIG", config_text.as_str()),
        ("PATH", path_text.as_str()),
    ];
    let first: Output = run(&sandbox, server.api_url.as_str(), &env);
    assert_eq!(
        first.status.code(),
        Some(0),
        "the listing must succeed after one token renewal: stderr={}",
        String::from_utf8_lossy(first.stderr.as_slice())
    );
    let second: Output = run(&sandbox, server.api_url.as_str(), &env);
    assert_same_answer(&second, &first, "the second listing after one renewal");
    let calls: Vec<String> = lines_of(&stand_in.calls);
    assert_eq!(
        calls.len(),
        2,
        "one refused token must be asked for anew once and no more: calls={calls:?}"
    );
    assert_eq!(
        unauthorized_count(&server.log),
        1,
        "the stand-in must refuse one request with 401"
    );
    let authorizations: Vec<String> = recorded_authorizations(&server.log);
    assert_eq!(
        authorizations
            .iter()
            .filter(|value| return value.as_str() == "Bearer stand-in-token-renew-1")
            .count(),
        1,
        "only the first request may send the refused token: {authorizations:?}"
    );
    assert!(
        authorizations
            .iter()
            .any(|value| return value.as_str() == "Bearer stand-in-token-renew-2"),
        "later requests must send the renewed token: {authorizations:?}"
    );
    let log_text: String = server_log_text(&sandbox);
    for token in ["stand-in-token-renew-1", "stand-in-token-renew-2"] {
        assert!(
            !log_text.contains(token),
            "no token may reach the server log"
        );
        assert!(
            !String::from_utf8_lossy(first.stdout.as_slice()).contains(token)
                && !String::from_utf8_lossy(first.stderr.as_slice()).contains(token)
                && !String::from_utf8_lossy(second.stdout.as_slice()).contains(token)
                && !String::from_utf8_lossy(second.stderr.as_slice()).contains(token),
            "no token may reach the client's output"
        );
    }
    thread::sleep(Duration::from_millis(1200));
}

/// Two callers with different accounts or credential files never share one token.
#[test]
fn callers_with_different_accounts_or_credentials_never_share_a_token() {
    let server: TestServer = start_server(Duration::ZERO);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-signins-");
    let first: GcloudStandIn =
        write_gcloud_stand_in(&sandbox, "account-a", "account-a@example.invalid");
    let other_account: GcloudStandIn =
        write_gcloud_stand_in(&sandbox, "account-b", "account-b@example.invalid");
    let other_file: GcloudStandIn =
        write_gcloud_stand_in(&sandbox, "account-c", "account-a@example.invalid");
    let env_base: [(&str, &str); 4] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "2000"),
        (SERVER_BUILD_ID_ENV, "build-signins"),
        ("MVM_GCLOUD_PROJECT", PROJECT),
    ];
    let run_with = |stand_in: &GcloudStandIn| -> Output {
        let config_text: String = stand_in.config.to_string_lossy().into_owned();
        let path_text: String = format!("{}:/usr/bin:/bin", stand_in.bin.display());
        let mut env: Vec<(&str, &str)> = env_base.to_vec();
        env.push(("CLOUDSDK_CONFIG", config_text.as_str()));
        env.push(("PATH", path_text.as_str()));
        return run(&sandbox, server.api_url.as_str(), env.as_slice());
    };
    let answer_a: Output = run_with(&first);
    assert_eq!(
        answer_a.status.code(),
        Some(0),
        "the first account's listing must succeed"
    );
    let answer_a_again: Output = run_with(&first);
    assert_same_answer(&answer_a_again, &answer_a, "the first account again");
    assert_eq!(
        lines_of(&first.calls).len(),
        1,
        "the first account's second listing must reuse its token"
    );
    let answer_b: Output = run_with(&other_account);
    assert_eq!(
        answer_b.status.code(),
        Some(0),
        "the other account's listing must succeed"
    );
    assert_eq!(
        lines_of(&other_account.calls).len(),
        1,
        "another account must ask for its own token"
    );
    let answer_c: Output = run_with(&other_file);
    assert_eq!(
        answer_c.status.code(),
        Some(0),
        "the listing with another credential file must succeed"
    );
    assert_eq!(
        lines_of(&other_file.calls).len(),
        1,
        "another credential file must ask for its own token"
    );
    assert_eq!(
        lines_of(&first.calls).len(),
        1,
        "the first account must not ask again for another caller's listing"
    );
    let authorizations: Vec<String> = recorded_authorizations(&server.log);
    for token in [
        "Bearer stand-in-token-account-a-1",
        "Bearer stand-in-token-account-b-1",
        "Bearer stand-in-token-account-c-1",
    ] {
        assert!(
            authorizations.iter().any(|value| return value == token),
            "each sign-in must send its own token {token}: {authorizations:?}"
        );
    }
    thread::sleep(Duration::from_millis(2200));
}

/// A listing that begins after a change is never answered from before that change,
/// and a finished listing is never kept for the next one.
#[test]
fn a_listing_that_begins_after_a_change_is_never_answered_from_before_it() {
    let server: TestServer = start_server(Duration::from_millis(400));
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-change-");
    let env: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1000"),
        (SERVER_BUILD_ID_ENV, "build-change"),
    ];
    let first: Child = spawn_listing(&sandbox, server.api_url.as_str(), &env);
    wait_for_requests(&server.log, 1);
    let second: Child = spawn_listing(&sandbox, server.api_url.as_str(), &env);
    let first_answer: Output = first
        .wait_with_output()
        .expect("the first client answer must be readable");
    let second_answer: Output = second
        .wait_with_output()
        .expect("the second client answer must be readable");
    assert_eq!(first_answer.status.code(), Some(0));
    assert_same_answer(
        &second_answer,
        &first_answer,
        "two clients before the change",
    );
    let first_text: String = String::from_utf8_lossy(first_answer.stdout.as_slice()).into_owned();
    assert!(
        first_text.contains("ms-01"),
        "the first listing must show the machine of the moment: {first_text}"
    );
    let (_connections, requests): (usize, Vec<String>) = take_counts(&server.log);
    assert_eq!(
        requests
            .iter()
            .filter(|target| return target.contains("/instances"))
            .count(),
        1,
        "the two clients before the change must cause one listing: requests={requests:?}"
    );
    {
        let mut names = server
            .machine_names
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        *names = vec![String::from("mvm-ms-02")];
    }
    let third: Output = run(&sandbox, server.api_url.as_str(), &env);
    assert_eq!(
        third.status.code(),
        Some(0),
        "the listing after the change must succeed"
    );
    let third_text: String = String::from_utf8_lossy(third.stdout.as_slice()).into_owned();
    assert!(
        third_text.contains("ms-02") && !third_text.contains("ms-01"),
        "the listing after the change must show the changed machine: {third_text}"
    );
    let (_later_connections, later_requests): (usize, Vec<String>) = take_counts(&server.log);
    assert_eq!(
        later_requests
            .iter()
            .filter(|target| return target.contains("/instances"))
            .count(),
        1,
        "the listing after the change must ask the provider again: requests={later_requests:?}"
    );
    thread::sleep(Duration::from_millis(1200));
}

/// A caller that goes away leaves the shared listing to the others.
#[test]
fn a_caller_that_goes_away_leaves_the_shared_listing_to_the_others() {
    let server: TestServer = start_server(Duration::from_millis(400));
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-server-going-");
    let baseline: Output = run(&sandbox, server.api_url.as_str(), &[]);
    let _: (usize, Vec<String>) = take_counts(&server.log);
    let env: [(&str, &str); 3] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "1500"),
        (SERVER_BUILD_ID_ENV, "build-going"),
    ];
    let mut command: Command = program_command(&sandbox, server.api_url.as_str(), &env);
    command.process_group(0);
    command.stdout(Stdio::piped());
    command.stderr(Stdio::null());
    let mut interrupted: Child = command.spawn().expect("the interrupted client must start");
    wait_for_requests(&server.log, 1);
    let second: Child = spawn_listing(&sandbox, server.api_url.as_str(), &env);
    let group = rustix::process::Pid::from_raw(interrupted.id() as i32)
        .expect("the client's process number must fit the process group type");
    rustix::process::kill_process_group(group, rustix::process::Signal::INT)
        .expect("the signal must reach the client's own group");
    let ended = interrupted
        .wait()
        .expect("the interrupted client must be waited for");
    assert_eq!(
        ended.signal(),
        Some(rustix::process::Signal::INT.as_raw()),
        "the client must end by the interrupt it was sent"
    );
    let second_answer: Output = second
        .wait_with_output()
        .expect("the second client answer must be readable");
    assert_same_answer(
        &second_answer,
        &baseline,
        "the answer a caller keeps when another goes away",
    );
    let (_connections, requests): (usize, Vec<String>) = take_counts(&server.log);
    assert_eq!(
        requests
            .iter()
            .filter(|target| return target.contains("/instances"))
            .count(),
        1,
        "a client that goes away must leave one shared listing: requests={requests:?}"
    );
    thread::sleep(Duration::from_millis(1700));
}
