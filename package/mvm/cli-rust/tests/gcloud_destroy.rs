//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend gcloud destroy <name>`,
//!     against a small stateful HTTP stand-in for Compute Engine,
//!     comparing both programs' streams and exit status byte for byte,
//!     the requests each sent,
//!     the machines and disks left and the provider records.
//! Why:
//!     The Rust program ends a Google Cloud machine over HTTPS without starting Node,
//!     keeps today's answers for every plain case,
//!     retries only where today's program retries,
//!     and sends no changing request for a machine whose name or label is not ours.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-destroy.test.ts: start a local HTTP stand-in, run both programs with one environment and compare.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in server and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the JSON value type that builds the stand-in's answers.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and read its results.
use std::fs;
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
/// Import the shared stop flag and request log.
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
/// Import the span type the server's accept loop sleeps for.
use std::time::Duration;
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Made-up project id both programs read from the environment.
const PROJECT: &str = "blue-example-project";

/// One made-up zone both programs search.
const ZONE: &str = "us-central1-a";

/// Second made-up zone for the two-zone control.
const SECOND_ZONE: &str = "us-east1-b";

/// Environment variable naming the zones both programs search.
const ZONES_ENV: &str = "MVM_GCLOUD_ZONES";

/// The trap `node` script's exit status,
/// chosen so only the trap can have produced it.
const TRAP_NODE_STATUS: i32 = 23;

/// Version number today's `isProviderRecord` accepts,
/// copied from `PROVIDER_RECORD_VERSION` in `package/mvm/cli/src/backend/provider-record-types.ts:24`.
const PROVIDER_RECORD_VERSION: i64 = 1;

/// What one DELETE of an instance does in the stand-in.
#[derive(Clone)]
enum DeleteAction {
    /// Refuse the delete with this HTTP status and remove nothing.
    Fail(u16),
    /// Remove the instance and its boot disk,
    /// then answer with this failure status.
    DeleteThenFail(u16),
    /// Delete the instance and answer with an operation.
    Ok,
}

/// What the stand-in's world holds before a program runs.
#[derive(Clone)]
struct WorldSeed {
    /// Instances the stand-in lists.
    instances: Vec<InstanceSeed>,
    /// Disks the stand-in lists.
    disks: Vec<DiskSeed>,
    /// What each DELETE answers in order.
    delete_actions: Vec<DeleteAction>,
    /// Wait polls still answered RUNNING before DONE.
    wait_polls: u32,
    /// HTTP status an instances listing refuses with,
    /// when any.
    list_instances_fails: Option<u16>,
    /// HTTP status a disks listing refuses with,
    /// when any.
    list_disks_fails: Option<u16>,
}

/// One instance the stand-in holds.
#[derive(Clone)]
struct InstanceSeed {
    /// Instance name.
    name: String,
    /// Zone the instance stands in.
    zone: String,
    /// State Compute Engine reports.
    status: String,
    /// Labels the instance carries as string values.
    labels: Vec<(String, String)>,
}

/// One disk the stand-in holds.
#[derive(Clone)]
struct DiskSeed {
    /// Disk name.
    name: String,
    /// Zone the disk stands in.
    zone: String,
    /// State Compute Engine reports.
    status: String,
    /// Labels the disk carries as string values.
    labels: Vec<(String, String)>,
}

/// One instance the stand-in holds while it runs.
#[derive(Clone)]
struct Instance {
    /// Instance name.
    name: String,
    /// Zone the instance stands in.
    zone: String,
    /// State Compute Engine reports.
    status: String,
    /// Labels the instance carries.
    labels: Vec<(String, String)>,
}

/// One disk the stand-in holds while it runs.
#[derive(Clone)]
struct Disk {
    /// Disk name.
    name: String,
    /// Zone the disk stands in.
    zone: String,
    /// State Compute Engine reports.
    status: String,
    /// Labels the disk carries.
    labels: Vec<(String, String)>,
}

/// One operation the stand-in answers.
struct Operation {
    /// Operation name its wait call names.
    name: String,
    /// Zone the operation belongs to.
    zone: String,
    /// Wait polls still answered RUNNING.
    polls_remaining: u32,
    /// Whether the finished operation carries an error.
    fails: bool,
}

/// The stand-in's mutable world.
struct WorldState {
    /// Instances standing now.
    instances: Vec<Instance>,
    /// Disks standing now.
    disks: Vec<Disk>,
    /// Operations this stand-in made.
    operations: Vec<Operation>,
    /// What each DELETE answers in order.
    delete_actions: Vec<DeleteAction>,
    /// Wait polls still answered RUNNING before DONE.
    wait_polls: u32,
    /// HTTP status an instances listing refuses with,
    /// when any.
    list_instances_fails: Option<u16>,
    /// HTTP status a disks listing refuses with,
    /// when any.
    list_disks_fails: Option<u16>,
    /// Next operation number.
    next_operation: u32,
}

/// One request the stand-in received,
/// kept for comparison.
#[derive(Clone)]
struct RecordedRequest {
    /// HTTP method.
    method: String,
    /// Path and query of the request target.
    target: String,
}

