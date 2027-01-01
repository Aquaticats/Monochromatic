//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend aws list` and its `ls` alias,
//!     against a small HTTP stand-in for Amazon and a stand-in `aws` credential command,
//!     comparing both programs' streams and exit status byte for byte.
//! Why:
//!     The Rust program answers Amazon's listing without starting Node,
//!     keeps every failure in today's words and status,
//!     and hands over before any request when its sign-in or records are not plain.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // aws-list.test.ts: start a local HTTP stand-in, run both programs with one environment and compare.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-in server, trap `node` and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the JSON value type that builds the stand-in's answers.
use serde_json::Value;
/// Import the SHA-1 digest that names an AWS CLI role-credential cache file.
use sha1::{
    Digest as _,
    Sha1,
};
/// Import the sorted map that stores one request's headers.
use std::collections::BTreeMap;
/// Import the filesystem calls that build the sandbox and its stand-in programs.
use std::fs;
/// Import the server's TCP listener and stream types.
use std::net::{
    TcpListener,
    TcpStream,
};
/// Import `PermissionsExt` to make the stand-in programs executable.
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
/// Import the atomic flag and mutex that share the server's stop state and requests.
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicUsize,
        Ordering,
    },
};
/// Import the thread handle and sleep used by the server.
use std::thread;
/// Import the clock and span types the server's wait uses.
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

/// Profile both programs select.
const PROFILE: &str = "mvm";

/// Made-up Identity Center session name in the sandbox configuration.
const SESSION_NAME: &str = "made-up-session";

/// Made-up role name in the sandbox configuration.
const ROLE_NAME: &str = "made-up-role";

/// Made-up Identity Center start address in the sandbox configuration.
const START_URL: &str = "https://made-up.example/start";

/// Made-up access key id in the sandbox cache and credential stand-in.
const ACCESS_KEY_ID: &str = "made-up-access-key-id";

/// Made-up secret access key in the sandbox cache and credential stand-in.
const SECRET_ACCESS_KEY: &str = "made-up-secret-key";

/// Made-up session token in the sandbox cache and credential stand-in.
const SESSION_TOKEN: &str = "made-up-session-token";

/// Made-up expiration that stays fresh for the whole test.
const FRESH_EXPIRATION: &str = "2999-01-01T00:00:00Z";

/// Made-up expiration that is already inside the fifteen-minute renewal window.
const STALE_EXPIRATION: &str = "2000-01-01T00:00:00Z";

/// Made-up readiness time in a provider record.
const RECORD_CREATED_AT: &str = "2026-01-01T00:00:00Z";

/// Made-up attempt word in a provider record.
const RECORD_ATTEMPT: &str = "made-up-attempt";

/// Made-up process start tick in a provider record.
const RECORD_PROCESS_START: &str = "0";

/// Made-up machine name used by several cases.
const MACHINE_NAME: &str = "yd-01";

/// Made-up worktree path in a provider record.
const WORKTREE: &str = "feat/example";

/// Made-up instance id of the first machine.
const INSTANCE_ID_ONE: &str = "i-made-up-one";

/// Made-up instance id of the second machine.
const INSTANCE_ID_TWO: &str = "i-made-up-two";

/// Made-up instance type both programs print sizes for.
const INSTANCE_TYPE: &str = "m7i.xlarge";

/// Made-up availability zone both programs print.
const ZONE: &str = "us-east-1a";

/// Made-up second region for incomplete and ordering cases.
const SECOND_REGION: &str = "eu-west-1";

/// Made-up second zone in that region.
const SECOND_ZONE: &str = "eu-west-1a";

/// Made-up state word of a running machine.
const RUNNING: &str = "running";

/// Made-up state word of a stopping machine.
const STOPPING: &str = "stopping";

/// Made-up memory in GiB read from a local machine record.
const MEMORY_GIB: i64 = 16;

/// Made-up vCPU count from two cores with two threads each.
const VCPUS: i64 = 4;

/// Milliseconds one concurrency hold waits before giving up.
const HOLD_WAIT_MS: u64 = 200;

/// Short deadline milliseconds for the hanging-request case.
const SHORT_DEADLINE_MS: &str = "500";

/// Short pause milliseconds between retries in the sandbox.
const SHORT_RETRY_MS: &str = "1";

/// Made-up account number in two pieces so no file holds it in account shape.
fn made_up_account() -> String {
    return ["0000", "00000000"].join("");
}

/// What the stand-in server answers one request.
enum Reply {
    /// An HTTP answer with one status and body.
    Answer {
        /// HTTP status code.
        status: u16,
        /// Response body text.
        body: String,
    },
    /// Hold the connection open until the server stops.
    Hang,
}

