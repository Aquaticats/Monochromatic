//! What:
//!     The sandbox,
//!     HTTPS stand-in and comparison helpers shared by the
//!     `remove-template` tests and its speed test.
//! Why:
//!     Both programs must run against one identical world,
//!     and the Rust program must answer without starting Node.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-remove-template.test.ts: start a local HTTP server and run both programs with one environment.
//! ```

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
/// Import the process builder and output type that start each program.
use std::process::{
    Command,
    Output,
};
/// Import the shared stop flag and request log.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// Import the thread handle and sleep used by the server.
use std::thread;
/// Import the time types the server's accept loop and overlap check use.
/// What:
///     `Duration` is a length of time and `Instant` is a moment on the monotonic clock.
///     Its sibling `SystemTime` is tied to a date and can move with the wall clock.
/// Why:
///     The accept loop pauses between polls and the overlap check bounds its wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout(resolve, milliseconds) and performance.now().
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
pub(crate) const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Made-up project id both programs read from the environment.
pub(crate) const PROJECT: &str = "blue-example-project";

/// One made-up zone both programs search.
pub(crate) const ZONE: &str = "us-central1-a";

/// Second made-up zone for the two-zone case.
pub(crate) const SECOND_ZONE: &str = "us-east1-b";

/// Environment variable naming the zones both programs search.
pub(crate) const ZONES_ENV: &str = "MVM_GCLOUD_ZONES";

/// The trap `node` script's exit status,
/// chosen so only the trap can have produced it.
pub(crate) const TRAP_NODE_STATUS: i32 = 23;

/// What one DELETE of a disk does in the stand-in.
#[derive(Clone)]
pub(crate) enum DeleteAction {
    /// Refuse the delete with this HTTP status and remove nothing.
    Fail(u16),
    /// Remove the disk and answer with an operation.
    Ok,
}

/// What the stand-in's world holds before a program runs.
#[derive(Clone)]
pub(crate) struct WorldSeed {
    /// Disks the stand-in lists.
    pub(crate) disks: Vec<DiskSeed>,
    /// Instances the stand-in lists.
    pub(crate) instances: Vec<InstanceSeed>,
    /// What each disk DELETE answers in order.
    pub(crate) delete_actions: Vec<DeleteAction>,
    /// Wait polls still answered RUNNING before DONE.
    pub(crate) wait_polls: u32,
    /// HTTP status an instances listing refuses with,
    /// when any.
    pub(crate) list_instances_fails: Option<u16>,
    /// HTTP status a disks listing refuses with,
    /// when any.
    pub(crate) list_disks_fails: Option<u16>,
    /// Whether the stand-in holds the first disks and machines listing until both arrive.
    pub(crate) listings_overlap: bool,
}

/// One disk the stand-in holds.
#[derive(Clone)]
pub(crate) struct DiskSeed {
    /// Disk name.
    pub(crate) name: String,
    /// Zone the disk stands in.
    pub(crate) zone: String,
    /// State Compute Engine reports,
    /// `READY` when empty.
    pub(crate) status: String,
    /// Labels the disk carries as string values.
    pub(crate) labels: Vec<(String, String)>,
    /// Names of machines the record says use the disk.
    pub(crate) used_by: Vec<String>,
    /// RFC 3339 creation time the record carries,
    /// when any.
    pub(crate) created_at: Option<String>,
}

/// One instance the stand-in holds.
#[derive(Clone)]
pub(crate) struct InstanceSeed {
    /// Instance name.
    pub(crate) name: String,
    /// Zone the instance stands in.
    pub(crate) zone: String,
    /// State Compute Engine reports,
    /// `RUNNING` when empty.
    pub(crate) status: String,
    /// Labels the instance carries as string values.
    pub(crate) labels: Vec<(String, String)>,
    /// Names of disks the instance attaches.
    pub(crate) attached_disks: Vec<String>,
}

/// One disk the stand-in holds while it runs.
#[derive(Clone)]
pub(crate) struct Disk {
    /// Disk name.
    pub(crate) name: String,
    /// Zone the disk stands in.
    pub(crate) zone: String,
    /// State Compute Engine reports.
    pub(crate) status: String,
    /// Labels the disk carries.
    pub(crate) labels: Vec<(String, String)>,
    /// Names of machines the record says use the disk.
    pub(crate) used_by: Vec<String>,
    /// RFC 3339 creation time the record carries,
    /// when any.
    pub(crate) created_at: Option<String>,
}

