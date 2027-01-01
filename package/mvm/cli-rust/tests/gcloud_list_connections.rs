//! What:
//!     Counts the connections and calls `mvm --backend gcloud list` makes over a local Compute Engine stand-in for many zones,
//!     comparing the Rust program against today's TypeScript program on the same input.
//! Why:
//!     Google answers every zone's instances in one aggregated request,
//!     and a default listing should not open one connection per zone;
//!     the stand-in proves the Rust program opens no more than the two connections today's program needs at Google.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-list-connections.test.ts: start a keep-alive stand-in, count accepted sockets and request lines for both programs.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-in server and the process calls are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the JSON value type the stand-in answers are built from.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which refuses unknown shapes.
/// Why:
///     The stand-in writes its answers as JSON text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify.
/// ```
use serde_json::Value;

/// Import the filesystem calls that build the sandbox.
/// What:
///     `fs` reads and writes files and creates folders.
/// Why:
///     The sandbox holds the home folder,
/// the provider records and the fresh sweep stamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the server's TCP listener and stream types.
/// What:
///     `TcpListener` accepts incoming connections and `TcpStream` reads and writes one connection.
///     Their sibling `UdpSocket` sends datagrams without connections.
/// Why:
///     The stand-in answers HTTP over TCP on a free loopback port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:net';
/// ```
use std::net::{
    TcpListener,
    TcpStream,
};

/// Import `PermissionsExt` to test whether a `node` candidate is executable.
/// What:
///     `PermissionsExt::mode` answers a file's Unix permission bits.
///     Its sibling `set_readonly` cannot express an executable mode.
/// Why:
///     Only an executable regular file named `node` is the Node this test starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: statSync(candidate).mode & 0o111.
/// ```
use std::os::unix::fs::PermissionsExt as _;

/// Import the owned path types.
/// What:
///     `Path` borrows one file system path and `PathBuf` owns one.
///     Their sibling `String` cannot join platform path separators.
/// Why:
///     The sandbox paths and the Node executable path are owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the process builder that starts each program.
/// What:
///     `Command` sets a program's arguments and environment and starts it.
/// Why:
///     Both programs run as real processes with the same sandbox environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// Import the shared state of the stand-in server.
/// What:
///     `Arc` shares one value across threads and `Mutex` lets one thread read or write it at a time.
///     Their sibling `Rc` is single-threaded and cannot cross threads.
/// Why:
///     Accepted connections and request lines are recorded from worker threads while the test reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: module-level arrays shared by the server callback and the test.
/// ```
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

/// Import the thread handle and sleep used by the server.
/// What:
///     `thread::spawn` starts a worker thread and `Duration` names a sleep span.
/// Why:
///     Each accepted connection is answered on its own thread so concurrent requests overlap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the event loop and setTimeout.
/// ```
use std::thread;

/// Import the clock span type the accept loop sleeps for.
/// What:
///     `Duration` is a length of time.
/// Why:
///     The non-blocking accept loop pauses briefly between polls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout(resolve, milliseconds).
/// ```
use std::time::Duration;

/// Import the disposable folder builder.
/// What:
///     `Builder` configures one `TempDir` that deletes itself when dropped.
///     Its sibling `TempDir::new` uses the system temporary folder without a prefix.
/// Why:
///     The sandbox lives under the build folder and is removed when the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Made-up project id both programs read from the environment.
const PROJECT: &str = "blue-example-project";

/// Number of zones the stand-in lists,
/// more than the sixteen the old per-zone reader asked at once.
const ZONE_COUNT: usize = 40;

/// Most connections the Rust program may open over the stand-in.
/// Today's TypeScript program opened two connections to Google over HTTP/2 for the 131-request listing measured on 2027-01-01.
const MOST_CONNECTIONS: usize = 2;

/// What the stand-in recorded about accepted connections and request lines.
struct ServerLog {
    /// Number of connections accepted since the last reset.
    connections: usize,
    /// Request targets seen since the last reset,
    /// in arrival order.
    requests: Vec<String>,
}

/// A running local HTTP stand-in that keeps connections open between requests.
struct TestServer {
    /// URL ending at the compute v1 path,
    /// handed to both programs.
    api_url: String,
    /// Flag that stops the accept loop and its workers.
    stop: Arc<AtomicBool>,
    /// Handle of the accept loop thread.
    handle: Option<thread::JoinHandle<()>>,
    /// Recorded connections and requests.
    log: Arc<Mutex<ServerLog>>,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Build the zone list answer with `ZONE_COUNT` zones in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const zonesBody = () => ({ items: Array.from({ length: ZONE_COUNT }, (_, index) => ({ name: `zone-${index}-a`, region: `.../${index}` })) });
/// ```
fn zones_answer() -> String {
    let mut records: Vec<Value> = Vec::new();
    for index in 0..ZONE_COUNT {
        let mut record = serde_json::Map::new();
        record.insert("name".to_owned(), Value::from(format!("zone-{index}-a")));
        record.insert(
            "region".to_owned(),
            Value::from(format!(
                "https://example.invalid/compute/v1/projects/{PROJECT}/regions/region-{index}"
            )),
        );
        records.push(Value::Object(record));
    }
    let mut root = serde_json::Map::new();
    root.insert("items".to_owned(), Value::Array(records));
    return Value::Object(root).to_string();
}

/// Start a keep-alive stand-in answering zones,
/// per-zone instances and the aggregated instances list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const server = createServer((request, response) => { ... });
/// ```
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
        let zones_body: String = zones_answer();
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
                    let zones_for_connection: String = zones_body.clone();
                    thread::spawn(move || {
                        handle_connection(
                            stream,
                            stop_for_connection,
                            log_for_connection,
                            zones_for_connection,
                        );
                        return;
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
        return;
    });
    return TestServer {
        api_url: format!("http://127.0.0.1:{port}/compute/v1"),
        stop,
        handle: Some(handle),
        log,
    };
}