/// A running local HTTP stand-in for Compute Engine.
struct TestServer {
    /// URL ending at the compute v1 path,
    /// handed to both programs.
    api_url: String,
    /// Flag that stops the accept loop.
    stop: Arc<AtomicBool>,
    /// Handle of the accept loop thread.
    handle: Option<thread::JoinHandle<()>>,
    /// Requests received,
    /// in arrival order.
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    /// The world the stand-in holds.
    world: Arc<Mutex<WorldState>>,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Build one labelled instance seed carrying mvm's ownership label.
fn labelled_instance(
    name: &str,
    zone: &str,
) -> InstanceSeed {
    return InstanceSeed {
        labels: vec![("mvm".to_owned(), "true".to_owned())],
        name: name.to_owned(),
        status: String::from("RUNNING"),
        zone: zone.to_owned(),
    };
}

/// Build one labelled disk seed carrying mvm's ownership label.
fn labelled_disk(
    name: &str,
    zone: &str,
) -> DiskSeed {
    return DiskSeed {
        labels: vec![("mvm".to_owned(), "true".to_owned())],
        name: name.to_owned(),
        status: String::from("READY"),
        zone: zone.to_owned(),
    };
}

/// Build one empty world seed.
fn empty_seed() -> WorldSeed {
    return WorldSeed {
        delete_actions: Vec::new(),
        disks: Vec::new(),
        instances: Vec::new(),
        list_disks_fails: None,
        list_instances_fails: None,
        wait_polls: 0,
    };
}

/// Start a stand-in server over one world seed.
fn start_server(seed: WorldSeed) -> TestServer {
    let listener: std::net::TcpListener =
        std::net::TcpListener::bind("127.0.0.1:0").expect("the stand-in server must bind a free port");
    let port: u16 = listener
        .local_addr()
        .expect("the stand-in server must report its address")
        .port();
    listener
        .set_nonblocking(true)
        .expect("the stand-in listener must be non-blocking");
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let requests: Arc<Mutex<Vec<RecordedRequest>>> = Arc::new(Mutex::new(Vec::new()));
    let world: Arc<Mutex<WorldState>> = Arc::new(Mutex::new(WorldState {
        delete_actions: seed.delete_actions,
        disks: seed
            .disks
            .into_iter()
            .map(|seed_disk| {
                return Disk {
                    labels: seed_disk.labels,
                    name: seed_disk.name,
                    status: seed_disk.status,
                    zone: seed_disk.zone,
                };
            })
            .collect(),
        instances: seed
            .instances
            .into_iter()
            .map(|seed_instance| {
                return Instance {
                    labels: seed_instance.labels,
                    name: seed_instance.name,
                    status: seed_instance.status,
                    zone: seed_instance.zone,
                };
            })
            .collect(),
        list_disks_fails: seed.list_disks_fails,
        list_instances_fails: seed.list_instances_fails,
        next_operation: 0,
        operations: Vec::new(),
        wait_polls: seed.wait_polls,
    }));
    let worker_stop: Arc<AtomicBool> = Arc::clone(&stop);
    let worker_requests: Arc<Mutex<Vec<RecordedRequest>>> = Arc::clone(&requests);
    let worker_world: Arc<Mutex<WorldState>> = Arc::clone(&world);
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        while !worker_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _address)) => {
                    let stop_for_connection: Arc<AtomicBool> = Arc::clone(&worker_stop);
                    let requests_for_connection: Arc<Mutex<Vec<RecordedRequest>>> =
                        Arc::clone(&worker_requests);
                    let world_for_connection: Arc<Mutex<WorldState>> = Arc::clone(&worker_world);
                    thread::spawn(move || {
                        handle_connection(
                            stream,
                            world_for_connection,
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
        world,
    };
}

/// Read one HTTP request and answer it from the stand-in world.
fn handle_connection(
    mut stream: std::net::TcpStream,
    world: Arc<Mutex<WorldState>>,
    stop: Arc<AtomicBool>,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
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
    if let Ok(mut recorded) = requests.lock() {
        recorded.push(RecordedRequest {
            method: method.clone(),
            target: target.clone(),
        });
    }
    let (status, body): (u16, String) = {
        let mut held = world.lock().unwrap_or_else(|error| return error.into_inner());
        answer_request(
            &mut held,
            method.as_str(),
            target.as_str(),
        )
    };
    let response: String = format!(
        "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
    while !stop.load(Ordering::SeqCst) {
        return;
    }
    return;
}

/// Read the zone named in a Compute Engine resource path.
fn zone_of_path(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    for (index, part) in parts.iter().enumerate() {
        if *part == "zones" {
            if let Some(zone) = parts.get(index + 1) {
                return (*zone).to_owned();
            }
        }
    }
    return String::new();
}

/// Read a JSON error body with one message.
fn error_body(message: &str) -> String {
    let mut error = serde_json::Map::new();
    error.insert("message".to_owned(), Value::from(message));
    let mut root = serde_json::Map::new();
    root.insert("error".to_owned(), Value::Object(error));
    return Value::Object(root).to_string();
}

/// Serialise one instance record as Compute Engine lists it.
fn instance_json(instance: &Instance) -> Value {
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(instance.name.as_str()));
    record.insert("status".to_owned(), Value::from(instance.status.as_str()));
    record.insert(
        "zone".to_owned(),
        Value::from(format!(
            "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{}",
            instance.zone
        )),
    );
    record.insert(
        "machineType".to_owned(),
        Value::from(format!(
            "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{}/machineTypes/e2-medium",
            instance.zone
        )),
    );
    let mut labels = serde_json::Map::new();
    for (key, value) in &instance.labels {
        labels.insert(key.clone(), Value::from(value.as_str()));
    }
    record.insert("labels".to_owned(), Value::Object(labels));
    return Value::Object(record);
}

/// Serialise one disk record as Compute Engine lists it.
fn disk_json(disk: &Disk) -> Value {
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(disk.name.as_str()));
    record.insert("status".to_owned(), Value::from(disk.status.as_str()));
    record.insert(
        "zone".to_owned(),
        Value::from(format!(
            "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{}",
            disk.zone
        )),
    );
    let mut labels = serde_json::Map::new();
    for (key, value) in &disk.labels {
        labels.insert(key.clone(), Value::from(value.as_str()));
    }
    record.insert("labels".to_owned(), Value::Object(labels));
    return Value::Object(record);
}

/// Serialise an items answer.
fn items_body(items: Vec<Value>) -> String {
    let mut root = serde_json::Map::new();
    root.insert("items".to_owned(), Value::Array(items));
    return Value::Object(root).to_string();
}

/// Serialise one operation record.
fn operation_json(operation: &Operation) -> Value {
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(operation.name.as_str()));
    record.insert(
        "zone".to_owned(),
        Value::from(format!(
            "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{}",
            operation.zone
        )),
    );
    if operation.fails {
        record.insert(
            "error".to_owned(),
            Value::from("operation refused"),
        );
    }
    return Value::Object(record);
}

