//! What:
//!     The sandbox,
//!     stand-in Compute Engine HTTPS server,
//!     stand-in `ssh` and stand-in `gcloud`
//!     shared by the `gcloud exec` comparison tests and speed test.
//! Why:
//!     Both programs must run against the same small world of one machine and one stand-in connection,
//!     and the Rust program must answer without starting Node.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-exec.test.ts: start a local HTTP server, write stand-in ssh and gcloud scripts, run both programs.
//! ```

/// Gives the helper access to the real home folder path for a short runtime folder.
use monochromatic_empty_home::real_home_path;
/// Import the JSON value type that writes the stand-in world.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and its files.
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
pub(crate) const BIN: &str = env!("CARGO_BIN_EXE_mvm");
/// The trap `node` script's exit status,
/// chosen so only the trap can have produced it.
pub(crate) const TRAP_NODE_STATUS: i32 = 23;
/// Made-up project id both programs read from the environment.
pub(crate) const PROJECT: &str = "blue-example-project";
/// Made-up zone both programs search.
pub(crate) const ZONE: &str = "us-central1-a";
/// Made-up machine name without mvm's prefix.
pub(crate) const NAME: &str = "dev";
/// Made-up full machine name.
pub(crate) const FULL_NAME: &str = "mvm-dev";
/// Made-up instance number the listing and host key alias name.
pub(crate) const INSTANCE_ID: &str = "111";
/// Made-up external address the listing carries.
pub(crate) const EXTERNAL_ADDRESS: &str = "203.0.113.5";

/// One request the stand-in received,
/// kept for comparison.
#[derive(Clone)]
pub(crate) struct RecordedRequest {
    /// HTTP method.
    pub(crate) method: String,
    /// Request target with its query.
    pub(crate) target: String,
}

/// The mutable world the stand-in HTTP server answers from.
pub(crate) struct World {
    /// Instance records the listing carries.
    pub(crate) instances: Vec<Value>,
    /// Requests received so far.
    pub(crate) requests: Vec<RecordedRequest>,
    /// HTTP status an instance listing refuses with,
    /// when any.
    pub(crate) list_fails: Option<u16>,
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
    /// The world the stand-in holds.
    pub(crate) world: Arc<Mutex<World>>,
}

/// Stops the stand-in server's accept loop when it goes out of scope.
impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Build one instance record the listing carries.
pub(crate) fn instance_value(
    name: &str,
    zone: &str,
    status: &str,
    id: &str,
    labels: &[(&str, &str)],
) -> Value {
    let mut label_object = serde_json::Map::new();
    for (key, value) in labels {
        label_object.insert((*key).to_owned(), Value::from(*value));
    }
    let mut access = serde_json::Map::new();
    access.insert("natIP".to_owned(), Value::from(EXTERNAL_ADDRESS));
    let mut interface = serde_json::Map::new();
    interface.insert(
        "accessConfigs".to_owned(),
        Value::Array(vec![Value::Object(access)]),
    );
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(name));
    record.insert("id".to_owned(), Value::from(id));
    record.insert("status".to_owned(), Value::from(status));
    record.insert(
        "zone".to_owned(),
        Value::from(format!(
            "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{zone}"
        )),
    );
    record.insert(
        "machineType".to_owned(),
        Value::from(format!(
            "https://example.invalid/compute/v1/projects/{PROJECT}/zones/{zone}/machineTypes/n4-highcpu-4"
        )),
    );
    record.insert("labels".to_owned(), Value::Object(label_object));
    record.insert(
        "networkInterfaces".to_owned(),
        Value::Array(vec![Value::Object(interface)]),
    );
    return Value::Object(record);
}

