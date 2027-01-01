//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend gcloud list` and its `ls` alias,
//!     against a small HTTP stand-in for Google Cloud,
//!     comparing both programs' streams and exit status byte for byte.
//! Why:
//!     The Rust program answers Google Cloud's listing without starting Node,
//!     keeps every failure in today's words and status,
//!     and hands over before any request when a sweep is due.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-list.test.ts: start a local HTTP stand-in, run both programs with one environment and compare.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in server and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the JSON value type that builds the stand-in's answers.
use serde_json::Value;
/// Import the sorted map that counts each request target.
use std::collections::BTreeMap;
/// Import the filesystem calls that build the sandbox and its trap `node`.
use std::fs;
/// Import the server's TCP listener and stream types.
use std::net::{
    TcpListener,
    TcpStream,
};
/// Import `PermissionsExt` to make the trap `node` script executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts each program.
use std::process::{
    Command,
    Output,
};
/// Import the condition variable that lets one held request wake another.
/// What:
///     `Condvar::wait_timeout` releases a mutex while waiting and wakes when another request arrives.
///     Its sibling `Mutex` only locks and unlocks without waiting.
/// Why:
///     The concurrency test holds a zone's answer until another zone's request stands open beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: await new Promise(resolve => setTimeout(resolve, ms)) with a shared flag.
/// ```
use std::sync::Condvar;
/// Import the atomic flag and mutex that share the server's stop state and requests.
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// Import the thread handle and sleep used by the server.
use std::thread;
/// Import the clock and span types the server's wait uses.
/// What:
///     `Duration` is a span and `Instant` a moment on the monotonic clock.
///     Their sibling `SystemTime` reads the wall clock and can step.
/// Why:
///     The held request wakes after a fixed deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() + milliseconds.
/// ```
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

/// The trap `node` script's exit status,
/// chosen so only the trap can have produced it.
const TRAP_NODE_STATUS: i32 = 23;

/// What the stand-in server answers one request.
enum Reply {
    /// A JSON body with one HTTP status.
    Json(u16, String),
    /// Hold the connection open until the server stops.
    Hang,
}