/// Answer one request against the world and return its HTTP status and body.
fn answer_request(
    world: &mut WorldState,
    method: &str,
    target: &str,
) -> (u16, String) {
    let (path, _query): (&str, &str) = match target.split_once('?') {
        Some((path_part, query_part)) => (path_part, query_part),
        None => (target, ""),
    };
    if method == "GET" && path.ends_with("/instances") {
        if let Some(status) = world.list_instances_fails {
            return (status, error_body("listing refused"));
        }
        let zone: String = zone_of_path(path);
        let items: Vec<Value> = world
            .instances
            .iter()
            .filter(|instance| {
                return instance.zone == zone;
            })
            .map(instance_json)
            .collect();
        return (200, items_body(items));
    }
    if method == "GET" && path.ends_with("/disks") {
        if let Some(status) = world.list_disks_fails {
            return (status, error_body("listing refused"));
        }
        let zone: String = zone_of_path(path);
        let items: Vec<Value> = world
            .disks
            .iter()
            .filter(|disk| {
                return disk.zone == zone;
            })
            .map(disk_json)
            .collect();
        return (200, items_body(items));
    }
    if method == "DELETE" && path.contains("/instances/") {
        let zone: String = zone_of_path(path);
        let name: String = path
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_owned();
        let action: DeleteAction = world
            .delete_actions
            .first()
            .cloned()
            .unwrap_or(DeleteAction::Ok);
        if !world.delete_actions.is_empty() {
            world.delete_actions.remove(0);
        }
        match action {
            DeleteAction::Fail(status) => {
                let message: &str = if status == 404 {
                    "not found"
                } else if status == 403 {
                    "permission denied"
                } else {
                    "try later"
                };
                return (status, error_body(message));
            }
            DeleteAction::DeleteThenFail(status) => {
                world.instances.retain(|instance| {
                    return !(instance.name == name && instance.zone == zone);
                });
                world.disks.retain(|disk| {
                    return !(disk.name == name && disk.zone == zone);
                });
                return (status, error_body("try later"));
            }
            DeleteAction::Ok => {
                let standing: bool = world.instances.iter().any(|instance| {
                    return instance.name == name && instance.zone == zone;
                });
                if !standing {
                    return (404, error_body("not found"));
                }
                world.instances.retain(|instance| {
                    return !(instance.name == name && instance.zone == zone);
                });
                world.disks.retain(|disk| {
                    return !(disk.name == name && disk.zone == zone);
                });
                world.next_operation += 1;
                let operation: Operation = Operation {
                    fails: false,
                    name: format!("operation-{}", world.next_operation),
                    polls_remaining: world.wait_polls,
                    zone: zone.clone(),
                };
                let mut reply: serde_json::Map<String, Value> = serde_json::Map::new();
                reply.insert("name".to_owned(), Value::from(operation.name.as_str()));
                reply.insert("zone".to_owned(), Value::from(operation.zone.as_str()));
                reply.insert("status".to_owned(), Value::from("RUNNING"));
                world.operations.push(operation);
                return (200, Value::Object(reply).to_string());
            }
        }
    }
    if method == "POST" && path.ends_with("/wait") {
        let name: String = path
            .trim_end_matches("/wait")
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_owned();
        let position: Option<usize> = world
            .operations
            .iter()
            .position(|operation| {
                return operation.name == name;
            });
        let Some(index) = position else {
            return (404, error_body("not found"));
        };
        let operation = &mut world.operations[index];
        let mut reply: serde_json::Map<String, Value> = serde_json::Map::new();
        reply.insert("name".to_owned(), Value::from(operation.name.as_str()));
        reply.insert("zone".to_owned(), Value::from(operation.zone.as_str()));
        if operation.polls_remaining > 0 {
            operation.polls_remaining -= 1;
            reply.insert("status".to_owned(), Value::from("RUNNING"));
            return (200, Value::Object(reply).to_string());
        }
        reply.insert("status".to_owned(), Value::from("DONE"));
        if operation.fails {
            let mut error = serde_json::Map::new();
            error.insert("code".to_owned(), Value::from(403));
            error.insert("message".to_owned(), Value::from("operation refused"));
            reply.insert("error".to_owned(), Value::Object(error));
        }
        return (200, Value::Object(reply).to_string());
    }
    return (404, error_body("not found"));
}

/// Build one program command over a sandbox.
fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    api_url: &str,
    zones: &str,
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
    command.env(ZONES_ENV, zones);
    command.env("MVM_GCLOUD_COMPUTE_API_URL", api_url);
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MVM_GCLOUD_DESTROY_POLL_MS", "1");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return command;
}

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

/// Build a sandbox with a trap `node`.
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