/// The ordinary instance record a case starts with.
pub(crate) fn ordinary_instance() -> Value {
    return instance_value(FULL_NAME, ZONE, "RUNNING", INSTANCE_ID, &[("mvm", "true")]);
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

/// Build an items answer from a list.
fn items_body(items: Vec<Value>) -> String {
    let mut root = serde_json::Map::new();
    root.insert("items".to_owned(), Value::Array(items));
    return Value::Object(root).to_string();
}

/// Build a JSON error body with one message.
fn error_body(message: &str) -> String {
    let mut error = serde_json::Map::new();
    error.insert("message".to_owned(), Value::from(message));
    let mut root = serde_json::Map::new();
    root.insert("error".to_owned(), Value::Object(error));
    return Value::Object(root).to_string();
}

/// Read one request and answer it from the stand-in world.
fn handle_connection(
    mut stream: std::net::TcpStream,
    world: Arc<Mutex<World>>,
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
        held.requests.push(RecordedRequest {
            method: method.clone(),
            target: target.clone(),
        });
        if method == "GET" && path.ends_with("/instances") {
            if let Some(failure) = held.list_fails {
                (failure, error_body("listing refused"))
            } else {
                let zone: String = zone_of_path(path);
                let items: Vec<Value> = held
                    .instances
                    .iter()
                    .filter(|instance| {
                        return instance
                            .get("zone")
                            .and_then(Value::as_str)
                            .map(|reference| {
                                return reference.ends_with(zone.as_str());
                            })
                            .unwrap_or(false);
                    })
                    .cloned()
                    .collect();
                (200, items_body(items))
            }
        } else {
            (404, error_body("not found"))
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

/// Start one stand-in server holding the given instances.
pub(crate) fn start_server(instances: Vec<Value>) -> TestServer {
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
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(World {
        instances,
        requests: Vec::new(),
        list_fails: None,
    }));
    let server_world: Arc<Mutex<World>> = Arc::clone(&world);
    let worker_stop: Arc<AtomicBool> = Arc::clone(&stop);
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        while !worker_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _address)) => {
                    let world_for_connection: Arc<Mutex<World>> = Arc::clone(&server_world);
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

/// The stand-in `ssh`,
/// modelling just enough of OpenSSH's kept connection.
///
/// A stand-in written by hand,
/// not a capture:
/// it treats `ControlMaster=auto` as creating the socket file,
/// runs the remote line with `/bin/sh`,
/// refuses a numbered option whose value is no number with the words captured from
/// OpenSSH 10.6 in `package/mvm/cli/src/backend/hosts/fixture.ssh-stand-in.ts:172`,
/// and reads `fail-ssh`,
/// `break-command` and `stale-socket` from the state folder.
pub(crate) const SSH_STAND_IN: &str = r#"
const fs = require('node:fs');
const path = require('node:path');
const { spawn } = require('node:child_process');
const state = process.env.MVM_GCLOUD_EXEC_STATE;
const args = process.argv.slice(2);
fs.appendFileSync(path.join(state, 'ssh-calls.jsonl'), JSON.stringify(args) + '\n');
const flags = {};
const options = [];
let E = null;
let O = null;
const operands = [];
let i = 0;
while (i < args.length) {
  const word = args[i];
  i += 1;
  if (word === '--') {
    operands.push(...args.slice(i));
    break;
  }
  if (word === '-E') { E = args[i]; i += 1; continue; }
  if (word === '-O') { O = args[i]; i += 1; continue; }
  if (word === '-o') {
    const setting = args[i];
    i += 1;
    options.push(setting);
    const equals = setting.indexOf('=');
    flags[setting.slice(0, equals)] = setting.slice(equals + 1);
    continue;
  }
  if (word === '-i' || word === '-F') { i += 1; continue; }
  if (word.startsWith('-')) continue;
  operands.push(word);
}
const NUMBER_OPTION_REFUSALS = {
  ConnectTimeout: 'command-line line 0: invalid time value.',
  ControlPersist: 'command-line line 0: Bad ControlPersist argument.',
  ServerAliveCountMax: 'command-line line 0: integer value invalid.',
  ServerAliveInterval: 'command-line line 0: invalid time value.',
};
for (const option of options) {
  const equals = option.indexOf('=');
  const name = equals === -1 ? option : option.slice(0, equals);
  const refusal = NUMBER_OPTION_REFUSALS[name];
  if (refusal === undefined) continue;
  const value = equals === -1 ? '' : option.slice(equals + 1);
  if (value === '' || Number.isNaN(Number(value))) {
    process.stderr.write(`${refusal}\n`);
    process.exit(255);
  }
}
function emit(text) {
  if (E !== null) {
    fs.appendFileSync(E, text);
  } else {
    process.stderr.write(text);
  }
}
const failFile = path.join(state, 'fail-ssh');
const breakFile = path.join(state, 'break-command');
const staleFile = path.join(state, 'stale-socket');
const guest = path.join(state, 'guest');
fs.mkdirSync(guest, { recursive: true });
if (O !== null) {
  if (typeof flags.ControlPath === 'string') fs.rmSync(flags.ControlPath, { force: true });
  fs.rmSync(staleFile, { force: true });
  process.exit(0);
}
const command = operands.length > 1 ? operands.slice(1).join(' ') : undefined;
if (flags.ControlMaster === 'auto') {
  if (fs.existsSync(failFile)) {
    process.stderr.write(fs.readFileSync(failFile, 'utf8'));
    process.exit(255);
  }
  if (typeof flags.ControlPath === 'string' && flags.ControlPath !== 'none' && !fs.existsSync(flags.ControlPath)) {
    fs.writeFileSync(flags.ControlPath, 'kept');
  }
  if (command === undefined || command === 'true') process.exit(0);
}
if (flags.ControlMaster === 'no' && typeof flags.ControlPath === 'string' && !fs.existsSync(flags.ControlPath)) {
  emit(`Control socket connect(${flags.ControlPath}): Connection refused\n`);
  process.exit(255);
}
if (flags.ControlMaster === 'no' && fs.existsSync(staleFile)) {
  emit('Connection reset by peer\n');
  process.exit(255);
}
if (fs.existsSync(failFile)) {
  emit(fs.readFileSync(failFile, 'utf8'));
  process.exit(255);
}
if (command === undefined) process.exit(0);
if (fs.existsSync(breakFile) && command.includes(fs.readFileSync(breakFile, 'utf8').trim())) {
  process.stdout.write('partial-out\n');
  process.stderr.write('partial-err\n');
  emit('debug1: debug line\nConnection reset by peer\n');
  process.exit(255);
}
fs.appendFileSync(path.join(state, 'guest-ran.jsonl'), JSON.stringify(command) + '\n');
const child = spawn('/bin/sh', ['-c', command], {
  cwd: guest,
  env: { PATH: '/usr/bin:/bin' },
  stdio: ['ignore', 'inherit', 'inherit'],
});
child.on('error', () => process.exit(127));
child.on('exit', (code, signal) => process.exit(code === null ? 255 : code));
"#;

/// The stand-in `gcloud`,
/// answering the `compute ssh` fallback from `fail-ssh`.
pub(crate) const GCLOUD_STAND_IN: &str = r#"
const fs = require('node:fs');
const path = require('node:path');
const state = process.env.MVM_GCLOUD_EXEC_STATE;
const args = process.argv.slice(2);
fs.appendFileSync(path.join(state, 'gcloud-calls.jsonl'), JSON.stringify(args) + '\n');
const failFile = path.join(state, 'fail-ssh');
if (args[0] === 'compute' && args[1] === 'ssh') {
  if (fs.existsSync(failFile)) {
    process.stderr.write(fs.readFileSync(failFile, 'utf8'));
    process.exit(255);
  }
  process.exit(0);
}
process.stderr.write('the gcloud stand-in answers only compute ssh\n');
process.exit(1);
"#;

/// One case's disposable sandbox and its stand-in state.
pub(crate) struct Sandbox {
    /// The root kept alive while the case runs.
    pub(crate) _root: TempDir,
    /// The home folder both programs read.
    pub(crate) home: PathBuf,
    /// The only folder on both programs' `PATH`,
    /// holding the trap `node` and the stand-in `gcloud`.
    pub(crate) bin: PathBuf,
    /// The stand-in's state folder.
    pub(crate) state: PathBuf,
    /// The provider-record folder both programs read.
    pub(crate) records: PathBuf,
    /// The gcloud configuration folder both programs read.
    pub(crate) config: PathBuf,
    /// The folder holding the managed host key pair.
    pub(crate) data: PathBuf,
    /// The runtime folder the kept connection sockets stand in.
    pub(crate) runtime: PathBuf,
    /// The runtime folder kept alive while the case runs.
    pub(crate) _runtime: TempDir,
    /// The file the trap `node` writes when anything starts it.
    pub(crate) node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    pub(crate) node_args: PathBuf,
    /// The `MVM_GCLOUD_SSH_COMMAND` JSON array naming the stand-in command.
    pub(crate) ssh_command: String,
}

/// Build one sandbox with a trap `node` and both stand-ins.
pub(crate) fn make_sandbox(
    prefix: &str,
    node: &Path,
) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    fs::create_dir_all(records.as_path()).expect("the records folder must be creatable");
    let config: PathBuf = root.path().join("gcloud-config");
    fs::create_dir_all(config.join("configurations").as_path())
        .expect("the gcloud configuration folder must be creatable");
    fs::write(config.join("active_config").as_path(), "work\n")
        .expect("the active configuration file must be writable");
    fs::write(
        config.join("configurations").join("config_work").as_path(),
        format!("[core]\nproject = {PROJECT}\naccount = test-account@example.invalid\n"),
    )
    .expect("the gcloud configuration file must be writable");
    let data: PathBuf = root.path().join("gcloud-data");
    fs::create_dir_all(data.as_path()).expect("the data folder must be creatable");
    fs::write(data.join("id_ed25519").as_path(), "stand-in private key\n")
        .expect("the stand-in private key must be writable");
    fs::write(
        data.join("id_ed25519.pub").as_path(),
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in\n",
    )
    .expect("the stand-in public key must be writable");
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path()).expect("the runtime parent must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("gx-")
        .tempdir_in(runtime_parent.as_path())
        .expect("the runtime folder must be creatable");
    let runtime: PathBuf = runtime_dir.path().to_path_buf();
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
    let gcloud_script: PathBuf = bin.join("gcloud");
    fs::write(
        gcloud_script.as_path(),
        format!("#!{}\n{GCLOUD_STAND_IN}", node.display()),
    )
    .expect("the stand-in gcloud must be writable");
    fs::set_permissions(gcloud_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the stand-in gcloud must be executable");
    let ssh_script: PathBuf = state.join("ssh-stand-in.cjs");
    fs::write(ssh_script.as_path(), SSH_STAND_IN).expect("the stand-in ssh must be writable");
    let ssh_command: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        ssh_script
            .to_str()
            .expect("the stand-in ssh path must be UTF-8"),
    ])
    .expect("the stand-in ssh command must encode as JSON");
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        records,
        config,
        data,
        runtime,
        _runtime: runtime_dir,
        node_marker,
        node_args,
        ssh_command,
    };
}