/// One request the stand-in server received.
#[derive(Clone)]
struct RecordedRequest {
    /// Request path and query.
    target: String,
    /// Lower-cased request headers.
    headers: BTreeMap<String, String>,
    /// Request body text.
    body: String,
}

/// A running local HTTP stand-in for Amazon.
struct TestServer {
    /// URL handed to both programs.
    api_url: String,
    /// Flag that stops the accept loop and hanging workers.
    stop: Arc<std::sync::atomic::AtomicBool>,
    /// Handle of the accept loop thread.
    handle: Option<thread::JoinHandle<()>>,
    /// Requests received in arrival order.
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    /// Largest number of requests served at once.
    most_active: Arc<AtomicUsize>,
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
/// const server = startAwsServer(handler);
/// ```
fn start_server<F>(handler: F) -> TestServer
where
    F: Fn(&RecordedRequest) -> Reply + Send + Sync + 'static,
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
    let stop: Arc<std::sync::atomic::AtomicBool> =
        Arc::new(std::sync::atomic::AtomicBool::new(false));
    let requests: Arc<Mutex<Vec<RecordedRequest>>> = Arc::new(Mutex::new(Vec::new()));
    let most_active: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let active: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let shared_handler: Arc<F> = Arc::new(handler);
    let worker_stop: Arc<std::sync::atomic::AtomicBool> = Arc::clone(&stop);
    let worker_requests: Arc<Mutex<Vec<RecordedRequest>>> = Arc::clone(&requests);
    let worker_most_active: Arc<AtomicUsize> = Arc::clone(&most_active);
    let worker_active: Arc<AtomicUsize> = Arc::clone(&active);
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        while !worker_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _address)) => {
                    let stop_for_connection: Arc<std::sync::atomic::AtomicBool> =
                        Arc::clone(&worker_stop);
                    let requests_for_connection: Arc<Mutex<Vec<RecordedRequest>>> =
                        Arc::clone(&worker_requests);
                    let handler_for_connection: Arc<F> = Arc::clone(&shared_handler);
                    let most_for_connection: Arc<AtomicUsize> = Arc::clone(&worker_most_active);
                    let active_for_connection: Arc<AtomicUsize> = Arc::clone(&worker_active);
                    thread::spawn(move || {
                        handle_connection(
                            stream,
                            handler_for_connection,
                            stop_for_connection,
                            requests_for_connection,
                            most_for_connection,
                            active_for_connection,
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
        api_url: format!("http://127.0.0.1:{port}"),
        stop,
        handle: Some(handle),
        requests,
        most_active,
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
    stop: Arc<std::sync::atomic::AtomicBool>,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    most_active: Arc<AtomicUsize>,
    active: Arc<AtomicUsize>,
) where
    F: Fn(&RecordedRequest) -> Reply + Send + Sync + 'static,
{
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
    let split: usize = buffer
        .windows(4)
        .position(|window| {
            return window == b"\r\n\r\n";
        })
        .map(|index| {
            return index + 4;
        })
        .unwrap_or(buffer.len());
    let head: String = String::from_utf8_lossy(&buffer[..split]).into_owned();
    let mut lines = head.lines();
    let first_line: &str = lines.next().unwrap_or("");
    let target: String = first_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("")
        .to_owned();
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_owned());
    }
    let length: usize = headers
        .get("content-length")
        .and_then(|text| {
            return text.parse::<usize>().ok();
        })
        .unwrap_or(0);
    let mut body_bytes: Vec<u8> = buffer[split..].to_vec();
    while body_bytes.len() < length {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => body_bytes.extend_from_slice(&chunk[..count]),
            Err(_) => break,
        }
    }
    let request_body: String =
        String::from_utf8_lossy(&body_bytes[..body_bytes.len().min(length)]).into_owned();
    let recorded: RecordedRequest = RecordedRequest {
        target,
        headers,
        body: request_body,
    };
    if let Ok(mut stored) = requests.lock() {
        stored.push(recorded.clone());
    }
    let now_active: usize = active.fetch_add(1, Ordering::SeqCst) + 1;
    most_active.fetch_max(now_active, Ordering::SeqCst);
    let reply: Reply = handler(&recorded);
    let response: Option<(u16, String)> = match reply {
        Reply::Answer {
            status,
            body: response_body,
        } => Some((status, response_body)),
        Reply::Hang => {
            while !stop.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_millis(5));
            }
            None
        }
    };
    active.fetch_sub(1, Ordering::SeqCst);
    if let Some((status, response_body)) = response {
        let text: String = format!(
            "HTTP/1.1 {status} OK\r\nContent-Type: text/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response_body}",
            response_body.len()
        );
        let _ = stream.write_all(text.as_bytes());
        let _ = stream.flush();
    }
    return;
}