/// Write one valid gcloud provider record into a sandbox's record folder.
fn write_gcloud_record(
    sandbox: &Sandbox,
    name: &str,
) {
    fs::create_dir_all(sandbox.records.as_path())
        .expect("the sandbox provider-record folder must be creatable");
    let mut object = serde_json::Map::new();
    object.insert("version".to_owned(), Value::from(PROVIDER_RECORD_VERSION));
    object.insert("name".to_owned(), Value::from(name));
    object.insert("provider".to_owned(), Value::from("gcloud"));
    object.insert("state".to_owned(), Value::from("ready"));
    object.insert("attempt".to_owned(), Value::from("attempt-1"));
    object.insert(
        "createdAt".to_owned(),
        Value::from("2027-01-01T00:00:00+00:00"),
    );
    object.insert("pid".to_owned(), Value::from(1));
    object.insert("processStart".to_owned(), Value::from("0"));
    let path: PathBuf = sandbox.records.join(format!("{name}.json"));
    fs::write(path.as_path(), Value::Object(object).to_string())
        .expect("the test record must be writable");
}

/// Read the sorted file names and bytes left in one provider-record folder.
fn record_folder_snapshot(records: &Path) -> Vec<(String, Vec<u8>)> {
    let entries = match fs::read_dir(records) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => panic!("the record folder must be readable: {error}"),
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        let item = entry.expect("a record folder entry must be readable");
        if item
            .file_type()
            .expect("a record entry's type must be readable")
            .is_file()
        {
            names.push(item.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    let mut snapshot: Vec<(String, Vec<u8>)> = Vec::with_capacity(names.len());
    for name in names {
        let bytes: Vec<u8> = fs::read(records.join(name.as_str()))
            .expect("a record file left behind must be readable");
        snapshot.push((name, bytes));
    }
    return snapshot;
}

/// Replace the clock reading inside every logger line prefix with `TIME`.
fn normalized_log_times(text: &str) -> String {
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        if let Some(rest) = line.strip_prefix('[')
            && let Some(level_end) = rest.find("] [")
        {
            let after_level: &str = &rest[level_end + 3..];
            if let Some(time_end) = after_level.find("] ") {
                out.push('[');
                out.push_str(&rest[..level_end]);
                out.push_str("] [TIME] ");
                out.push_str(&after_level[time_end + 2..]);
                continue;
            }
        }
        out.push_str(line);
    }
    return out;
}

/// Normalise request ids in one request target so two programs' random ids compare.
fn normalized_target(target: &str) -> String {
    let Some((path, query)) = target.split_once('?') else {
        return target.to_owned();
    };
    let mut parts: Vec<String> = Vec::new();
    for part in query.split('&') {
        if let Some((key, _value)) = part.split_once('=')
            && key == "requestId"
        {
            parts.push(format!("{key}=REQUEST_ID"));
            continue;
        }
        parts.push(part.to_owned());
    }
    return format!("{path}?{}", parts.join("&"));
}

/// Read the stand-in's requests as sorted normalised lines.
fn normalized_requests(server: &TestServer) -> Vec<String> {
    let held = server
        .requests
        .lock()
        .expect("the request log must lock");
    let mut lines: Vec<String> = held
        .iter()
        .map(|request| {
            return format!(
                "{} {}",
                request.method,
                normalized_target(request.target.as_str())
            );
        })
        .collect();
    lines.sort();
    return lines;
}

/// Count requests of one method whose path ends with a suffix.
fn count_requests(
    server: &TestServer,
    method: &str,
    path_suffix: &str,
) -> usize {
    let held = server
        .requests
        .lock()
        .expect("the request log must lock");
    return held
        .iter()
        .filter(|request| {
            let path: &str = match request.target.split_once('?') {
                Some((path_part, _query)) => path_part,
                None => request.target.as_str(),
            };
            return request.method == method && path.ends_with(path_suffix);
        })
        .count();
}

/// Collect the request ids of one method and path suffix in arrival order.
fn request_ids_for(
    server: &TestServer,
    method: &str,
    path_suffix: &str,
) -> Vec<String> {
    let held = server
        .requests
        .lock()
        .expect("the request log must lock");
    let mut ids: Vec<String> = Vec::new();
    for request in held.iter() {
        let (path, query): (&str, &str) = match request.target.split_once('?') {
            Some((path_part, query_part)) => (path_part, query_part),
            None => (request.target.as_str(), ""),
        };
        if request.method != method || !path.ends_with(path_suffix) {
            continue;
        }
        for part in query.split('&') {
            if let Some((key, value)) = part.split_once('=')
                && key == "requestId"
            {
                ids.push(value.to_owned());
            }
        }
    }
    return ids;
}

/// Serialise the stand-in world left after a run for comparison.
fn world_snapshot(server: &TestServer) -> String {
    let held = server.world.lock().expect("the stand-in world must lock");
    let mut instances: Vec<Value> = held.instances.iter().map(instance_json).collect();
    let mut disks: Vec<Value> = held.disks.iter().map(disk_json).collect();
    instances.sort_by_key(|value| {
        return value.to_string();
    });
    disks.sort_by_key(|value| {
        return value.to_string();
    });
    return items_body(vec![
        Value::Array(instances),
        Value::Array(disks),
    ]);
}

/// Whether the stand-in world still holds one instance.
fn has_instance(
    server: &TestServer,
    zone: &str,
    name: &str,
) -> bool {
    let held = server.world.lock().expect("the stand-in world must lock");
    return held.instances.iter().any(|instance| {
        return instance.zone == zone && instance.name == name;
    });
}

/// Whether the stand-in world still holds one disk.
fn has_disk(
    server: &TestServer,
    zone: &str,
    name: &str,
) -> bool {
    let held = server.world.lock().expect("the stand-in world must lock");
    return held.disks.iter().any(|disk| {
        return disk.zone == zone && disk.name == name;
    });
}

/// Run both programs over identical worlds and compare every result.
fn check_both_with(
    name: &str,
    args: &[&str],
    seed: &WorldSeed,
    zones: &str,
    extra_env: &[(&str, &str)],
    compare_requests: bool,
) -> (TestServer, TestServer, Sandbox, Sandbox, Output, Output) {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let rust_server: TestServer = start_server(seed.clone());
    let ts_server: TestServer = start_server(seed.clone());
    let rust_sandbox: Sandbox = make_sandbox("mvm-gcloud-destroy-");
    let mut ts_sandbox: Sandbox = make_sandbox("mvm-gcloud-destroy-ts-");
    ts_sandbox.home = rust_sandbox.home.clone();
    let rust_output: Output = program_command(
        Path::new(BIN),
        &[],
        args,
        &rust_sandbox,
        rust_server.api_url.as_str(),
        zones,
        extra_env,
    )
    .output()
    .expect("the Rust program must start");
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node; trap args: {}",
        fs::read_to_string(rust_sandbox.node_args.as_path()).unwrap_or_default()
    );
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        &ts_sandbox,
        ts_server.api_url.as_str(),
        zones,
        extra_env,
    )
    .output()
    .expect("the TypeScript program must start");
    assert_eq!(
        (
            rust_output.status.code(),
            normalized_log_times(String::from_utf8_lossy(rust_output.stdout.as_slice()).as_ref()),
            normalized_log_times(String::from_utf8_lossy(rust_output.stderr.as_slice()).as_ref())
        ),
        (
            ts_output.status.code(),
            normalized_log_times(String::from_utf8_lossy(ts_output.stdout.as_slice()).as_ref()),
            normalized_log_times(String::from_utf8_lossy(ts_output.stderr.as_slice()).as_ref())
        ),
        "the two programs must answer {name} alike; rust stdout={:?} stderr={:?} ts stdout={:?} stderr={:?}",
        String::from_utf8_lossy(rust_output.stdout.as_slice()),
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stdout.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    if compare_requests {
        assert_eq!(
            normalized_requests(&rust_server),
            normalized_requests(&ts_server),
            "both programs must make the same requests for {name}"
        );
    }
    assert_eq!(
        world_snapshot(&rust_server),
        world_snapshot(&ts_server),
        "both programs must leave the same world for {name}"
    );
    assert_eq!(
        record_folder_snapshot(rust_sandbox.records.as_path()),
        record_folder_snapshot(ts_sandbox.records.as_path()),
        "both programs must leave the same provider records for {name}"
    );
    return (
        rust_server,
        ts_server,
        rust_sandbox,
        ts_sandbox,
        rust_output,
        ts_output,
    );
}