/// A running local HTTP stand-in for Google Cloud.
struct TestServer {
    /// URL ending at the compute v1 path,
    /// handed to both programs.
    api_url: String,
    /// Flag that stops the accept loop and every hanging worker.
    stop: Arc<AtomicBool>,
    /// Handle of the accept loop thread.
    handle: Option<thread::JoinHandle<()>>,
    /// Request targets received,
    /// in arrival order.
    requests: Arc<Mutex<Vec<String>>>,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Start a local server answering every request through one handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const server = startGcloudHttpsServer(handler);
/// ```
fn start_server<F>(handler: F) -> TestServer
where
    F: Fn(&str) -> Reply + Send + Sync + 'static,
{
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
    let requests: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let shared_handler: Arc<F> = Arc::new(handler);
    let worker_stop: Arc<AtomicBool> = Arc::clone(&stop);
    let worker_requests: Arc<Mutex<Vec<String>>> = Arc::clone(&requests);
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        while !worker_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _address)) => {
                    let stop_for_connection: Arc<AtomicBool> = Arc::clone(&worker_stop);
                    let requests_for_connection: Arc<Mutex<Vec<String>>> =
                        Arc::clone(&worker_requests);
                    let handler_for_connection: Arc<F> = Arc::clone(&shared_handler);
                    thread::spawn(move || {
                        handle_connection(
                            stream,
                            handler_for_connection,
                            stop_for_connection,
                            requests_for_connection,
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
        requests,
    };
}

/// Read one HTTP request and answer it through the handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleConnection(stream, handler, stop, requests) { ... }
/// ```
fn handle_connection<F>(
    mut stream: TcpStream,
    handler: Arc<F>,
    stop: Arc<AtomicBool>,
    requests: Arc<Mutex<Vec<String>>>,
) where
    F: Fn(&str) -> Reply + Send + Sync + 'static,
{
    use std::io::{
        Read,
        Write,
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    // What: the request bytes read so far.
    // Why:  the request line and headers end at a blank line.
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
    // What: the request target on the first line.
    // Why:  the stand-in handler chooses its answer from the path and query.
    let target: String = text
        .lines()
        .next()
        .and_then(|line| {
            return line.split_whitespace().nth(1);
        })
        .unwrap_or("")
        .to_owned();
    if let Ok(mut recorded) = requests.lock() {
        recorded.push(target.clone());
    }
    match handler(target.as_str()) {
        Reply::Json(status, body) => {
            let response: String = format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        }
        Reply::Hang => {
            while !stop.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_millis(5));
            }
        }
    }
    return;
}

/// Build a JSON reply from a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const jsonReply = (value) => ({ status: 200, body: JSON.stringify(value) });
/// ```
fn json_reply(value: &Value) -> Reply {
    return Reply::Json(
        200,
        serde_json::to_string(value).expect("the stand-in answer must encode as JSON"),
    );
}

/// Build an instances list answer with the given records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const instancesAnswer = (...items) => ({ items });
/// ```
fn instances_answer(items: Vec<Value>) -> Value {
    let mut root = serde_json::Map::new();
    root.insert("items".to_owned(), Value::Array(items));
    return Value::Object(root);
}

/// Build an answer object holding a list of records under `items`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const itemsAnswer = (items) => ({ items });
/// ```
fn items_answer(items: Vec<Value>) -> Value {
    let mut root = serde_json::Map::new();
    root.insert("items".to_owned(), Value::Array(items));
    return Value::Object(root);
}

/// Build a paged answer carrying a next-page token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pageAnswer = (items, nextPageToken) => ({ items, nextPageToken });
/// ```
fn page_answer(
    items: Vec<Value>,
    next_page_token: &str,
) -> Value {
    let mut root = serde_json::Map::new();
    root.insert("items".to_owned(), Value::Array(items));
    root.insert("nextPageToken".to_owned(), Value::from(next_page_token));
    return Value::Object(root);
}

/// Build one offered machine-type record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const machineType = (name, zone, guestCpus, memoryMb) => ({ name, zone, guestCpus, memoryMb });
/// ```
fn stand_in_machine_type(
    name: &str,
    zone: &str,
    guest_cpus: Value,
    memory_mb: Value,
) -> Value {
    let mut root = serde_json::Map::new();
    root.insert("name".to_owned(), Value::from(name));
    root.insert("zone".to_owned(), Value::from(zone));
    root.insert("guestCpus".to_owned(), guest_cpus);
    root.insert("memoryMb".to_owned(), memory_mb);
    return Value::Object(root);
}

/// Build one instances record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const instance = (name, status, machineType, zone, extra = {}) => ({ name, status, machineType: `.../machineTypes/${machineType}`, zone: `.../zones/${zone}`, ...extra });
/// ```
fn instance(
    name: &str,
    status: &str,
    machine_type: &str,
    zone: &str,
) -> Value {
    let mut root = serde_json::Map::new();
    root.insert("name".to_owned(), Value::from(name));
    root.insert("status".to_owned(), Value::from(status));
    root.insert(
        "machineType".to_owned(),
        Value::from(format!(
            "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{zone}/machineTypes/{machine_type}"
        )),
    );
    root.insert(
        "zone".to_owned(),
        Value::from(format!(
            "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{zone}"
        )),
    );
    return Value::Object(root);
}

/// One case's disposable folder and trap `node`.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on both programs' `PATH`,
    /// holding the trap `node`.
    bin: PathBuf,
    /// The provider-record folder both programs read.
    records: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
}

/// Find Node on this test process's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeOnPath = () => process.env.PATH.split(':').map(f => join(f, 'node')).find(isExecutable);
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

/// Build a sandbox with a trap `node`,
/// a fresh sweep stamp and both record folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix) => ({ root, home, bin, records, nodeMarker, nodeArgs });
/// ```
fn make_sandbox(prefix: &str) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    fs::create_dir_all(records.as_path()).expect("the records folder must be creatable");
    fs::write(records.join("gcloud-gone-run-sweep-at").as_path(), "")
        .expect("the fresh sweep stamp must be writable");
    let node_marker: PathBuf = root.path().join("node-started");
    let node_args: PathBuf = root.path().join("node-args");
    let node_script: PathBuf = bin.join("node");
    fs::write(
        node_script.as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nprintf '%s\\n' \"$@\" > \"{}\"\nprintf 'node-started\\n'\nexit {TRAP_NODE_STATUS}\n",
            node_marker.display(),
            node_args.display()
        ),
    )
    .expect("the trap node must be writable");
    fs::set_permissions(node_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap node must be executable");
    return Sandbox {
        _root: root,
        home,
        bin,
        records,
        node_marker,
        node_args,
    };
}

