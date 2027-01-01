//! What:
//!     Times `mvm --backend gcloud list` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over a local Compute Engine stand-in with a per-request delay.
//! Why:
//!     The stand-in answers one request per round trip,
//!     so the timing shows the Rust listing asks Google's aggregated request in two round trips instead of one per zone wave.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-gcloud-list-is.test.ts: alternate the Rust mvm and node cli.ts list against a slow stand-in.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-in server and the process calls are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the comparison of two programs that take turns.
/// What:
///     `compare_two_programs` runs both sides in turns and judges the ratio,
///     `Rounds` names how many turns run,
///     `Side` names the subject and control,
///     and `TimeASide` is the trait whose `time` method times one turn.
///     Their sibling `judging_the_turns::Bounds` carries the accepted ratio and control spread.
/// Why:
///     The timing compares the Rust program against today's TypeScript program on one stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns/ts';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};

/// Import what the subject is held to.
/// What:
///     `Bounds` carries the accepted ratio and control spread,
///     and `Figure` names the judging figure,
///     here `NearFastest`.
///     Their sibling `Rounds` names how many turns run.
/// Why:
///     The Rust listing must take at most a quarter more time than today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bounds, Figure } from '@monochromatic-dev/speed-comparison-in-turns/ts';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};

/// Import the JSON value type the stand-in answers are built from.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which refuses unknown shapes.
/// Why:
///     The stand-in builds its zone list as JSON text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify.
/// ```
use serde_json::Value;

/// Import the filesystem calls that build the case folder.
/// What:
///     `fs` reads and writes files and creates folders.
/// Why:
///     The case folder holds both programs' home and fresh sweep stamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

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
///     The script path and sandbox folders are owned paths.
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
use std::process::Command;

/// Import the shared state that stops the stand-in server.
/// What:
///     `Arc` shares one value across threads and `AtomicBool` flips it from another thread.
///     Their siblings `Rc` and `Cell` are single-threaded.
/// Why:
///     The accept loop and its connection threads stop when the test drops the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an AbortController signal shared with the server.
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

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

/// Import the thread handle and sleep used by the server.
/// What:
///     `thread::spawn` starts a worker thread and `thread::sleep` pauses one.
/// Why:
///     Each connection runs on its own thread and pauses before answering to model one round trip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the event loop and setTimeout.
/// ```
use std::thread;

/// Import the clock and span types the server and turns use.
/// What:
///     `Duration` is a length of time and `Instant` is a moment on the monotonic clock.
///     Their sibling `SystemTime` reads the wall clock and can step.
/// Why:
///     The server sleeps for one round trip and each turn is timed on the monotonic clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now() and setTimeout(resolve, milliseconds).
/// ```
use std::time::{
    Duration,
    Instant,
};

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
/// matching the project's measured 130 zones.
const ZONE_COUNT: usize = 130;

/// Milliseconds the stand-in holds each answer,
/// modelling one Google round trip.
const RESPONSE_DELAY_MS: u64 = 200;

/// The warm-up rounds thrown away before counting.
const WARM_UP_ROUNDS: usize = 1;

/// The counted rounds before the first verdict.
const COUNTED_ROUNDS: usize = 20;

/// The counted rounds at most before a failing verdict.
const COUNTED_ROUNDS_AT_MOST: usize = 30;

/// Most times the Rust program may take what the direct program takes.
const MOST_TIMES_DIRECT: f64 = 1.25;

/// Most the two control arms may differ before the run says nothing.
const MOST_CONTROL_SPREAD: f64 = 2.0;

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