/// Run both programs and compare every result,
/// requests included.
fn check_both(
    name: &str,
    args: &[&str],
    seed: &WorldSeed,
    zones: &str,
    extra_env: &[(&str, &str)],
) -> (TestServer, TestServer, Sandbox, Sandbox, Output, Output) {
    return check_both_with(
        name,
        args,
        seed,
        zones,
        extra_env,
        true,
    );
}

/// A labelled machine and its boot disk are ended and the provider record is removed.
#[test]
fn ends_the_named_machine_and_its_record() {
    let mut seed: WorldSeed = empty_seed();
    seed.instances.push(labelled_instance("mvm-dev", ZONE));
    seed.disks.push(labelled_disk("mvm-dev", ZONE));
    let node: PathBuf = node_on_path();
    let rust_server: TestServer = start_server(seed.clone());
    let ts_server: TestServer = start_server(seed.clone());
    let rust_sandbox: Sandbox = make_sandbox("mvm-gcloud-destroy-plain-");
    let mut ts_sandbox: Sandbox = make_sandbox("mvm-gcloud-destroy-plain-ts-");
    ts_sandbox.home = rust_sandbox.home.clone();
    write_gcloud_record(&rust_sandbox, "dev");
    write_gcloud_record(&ts_sandbox, "dev");
    let args: [&str; 2] = ["destroy", "dev"];
    let rust_output: Output = program_command(
        Path::new(BIN),
        &[],
        &args,
        &rust_sandbox,
        rust_server.api_url.as_str(),
        ZONE,
        &[],
    )
    .output()
    .expect("the Rust program must start");
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer without starting Node"
    );
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &args,
        &ts_sandbox,
        ts_server.api_url.as_str(),
        ZONE,
        &[],
    )
    .output()
    .expect("the TypeScript program must start");
    assert_eq!(rust_output.status.code(), Some(0));
    assert_eq!(
        normalized_log_times(String::from_utf8_lossy(rust_output.stdout.as_slice()).as_ref()),
        normalized_log_times(String::from_utf8_lossy(ts_output.stdout.as_slice()).as_ref()),
        "both programs must print the same lines"
    );
    assert_eq!(rust_output.stderr, ts_output.stderr);
    assert_eq!(normalized_requests(&rust_server), normalized_requests(&ts_server));
    assert_eq!(world_snapshot(&rust_server), world_snapshot(&ts_server));
    assert!(!has_instance(&rust_server, ZONE, "mvm-dev"));
    assert!(!has_disk(&rust_server, ZONE, "mvm-dev"));
    assert!(!rust_sandbox.records.join("dev.json").exists());
    assert_eq!(
        record_folder_snapshot(rust_sandbox.records.as_path()),
        record_folder_snapshot(ts_sandbox.records.as_path())
    );
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert!(stdout.contains("destroying mvm-dev in us-central1-a"), "{stdout:?}");
    assert!(stdout.contains("ended 1 Google Cloud instance named mvm-dev"), "{stdout:?}");
    assert!(stdout.contains("VM dev destroyed"), "{stdout:?}");
    assert!(stdout.contains("went over HTTPS"), "{stdout:?}");
    assert_eq!(count_requests(&rust_server, "DELETE", "/instances/mvm-dev"), 1);
    assert_eq!(count_requests(&rust_server, "POST", "/wait"), 1);
    assert_eq!(count_requests(&rust_server, "GET", "/disks"), 2);
    assert_eq!(count_requests(&rust_server, "GET", "/instances"), 3);
}