/// Build the command that runs one of the two programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (program, words, args, sandbox, apiUrl, extraEnv) => spawn(program, [...words, '--backend', 'gcloud', ...args], { env });
/// ```
fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    api_url: &str,
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "gcloud"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_GCLOUD_PROJECT", PROJECT);
    command.env("MVM_GCLOUD_ZONES", ZONE);
    command.env("MVM_GCLOUD_COMPUTE_API_URL", api_url);
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MONOCHROMATIC_WARN", "false");
    command.env("MONOCHROMATIC_LOG_CONSOLE", "off");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return file_sink_off::with_file_sink_off(command);
}

/// Run both programs over one sandbox and assert equal bytes and status,
/// with Rust starting no Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, args, server, extraEnv) => { const rust = runRust(); expectNoNode(); const ts = runTs(); expect(rust).toEqual(ts); };
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    sandbox: &Sandbox,
    server: &TestServer,
    extra_env: &[(&str, &str)],
) {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let rust_output: Output = program_command(
        Path::new(BIN),
        &[],
        args,
        sandbox,
        server.api_url.as_str(),
        extra_env,
    )
    .output()
    .expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node; trap args: {}",
        fs::read_to_string(sandbox.node_args.as_path()).unwrap_or_default()
    );
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        sandbox,
        server.api_url.as_str(),
        extra_env,
    )
    .output()
    .expect("the TypeScript program must start");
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
        "the two programs must answer {name} alike; rust stdout={:?} stderr={:?} ts stdout={:?} stderr={:?}",
        String::from_utf8_lossy(rust_output.stdout.as_slice()),
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stdout.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    // What: the project id both programs must never print.
    // Why:  Google's answers name the project and messages mask it.
    let text: String = format!(
        "{}{}",
        String::from_utf8_lossy(rust_output.stdout.as_slice()),
        String::from_utf8_lossy(rust_output.stderr.as_slice())
    );
    assert!(
        !text.contains(PROJECT),
        "the answer for {name} must not print the project id"
    );
}

/// An empty listing prints today's no-VMs line and exits zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints no VMs found for an empty listing', () => { checkBoth('no machine', ['list'], sandbox, server); });
/// ```
#[test]
fn answers_no_machine() {
    let server: TestServer = start_server(|target| {
        if target.contains("/instances") {
            return json_reply(&instances_answer(Vec::new()));
        }
        return Reply::Json(404, String::from("{\"error\":{\"message\":\"not found\"}}"));
    });
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-empty-");
    check_both("no machine", &["list"], &sandbox, &server, &[]);
    assert!(
        server
            .requests
            .lock()
            .expect("the request log must lock")
            .iter()
            .any(|target| {
                return target.contains("/instances");
            }),
        "the listing must ask Google Cloud for the instances"
    );
}

/// Several machines in different states print their rows with sizes and regions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints several machines with states, sizes and gone times', () => { ... });
/// ```
#[test]
fn answers_several_machines_with_states_and_sizes() {
    let server: TestServer = start_server(|target| {
        if target.contains("/instances") {
            let terminated_value: Value =
                instance("mvm-yd-02", "TERMINATED", "n4-standard-16", ZONE);
            let mut terminated: serde_json::Map<String, Value> = terminated_value
                .as_object()
                .expect("the built instance must be an object")
                .clone();
            let mut scheduling = serde_json::Map::new();
            scheduling.insert(
                "terminationTimestamp".to_owned(),
                Value::from("2027-01-02T03:04:05Z"),
            );
            let mut resource_status = serde_json::Map::new();
            resource_status.insert("scheduling".to_owned(), Value::Object(scheduling));
            terminated.insert("resourceStatus".to_owned(), Value::Object(resource_status));
            return json_reply(&instances_answer(vec![
                instance("mvm-yd-01", "RUNNING", "n4-standard-16", ZONE),
                Value::Object(terminated),
                instance("mvm-yd-03", "STOPPING", "n4-standard-16", ZONE),
            ]));
        }
        if target.contains("/machineTypes") {
            return json_reply(&items_answer(vec![stand_in_machine_type(
                "n4-standard-16",
                ZONE,
                Value::from(16),
                Value::from(65536),
            )]));
        }
        return Reply::Json(404, String::from("{\"error\":{\"message\":\"not found\"}}"));
    });
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-several-");
    check_both("several machines", &["list"], &sandbox, &server, &[]);
}

