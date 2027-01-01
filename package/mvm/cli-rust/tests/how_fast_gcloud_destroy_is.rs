//! What:
//!     Times `mvm --backend gcloud destroy` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over a local Compute Engine stand-in both use.
//! Why:
//!     The command is now answered without starting Node,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-gcloud-destroy-is.test.ts: alternate the Rust mvm and node cli.ts destroy.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the program under test and the stand-in server exist on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the comparison of two programs that take turns.
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
/// Import what the subject is held to.
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};
/// Import the JSON value type the stand-in answers carry.
use serde_json::Value;
/// Import the filesystem calls that build the case folder.
use std::fs;
/// Import `PermissionsExt` to test whether a `node` candidate is executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts one program.
use std::process::Command;
/// Import the shared state of the stand-in server.
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// Import the accept-loop thread and its short sleep.
use std::thread;
/// Import the clock span types and the accept-loop sleep span.
use std::time::{
    Duration,
    Instant,
};
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Made-up project id both programs read from the environment.
const PROJECT: &str = "blue-example-project";

/// Made-up zone both programs search.
const ZONE: &str = "us-central1-a";

/// Full name of the one machine the timed destroy ends.
const MACHINE_NAME: &str = "mvm-yd-01";

/// Unprefixed name of the machine the destroy ends.
const SHORT_NAME: &str = "yd-01";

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

/// Find Node on this test process's `PATH`.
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

/// The stand-in's per-run state.
struct SpeedWorld {
    /// Whether the machine and its boot disk stand.
    name_stands: bool,
    /// Instance listing reads seen since the delete that returned empty answers.
    gone_instance_reads: u32,
    /// Disk listing reads seen since the delete that returned empty answers.
    gone_disk_reads: u32,
}

/// A running local Compute Engine stand-in that resets after each finished destroy.
struct TestServer {
    /// URL ending at the compute v1 path.
    api_url: String,
    /// Flag that stops the accept loop.
    stop: Arc<AtomicBool>,
    /// Handle of the accept loop thread.
    handle: Option<thread::JoinHandle<()>>,
    /// The stand-in's per-run state.
    world: Arc<Mutex<SpeedWorld>>,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Start one stand-in server with the machine and disk standing.
fn start_server() -> TestServer {
    let listener: std::net::TcpListener = std::net::TcpListener::bind("127.0.0.1:0")
        .expect("the stand-in server must bind a free port");
    let port: u16 = listener
        .local_addr()
        .expect("the stand-in server must report its address")
        .port();
    listener
        .set_nonblocking(true)
        .expect("the stand-in listener must be non-blocking");
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let world: Arc<Mutex<SpeedWorld>> = Arc::new(Mutex::new(SpeedWorld {
        gone_disk_reads: 0,
        gone_instance_reads: 0,
        name_stands: true,
    }));
    let server_world: Arc<Mutex<SpeedWorld>> = Arc::clone(&world);
    let worker_stop: Arc<AtomicBool> = Arc::clone(&stop);
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        while !worker_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _address)) => {
                    let world_for_connection: Arc<Mutex<SpeedWorld>> = Arc::clone(&server_world);
                    thread::spawn(move || {
                        handle_connection(stream, world_for_connection);
                        return;
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(1));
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
        world,
    };
}

/// Build one instance record.
fn instance_json() -> Value {
    let mut labels = serde_json::Map::new();
    labels.insert("mvm".to_owned(), Value::from("true"));
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(MACHINE_NAME));
    record.insert("status".to_owned(), Value::from("RUNNING"));
    record.insert(
        "zone".to_owned(),
        Value::from(format!(
            "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{ZONE}"
        )),
    );
    record.insert("labels".to_owned(), Value::Object(labels));
    return Value::Object(record);
}

/// Build one disk record.
fn disk_json() -> Value {
    let mut labels = serde_json::Map::new();
    labels.insert("mvm".to_owned(), Value::from("true"));
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(MACHINE_NAME));
    record.insert("status".to_owned(), Value::from("READY"));
    record.insert(
        "zone".to_owned(),
        Value::from(format!(
            "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{ZONE}"
        )),
    );
    record.insert("labels".to_owned(), Value::Object(labels));
    return Value::Object(record);
}

/// Build an items answer from a list.
fn items_body(items: Vec<Value>) -> String {
    let mut root = serde_json::Map::new();
    root.insert("items".to_owned(), Value::Array(items));
    return Value::Object(root).to_string();
}