/// Build an HTTP answer with one status and body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = (status, body) => ({ status, body });
/// ```
fn answer(
    status: u16,
    body: String,
) -> Reply {
    return Reply::Answer {
        status,
        body,
    };
}

/// Build an EC2 DescribeRegions answer naming the given regions.
///
/// The XML shape follows `package/mvm/cli/src/backend/aws/fixture.aws-direct-server.ts`
/// (`regionsXml`).
fn regions_xml(regions: &[&str]) -> String {
    let mut items: String = String::new();
    for region in regions {
        items.push_str(format!("<item><regionName>{region}</regionName></item>").as_str());
    }
    return format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><DescribeRegionsResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><regionInfo>{items}</regionInfo></DescribeRegionsResponse>"
    );
}

/// Build one EC2 instance item of a DescribeInstances answer.
///
/// The XML shape follows `package/mvm/cli/src/backend/aws/fixture.aws-direct-answers.ts`
/// (`INSTANCES_XML`).
#[allow(clippy::too_many_arguments)]
fn instance_item(
    id: &str,
    name: &str,
    state: &str,
    instance_type: &str,
    zone: &str,
    lifecycle: Option<&str>,
    cores_threads: Option<(u32, u32)>,
    ends_at: Option<&str>,
) -> String {
    let mut tags: String = format!("<item><key>Name</key><value>mvm-{name}</value></item>");
    if let Some(end_value) = ends_at {
        tags.push_str(
            format!("<item><key>mvm-ends-at</key><value>{end_value}</value></item>").as_str(),
        );
    }
    let lifecycle_xml: String = match lifecycle {
        Some(word) => format!("<instanceLifecycle>{word}</instanceLifecycle>"),
        None => String::new(),
    };
    let cpu_xml: String = match cores_threads {
        Some((cores, threads)) => format!(
            "<cpuOptions><coreCount>{cores}</coreCount><threadsPerCore>{threads}</threadsPerCore></cpuOptions>"
        ),
        None => String::new(),
    };
    return format!(
        "<item><instanceId>{id}</instanceId><instanceType>{instance_type}</instanceType><placement><availabilityZone>{zone}</availabilityZone></placement><instanceState><name>{state}</name></instanceState>{cpu_xml}{lifecycle_xml}<tagSet>{tags}</tagSet></item>"
    );
}

/// Build an EC2 DescribeInstances answer with the given instance items.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const instancesXml = (items, token) => `<DescribeInstancesResponse>...`;
/// ```
fn instances_xml(
    items: &[String],
    next_token: Option<&str>,
) -> String {
    let joined: String = items.join("");
    let token_xml: String = match next_token {
        Some(token) => format!("<nextToken>{token}</nextToken>"),
        None => String::new(),
    };
    return format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><DescribeInstancesResponse xmlns=\"http://ec2.amazonaws.com/doc/2016-11-15/\"><reservationSet><item><instancesSet>{joined}</instancesSet></item></reservationSet>{token_xml}</DescribeInstancesResponse>"
    );
}

/// Build an EC2 Query refusal carrying one code and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = (code, message) => `<Response><Errors><Error><Code>${code}</Code><Message>${message}</Message></Error></Errors></Response>`;
/// ```
fn refusal_xml(
    code: &str,
    message: &str,
) -> String {
    return format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Response><Errors><Error><Code>{code}</Code><Message>{message}</Message></Error></Errors></Response>"
    );
}

/// One case's disposable folder and stand-in programs.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on both programs' `PATH`.
    bin: PathBuf,
    /// The provider-record folder both programs read.
    records: PathBuf,
    /// The AWS data folder both programs read.
    data_dir: PathBuf,
    /// The file the `node` wrapper writes when anything starts it.
    node_marker: PathBuf,
    /// Empty hosts file handed to both programs.
    hosts_file: PathBuf,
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

/// Write one executable script into the sandbox bin folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeScript = (path, body) => writeFile(path, body, { mode: 0o700 });
/// ```
fn write_script(
    path: &Path,
    body: &str,
) {
    fs::write(path, body).expect("the stand-in script must be writable");
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
        .expect("the stand-in script must be executable");
}