/// A machine whose name begins the same way is never named in a request.
#[test]
fn ends_only_the_machine_the_name_names() {
    let mut seed: WorldSeed = empty_seed();
    seed.instances.push(labelled_instance("mvm-dev", ZONE));
    seed.instances.push(labelled_instance("mvm-dev-2", ZONE));
    seed.disks.push(labelled_disk("mvm-dev", ZONE));
    seed.disks.push(labelled_disk("mvm-dev-2", ZONE));
    let (rust_server, _ts_server, _rust_sandbox, _ts_sandbox, rust_output, _ts_output) =
        check_both(
            "a sibling whose name begins the same way",
            &["destroy", "dev"],
            &seed,
            ZONE,
            &[],
        );
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(!has_instance(&rust_server, ZONE, "mvm-dev"));
    assert!(has_instance(&rust_server, ZONE, "mvm-dev-2"));
    assert!(has_disk(&rust_server, ZONE, "mvm-dev-2"));
    let held = rust_server
        .requests
        .lock()
        .expect("the request log must lock");
    assert!(
        !held.iter().any(|request| {
            return request.target.contains("mvm-dev-2");
        }),
        "no request may name the sibling: {:?}",
        held.iter()
            .map(|request| return request.target.as_str())
            .collect::<Vec<&str>>()
    );
}

/// A machine without mvm's ownership label gets no changing request.
#[test]
fn ends_nothing_for_a_machine_without_the_label() {
    let mut seed: WorldSeed = empty_seed();
    let mut instance: InstanceSeed = labelled_instance("mvm-dev", ZONE);
    instance.labels = Vec::new();
    seed.instances.push(instance);
    let mut disk: DiskSeed = labelled_disk("mvm-dev", ZONE);
    disk.labels = Vec::new();
    seed.disks.push(disk);
    let (rust_server, _ts_server, _rust_sandbox, _ts_sandbox, rust_output, _ts_output) =
        check_both(
            "a machine without the label",
            &["destroy", "dev"],
            &seed,
            ZONE,
            &[],
        );
    assert_eq!(rust_output.status.code(), Some(1));
    assert!(has_instance(&rust_server, ZONE, "mvm-dev"));
    assert!(has_disk(&rust_server, ZONE, "mvm-dev"));
    assert_eq!(count_requests(&rust_server, "DELETE", "/instances/"), 0);
    assert_eq!(count_requests(&rust_server, "POST", "/wait"), 0);
    let stderr: String = String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("no mvm-managed Google Cloud machine named dev"),
        "{stderr:?}"
    );
}

/// Two zones holding the name are both ended.
#[test]
fn ends_one_name_in_two_zones() {
    let mut seed: WorldSeed = empty_seed();
    seed.instances.push(labelled_instance("mvm-dev", ZONE));
    seed.instances.push(labelled_instance("mvm-dev", SECOND_ZONE));
    seed.disks.push(labelled_disk("mvm-dev", ZONE));
    seed.disks.push(labelled_disk("mvm-dev", SECOND_ZONE));
    let zones: String = format!("{ZONE},{SECOND_ZONE}");
    let (rust_server, _ts_server, _rust_sandbox, _ts_sandbox, rust_output, _ts_output) =
        check_both(
            "one name in two zones",
            &["destroy", "dev"],
            &seed,
            zones.as_str(),
            &[],
        );
    assert_eq!(rust_output.status.code(), Some(0));
    assert!(!has_instance(&rust_server, ZONE, "mvm-dev"));
    assert!(!has_instance(&rust_server, SECOND_ZONE, "mvm-dev"));
    assert_eq!(count_requests(&rust_server, "DELETE", "/instances/mvm-dev"), 2);
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert!(stdout.contains("ended 2 Google Cloud instances named mvm-dev"), "{stdout:?}");
}

/// One 503 asks the same delete again with the same request id.
#[test]
fn asks_a_delete_again_with_the_same_request_id_after_one_503() {
    let mut seed: WorldSeed = empty_seed();
    seed.instances.push(labelled_instance("mvm-dev", ZONE));
    seed.disks.push(labelled_disk("mvm-dev", ZONE));
    seed.delete_actions.push(DeleteAction::Fail(503));
    let extra: [(&str, &str); 2] = [
        ("MVM_GCLOUD_ANSWER_PAUSE_MS", "5"),
        ("MVM_GCLOUD_ANSWER_WAIT_MS", "1000"),
    ];
    let (rust_server, ts_server, _rust_sandbox, _ts_sandbox, rust_output, _ts_output) =
        check_both(
            "a delete that failed once with 503",
            &["destroy", "dev"],
            &seed,
            ZONE,
            &extra,
        );
    assert_eq!(rust_output.status.code(), Some(0));
    assert_eq!(count_requests(&rust_server, "DELETE", "/instances/mvm-dev"), 2);
    let rust_ids: Vec<String> = request_ids_for(&rust_server, "DELETE", "/instances/mvm-dev");
    assert_eq!(rust_ids.len(), 2);
    assert_eq!(rust_ids[0], rust_ids[1]);
    let ts_ids: Vec<String> = request_ids_for(&ts_server, "DELETE", "/instances/mvm-dev");
    assert_eq!(ts_ids.len(), 2);
    assert_eq!(ts_ids[0], ts_ids[1]);
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert_eq!(
        stdout.matches("went over HTTPS").count(),
        2,
        "each try logs one line: {stdout:?}"
    );
}