/// A listing split across two pages prints every record in page order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('follows nextPageToken to the second page', () => { checkBoth('two pages', ['list'], sandbox, server); });
/// ```
#[test]
fn answers_two_pages() {
    let server: TestServer = start_server(|target| {
        if target.contains("/instances") {
            if target.contains("pageToken=second-page") {
                return json_reply(&instances_answer(vec![instance(
                    "mvm-yd-02",
                    "RUNNING",
                    "e2-medium",
                    ZONE,
                )]));
            }
            return json_reply(&page_answer(
                vec![instance("mvm-yd-01", "RUNNING", "e2-medium", ZONE)],
                "second-page",
            ));
        }
        if target.contains("/machineTypes") {
            return json_reply(&items_answer(vec![stand_in_machine_type(
                "e2-medium",
                ZONE,
                Value::from(2),
                Value::from(4096),
            )]));
        }
        return Reply::Json(404, String::from("{\"error\":{\"message\":\"not found\"}}"));
    });
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-pages-");
    check_both("two pages", &["list"], &sandbox, &server, &[]);
}

/// A machine of somebody else is dropped before its other fields are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('drops a foreign machine', () => { checkBoth('a foreign machine', ['list'], sandbox, server); });
/// ```
#[test]
fn drops_a_machine_of_somebody_else() {
    let server: TestServer = start_server(|target| {
        if target.contains("/instances") {
            let mut foreign = serde_json::Map::new();
            foreign.insert("name".to_owned(), Value::from("other-01"));
            return json_reply(&instances_answer(vec![Value::Object(foreign)]));
        }
        return Reply::Json(404, String::from("{\"error\":{\"message\":\"not found\"}}"));
    });
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-foreign-");
    check_both("a foreign machine", &["list"], &sandbox, &server, &[]);
}

/// A refused listing keeps today's words,
/// masks the project and exits one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a refused request with the project masked', () => { checkBoth('a refused request', ['list'], sandbox, server); });
/// ```
#[test]
fn answers_a_refused_request() {
    let server: TestServer = start_server(|target| {
        if target.contains("/instances") {
            return Reply::Json(
                404,
                format!(
                    "{{\"error\":{{\"message\":\"The resource 'projects/{PROJECT}/zones/{ZONE}/instances' was not found\",\"status\":\"NOT_FOUND\"}}}}"
                ),
            );
        }
        return Reply::Json(404, String::from("{\"error\":{\"message\":\"not found\"}}"));
    });
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-refused-");
    check_both(
        "a refused request",
        &["list"],
        &sandbox,
        &server,
        &[("MVM_GCLOUD_LIST_TIMEOUT_MS", "2000")],
    );
}

/// A request that never answers ends at today's deadline with today's sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends a hanging request at its deadline', () => { checkBoth('a request that never answers', ['list'], sandbox, server, shortDeadlines); });
/// ```
#[test]
fn answers_a_request_that_never_answers() {
    let server: TestServer = start_server(|target| {
        if target.contains("/instances") {
            return Reply::Hang;
        }
        return Reply::Json(404, String::from("{\"error\":{\"message\":\"not found\"}}"));
    });
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-hang-");
    check_both(
        "a request that never answers",
        &["list"],
        &sandbox,
        &server,
        &[
            ("MVM_GCLOUD_LIST_TIMEOUT_MS", "80"),
            ("MVM_GCLOUD_ANSWER_WAIT_MS", "120"),
            ("MVM_GCLOUD_ANSWER_PAUSE_MS", "5"),
        ],
    );
}

/// Record fields arrive as numbers or numeric text and their provider words matter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads numeric text sizes, bare zone and type names and a gone time', () => { checkBoth('record cases', ['list'], sandbox, server); });
/// ```
#[test]
fn answers_the_record_cases_where_the_providers_words_matter() {
    let server: TestServer = start_server(|target| {
        if target.contains("/instances") {
            let mut record = serde_json::Map::new();
            record.insert("name".to_owned(), Value::from("mvm-yd-01"));
            record.insert("status".to_owned(), Value::from("STOPPING"));
            record.insert("machineType".to_owned(), Value::from("n4-highcpu-4"));
            record.insert("zone".to_owned(), Value::from(ZONE));
            let mut scheduling = serde_json::Map::new();
            scheduling.insert(
                "terminationTimestamp".to_owned(),
                Value::from("2027-01-02T03:04:05Z"),
            );
            let mut resource_status = serde_json::Map::new();
            resource_status.insert("scheduling".to_owned(), Value::Object(scheduling));
            record.insert("resourceStatus".to_owned(), Value::Object(resource_status));
            return json_reply(&instances_answer(vec![Value::Object(record)]));
        }
        if target.contains("/machineTypes") {
            // What: a machine type whose size fields arrive as numeric text and without architecture.
            // Why:  today's parser reads numbers written as text and treats absent architecture as optional.
            return json_reply(&items_answer(vec![stand_in_machine_type(
                "n4-highcpu-4",
                ZONE,
                Value::from("4"),
                Value::from("8192"),
            )]));
        }
        return Reply::Json(404, String::from("{\"error\":{\"message\":\"not found\"}}"));
    });
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-records-");
    check_both(
        "the record cases where the provider's words matter",
        &["list"],
        &sandbox,
        &server,
        &[],
    );
}