/// Read one request and answer it from the speed world.
fn handle_connection(
    mut stream: std::net::TcpStream,
    world: Arc<Mutex<SpeedWorld>>,
) {
    use std::io::{
        Read,
        Write,
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunk: [u8; 1024] = [0; 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return,
            Ok(count) => {
                buffer.extend_from_slice(&chunk[..count]);
                if buffer.windows(4).any(|window| {
                    return window == b"\r\n\r\n";
                }) {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let text: String = String::from_utf8_lossy(buffer.as_slice()).into_owned();
    let request_line: &str = text.lines().next().unwrap_or("");
    let mut words = request_line.split_whitespace();
    let method: String = words.next().unwrap_or("").to_owned();
    let target: String = words.next().unwrap_or("").to_owned();
    let (path, _query): (&str, &str) = match target.split_once('?') {
        Some((path_part, query_part)) => (path_part, query_part),
        None => (target.as_str(), ""),
    };
    let (status, body): (u16, String) = {
        let mut held = world
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        if method == "GET" && path.ends_with("/instances") {
            if held.name_stands {
                (200, items_body(vec![instance_json()]))
            } else {
                held.gone_instance_reads += 1;
                (200, items_body(Vec::new()))
            }
        } else if method == "GET" && path.ends_with("/disks") {
            if held.name_stands {
                (200, items_body(vec![disk_json()]))
            } else {
                held.gone_disk_reads += 1;
                (200, items_body(Vec::new()))
            }
        } else if method == "DELETE" && path.contains("/instances/") {
            held.name_stands = false;
            held.gone_disk_reads = 0;
            held.gone_instance_reads = 0;
            let mut operation = serde_json::Map::new();
            operation.insert("name".to_owned(), Value::from("operation-1"));
            operation.insert("status".to_owned(), Value::from("RUNNING"));
            (200, Value::Object(operation).to_string())
        } else if method == "POST" && path.ends_with("/wait") {
            let mut operation = serde_json::Map::new();
            operation.insert("name".to_owned(), Value::from("operation-1"));
            operation.insert("status".to_owned(), Value::from("DONE"));
            (200, Value::Object(operation).to_string())
        } else {
            let mut error = serde_json::Map::new();
            error.insert("message".to_owned(), Value::from("not found"));
            let mut root = serde_json::Map::new();
            root.insert("error".to_owned(), Value::Object(error));
            (404, Value::Object(root).to_string())
        }
    };
    let response: String = format!(
        "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
    return;
}

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// Node's absolute path for the control arm.
    node_path: PathBuf,
    /// The folder holding both programs' home.
    home: PathBuf,
    /// The provider-record folder named through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
    /// The stand-in server both programs talk to.
    _server: TestServer,
    /// The stand-in world reset before every turn.
    world: Arc<Mutex<SpeedWorld>>,
    /// URL ending at the compute v1 path.
    api_url: String,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
}

/// Time one turn of the named side.
impl TimeASide for Programs {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        {
            let mut held = self
                .world
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            held.name_stands = true;
            held.gone_disk_reads = 0;
            held.gone_instance_reads = 0;
        }
        let started: Instant = Instant::now();
        let mut command: Command = if side == Side::Subject {
            Command::new(BIN)
        } else {
            Command::new(self.node_path.as_path())
        };
        if side == Side::Control {
            command.arg(self.script_path.as_path());
        }
        command.args(["--backend", "gcloud", "destroy", SHORT_NAME]);
        command.env_clear();
        command.env("HOME", self.home.as_os_str());
        command.env("MVM_GCLOUD_PROJECT", PROJECT);
        command.env("MVM_GCLOUD_ZONES", ZONE);
        command.env("MVM_GCLOUD_COMPUTE_API_URL", self.api_url.as_str());
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
        command.env("MVM_GCLOUD_DESTROY_POLL_MS", "1");
        let output = command.output().expect("the timed program must start");
        let elapsed: Duration = started.elapsed();
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the timed program must exit 0: stdout={stdout:?} stderr={stderr:?}"
        );
        assert!(
            stdout.contains("destroying mvm-yd-01") && stdout.contains("VM yd-01 destroyed"),
            "the timed program must print today's destroy lines: {stdout:?}"
        );
        assert_eq!(
            stderr, "",
            "the timed program must print nothing on standard error"
        );
        return elapsed;
    }
}

/// Answering `--backend gcloud destroy` takes at most a quarter more time than today's program alone.
#[test]
fn gcloud_destroy_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-gcloud-destroy-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    let server: TestServer = start_server();
    let api_url: String = server.api_url.clone();
    let world: Arc<Mutex<SpeedWorld>> = Arc::clone(&server.world);
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let mut programs: Programs = Programs {
        script_path,
        node_path: node_on_path(),
        home,
        records,
        _server: server,
        world,
        api_url,
        _root: root,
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
    judged.expect_within("mvm --backend gcloud destroy answered in Rust");
}