/// Build a sandbox with a logging `node` wrapper and an `aws` credential stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix) => ({ root, home, bin, records, dataDir, nodeMarker, hostsFile });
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
    let data_dir: PathBuf = home.join("aws-data");
    fs::create_dir_all(data_dir.join("machines").as_path())
        .expect("the AWS data folder must be creatable");
    let hosts_file: PathBuf = root.path().join("no-hosts");
    fs::write(hosts_file.as_path(), "").expect("the empty hosts file must be writable");
    let node_marker: PathBuf = root.path().join("node-started");
    let real_node: PathBuf = node_on_path();
    write_script(
        bin.join("node").as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nexec \"{}\" \"$@\"\n",
            node_marker.display(),
            real_node.display()
        )
        .as_str(),
    );
    let credentials: String = format!(
        "{{\"Version\":1,\"AccessKeyId\":\"{ACCESS_KEY_ID}\",\"SecretAccessKey\":\"{SECRET_ACCESS_KEY}\",\"SessionToken\":\"{SESSION_TOKEN}\",\"Expiration\":\"{FRESH_EXPIRATION}\"}}"
    );
    write_script(
        bin.join("aws").as_path(),
        format!(
            "#!/bin/sh\nif [ \"$1\" = configure ] && [ \"$2\" = export-credentials ]; then\n  printf '%s' '{}'\n  exit 0\nfi\nif [ \"${{MVM_FAKE_AWS_FALLBACK_HANG:-}}\" = 1 ]; then\n  exec /bin/sleep 5\nfi\nprintf 'unexpected aws call\\n' >&2\nexit 1\n",
            credentials.replace('\'', "'\\''")
        )
        .as_str(),
    );
    return Sandbox {
        _root: root,
        home,
        bin,
        records,
        data_dir,
        node_marker,
        hosts_file,
    };
}

/// Write a plain Identity Center profile and one fresh or stale role-credential cache file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeCredentials = (sandbox, expiration) => { writeFile(config, ...); writeFile(cache, ...); };
/// ```
fn write_credentials(
    sandbox: &Sandbox,
    expiration: &str,
) {
    let account: String = made_up_account();
    let config: String = format!(
        "[profile {PROFILE}]\nsso_session = {SESSION_NAME}\nsso_account_id = {account}\nsso_role_name = {ROLE_NAME}\n\n[sso-session {SESSION_NAME}]\nsso_start_url = {START_URL}\nsso_region = us-east-1\n"
    );
    let aws_folder: PathBuf = sandbox.home.join(".aws");
    fs::create_dir_all(aws_folder.as_path()).expect("the .aws folder must be creatable");
    fs::write(aws_folder.join("config").as_path(), config)
        .expect("the AWS config must be writable");
    let arguments: String = format!(
        "{{\"accountId\":\"{account}\",\"roleName\":\"{ROLE_NAME}\",\"sessionName\":\"{SESSION_NAME}\"}}"
    );
    let mut hasher = Sha1::new();
    hasher.update(arguments.as_bytes());
    let digest = hasher.finalize();
    let mut hex: String = String::new();
    for byte in digest {
        hex.push_str(format!("{byte:02x}").as_str());
    }
    let cache_folder: PathBuf = aws_folder.join("cli").join("cache");
    fs::create_dir_all(cache_folder.as_path()).expect("the cache folder must be creatable");
    let cache: String = format!(
        "{{\"ProviderType\":\"sso\",\"Credentials\":{{\"AccessKeyId\":\"{ACCESS_KEY_ID}\",\"SecretAccessKey\":\"{SECRET_ACCESS_KEY}\",\"SessionToken\":\"{SESSION_TOKEN}\",\"Expiration\":\"{expiration}\",\"AccountId\":\"{account}\"}}}}"
    );
    fs::write(cache_folder.join(format!("{hex}.json")).as_path(), cache)
        .expect("the role-credential cache must be writable");
}

/// Write one local machine record both programs read for memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeMachineRecord = (sandbox, name, instanceId, memoryGiB) => writeFile(join(dataDir, 'machines', `${name}.json`), JSON.stringify({ name, region: 'us-east-1', endsAt: FRESH_EXPIRATION, instanceId, memoryGiB }));
/// ```
fn write_machine_record(
    sandbox: &Sandbox,
    name: &str,
    instance_id: &str,
    memory_gib: Option<i64>,
) {
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(name));
    record.insert("region".to_owned(), Value::from("us-east-1"));
    record.insert("endsAt".to_owned(), Value::from(FRESH_EXPIRATION));
    record.insert("instanceId".to_owned(), Value::from(instance_id));
    if let Some(memory) = memory_gib {
        record.insert("memoryGiB".to_owned(), Value::from(memory));
    }
    let path: PathBuf = sandbox
        .data_dir
        .join("machines")
        .join(format!("{name}.json"));
    fs::write(path.as_path(), Value::Object(record).to_string())
        .expect("the machine record must be writable");
}