/// A refused delete is not asked again and the machine stays.
#[test]
fn does_not_ask_a_refused_delete_again() {
    let mut seed: WorldSeed = empty_seed();
    seed.instances.push(labelled_instance("mvm-dev", ZONE));
    seed.disks.push(labelled_disk("mvm-dev", ZONE));
    seed.delete_actions.push(DeleteAction::Fail(403));
    let (rust_server, _ts_server, rust_sandbox, _ts_sandbox, rust_output, _ts_output) =
        check_both(
            "a delete refused with 403",
            &["destroy", "dev"],
            &seed,
            ZONE,
            &[],
        );
    assert_eq!(rust_output.status.code(), Some(1));
    assert_eq!(count_requests(&rust_server, "DELETE", "/instances/mvm-dev"), 1);
    assert_eq!(count_requests(&rust_server, "POST", "/wait"), 0);
    assert!(has_instance(&rust_server, ZONE, "mvm-dev"));
    assert!(has_disk(&rust_server, ZONE, "mvm-dev"));
    write_gcloud_record(&rust_sandbox, "dev");
    let stderr: String = String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("did not confirm it gone"), "{stderr:?}");
    assert!(stderr.contains("gcloud compute instances delete exited 1"), "{stderr:?}");
}

/// A running operation is waited for by name until it is DONE.
#[test]
fn waits_for_a_running_operation_until_it_is_done() {
    let mut seed: WorldSeed = empty_seed();
    seed.instances.push(labelled_instance("mvm-dev", ZONE));
    seed.disks.push(labelled_disk("mvm-dev", ZONE));
    seed.wait_polls = 1;
    let (rust_server, _ts_server, _rust_sandbox, _ts_sandbox, rust_output, _ts_output) =
        check_both(
            "a running operation",
            &["destroy", "dev"],
            &seed,
            ZONE,
            &[],
        );
    assert_eq!(rust_output.status.code(), Some(0));
    assert_eq!(count_requests(&rust_server, "POST", "/wait"), 2);
    assert!(!has_instance(&rust_server, ZONE, "mvm-dev"));
}

/// A not-found answer to a repeat means the delete already finished.
#[test]
fn treats_a_not_found_on_a_repeat_as_a_finished_delete() {
    let mut seed: WorldSeed = empty_seed();
    seed.instances.push(labelled_instance("mvm-dev", ZONE));
    seed.disks.push(labelled_disk("mvm-dev", ZONE));
    seed.delete_actions.push(DeleteAction::DeleteThenFail(503));
    let extra: [(&str, &str); 2] = [
        ("MVM_GCLOUD_ANSWER_PAUSE_MS", "5"),
        ("MVM_GCLOUD_ANSWER_WAIT_MS", "1000"),
    ];
    let (rust_server, _ts_server, _rust_sandbox, _ts_sandbox, rust_output, _ts_output) =
        check_both(
            "a delete whose first answer was lost after it applied",
            &["destroy", "dev"],
            &seed,
            ZONE,
            &extra,
        );
    assert_eq!(rust_output.status.code(), Some(0));
    assert_eq!(count_requests(&rust_server, "DELETE", "/instances/mvm-dev"), 2);
    let rust_ids: Vec<String> = request_ids_for(&rust_server, "DELETE", "/instances/mvm-dev");
    assert_eq!(rust_ids.len(), 2);
    assert_eq!(rust_ids[0], rust_ids[1]);
    assert!(!has_instance(&rust_server, ZONE, "mvm-dev"));
}

/// A name no machine and no folder holds is refused with today's sentence.
#[test]
fn reports_a_machine_already_gone() {
    let seed: WorldSeed = empty_seed();
    let (rust_server, _ts_server, _rust_sandbox, _ts_sandbox, rust_output, _ts_output) =
        check_both(
            "a machine already gone",
            &["destroy", "gone"],
            &seed,
            ZONE,
            &[],
        );
    assert_eq!(rust_output.status.code(), Some(1));
    assert_eq!(count_requests(&rust_server, "DELETE", "/instances/"), 0);
    assert_eq!(count_requests(&rust_server, "POST", "/wait"), 0);
    assert_eq!(count_requests(&rust_server, "GET", "/instances"), 1);
    assert_eq!(count_requests(&rust_server, "GET", "/disks"), 1);
    let stdout: String = String::from_utf8_lossy(rust_output.stdout.as_slice()).into_owned();
    assert!(
        stdout.contains("no Google Cloud machine is named mvm-gone any more"),
        "{stdout:?}"
    );
    let stderr: String = String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("no mvm-managed Google Cloud machine named gone"),
        "{stderr:?}"
    );
}