/// Make every simulated connection fail with these words.
pub(crate) fn fail_ssh(
    sandbox: &Sandbox,
    text: &str,
) {
    fs::write(sandbox.state.join("fail-ssh").as_path(), text)
        .expect("the failure note must be writable");
}

/// Make the kept connection's socket exist while every call over it fails,
/// as when a machine of the same name was made anew.
pub(crate) fn stale_socket(sandbox: &Sandbox) {
    fs::write(sandbox.state.join("stale-socket").as_path(), "stale\n")
        .expect("the stale socket note must be writable");
}

/// Replace the sandbox's `node` with one that records the call and runs the real Node.
pub(crate) fn use_passthrough_node(
    sandbox: &Sandbox,
    node: &Path,
) {
    let script: PathBuf = sandbox.bin.join("node");
    fs::write(
        script.as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nprintf '%s\\n' \"$@\" > \"{}\"\nexec \"{}\" \"$@\"\n",
            sandbox.node_marker.display(),
            sandbox.node_args.display(),
            node.display()
        ),
    )
    .expect("the passthrough node must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the passthrough node must be executable");
}

/// Remove the per-run logs and the trap's records so one call's counts stand alone.
pub(crate) fn reset_logs(sandbox: &Sandbox) {
    for file in [
        "ssh-calls.jsonl",
        "gcloud-calls.jsonl",
        "guest-ran.jsonl",
    ] {
        fs::remove_file(sandbox.state.join(file)).ok();
    }
    fs::remove_dir_all(sandbox.state.join("guest")).ok();
    fs::remove_file(sandbox.node_marker.as_path()).ok();
    fs::remove_file(sandbox.node_args.as_path()).ok();
}