/// Write one plain provider record naming a worktree for a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeProviderRecord = (sandbox, name, worktree) => writeFile(join(records, `${name}.json`), JSON.stringify({ version: 1, provider: 'aws', state: 'ready', name, attempt: 'made-up-attempt', createdAt: '2026-01-01T00:00:00Z', pid: 1, processStart: '0', worktree }));
/// ```
fn write_provider_record(
    sandbox: &Sandbox,
    name: &str,
    worktree: &str,
) {
    let record: String = format!(
        "{{\"version\":1,\"provider\":\"aws\",\"state\":\"ready\",\"name\":\"{name}\",\"attempt\":\"{RECORD_ATTEMPT}\",\"createdAt\":\"{RECORD_CREATED_AT}\",\"pid\":1,\"processStart\":\"{RECORD_PROCESS_START}\",\"worktree\":\"{worktree}\"}}"
    );
    fs::write(
        sandbox.records.join(format!("{name}.json")).as_path(),
        record,
    )
    .expect("the provider record must be writable");
}

/// Build the command that runs one of the two programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (program, args, sandbox, apiUrl, extraEnv) => spawn(program, ['--backend', 'aws', ...args], { env });
/// ```
fn program_command(
    program: &Path,
    leading: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    api_url: &str,
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(program);
    command.args(leading);
    command.args(["--backend", "aws"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_HOSTS_FILE", sandbox.hosts_file.as_os_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MVM_AWS_DATA_DIR", sandbox.data_dir.as_os_str());
    command.env("MVM_AWS_API_URL", api_url);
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
/// const checkBoth = (name, args, sandbox, server, extraEnv) => { const rust = runRust(); expectNoNode(); const ts = runTs(); expect(rust).toEqual(ts); };
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    sandbox: &Sandbox,
    server: &TestServer,
    extra_env: &[(&str, &str)],
) -> Output {
    let real_node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let _ = fs::remove_file(sandbox.node_marker.as_path());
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
        "the Rust program must answer {name} without starting Node"
    );
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let ts_output: Output = program_command(
        real_node.as_path(),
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
    return rust_output;
}

/// Run only the Rust program,
/// expecting it to hand over to Node,
/// and compare its answer with today's program run directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkHandOver = (name, args, sandbox, server, extraEnv) => { clearMarker(); const rust = runRust(); expect(marker).exist(); const ts = runTs(); expect(rust).toEqual(ts); };
/// ```
fn check_hand_over(
    name: &str,
    args: &[&str],
    sandbox: &Sandbox,
    server: &TestServer,
    extra_env: &[(&str, &str)],
) -> Output {
    let real_node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let _ = fs::remove_file(sandbox.node_marker.as_path());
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
        sandbox.node_marker.exists(),
        "the Rust program must hand {name} over to Node"
    );
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let ts_output: Output = program_command(
        real_node.as_path(),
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
        "the handed-over and direct answers for {name} must match"
    );
    return rust_output;
}

/// The ordinary server answers one region and the requested instances.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ordinaryServer = (regions, instances) => startServer((request) => request.body.includes('DescribeRegions') ? answer(200, regionsXml(regions)) : answer(200, instancesXml(instances, undefined)));
/// ```
fn ordinary_server(
    regions: &'static [&'static str],
    instances: Vec<String>,
) -> TestServer {
    return start_server(move |request| {
        if request.body.contains("Action=DescribeRegions") {
            return answer(200, regions_xml(regions));
        }
        return answer(200, instances_xml(instances.as_slice(), None));
    });
}

/// An empty listing prints today's no-VMs line and exits zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints no VMs found for an empty listing', () => { checkBoth('no machine', ['list'], sandbox, server); });
/// ```
#[test]
fn answers_no_machine() {
    let server: TestServer = ordinary_server(&["us-east-1"], Vec::new());
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-empty-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    let output: Output = check_both("no machine", &["list"], &sandbox, &server, &[]);
    assert_eq!(output.status.code(), Some(0));
    let recorded = server
        .requests
        .lock()
        .unwrap_or_else(|error| return error.into_inner());
    assert!(
        recorded
            .iter()
            .any(|request| return request.body.contains("Action=DescribeInstances")),
        "the listing must ask Amazon for the instances"
    );
    assert!(
        recorded.iter().all(|request| {
            return request
                .headers
                .get("authorization")
                .map(|value| return value.starts_with("AWS4-HMAC-SHA256 Credential="))
                .unwrap_or(false);
        }),
        "every request must carry today's signature header"
    );
}