/// A running local HTTP stand-in that delays each answer and keeps connections open.
struct TestServer {
    /// URL ending at the compute v1 path,
    /// handed to both programs.
    api_url: String,
    /// Flag that stops the accept loop and its workers.
    stop: Arc<AtomicBool>,
    /// Handle of the accept loop thread.
    handle: Option<thread::JoinHandle<()>>,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Start one keep-alive stand-in answering zones,
/// per-zone instances and the aggregated instances list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const server = createServer((request, response) => setTimeout(() => response.end(body), RESPONSE_DELAY_MS));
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
    let worker_stop: Arc<AtomicBool> = Arc::clone(&stop);
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        let zones_body: String = zones_answer();
        while !worker_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _address)) => {
                    let stop_for_connection: Arc<AtomicBool> = Arc::clone(&worker_stop);
                    let zones_for_connection: String = zones_body.clone();
                    thread::spawn(move || {
                        handle_connection(stream, stop_for_connection, zones_for_connection);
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
    };
}

/// Read requests from one connection and answer each after one round trip,
/// keeping the connection open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleConnection(stream) { let buffer = ''; stream.on('data', chunk => { ... }); }
/// ```
fn handle_connection(
    mut stream: TcpStream,
    stop: Arc<AtomicBool>,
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
        let path: &str = target.split('?').next().unwrap_or("");
        let (status, body): (u16, String) = if path.ends_with("/zones") {
            (200, zones_body.clone())
        } else if path.ends_with("/aggregated/instances") {
            (200, String::from("{\"items\":{}}"))
        } else if path.ends_with("/instances") {
            (200, String::from("{\"items\":[]}"))
        } else {
            (404, String::from("{\"error\":{\"message\":\"not found\"}}"))
        };
        thread::sleep(Duration::from_millis(RESPONSE_DELAY_MS));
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

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// Node's absolute path for the control arm.
    node_path: PathBuf,
    /// The folder holding both programs' home.
    home: PathBuf,
    /// The provider-record folder with a fresh sweep stamp.
    records: PathBuf,
    /// URL ending at the compute v1 path.
    api_url: String,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
    /// The stand-in server both programs talk to.
    _server: TestServer,
}

/// Time one turn of the named side.
impl TimeASide for Programs {
    /// Run the call once through the Rust program or directly and answer the clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let started: Instant = Instant::now();
        let mut command: Command = if side == Side::Subject {
            Command::new(BIN)
        } else {
            Command::new(self.node_path.as_path())
        };
        if side == Side::Control {
            command.arg(self.script_path.as_path());
        }
        command.args(["--backend", "gcloud", "list"]);
        command.env_clear();
        command.env("HOME", self.home.as_os_str());
        command.env("MVM_GCLOUD_PROJECT", PROJECT);
        command.env("MVM_GCLOUD_ZONES", "");
        command.env("MVM_GCLOUD_COMPUTE_API_URL", self.api_url.as_str());
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
        command.env("MONOCHROMATIC_WARN", "false");
        command.env("MONOCHROMATIC_LOG_CONSOLE", "off");
        command = file_sink_off::with_file_sink_off(command);
        let output = command.output().expect("the timed program must start");
        let elapsed: Duration = started.elapsed();
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the timed program must exit 0: stdout={stdout:?} stderr={stderr:?}"
        );
        assert_eq!(
            stderr, "no VMs found\n",
            "the timed program must print today's empty listing line: {stderr:?}"
        );
        assert_eq!(
            stdout, "",
            "the timed program must print nothing on standard output"
        );
        return elapsed;
    }
}

/// Answering `--backend gcloud list` takes at most a quarter more time than today's program alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node cli.ts list in turns', () => { ... });
/// ```
#[test]
fn gcloud_list_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-gcloud-list-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    fs::create_dir_all(records.as_path()).expect("the records folder must be creatable");
    fs::write(records.join("gcloud-gone-run-sweep-at").as_path(), "")
        .expect("the fresh sweep stamp must be writable");
    let server: TestServer = start_server();
    let api_url: String = server.api_url.clone();
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let mut programs: Programs = Programs {
        script_path,
        node_path: node_on_path(),
        home,
        records,
        api_url,
        _root: root,
        _server: server,
    };
    let judged = compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_DIRECT,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    );
    judged.expect_within("mvm --backend gcloud list answered in Rust");
}