/// Clear the requests the stand-in server recorded so far.
pub(crate) fn clear_requests(server: &TestServer) {
    let mut held = server
        .world
        .lock()
        .unwrap_or_else(|error| return error.into_inner());
    held.requests.clear();
}

/// Replace the instance records the stand-in server answers with.
pub(crate) fn set_instances(
    server: &TestServer,
    instances: Vec<Value>,
) {
    let mut held = server
        .world
        .lock()
        .unwrap_or_else(|error| return error.into_inner());
    held.instances = instances;
}

/// Read one JSON-lines file of recorded calls.
fn recorded_lines(
    sandbox: &Sandbox,
    file: &str,
) -> Vec<String> {
    let Ok(text) = fs::read_to_string(sandbox.state.join(file).as_path()) else {
        return Vec::new();
    };
    return text
        .lines()
        .filter(|line| return !line.trim().is_empty())
        .map(str::to_owned)
        .collect();
}

/// Read the `ssh` calls the sandbox's stand-in recorded.
pub(crate) fn ssh_calls(sandbox: &Sandbox) -> Vec<Vec<String>> {
    return recorded_lines(sandbox, "ssh-calls.jsonl")
        .iter()
        .map(|line| {
            return serde_json::from_str::<Vec<String>>(line.as_str())
                .expect("a recorded ssh call must be a JSON array of words");
        })
        .collect();
}