/// Several machines print states,
/// sizes,
/// memory,
/// worktree and duplicate identifiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints several machines with sizes, memory and worktrees', () => { ... });
/// ```
#[test]
fn answers_several_machines_with_states_sizes_and_records() {
    let items: Vec<String> = vec![
        instance_item(
            INSTANCE_ID_ONE,
            MACHINE_NAME,
            RUNNING,
            INSTANCE_TYPE,
            ZONE,
            Some("spot"),
            Some((2, 2)),
            Some("2999-02-03T04:05:06Z"),
        ),
        instance_item(
            "i-made-up-foreign",
            "other-01",
            RUNNING,
            INSTANCE_TYPE,
            ZONE,
            None,
            None,
            None,
        ),
        instance_item(
            INSTANCE_ID_TWO,
            "yd-02",
            STOPPING,
            INSTANCE_TYPE,
            SECOND_ZONE,
            None,
            None,
            None,
        ),
    ];
    let server: TestServer = ordinary_server(&["us-east-1", SECOND_REGION], items);
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-several-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    write_machine_record(&sandbox, MACHINE_NAME, INSTANCE_ID_ONE, Some(MEMORY_GIB));
    write_machine_record(&sandbox, "yd-02", "i-made-up-other", Some(MEMORY_GIB));
    write_provider_record(&sandbox, MACHINE_NAME, WORKTREE);
    let output: Output = check_both("several machines", &["list"], &sandbox, &server, &[]);
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    assert!(
        stdout.contains(format!("{VCPUS} vCPUs").as_str()),
        "the row must print the vCPU count: {stdout:?}"
    );
    assert!(
        stdout.contains(format!("{MEMORY_GIB} GiB").as_str()),
        "the row must print the record's memory: {stdout:?}"
    );
    assert!(
        stdout.contains(format!("made in {WORKTREE}").as_str()),
        "the row must print the record's worktree: {stdout:?}"
    );
}

/// A repeated next-page token becomes today's incomplete-listing failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a repeated page token', () => { ... });
/// ```
#[test]
fn refuses_a_repeated_next_page_token() {
    let server: TestServer = start_server(|request| {
        if request.body.contains("Action=DescribeRegions") {
            return answer(200, regions_xml(&["us-east-1"]));
        }
        return answer(200, instances_xml(&[], Some("same-page")));
    });
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-repeat-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    let output: Output = check_both("a repeated page token", &["list"], &sandbox, &server, &[]);
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("VM listing incomplete"),
        "the failure must keep today's incomplete-listing words: {stderr:?}"
    );
}

/// Two pages print every machine in page order and send the next token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('follows nextToken to the second page', () => { checkBoth('two pages', ['list'], sandbox, server); });
/// ```
#[test]
fn answers_two_pages() {
    let server: TestServer = start_server(|request| {
        if request.body.contains("Action=DescribeRegions") {
            return answer(200, regions_xml(&["us-east-1"]));
        }
        if request.body.contains("NextToken=second-page") {
            return answer(
                200,
                instances_xml(
                    &[instance_item(
                        INSTANCE_ID_TWO,
                        "yd-02",
                        RUNNING,
                        INSTANCE_TYPE,
                        ZONE,
                        None,
                        None,
                        None,
                    )],
                    None,
                ),
            );
        }
        return answer(
            200,
            instances_xml(
                &[instance_item(
                    INSTANCE_ID_ONE,
                    MACHINE_NAME,
                    RUNNING,
                    INSTANCE_TYPE,
                    ZONE,
                    None,
                    None,
                    None,
                )],
                Some("second-page"),
            ),
        );
    });
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-pages-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    let _ = check_both("two pages", &["list"], &sandbox, &server, &[]);
    let recorded = server
        .requests
        .lock()
        .unwrap_or_else(|error| return error.into_inner());
    assert!(
        recorded
            .iter()
            .any(|request| return request.body.contains("NextToken=second-page")),
        "the listing must ask the second page with its token"
    );
}

/// A foreign machine is dropped and the ls alias,
/// prefix filter and empty prefix match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers ls, filters by prefix and refuses an empty prefix', () => { ... });
/// ```
#[test]
fn answers_the_ls_alias_and_prefix_filter() {
    let items: Vec<String> = vec![
        instance_item(
            INSTANCE_ID_ONE,
            MACHINE_NAME,
            RUNNING,
            INSTANCE_TYPE,
            ZONE,
            None,
            None,
            None,
        ),
        instance_item(
            INSTANCE_ID_TWO,
            "ze-02",
            RUNNING,
            INSTANCE_TYPE,
            ZONE,
            None,
            None,
            None,
        ),
    ];
    let server: TestServer = ordinary_server(&["us-east-1"], items);
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-prefix-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    let _ = check_both("the ls alias", &["ls"], &sandbox, &server, &[]);
    let _ = check_both(
        "a prefix filter",
        &["list", "--prefix", "yd-"],
        &sandbox,
        &server,
        &[],
    );
    let _ = check_both(
        "an empty prefix",
        &["list", "--prefix", ""],
        &sandbox,
        &server,
        &[],
    );
}