/// A refused initial listing stops the destroy without any delete.
#[test]
fn answers_a_refused_listing_and_deletes_nothing() {
    let mut seed: WorldSeed = empty_seed();
    seed.instances.push(labelled_instance("mvm-dev", ZONE));
    seed.disks.push(labelled_disk("mvm-dev", ZONE));
    seed.list_instances_fails = Some(503);
    let extra: [(&str, &str); 2] = [
        ("MVM_GCLOUD_ANSWER_PAUSE_MS", "1"),
        ("MVM_GCLOUD_ANSWER_WAIT_MS", "1"),
    ];
    let (rust_server, _ts_server, _rust_sandbox, _ts_sandbox, rust_output, _ts_output) =
        check_both_with(
            "a listing that refuses",
            &["destroy", "dev"],
            &seed,
            ZONE,
            &extra,
            false,
        );
    assert_eq!(rust_output.status.code(), Some(1));
    assert_eq!(count_requests(&rust_server, "DELETE", "/instances/"), 0);
    assert!(has_instance(&rust_server, ZONE, "mvm-dev"));
    let stderr: String = String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("got no answer from gcloud for the instances list"), "{stderr:?}");
}

/// An identifier reading and an invalid name are refused before any request.
#[test]
fn refuses_an_identifier_reading_and_an_invalid_name() {
    let seed: WorldSeed = empty_seed();
    let (rust_by_id, _ts_by_id, _a, _b, output_by_id, _c) = check_both(
        "the identifier reading",
        &["destroy", "--by", "id", "dev"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(output_by_id.status.code(), Some(1));
    assert_eq!(count_requests(&rust_by_id, "GET", "/instances"), 0);
    let stderr_by_id: String = String::from_utf8_lossy(output_by_id.stderr.as_slice()).into_owned();
    assert!(
        stderr_by_id.contains("looks no machine up by an identifier"),
        "{stderr_by_id:?}"
    );
    let (rust_invalid, _ts_invalid, _d, _e, output_invalid, _f) = check_both(
        "an invalid name",
        &["destroy", "Bad_Name"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(output_invalid.status.code(), Some(1));
    assert_eq!(count_requests(&rust_invalid, "GET", "/instances"), 0);
    let stderr_invalid: String =
        String::from_utf8_lossy(output_invalid.stderr.as_slice()).into_owned();
    assert!(
        stderr_invalid.contains("only lowercase letters, digits and hyphens"),
        "{stderr_invalid:?}"
    );
}

/// Run the Rust program with the trap `node` on PATH and require a hand-over before any change.
fn expect_handover_without_changes(
    name: &str,
    args: &[&str],
    seed: &WorldSeed,
    prepare: &dyn Fn(&Sandbox),
) -> (TestServer, Sandbox, Output) {
    let server: TestServer = start_server(seed.clone());
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-destroy-handover-");
    prepare(&sandbox);
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        args,
        &sandbox,
        server.api_url.as_str(),
        ZONE,
        &[],
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(
        output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand {name} over to Node"
    );
    assert!(
        sandbox.node_marker.exists(),
        "the Rust program must start the trap node for {name}"
    );
    assert_eq!(
        count_requests(&server, "DELETE", "/instances/"),
        0,
        "no delete may leave for {name}: {:?}",
        normalized_requests(&server)
    );
    assert_eq!(
        count_requests(&server, "POST", "/wait"),
        0,
        "no operation wait may leave for {name}"
    );
    return (server, sandbox, output);
}

/// A kept template disk hands the whole destroy over before any change.
#[test]
fn hands_over_a_kept_template_disk_before_changing_anything() {
    let mut seed: WorldSeed = empty_seed();
    let mut disk: DiskSeed = labelled_disk("mvm-wt-a", ZONE);
    disk.labels.push(("mvm-template".to_owned(), "wt-a".to_owned()));
    seed.disks.push(disk);
    let (_server, _sandbox, _output) = expect_handover_without_changes(
        "a kept template disk",
        &["destroy", "wt-a"],
        &seed,
        &|_sandbox| {},
    );
}

/// A run-commit machine hands the whole destroy over before any change.
#[test]
fn hands_over_a_run_commit_machine_before_changing_anything() {
    let mut seed: WorldSeed = empty_seed();
    let mut instance: InstanceSeed = labelled_instance("mvm-wt-e1a2b3c4", ZONE);
    instance
        .labels
        .push(("mvm-run-commit".to_owned(), "wt-0123456789ab".to_owned()));
    seed.instances.push(instance);
    let (_server, _sandbox, _output) = expect_handover_without_changes(
        "a run-commit machine",
        &["destroy", "wt-e1a2b3c4"],
        &seed,
        &|_sandbox| {},
    );
}

/// A standing host folder hands the whole destroy over before any request.
#[test]
fn hands_over_a_standing_host_folder_before_any_request() {
    let mut seed: WorldSeed = empty_seed();
    seed.instances.push(labelled_instance("mvm-dev", ZONE));
    let (server, _sandbox, _output) = expect_handover_without_changes(
        "a standing host folder",
        &["destroy", "dev"],
        &seed,
        &|sandbox| {
            let folder: PathBuf = sandbox
                .home
                .join(".local")
                .join("share")
                .join("mvm")
                .join("vms")
                .join("dev");
            fs::create_dir_all(folder.as_path()).expect("the host folder must be creatable");
        },
    );
    assert!(
        server
            .requests
            .lock()
            .expect("the request log must lock")
            .is_empty(),
        "no request may leave for a standing host folder"
    );
}

/// `--all` hands the whole destroy over before any request.
#[test]
fn hands_over_all_before_any_request() {
    let seed: WorldSeed = empty_seed();
    let (server, _sandbox, _output) = expect_handover_without_changes(
        "--all",
        &["destroy", "--all"],
        &seed,
        &|_sandbox| {},
    );
    assert!(
        server
            .requests
            .lock()
            .expect("the request log must lock")
            .is_empty(),
        "no request may leave for --all"
    );
}