/// Read the `gcloud` calls the sandbox's stand-in recorded.
pub(crate) fn gcloud_calls(sandbox: &Sandbox) -> Vec<Vec<String>> {
    return recorded_lines(sandbox, "gcloud-calls.jsonl")
        .iter()
        .map(|line| {
            return serde_json::from_str::<Vec<String>>(line.as_str())
                .expect("a recorded gcloud call must be a JSON array of words");
        })
        .collect();
}

/// Read the commands the sandbox's stand-in guest ran.
pub(crate) fn guest_commands(sandbox: &Sandbox) -> Vec<String> {
    return recorded_lines(sandbox, "guest-ran.jsonl")
        .iter()
        .map(|line| {
            return serde_json::from_str::<String>(line.as_str())
                .expect("a recorded guest command must be a JSON string");
        })
        .collect();
}

/// Read the arguments the sandbox's `node` recorded when the Rust program handed a call over.
pub(crate) fn node_arguments(sandbox: &Sandbox) -> Vec<String> {
    let Ok(text) = fs::read_to_string(sandbox.node_args.as_path()) else {
        return Vec::new();
    };
    return text
        .lines()
        .filter(|line| return !line.trim().is_empty())
        .map(str::to_owned)
        .collect();
}

/// Read one ssh call's words without its `-E <message file>` pair.
pub(crate) fn without_message_file(args: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    let mut index: usize = 0;
    while index < args.len() {
        if args[index] == "-E" {
            index += 2;
            continue;
        }
        kept.push(args[index].clone());
        index += 1;
    }
    return kept;
}