/// A refused listing keeps today's words,
/// masks identifiers and exits one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a refused request with identifiers masked', () => { checkBoth('a refused request', ['list'], sandbox, server); });
/// ```
#[test]
fn answers_a_refused_request_with_masked_identifiers() {
    let account: String = made_up_account();
    let arn: String = format!("arn:aws:iam::{account}:role/made-up");
    let message: String = format!("The group for {account} with {arn} already exists");
    let server: TestServer = start_server(move |request| {
        if request.body.contains("Action=DescribeRegions") {
            return answer(400, refusal_xml("InvalidGroup.Duplicate", message.as_str()));
        }
        return answer(200, instances_xml(&[], None));
    });
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-refused-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    let output: Output = check_both("a refused request", &["list"], &sandbox, &server, &[]);
    assert_eq!(output.status.code(), Some(1));
    let text: String = format!(
        "{}{}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(
        !text.contains(account.as_str()) && !text.contains("arn:aws"),
        "the answer must mask account numbers and ARNs: {text:?}"
    );
}

/// An ended sign-in refusal becomes today's sign-in sentence and exits one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports an ended sign-in with the login sentence', () => { ... });
/// ```
#[test]
fn answers_an_ended_sign_in() {
    let server: TestServer = start_server(|request| {
        if request.body.contains("Action=DescribeRegions") {
            return answer(
                400,
                refusal_xml("ExpiredToken", "The provided token has expired."),
            );
        }
        return answer(200, instances_xml(&[], None));
    });
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-endsignin-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    let output: Output = check_both("an ended sign-in", &["list"], &sandbox, &server, &[]);
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("the AWS sign-in has ended: type `aws sso login --profile mvm`"),
        "the answer must keep today's sign-in sentence: {stderr:?}"
    );
}

/// An unread region prints readable rows and today's incomplete summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints readable rows before the incomplete-listing error', () => { ... });
/// ```
#[test]
fn answers_an_incomplete_listing() {
    let server: TestServer = start_server(|request| {
        if request.body.contains("Action=DescribeRegions") {
            return answer(200, regions_xml(&["us-east-1", SECOND_REGION]));
        }
        if request.target.contains(SECOND_REGION) {
            return answer(400, refusal_xml("AuthFailure", "not allowed"));
        }
        return answer(
            200,
            instances_xml(
                &[instance_item(
                    INSTANCE_ID_ONE,
                    MACHINE_NAME,
                    RUNNING,
                    INSTANCE_TYPE,
                    ZONE,
                    None,
                    None,
                    None,
                )],
                None,
            ),
        );
    });
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-incomplete-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    let output: Output = check_both("an incomplete listing", &["list"], &sandbox, &server, &[]);
    assert_eq!(output.status.code(), Some(1));
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    assert!(
        stdout.contains(MACHINE_NAME),
        "the readable region's row must print: {stdout:?}"
    );
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("VM listing incomplete. Could not read AWS regions eu-west-1"),
        "the failure must keep today's incomplete summary: {stderr:?}"
    );
}

/// A hanging request ends at today's deadline sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends a hanging request at its deadline', () => { checkBoth('a request that never answers', ['list'], sandbox, server, shortDeadline); });
/// ```
#[test]
fn answers_a_request_that_never_answers() {
    let server: TestServer = start_server(|request| {
        if request.body.contains("Action=DescribeRegions") {
            return answer(200, regions_xml(&["us-east-1"]));
        }
        return Reply::Hang;
    });
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-hang-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    let output: Output = check_both(
        "a request that never answers",
        &["list"],
        &sandbox,
        &server,
        &[
            ("MVM_AWS_CALL_DEADLINE_MS", SHORT_DEADLINE_MS),
            ("MVM_FAKE_AWS_FALLBACK_HANG", "1"),
        ],
    );
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr
            .contains(format!("did not finish before its {SHORT_DEADLINE_MS}ms deadline").as_str()),
        "the failure must name the deadline: {stderr:?}"
    );
}