/// One instance the stand-in holds while it runs.
#[derive(Clone)]
pub(crate) struct Instance {
    /// Instance name.
    pub(crate) name: String,
    /// Zone the instance stands in.
    pub(crate) zone: String,
    /// State Compute Engine reports.
    pub(crate) status: String,
    /// Labels the instance carries.
    pub(crate) labels: Vec<(String, String)>,
    /// Names of disks the instance attaches.
    pub(crate) attached_disks: Vec<String>,
}

/// One operation the stand-in answers.
struct Operation {
    /// Operation name its wait call names.
    name: String,
    /// Zone the operation belongs to.
    zone: String,
    /// Disk the operation deletes when it finishes.
    disk_name: String,
    /// Wait polls still answered RUNNING.
    polls_remaining: u32,
}

/// The stand-in's mutable world.
pub(crate) struct WorldState {
    /// Disks standing now.
    pub(crate) disks: Vec<Disk>,
    /// Instances standing now.
    pub(crate) instances: Vec<Instance>,
    /// Operations this stand-in made.
    operations: Vec<Operation>,
    /// What each disk DELETE answers in order.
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
pub(crate) struct RecordedRequest {
    /// HTTP method.
    pub(crate) method: String,
    /// Path and query of the request target.
    pub(crate) target: String,
}

/// Holds the first disks and machines listing until the other arrives.
pub(crate) struct ListingOverlap {
    /// Which of the two listings is waiting now.
    waiting: Mutex<[bool; 2]>,
    /// Wakes both listings when both are waiting.
    changed: Condvar,
    /// Whether both listings were waiting at the same time.
    overlapped: AtomicBool,
}

impl ListingOverlap {
    /// Build an overlap check with neither listing waiting.
    fn new() -> ListingOverlap {
        return ListingOverlap {
            waiting: Mutex::new([false, false]),
            changed: Condvar::new(),
            overlapped: AtomicBool::new(false),
        };
    }