/// Open one kept connection with today's program and clear its logs and requests.
pub(crate) fn open_kept_connection(
    sandbox: &Sandbox,
    server: &TestServer,
    node: &Path,
) {
    let output: Output = run_typescript(node, &["exec", NAME, "--", "true"], sandbox, server, &[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "today's program must open the kept connection; stderr={:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let folder: PathBuf = sandbox.runtime.join("mvm-gcloud-ssh");
    let sockets: Vec<String> = fs::read_dir(folder.as_path())
        .expect("the socket folder must exist after the connection opened")
        .filter_map(|entry| entry.ok())
        .map(|entry| return entry.file_name().to_string_lossy().into_owned())
        .filter(|name| return !name.starts_with("log-"))
        .collect();
    assert!(!sockets.is_empty(), "a kept connection socket must stand");
    reset_logs(sandbox);
    clear_requests(server);
}

/// Make a command containing this marker break its connection in the middle.
pub(crate) fn break_command(
    sandbox: &Sandbox,
    marker: &str,
) {
    fs::write(sandbox.state.join("break-command").as_path(), marker)
        .expect("the break marker must be writable");
}

/// Build the command that runs one of the two programs.
pub(crate) fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    server: &TestServer,
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "gcloud"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("XDG_RUNTIME_DIR", sandbox.runtime.as_os_str());
    command.env("CLOUDSDK_CONFIG", sandbox.config.as_os_str());
    command.env("MVM_GCLOUD_PROJECT", PROJECT);
    command.env("MVM_GCLOUD_ZONES", ZONE);
    command.env("MVM_GCLOUD_COMPUTE_API_URL", server.api_url.as_str());
    command.env("MVM_GCLOUD_DATA_DIR", sandbox.data.as_os_str());
    command.env("MVM_GCLOUD_SSH_COMMAND", sandbox.ssh_command.as_str());
    command.env("MVM_GCLOUD_EXEC_STATE", sandbox.state.as_os_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MVM_GCLOUD_ANSWER_PAUSE_MS", "1");
    command.env("MVM_GCLOUD_ANSWER_WAIT_MS", "3000");
    command.env("MVM_GCLOUD_SSH_READY_POLL_MS", "1");
    command.env("MVM_GCLOUD_CONNECTION_PROBE_MS", "5000");
    command.env("MVM_GCLOUD_CONNECTION_IDLE_SECONDS", "30");
    command.env("MONOCHROMATIC_WARN", "false");
    command.env("MONOCHROMATIC_LOG_CONSOLE", "off");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return command;
}

/// Run the Rust program over one sandbox and assert it started no Node.
pub(crate) fn run_rust(
    args: &[&str],
    sandbox: &Sandbox,
    server: &TestServer,
    extra_env: &[(&str, &str)],
) -> Output {
    let output: Output = program_command(Path::new(BIN), &[], args, sandbox, server, extra_env)
        .output()
        .expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer {args:?} without starting Node; trap args: {}",
        fs::read_to_string(sandbox.node_args.as_path()).unwrap_or_default()
    );
    return output;
}

/// Run today's TypeScript program over one sandbox.
pub(crate) fn run_typescript(
    node: &Path,
    args: &[&str],
    sandbox: &Sandbox,
    server: &TestServer,
    extra_env: &[(&str, &str)],
) -> Output {
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    return program_command(node, &[cli_text.as_str()], args, sandbox, server, extra_env)
        .output()
        .expect("the TypeScript program must start");
}

/// Run both programs over identical sandboxes with a kept connection standing and compare every result.
pub(crate) fn check_both(
    name: &str,
    args: &[&str],
    instances: Vec<Value>,
    extra_env: &[(&str, &str)],
) -> (Sandbox, Sandbox, TestServer, Output) {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(instances);
    let rust_sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-", node.as_path());
    let ts_sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-ts-", node.as_path());
    open_kept_connection(&rust_sandbox, &server, node.as_path());
    open_kept_connection(&ts_sandbox, &server, node.as_path());
    let rust_output: Output = run_rust(args, &rust_sandbox, &server, extra_env);
    let ts_output: Output = run_typescript(node.as_path(), args, &ts_sandbox, &server, extra_env);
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
    let rust_ran: String =
        fs::read_to_string(rust_sandbox.state.join("guest-ran.jsonl")).unwrap_or_default();
    let ts_ran: String =
        fs::read_to_string(ts_sandbox.state.join("guest-ran.jsonl")).unwrap_or_default();
    assert_eq!(
        rust_ran, ts_ran,
        "both programs must run the same guest command for {name}"
    );
    return (rust_sandbox, ts_sandbox, server, rust_output);
}

/// Run the Rust program with the trap `node` on PATH and require a hand-over before ssh or gcloud.
pub(crate) fn expect_handover(
    name: &str,
    args: &[&str],
    instances: Vec<Value>,
    extra_env: &[(&str, &str)],
) -> (Sandbox, TestServer, Output) {
    let node: PathBuf = node_on_path();
    let server: TestServer = start_server(instances);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-exec-handover-", node.as_path());
    let output: Output = program_command(Path::new(BIN), &[], args, &sandbox, &server, extra_env)
        .output()
        .expect("the Rust program must start");
    assert_eq!(
        output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand {name} over to Node; stderr={:?}",
        String::from_utf8_lossy(output.stderr.as_slice()),
    );
    assert!(
        sandbox.node_marker.exists(),
        "the Rust program must start Node for {name}"
    );
    assert!(
        !sandbox.state.join("ssh-calls.jsonl").exists(),
        "the Rust program must not start ssh before handing over for {name}"
    );
    assert!(
        !sandbox.state.join("gcloud-calls.jsonl").exists(),
        "the Rust program must not start gcloud before handing over for {name}"
    );
    return (sandbox, server, output);
}

/// Read the requests the stand-in server received.
pub(crate) fn requests_of(server: &TestServer) -> Vec<RecordedRequest> {
    let held = server
        .world
        .lock()
        .unwrap_or_else(|error| return error.into_inner());
    return held.requests.clone();
}