/// A 5xx answer is retried once and the second answer is printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('asks a read again after a 5xx', () => { ... });
/// ```
#[test]
fn retries_an_answer_that_asks_for_another_try() {
    let seen: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let seen_for_handler: Arc<AtomicUsize> = Arc::clone(&seen);
    let server: TestServer = start_server(move |request| {
        if request.body.contains("Action=DescribeRegions") {
            let before: usize = seen_for_handler.fetch_add(1, Ordering::SeqCst);
            if before == 0 {
                return answer(500, refusal_xml("InternalError", "try later"));
            }
            return answer(200, regions_xml(&["us-east-1"]));
        }
        return answer(200, instances_xml(&[], None));
    });
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-retry-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    let output: Output = check_both(
        "a retried answer",
        &["list"],
        &sandbox,
        &server,
        &[("MVM_AWS_RETRY_MS", SHORT_RETRY_MS)],
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(
        seen.load(Ordering::SeqCst) >= 2,
        "the stand-in must see the retry"
    );
}

/// A refused region in one of two regions leaves the other's rows readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('shows one region beside an unread region', () => { ... });
/// ```
#[test]
fn answers_one_region_beside_an_unread_region() {
    let server: TestServer = start_server(|request| {
        if request.body.contains("Action=DescribeRegions") {
            return answer(200, regions_xml(&["us-east-1", SECOND_REGION]));
        }
        if request.target.contains("eu-west-1") {
            return answer(400, refusal_xml("AuthFailure", "not allowed"));
        }
        return answer(
            200,
            instances_xml(
                &[instance_item(
                    INSTANCE_ID_ONE,
                    MACHINE_NAME,
                    RUNNING,
                    INSTANCE_TYPE,
                    ZONE,
                    None,
                    None,
                    None,
                )],
                None,
            ),
        );
    });
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-one-region-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    let output: Output = check_both(
        "one region beside an unread region",
        &["list"],
        &sandbox,
        &server,
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    assert!(
        stdout.contains(MACHINE_NAME),
        "the readable region's row must print: {stdout:?}"
    );
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("AWS regions eu-west-1"),
        "the summary must name the unread region: {stderr:?}"
    );
}

/// All enabled regions are asked side by side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('asks all regions together', () => { ... });
/// ```
#[test]
fn asks_regions_together() {
    let state = Arc::new(Mutex::new((0usize, false)));
    let changed = Arc::new(std::sync::Condvar::new());
    let state_for_handler = Arc::clone(&state);
    let changed_for_handler = Arc::clone(&changed);
    let server: TestServer = start_server(move |request| {
        if request.body.contains("Action=DescribeRegions") {
            return answer(200, regions_xml(&["us-east-1", SECOND_REGION]));
        }
        let mut held = state_for_handler
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        held.0 += 1;
        if held.0 >= 2 {
            held.1 = true;
            changed_for_handler.notify_all();
        }
        let deadline = Instant::now() + Duration::from_millis(HOLD_WAIT_MS);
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
            return answer(503, refusal_xml("ServiceUnavailable", "busy"));
        }
        return answer(200, instances_xml(&[], None));
    });
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-together-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    let _ = check_both(
        "regions asked together",
        &["list"],
        &sandbox,
        &server,
        &[
            ("MVM_AWS_RETRY_MS", SHORT_RETRY_MS),
            ("MVM_AWS_CALL_DEADLINE_MS", "2000"),
        ],
    );
}

/// Another request path never exceeds the direct line's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps no more than 24 requests in flight', () => { ... });
/// ```
#[test]
fn asks_regions_with_the_direct_line_bound() {
    let mut region_names: Vec<String> = Vec::new();
    for index in 0..30 {
        region_names.push(format!("us-made-up-{index:02}"));
    }
    let server: TestServer = start_server(move |request| {
        if request.body.contains("Action=DescribeRegions") {
            let regions: Vec<&str> = region_names.iter().map(String::as_str).collect();
            return answer(200, regions_xml(regions.as_slice()));
        }
        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(20) {
            thread::sleep(Duration::from_millis(5));
        }
        return answer(200, instances_xml(&[], None));
    });
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-bound-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    let _ = check_both("the direct line bound", &["list"], &sandbox, &server, &[]);
    let most: usize = server.most_active.load(Ordering::SeqCst);
    assert!(
        most <= 24 && most > 1,
        "the stand-in must see parallel requests within the bound: {most}"
    );
}

/// A missing or stale role credential hands the whole call over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over when the cached role credentials are stale', () => { ... });
/// ```
#[test]
fn hands_over_when_the_cached_credentials_are_stale() {
    let server: TestServer = ordinary_server(&["us-east-1"], Vec::new());
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-stale-");
    write_credentials(&sandbox, STALE_EXPIRATION);
    let _ = check_hand_over(
        "stale cached credentials",
        &["list"],
        &sandbox,
        &server,
        &[],
    );
}

/// One malformed local machine record hands the call over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over for a malformed machine record', () => { ... });
/// ```
#[test]
fn hands_over_when_a_machine_record_is_malformed() {
    let server: TestServer = ordinary_server(&["us-east-1"], Vec::new());
    let sandbox: Sandbox = make_sandbox("mvm-aws-list-badrecord-");
    write_credentials(&sandbox, FRESH_EXPIRATION);
    fs::write(
        sandbox
            .data_dir
            .join("machines")
            .join("broken.json")
            .as_path(),
        "not json",
    )
    .expect("the malformed record must be writable");
    let _ = check_hand_over(
        "a malformed machine record",
        &["list"],
        &sandbox,
        &server,
        &[],
    );
}