/// A readable machine beside an unreadable owned record prints the row and the incomplete summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints readable rows before the incomplete-listing error', () => { checkBoth('incomplete listing', ['list'], sandbox, server); });
/// ```
#[test]
fn answers_an_incomplete_listing_beside_a_readable_machine() {
    let server: TestServer = start_server(|target| {
        if target.contains("/instances") {
            let mut broken = serde_json::Map::new();
            broken.insert("name".to_owned(), Value::from("mvm-yd-02"));
            return json_reply(&instances_answer(vec![
                instance("mvm-yd-01", "RUNNING", "e2-medium", ZONE),
                Value::Object(broken),
            ]));
        }
        if target.contains("/machineTypes") {
            return json_reply(&items_answer(vec![stand_in_machine_type(
                "e2-medium",
                ZONE,
                Value::from(2),
                Value::from(4096),
            )]));
        }
        return Reply::Json(404, String::from("{\"error\":{\"message\":\"not found\"}}"));
    });
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-incomplete-");
    check_both(
        "an incomplete listing beside a readable machine",
        &["list"],
        &sandbox,
        &server,
        &[],
    );
}

/// The `ls` alias,
/// a prefix filter and an empty-prefix refusal behave like today's command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers ls, filters by prefix and refuses an empty prefix', () => { ... });
/// ```
#[test]
fn answers_the_ls_alias_and_prefix_filter() {
    let server: TestServer = start_server(|target| {
        if target.contains("/instances") {
            return json_reply(&instances_answer(vec![
                instance("mvm-yd-01", "RUNNING", "e2-medium", ZONE),
                instance("mvm-ze-02", "RUNNING", "e2-medium", ZONE),
            ]));
        }
        if target.contains("/machineTypes") {
            return json_reply(&items_answer(vec![stand_in_machine_type(
                "e2-medium",
                ZONE,
                Value::from(2),
                Value::from(4096),
            )]));
        }
        return Reply::Json(404, String::from("{\"error\":{\"message\":\"not found\"}}"));
    });
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-prefix-");
    check_both("the ls alias", &["ls"], &sandbox, &server, &[]);
    check_both(
        "a prefix filter",
        &["list", "--prefix", "yd-"],
        &sandbox,
        &server,
        &[],
    );
    check_both(
        "an empty prefix",
        &["list", "--prefix", ""],
        &sandbox,
        &server,
        &[],
    );
}

/// The zones are asked side by side,
/// so a zone held until another stands open still answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('asks all zones together', () => { ... checkBoth('zones together', ['list'], sandbox, server, shortDeadlines); });
/// ```
#[test]
fn asks_zones_together_when_each_zone_holds_until_several_stand_open() {
    let state = Arc::new(Mutex::new((0usize, false)));
    let changed = Arc::new(Condvar::new());
    let state_for_handler = Arc::clone(&state);
    let changed_for_handler = Arc::clone(&changed);
    let server: TestServer = start_server(move |target| {
        if target.contains("/instances") {
            let zone = if target.contains("us-east1-b") {
                "us-east1-b"
            } else {
                ZONE
            };
            let mut held = state_for_handler
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            held.0 += 1;
            if held.0 >= 2 {
                held.1 = true;
                changed_for_handler.notify_all();
            }
            let deadline = Instant::now() + Duration::from_millis(100);
            while !held.1 {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    break;
                }
                let waited = changed_for_handler
                    .wait_timeout(held, remaining)
                    .unwrap_or_else(|error| return error.into_inner());
                held = waited.0;
                if waited.1.timed_out() {
                    break;
                }
            }
            let opened = held.1;
            held.0 -= 1;
            if held.0 == 0 {
                held.1 = false;
            }
            changed_for_handler.notify_all();
            if !opened {
                return Reply::Json(
                    503,
                    String::from("{\"error\":{\"message\":\"unavailable\"}}"),
                );
            }
            let name = if zone == ZONE {
                "mvm-yd-01"
            } else {
                "mvm-yd-02"
            };
            return json_reply(&instances_answer(vec![instance(
                name,
                "RUNNING",
                "e2-medium",
                zone,
            )]));
        }
        if target.contains("/machineTypes") {
            let zone = if target.contains("us-east1-b") {
                "us-east1-b"
            } else {
                ZONE
            };
            return json_reply(&items_answer(vec![stand_in_machine_type(
                "e2-medium",
                zone,
                Value::from(2),
                Value::from(4096),
            )]));
        }
        return Reply::Json(404, String::from("{\"error\":{\"message\":\"not found\"}}"));
    });
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-together-");
    check_both(
        "zones asked together",
        &["list"],
        &sandbox,
        &server,
        &[
            ("MVM_GCLOUD_ZONES", "us-central1-a,us-east1-b"),
            ("MVM_GCLOUD_LIST_TIMEOUT_MS", "1000"),
            ("MVM_GCLOUD_ANSWER_WAIT_MS", "250"),
            ("MVM_GCLOUD_ANSWER_PAUSE_MS", "10"),
        ],
    );
}