    /// Record one listing as waiting and wait for the other listing a bounded moment.
    fn wait(
        &self,
        listing: usize,
    ) {
        let started: Instant = Instant::now();
        let mut held = self
            .waiting
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        held[listing] = true;
        if held[0] && held[1] {
            self.overlapped.store(true, Ordering::SeqCst);
            self.changed.notify_all();
        }
        while !self.overlapped.load(Ordering::SeqCst) {
            let Some(remaining) = Duration::from_millis(500).checked_sub(started.elapsed()) else {
                break;
            };
            let (next, _) = self
                .changed
                .wait_timeout(held, remaining)
                .unwrap_or_else(|error| return error.into_inner());
            held = next;
        }
        held[listing] = false;
        self.changed.notify_all();
    }
}

/// A running local HTTP stand-in for Compute Engine.
pub(crate) struct TestServer {
    /// URL ending at the compute v1 path,
    /// handed to both programs.
    pub(crate) api_url: String,
    /// Flag that stops the accept loop.
    stop: Arc<AtomicBool>,
    /// Handle of the accept loop thread.
    handle: Option<thread::JoinHandle<()>>,
    /// Requests received,
    /// in arrival order.
    pub(crate) requests: Arc<Mutex<Vec<RecordedRequest>>>,
    /// The world the stand-in holds.
    pub(crate) world: Arc<Mutex<WorldState>>,
    /// The optional overlap check of the first disks and machines listing.
    overlap: Option<Arc<ListingOverlap>>,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Build one disk seed carrying mvm's ownership label.
pub(crate) fn labelled_disk(
    name: &str,
    zone: &str,
) -> DiskSeed {
    return DiskSeed {
        created_at: None,
        labels: vec![("mvm".to_owned(), "true".to_owned())],
        name: name.to_owned(),
        status: String::from("READY"),
        used_by: Vec::new(),
        zone: zone.to_owned(),
    };
}

/// Build one kept template disk seed of one template name.
pub(crate) fn template_disk(
    name: &str,
    zone: &str,
    template: &str,
) -> DiskSeed {
    let mut disk: DiskSeed = labelled_disk(name, zone);
    disk.labels
        .push(("mvm-template".to_owned(), template.to_owned()));
    return disk;
}

/// Build one label-carrying instance seed.
pub(crate) fn labelled_instance(
    name: &str,
    zone: &str,
) -> InstanceSeed {
    return InstanceSeed {
        attached_disks: Vec::new(),
        labels: vec![("mvm".to_owned(), "true".to_owned())],
        name: name.to_owned(),
        status: String::from("RUNNING"),
        zone: zone.to_owned(),
    };
}

/// Build one empty world seed.
pub(crate) fn empty_seed() -> WorldSeed {
    return WorldSeed {
        delete_actions: Vec::new(),
        disks: Vec::new(),
        instances: Vec::new(),
        list_disks_fails: None,
        list_instances_fails: None,
        listings_overlap: false,
        wait_polls: 0,
    };
}

/// Build the mutable stand-in world from one seed.
fn world_of(seed: &WorldSeed) -> WorldState {
    let disks: Vec<Disk> = seed
        .disks
        .iter()
        .map(|disk| {
            return Disk {
                created_at: disk.created_at.clone(),
                labels: disk.labels.clone(),
                name: disk.name.clone(),
                status: disk.status.clone(),
                used_by: disk.used_by.clone(),
                zone: disk.zone.clone(),
            };
        })
        .collect();
    let instances: Vec<Instance> = seed
        .instances
        .iter()
        .map(|instance| {
            return Instance {
                attached_disks: instance.attached_disks.clone(),
                labels: instance.labels.clone(),
                name: instance.name.clone(),
                status: instance.status.clone(),
                zone: instance.zone.clone(),
            };
        })
        .collect();
    return WorldState {
        delete_actions: seed.delete_actions.clone(),
        disks,
        instances,
        list_disks_fails: seed.list_disks_fails,
        list_instances_fails: seed.list_instances_fails,
        next_operation: 0,
        operations: Vec::new(),
        wait_polls: seed.wait_polls,
    };
}

/// Start a stand-in server over one world seed.
pub(crate) fn start_server(seed: &WorldSeed) -> TestServer {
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
    let requests: Arc<Mutex<Vec<RecordedRequest>>> = Arc::new(Mutex::new(Vec::new()));
    let world: Arc<Mutex<WorldState>> = Arc::new(Mutex::new(world_of(seed)));
    let worker_stop: Arc<AtomicBool> = Arc::clone(&stop);
    let worker_requests: Arc<Mutex<Vec<RecordedRequest>>> = Arc::clone(&requests);
    let worker_world: Arc<Mutex<WorldState>> = Arc::clone(&world);
    let overlap: Option<Arc<ListingOverlap>> = if seed.listings_overlap {
        Some(Arc::new(ListingOverlap::new()))
    } else {
        None
    };
    let worker_overlap: Option<Arc<ListingOverlap>> = overlap.clone();
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        while !worker_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _address)) => {
                    let requests_for_connection: Arc<Mutex<Vec<RecordedRequest>>> =
                        Arc::clone(&worker_requests);
                    let world_for_connection: Arc<Mutex<WorldState>> = Arc::clone(&worker_world);
                    let overlap_for_connection: Option<Arc<ListingOverlap>> =
                        worker_overlap.clone();
                    thread::spawn(move || {
                        handle_connection(
                            stream,
                            world_for_connection,
                            requests_for_connection,
                            overlap_for_connection,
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
        overlap,
        requests,
        world,
    };
}

/// Whether the first disks and machines listing waited for each other.
pub(crate) fn listings_overlapped(server: &TestServer) -> bool {
    return server
        .overlap
        .as_ref()
        .is_some_and(|overlap| return overlap.overlapped.load(Ordering::SeqCst));
}

/// Reset the stand-in world to a seed and clear its request log.
pub(crate) fn reset_server(
    server: &TestServer,
    seed: &WorldSeed,
) {
    {
        let mut held = server
            .world
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        *held = world_of(seed);
    }
    {
        let mut held = server
            .requests
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        held.clear();
    }
    if let Some(overlap) = server.overlap.as_ref() {
        overlap.overlapped.store(false, Ordering::SeqCst);
        let mut held = overlap
            .waiting
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        *held = [false, false];
    }
}

/// Read one HTTP request and answer it from the stand-in world.
fn handle_connection(
    mut stream: std::net::TcpStream,
    world: Arc<Mutex<WorldState>>,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    overlap: Option<Arc<ListingOverlap>>,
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
    if method == "GET"
        && let Some(check) = overlap.as_ref()
    {
        let path: &str = target.split('?').next().unwrap_or("");
        if path.ends_with("/disks") {
            check.wait(0);
        } else if path.ends_with("/instances") {
            check.wait(1);
        }
    }
    let (status, body): (u16, String) = {
        let mut held = world
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        answer_request(&mut held, method.as_str(), target.as_str())
    };
    let response: String = format!(
        "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
    return;
}

/// Read the zone named in a Compute Engine resource path.
fn zone_of_path(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    for (index, part) in parts.iter().enumerate() {
        if *part == "zones"
            && let Some(zone) = parts.get(index + 1)
        {
            return (*zone).to_owned();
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
    let disks: Vec<Value> = instance
        .attached_disks
        .iter()
        .map(|name| {
            let mut entry = serde_json::Map::new();
            entry.insert(
                "source".to_owned(),
                Value::from(format!(
                    "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{}/disks/{name}",
                    instance.zone
                )),
            );
            return Value::Object(entry);
        })
        .collect();
    record.insert("disks".to_owned(), Value::Array(disks));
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
    if !disk.used_by.is_empty() {
        let users: Vec<Value> = disk
            .used_by
            .iter()
            .map(|name| {
                return Value::from(format!(
                    "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{}/instances/{name}",
                    disk.zone
                ));
            })
            .collect();
        record.insert("users".to_owned(), Value::Array(users));
    }
    if let Some(created_at) = disk.created_at.as_ref() {
        record.insert(
            "creationTimestamp".to_owned(),
            Value::from(created_at.as_str()),
        );
    }
    return Value::Object(record);
}

/// Serialise an items answer.
fn items_body(items: Vec<Value>) -> String {
    let mut root = serde_json::Map::new();
    root.insert("items".to_owned(), Value::Array(items));
    return Value::Object(root).to_string();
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
    if method == "GET" && path.ends_with("/zones") {
        let mut records: Vec<Value> = Vec::new();
        for zone in [ZONE, SECOND_ZONE] {
            let mut record = serde_json::Map::new();
            record.insert("name".to_owned(), Value::from(zone));
            record.insert(
                "region".to_owned(),
                Value::from(format!(
                    "https://example.invalid/compute/v1/projects/{PROJECT}/regions/us-central1"
                )),
            );
            records.push(Value::Object(record));
        }
        return (200, items_body(records));
    }
    if method == "GET" && path.ends_with("/aggregated/instances") {
        if let Some(status) = world.list_instances_fails {
            return (status, error_body("listing refused"));
        }
        let mut scopes = serde_json::Map::new();
        for zone in [ZONE, SECOND_ZONE] {
            let items: Vec<Value> = world
                .instances
                .iter()
                .filter(|instance| {
                    return instance.zone == zone;
                })
                .map(instance_json)
                .collect();
            let mut scoped = serde_json::Map::new();
            scoped.insert("instances".to_owned(), Value::Array(items));
            scopes.insert(format!("zones/{zone}"), Value::Object(scoped));
        }
        let mut root = serde_json::Map::new();
        root.insert("items".to_owned(), Value::Object(scopes));
        return (200, Value::Object(root).to_string());
    }
    if method == "GET" && path.ends_with("/aggregated/disks") {
        if let Some(status) = world.list_disks_fails {
            return (status, error_body("listing refused"));
        }
        let mut scopes = serde_json::Map::new();
        for zone in [ZONE, SECOND_ZONE] {
            let items: Vec<Value> = world
                .disks
                .iter()
                .filter(|disk| {
                    return disk.zone == zone;
                })
                .map(disk_json)
                .collect();
            let mut scoped = serde_json::Map::new();
            scoped.insert("disks".to_owned(), Value::Array(items));
            scopes.insert(format!("zones/{zone}"), Value::Object(scoped));
        }
        let mut root = serde_json::Map::new();
        root.insert("items".to_owned(), Value::Object(scopes));
        return (200, Value::Object(root).to_string());
    }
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
    if method == "DELETE" && path.contains("/disks/") {
        let zone: String = zone_of_path(path);
        let name: String = path.rsplit('/').next().unwrap_or("").to_owned();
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
            DeleteAction::Ok => {
                let standing: bool = world.disks.iter().any(|disk| {
                    return disk.name == name && disk.zone == zone;
                });
                if !standing {
                    return (404, error_body("not found"));
                }
                world.next_operation += 1;
                let operation: Operation = Operation {
                    disk_name: name.clone(),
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
        let position: Option<usize> = world.operations.iter().position(|operation| {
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
        let disk_name: String = operation.disk_name.clone();
        let disk_zone: String = operation.zone.clone();
        world.disks.retain(|disk| {
            return !(disk.name == disk_name && disk.zone == disk_zone);
        });
        return (200, Value::Object(reply).to_string());
    }
    return (404, error_body("not found"));
}

/// Build one program command over a sandbox.
pub(crate) fn program_command(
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
    if !api_url.is_empty() {
        command.env("MVM_GCLOUD_COMPUTE_API_URL", api_url);
    }
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MVM_GCLOUD_DESTROY_POLL_MS", "1");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return crate::file_sink_off::with_file_sink_off(command);
}

/// Find Node on this test process's `PATH`.
pub(crate) fn node_on_path() -> PathBuf {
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

/// The checkout's TypeScript program path as text.
pub(crate) fn cli_path_text() -> String {
    return fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
        .expect("the checkout's TypeScript program must resolve")
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
}

/// One case's disposable folder and trap `node`.
pub(crate) struct Sandbox {
    /// The root kept alive while the case runs.
    pub(crate) _root: TempDir,
    /// The home folder both programs read.
    pub(crate) home: PathBuf,
    /// The only folder on both programs' `PATH`,
    /// holding the trap `node`.
    pub(crate) bin: PathBuf,
    /// The provider-record folder both programs read.
    pub(crate) records: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    pub(crate) node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    pub(crate) node_args: PathBuf,
}

/// Build a sandbox with a trap `node`.
pub(crate) fn make_sandbox(prefix: &str) -> Sandbox {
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

/// Replace the clock reading inside every logger line prefix with `TIME`.
pub(crate) fn normalized_log_times(text: &str) -> String {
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
pub(crate) fn normalized_target(target: &str) -> String {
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

/// Read a server's requests as sorted normalised lines.
pub(crate) fn normalized_requests(server: &TestServer) -> Vec<String> {
    let held = server.requests.lock().expect("the request log must lock");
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
pub(crate) fn count_requests(
    server: &TestServer,
    method: &str,
    path_suffix: &str,
) -> usize {
    let held = server.requests.lock().expect("the request log must lock");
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

/// Serialise the stand-in world left after a run for comparison.
pub(crate) fn world_snapshot(server: &TestServer) -> String {
    let held = server.world.lock().expect("the stand-in world must lock");
    let mut instances: Vec<Value> = held.instances.iter().map(instance_json).collect();
    let mut disks: Vec<Value> = held.disks.iter().map(disk_json).collect();
    instances.sort_by_key(|value| {
        return value.to_string();
    });
    disks.sort_by_key(|value| {
        return value.to_string();
    });
    return items_body(vec![Value::Array(instances), Value::Array(disks)]);
}

/// Whether the stand-in world still holds one disk.
pub(crate) fn has_disk(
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
pub(crate) struct Compared {
    /// The stand-in the Rust program used.
    pub(crate) rust_server: TestServer,
    /// The stand-in the TypeScript program used.
    pub(crate) ts_server: TestServer,
    /// The Rust program's answer.
    pub(crate) rust_output: Output,
    /// The sandbox both programs read.
    pub(crate) sandbox: Sandbox,
}

/// Run both programs over identical worlds and compare every result.
pub(crate) fn check_both(
    name: &str,
    args: &[&str],
    seed: &WorldSeed,
    zones: &str,
    extra_env: &[(&str, &str)],
) -> Compared {
    return check_both_prepared(name, args, seed, zones, extra_env, &|_sandbox| {});
}

/// Run both programs over worlds prepared by one callback and compare every result.
pub(crate) fn check_both_prepared(
    name: &str,
    args: &[&str],
    seed: &WorldSeed,
    zones: &str,
    extra_env: &[(&str, &str)],
    prepare: &dyn Fn(&Sandbox),
) -> Compared {
    let node: PathBuf = node_on_path();
    let cli_text: String = cli_path_text();
    let rust_server: TestServer = start_server(seed);
    let ts_server: TestServer = start_server(seed);
    let rust_sandbox: Sandbox = make_sandbox("mvm-gcloud-remove-");
    let mut ts_sandbox: Sandbox = make_sandbox("mvm-gcloud-remove-ts-");
    ts_sandbox.home = rust_sandbox.home.clone();
    prepare(&rust_sandbox);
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
    assert_eq!(
        normalized_requests(&rust_server),
        normalized_requests(&ts_server),
        "both programs must make the same requests for {name}"
    );
    assert_eq!(
        world_snapshot(&rust_server),
        world_snapshot(&ts_server),
        "both programs must leave the same world for {name}"
    );
    return Compared {
        rust_output,
        rust_server,
        ts_server,
        sandbox: rust_sandbox,
    };
}