/// Read requests from one connection and answer each one while keeping the connection open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleConnection(stream) { let buffer = ''; stream.on('data', chunk => { ... }); }
/// ```
fn handle_connection(
    mut stream: TcpStream,
    stop: Arc<AtomicBool>,
    log: Arc<Mutex<ServerLog>>,
    zones_body: String,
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
        let body: String = if path.ends_with("/zones") {
            zones_body.clone()
        } else if path.ends_with("/aggregated/instances") {
            String::from("{\"items\":{}}")
        } else if path.ends_with("/instances") {
            String::from("{\"items\":[]}")
        } else {
            String::from("{\"error\":{\"message\":\"not found\"}}")
        };
        let status: u16 = if path.ends_with("/zones")
            || path.ends_with("/aggregated/instances")
            || path.ends_with("/instances")
        {
            200
        } else {
            404
        };
        let response: String = format!(
            "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    }
}

/// Find Node on this test process's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeOnPath = () => process.env.PATH.split(':').map(folder => join(folder, 'node')).find(isExecutable);
/// ```
fn node_on_path() -> PathBuf {
    let path = std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && ((metadata.permissions().mode() & 0o111) != 0)
        {
            return candidate;
        }
    }
    panic!("no executable node on PATH");
}

/// One case's disposable folder.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The provider-record folder with a fresh sweep stamp.
    records: PathBuf,
}

/// Build a sandbox with an empty home and a fresh sweep stamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = prefix => ({ root: mkdtempSync(prefix), home: join(root, 'home'), records: join(root, 'provider-records') });
/// ```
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
    return Sandbox {
        _root: root,
        home,
        records,
    };
}

/// Build the command that runs one of the two programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (program, prefixArgs, args, sandbox, apiUrl) => spawn(program, [...prefixArgs, '--backend', 'gcloud', ...args], { env });
/// ```
fn program_command(
    program: &Path,
    prefix_args: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    api_url: &str,
) -> Command {
    let mut command = Command::new(program);
    command.args(prefix_args);
    command.args(["--backend", "gcloud"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("MVM_GCLOUD_PROJECT", PROJECT);
    command.env("MVM_GCLOUD_ZONES", "");
    command.env("MVM_GCLOUD_COMPUTE_API_URL", api_url);
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MONOCHROMATIC_WARN", "false");
    command.env("MONOCHROMATIC_LOG_CONSOLE", "off");
    return file_sink_off::with_file_sink_off(command);
}

/// Read the recorded connection and request counts and clear them for the next arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takeCounts = log => { const { connections, requests } = log; log.connections = 0; log.requests = []; return { connections, requests }; };
/// ```
fn take_counts(log: &Arc<Mutex<ServerLog>>) -> (usize, Vec<String>) {
    let mut held = log.lock().unwrap_or_else(|error| return error.into_inner());
    let connections: usize = held.connections;
    let requests: Vec<String> = std::mem::take(&mut held.requests);
    held.connections = 0;
    return (connections, requests);
}

/// Default-zone listings open at most two connections and ask fewer calls than today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('uses at most two connections over the stand-in for forty zones', () => { ... });
/// ```
#[test]
fn default_zones_list_opens_at_most_two_connections() {
    let server: TestServer = start_server();
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-connections-");
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let rust_output: Output = program_command(
        Path::new(BIN),
        &[],
        &["list"],
        &sandbox,
        server.api_url.as_str(),
    )
    .output()
    .expect("the Rust program must start");
    let (rust_connections, rust_requests): (usize, Vec<String>) = take_counts(&server.log);
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &["list"],
        &sandbox,
        server.api_url.as_str(),
    )
    .output()
    .expect("the TypeScript program must start");
    let (_ts_connections, ts_requests): (usize, Vec<String>) = take_counts(&server.log);
    assert_eq!(
        (
            rust_output.status.code(),
            rust_output.stdout.as_slice(),
            rust_output.stderr.as_slice()
        ),
        (
            ts_output.status.code(),
            ts_output.stdout.as_slice(),
            ts_output.stderr.as_slice()
        ),
        "the two programs must answer the default-zone listing alike"
    );
    assert!(
        rust_connections <= MOST_CONNECTIONS,
        "the Rust listing must open at most {MOST_CONNECTIONS} connections, not {rust_connections}: requests={rust_requests:?}"
    );
    assert!(
        rust_requests.len() <= ts_requests.len(),
        "the Rust listing must make no more requests than today's program: Rust asked {} and today's asked {}",
        rust_requests.len(),
        ts_requests.len()
    );
    assert!(
        rust_requests
            .iter()
            .any(|target| return target.contains("/aggregated/instances")),
        "the default-zone listing must ask Google's aggregated instances list: requests={rust_requests:?}"
    );
}