/// Two zones with two pages ask every page and zone exactly once per program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('asks each page once', () => { ... checkBoth('each page once', ['list'], sandbox, server, zones); expectEachTargetTwice(); });
/// ```
#[test]
fn asks_each_listing_request_once() {
    let server: TestServer = start_server(|target| {
        if target.contains("/instances") {
            let zone = if target.contains("us-east1-b") {
                "us-east1-b"
            } else {
                ZONE
            };
            let name = if zone == ZONE {
                "mvm-yd-01"
            } else {
                "mvm-yd-02"
            };
            if target.contains("pageToken=two") {
                return json_reply(&instances_answer(vec![instance(
                    name,
                    "STOPPING",
                    "e2-medium",
                    zone,
                )]));
            }
            return json_reply(&page_answer(
                vec![instance(name, "RUNNING", "e2-medium", zone)],
                "two",
            ));
        }
        if target.contains("/machineTypes") {
            let zone = if target.contains("us-east1-b") {
                "us-east1-b"
            } else {
                ZONE
            };
            return json_reply(&items_answer(vec![stand_in_machine_type(
                "e2-medium",
                zone,
                Value::from(2),
                Value::from(4096),
            )]));
        }
        return Reply::Json(404, String::from("{\"error\":{\"message\":\"not found\"}}"));
    });
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-once-");
    check_both(
        "each page asked once",
        &["list"],
        &sandbox,
        &server,
        &[("MVM_GCLOUD_ZONES", "us-central1-a,us-east1-b")],
    );
    let recorded = server
        .requests
        .lock()
        .unwrap_or_else(|error| return error.into_inner());
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for target in recorded.iter() {
        if target.contains("/instances") || target.contains("/machineTypes") {
            *counts.entry(target.clone()).or_insert(0) += 1;
        }
    }
    assert!(!counts.is_empty(), "the listing must ask the stand-in");
    for (target, count) in counts {
        assert_eq!(
            count, 2,
            "each program must ask {target} once, not {count} times"
        );
    }
}

/// A file sink probe held open past the logger's deadline turns no comparison red.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps a held file sink probe out of the comparison', () => { ... });
/// ```
#[test]
fn a_held_file_sink_probe_turns_no_comparison_red() {
    let server: TestServer = start_server(|target| {
        if target.contains("/instances") {
            let mut broken = serde_json::Map::new();
            broken.insert("name".to_owned(), Value::from("mvm-yd-02"));
            return json_reply(&instances_answer(vec![
                instance("mvm-yd-01", "RUNNING", "e2-medium", ZONE),
                Value::Object(broken),
            ]));
        }
        if target.contains("/machineTypes") {
            return json_reply(&items_answer(vec![stand_in_machine_type(
                "e2-medium",
                ZONE,
                Value::from(2),
                Value::from(4096),
            )]));
        }
        return Reply::Json(404, String::from("{\"error\":{\"message\":\"not found\"}}"));
    });
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-list-held-probe-");
    let hold: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixture.hold-file-sink-probe.ts");
    let node_options: String = format!("--import {}", hold.display());
    check_both(
        "a held file sink probe",
        &["list"],
        &sandbox,
        &server,
        &[("NODE_OPTIONS", node_options.as_str())],
    );
}
