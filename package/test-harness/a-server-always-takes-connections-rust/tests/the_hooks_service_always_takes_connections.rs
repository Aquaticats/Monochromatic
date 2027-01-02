//! What:
//!  The real standing hooks service answers a new hook in each of the six states the decision record names,
//!  checked through the shared test harness.
//! Why:
//!  A hook that hears nothing holds up a tool call of a session,
//!  so the service must always answer a new client or fall back on its own bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // aServerAlwaysTakesConnections({ start, connect, ... });
//! ```
#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

/// What:
///  The shared six-state server check and the types its caller fills in.
/// Why:
///  One check holds all six states,
///  so this test supplies only what only this service knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aServerAlwaysTakesConnections } from 'a-server-always-takes-connections';
/// ```
use a_server_always_takes_connections::{
    NO_OPEN_FILE_IS_LEFT,
    ServerAnswer,
    ServerConnection,
    ServerUnderCheck,
    a_server_always_takes_connections_with_observer,
};
/// What:
///  Constructing a null-terminated path for the `mkfifo` call.
/// Why:
///  The stress state needs a named pipe whose open blocks a judgment worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node API: `mkfifo` is a system call.
/// ```
use std::ffi::CString;
/// What:
///  Input and output failures.
/// Why:
///  Creating the state folders,
///  pipes and TCP connections can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io::{
    self,
    Write,
};
/// What:
///  TCP listener and stream types for the service's loopback port.
/// Why:
///  The service listens on a TCP port and not on a Unix socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection, createServer } from 'node:net';
/// ```
use std::net::{
    SocketAddr,
    TcpListener,
    TcpStream,
};
/// What:
///  Extracting raw bytes of a path for the pipe call.
/// Why:
///  `libc::mkfifo` takes a C string of the filesystem path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Buffer.from(path).toString('binary')
/// ```
use std::os::unix::ffi::OsStrExt;
/// What:
///  Owned filesystem paths.
/// Why:
///  Each state gets its own throwaway home,
///  runtime folder and bundle copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Constructing the service program start command.
/// Why:
///  The shared check starts a fresh real service process for each state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};
/// What:
///  Sharing mutable test state among the check's callbacks.
/// Why:
///  The check takes `Fn` callbacks,
///  and one started service's state is needed by the later connect and end callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: closures capture a shared mutable object.
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// What:
///  Time spans and instants for bounded waits and measurements.
/// Why:
///  Every wait in the callbacks has a deadline and every state's answer is timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  Path of the committed service bundle relative to this package's manifest.
/// Why:
///  The test must start the real service program,
///  not a copy of its source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUNDLE = join(repoRoot, 'package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/index.mjs');
/// ```
const SERVICE_BUNDLE_RELATIVE_PATH: &str =
    "../../claude-code-plugin/hooks-answered-by-one-service/bundle/node/index.mjs";
/// What:
///  Path of the hooks service's worker count declaration relative to this package's manifest.
/// Why:
///  The check asks how many clients the service serves at once,
///  and that number is the service's own default worker count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKER_COUNT_SOURCE = join(repoRoot, 'package/claude-code-plugin/hooks-answered-by-one-service/src/worker-pool-types.ts');
/// ```
const WORKER_COUNT_SOURCE_RELATIVE_PATH: &str =
    "../../claude-code-plugin/hooks-answered-by-one-service/src/worker-pool-types.ts";
/// What:
///  Path of the hook runtime's default deadline declaration relative to this package's manifest.
/// Why:
///  A stuck judgment answers at the service's own bound,
///  so the check's wait is derived from that declared value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOOK_DEADLINE_SOURCE = join(repoRoot, 'package/claude-code-plugin/source/src/runtime/handler-runtime.ts');
/// ```
const HOOK_DEADLINE_SOURCE_RELATIVE_PATH: &str =
    "../../claude-code-plugin/source/src/runtime/handler-runtime.ts";
/// What:
///  Name of the worker-count constant in its source file.
/// Why:
///  It is the service's own declaration of how many judgments it runs at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKER_COUNT_NAME = 'DEFAULT_WORKER_COUNT';
/// ```
const WORKER_COUNT_CONSTANT_NAME: &str = "DEFAULT_WORKER_COUNT";
/// What:
///  Name of the hook deadline constant in its source file.
/// Why:
///  It is the bound after which the service answers a judgement with its deadline fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOOK_DEADLINE_NAME = 'DEFAULT_HOOK_DEADLINE_MS';
/// ```
const HOOK_DEADLINE_CONSTANT_NAME: &str = "DEFAULT_HOOK_DEADLINE_MS";
/// What:
///  Extra time the check waits beyond the service's own hook deadline.
/// Why:
///  The service answers a stuck judgment at its deadline,
///  and the check needs room for the answer to travel after that timer fires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROOM_AFTER_THE_SERVICE_BOUND = 5_000;
/// ```
const ROOM_AFTER_THE_SERVICE_BOUND: Duration = Duration::from_secs(5);
/// What:
///  How long a retry waits between attempts while the service starts or ends.
/// Why:
///  Ten milliseconds keeps the test responsive without spinning the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RETRY_PAUSE = 10;
/// ```
const RETRY_PAUSE: Duration = Duration::from_millis(10);
/// What:
///  How long the stuck state waits after writing both pipe requests before the check probes.
/// Why:
///  The service waits for both workers to report ready before it listens,
///  and this pause lets both workers enter the blocking pipe open before the probe arrives;
///  a local probe on 2027-01-02 showed both worker threads waiting in `wait_for_partner` within this wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STUCK_WORK_PICKUP_WAIT = 1_000; // ms
/// ```
const STUCK_WORK_PICKUP_WAIT: Duration = Duration::from_secs(1);
/// What:
///  Number of states the decision record names.
/// Why:
///  The per-state observation lists are indexed by the order the check starts each state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIX_STATES = 6;
/// ```
const SIX_STATES: usize = 6;
/// What:
///  Why the no-open-file state is left out of this check.
/// Why:
///  Node's HTTP server closes the next client itself before any line of the service runs when no descriptor is left,
///  and the running service holds 48 open files under the unit's 65,536 open-file limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_OPEN_FILE_LEFT_OUT_REASON = "Node's HTTP server closes the next client itself before any line of the service runs when no descriptor is left, and the running service holds 48 open files under the unit's 65,536 open-file limit";
/// ```
const NO_OPEN_FILE_LEFT_OUT_REASON: &str = "Node's HTTP server closes the next client itself before any line of the service runs when no descriptor is left, and the running service holds 48 open files under the unit's 65,536 open-file limit";

/// What:
///  What a new client met on its most recent connection in one state.
///  Its siblings are the seen answer,
///  closed door and silence cases below.
/// Why:
///  The test reports what a hook heard in each state,
///  not only whether the check passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Heard = { kind: 'word'; line: string } | { kind: 'closed' } | { kind: 'silent' } | { kind: 'refused'; message: string };
/// ```
#[derive(Clone, Debug)]
enum Heard {
    /// The server sent bytes;
    /// the first line of the response is kept.
    Word(String),
    /// The connection was taken and closed without a byte.
    Closed,
    /// The read waited until its timeout without a byte.
    Silent,
    /// A connect failed before the server took the connection.
    ConnectFailed(String),
}

/// What:
///  The mutable state shared by one test's callbacks.
/// Why:
///  The check's callbacks are separate closures over one running service's files and observations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckState = { nextState: number; currentState: number; ... };
/// ```
struct CheckState {
    /// Index of the next state the check starts.
    next_state: usize,
    /// Index of the state whose service is running now.
    current_state: usize,
    /// Source bundle path copied for each started service.
    source_bundle: PathBuf,
    /// Root folder under the test's runtime directory for all state folders.
    runtime_root: PathBuf,
    /// What a new client met last in each state.
    heard: Vec<Option<Heard>>,
    /// How long the ending state took to close its door after the bundle was replaced.
    ending_door_closed_after: Vec<Option<Duration>>,
}

/// What:
///  Reads one numeric constant declaration from a TypeScript source file.
/// Why:
///  The test derives the service's own worker count and hook deadline from its producer source
///  instead of typing those limits as numbers here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numericConstantOf(file: string, name: string): number {
///   const line = readFileSync(file, 'utf8').split('\n').find((one) => one.startsWith(`const ${name} = `));
///   return Number(line.split('=')[1].replaceAll('_', '').replace(';', ''));
/// }
/// ```
fn numeric_constant_of(
    file: &Path,
    name: &str,
) -> u64 {
    // What: the source text of the declaration's file.
    // Why:  the constant is parsed from its producer,
    //       so a changed bound reaches this test without a second literal here.
    let source: String = std::fs::read_to_string(file).unwrap_or_else(|error| {
        panic!(
            "could not read the constant source {}: {error}",
            file.display()
        )
    });
    // What: prefix before the constant's numeric text.
    // Why:  only the exact declaration line names the value this test takes.
    let prefix: String = format!("const {name} = ");
    // What: the declaration line holding the value.
    // Why:  other lines may mention the name without declaring it.
    let line: &str = source
        .lines()
        .find(|one| return one.trim_start().starts_with(prefix.as_str()))
        .unwrap_or_else(|| panic!("no {name} declaration in {}", file.display()));
    // What: numeric text after the equals sign, with underscores and semicolon removed.
    // Why:  TypeScript numeric separators are not accepted by Rust's integer parser.
    let value_text: String = line
        .trim()
        .strip_prefix("const ")
        .and_then(|rest| return rest.split_once('=').map(|(_name, value)| return value))
        .unwrap_or_else(|| panic!("cannot parse {name} declaration in {}", file.display()))
        .trim()
        .trim_end_matches(';')
        .replace('_', "");
    return value_text.parse::<u64>().unwrap_or_else(|error| {
        panic!("cannot read {name} value in {}: {error}", file.display());
    });
}

/// What:
///  Builds one JSON PreToolUse event for the service.
/// Why:
///  A new hook sends the same event in every state,
///  and the stuck state changes only its command to a script path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function eventJson(command: string): string { return JSON.stringify({ ... }); }
/// ```
fn event_json(command: &str) -> String {
    return format!(
        "{{\"hook_event_name\":\"PreToolUse\",\"session_id\":\"state-probe\",\"transcript_path\":\"\",\"cwd\":\"/\",\"permission_mode\":\"default\",\"tool_name\":\"Bash\",\"tool_input\":{{\"command\":\"{command}\"}},\"tool_use_id\":\"toolu_state_probe\"}}"
    );
}

/// What:
///  Builds one HTTP POST request to the guardrail endpoint.
/// Why:
///  The service answers an HTTP hook only when the request is complete and its Host matches its port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function postRequest(port: number, body: string): Buffer { ... }
/// ```
fn post_request(
    port: u16,
    body: &str,
) -> Vec<u8> {
    // What: the request body bytes.
    // Why:  Content-Length must count bytes, not characters.
    let body_bytes: &[u8] = body.as_bytes();
    // What: the complete HTTP request text and body.
    // Why:  the shared check writes these bytes as the new client's first words.
    let head: String = format!(
        "POST /guardrail HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body_bytes.len()
    );
    let mut request: Vec<u8> = head.into_bytes();
    request.extend_from_slice(body_bytes);
    return request;
}

/// What:
///  Makes one named pipe path for a blocking judgment request.
/// Why:
///  Opening this pipe for reading blocks a worker,
///  which puts all the service's work into the stuck state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeFifo(path: string): void { execFileSync('mkfifo', [path]); }
/// ```
fn make_fifo(path: &Path) -> io::Result<()> {
    // What: the path as a C string for the system call.
    // Why:  `mkfifo` takes a null-terminated C path.
    let path_c: CString = CString::new(path.as_os_str().as_bytes())
        .map_err(|_error| return io::Error::other("the FIFO path holds a null byte"))?;
    // SAFETY: `path_c` is a valid null-terminated path and the call only creates that path.
    let result: libc::c_int = unsafe { libc::mkfifo(path_c.as_ptr(), 0o600) };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    return Ok(());
}

/// What:
///  Connects to the service's loopback address before a deadline,
///  retrying a refused connection.
/// Why:
///  A fresh state's service may still be starting when the stuck setup writes its pipe requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectUntilOpen(address: SocketAddr, deadline: Instant): io::Result<TcpStream>
/// ```
fn connect_until_open(
    address: &SocketAddr,
    deadline: Instant,
) -> io::Result<TcpStream> {
    loop {
        // What: time left before the service must be listening.
        // Why:  each connect and retry pause stays within the state's bound.
        let remaining: Duration = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the service did not listen before the bound",
            ));
        }
        match TcpStream::connect_timeout(address, remaining) {
            Ok(stream) => return Ok(stream),
            Err(_error) if Instant::now() < deadline => {
                // What: time left before the bound.
                // Why:  the pause is short enough to retry many times before it runs out.
                let left: Duration = deadline.saturating_duration_since(Instant::now());
                std::thread::sleep(left.min(RETRY_PAUSE));
            }
            Err(error) => return Err(error),
        }
    }
}

/// What:
///  The result of one probe for one state,
///  as the shared check reports it.
/// Why:
///  The test prints every state's timing and failure beside what the hook heard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ObservedState = { state: string; outcome: Result<Duration, string> };
/// ```
type ObservedOutcome = Result<Duration, String>;

/// What:
///  Turns one state's observations into a plain line a reader can check.
/// Why:
///  The test's failure message and the server page name what a new hook heard and after how long in each state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeState(index: number, state: string, outcome: Result<number, string>, heard: Heard | undefined): string
/// ```
fn describe_state(
    index: usize,
    state: &str,
    outcome: &ObservedOutcome,
    heard: Option<&Heard>,
) -> String {
    // What: what the new client heard in this state.
    // Why:  the report must say whether the hook got a word, a refusal or silence.
    let heard_text: String = match heard {
        Some(Heard::Word(line)) => format!("heard {line:?}"),
        Some(Heard::Closed) => String::from("the connection was closed without a word"),
        Some(Heard::Silent) => String::from("the connection stayed silent until its read bound"),
        Some(Heard::ConnectFailed(message)) => format!("the connection was refused: {message}"),
        None => String::from("the check did not record an answer"),
    };
    // What: whether the state passed or how long its wait ran.
    // Why:  a passing state's duration is the time until the answer, and a failing state names the bound reached.
    let outcome_text: String = match outcome {
        Ok(waited) => format!("answered after {waited:?}"),
        Err(reason) => format!("failed: {reason}"),
    };
    return format!("{index}: {state}: {heard_text}; {outcome_text}");
}

/// What:
///  Runs the shared six-state check against the real hooks service in its own throwaway home and socket.
/// Why:
///  One real run shows what a new hook hears in each state and after how long,
///  and names any state where the service stopped taking connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the hooks service takes a new hook in every state', () => { ... });
/// ```
#[test]
fn the_hooks_service_takes_a_new_hook_in_every_state() {
    // What: this package's manifest folder.
    // Why:  the service bundle and its source constants are named relative to the checkout.
    let manifest_dir: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // What: the committed real service program.
    // Why:  the shared check must start the program users run.
    let source_bundle: PathBuf = manifest_dir.join(SERVICE_BUNDLE_RELATIVE_PATH);
    if !source_bundle.is_file() {
        panic!("the service bundle is missing: {}", source_bundle.display());
    }
    // What: worker count the service declares.
    // Why:  the check opens as many silent clients as the service serves at once.
    let serves_at_once: usize = usize::try_from(numeric_constant_of(
        manifest_dir
            .join(WORKER_COUNT_SOURCE_RELATIVE_PATH)
            .as_path(),
        WORKER_COUNT_CONSTANT_NAME,
    ))
    .expect("the worker count fits in usize");
    // What: the service's own deadline for one judgment.
    // Why:  a stuck judgment answers at this bound, so the check waits past it for the fallback answer.
    let hook_deadline_ms: u64 = numeric_constant_of(
        manifest_dir
            .join(HOOK_DEADLINE_SOURCE_RELATIVE_PATH)
            .as_path(),
        HOOK_DEADLINE_CONSTANT_NAME,
    );
    // What: the bound the shared check gives each state.
    // Why:  the service's stuck state answers at its own switch-to-fallback deadline,
    //       and the check needs a little room to receive that answer.
    let check_bound: Duration =
        Duration::from_millis(hook_deadline_ms) + ROOM_AFTER_THE_SERVICE_BOUND;
    // What: the node interpreter on this test's search path.
    // Why:  the service is a Node program.
    let node: PathBuf = monochromatic_empty_home::node_on_path();
    // What: a free loopback port this test keeps for the six sequential service starts.
    // Why:  the request's Host header must name the service's port,
    //       and the shared check's first words stand before any single state starts.
    let port: u16 = {
        let probe_listener: TcpListener =
            TcpListener::bind(("127.0.0.1", 0)).expect("the test takes one free loopback port");
        let port: u16 = probe_listener
            .local_addr()
            .expect("the test listener has a local address")
            .port();
        drop(probe_listener);
        port
    };
    // What: address of the service's loopback listener.
    // Why:  the connect callback and the end wait reach the same address.
    let address: SocketAddr = SocketAddr::from(([127, 0, 0, 1], port));
    // What: the hook request every state's new client sends first.
    // Why:  a hook sends this exact HTTP envelope to the service's guardrail endpoint.
    let first_words: Vec<u8> = post_request(port, event_json("ls -la").as_str());
    // What: root folder for each state's throwaway home, runtime folder and bundle copy.
    // Why:  the test must not touch the account's home or the running service's own units.
    let runtime_root: PathBuf = std::env::var_os("XDG_RUNTIME_DIR")
        .expect("the test binary has its own runtime folder")
        .into();
    // What: shared mutable state between the check's callbacks.
    // Why:  the shared check calls separate closures that must agree on the currently running state.
    let state: Arc<Mutex<CheckState>> = Arc::new(Mutex::new(CheckState {
        next_state: 0,
        current_state: 0,
        source_bundle,
        runtime_root,
        heard: vec![None; SIX_STATES],
        ending_door_closed_after: vec![None; SIX_STATES],
    }));
    // What: the per-state start closure.
    // Why:  each state starts a fresh real service in a private home with a private copy of its rubble file.
    let start_state: Arc<Mutex<CheckState>> = Arc::clone(&state);
    let start_node: PathBuf = node.clone();
    let start = move || -> Command {
        let mut locked: std::sync::MutexGuard<'_, CheckState> = start_state
            .lock()
            .expect("the check state lock is not poisoned");
        let index: usize = locked.next_state;
        locked.next_state += 1;
        locked.current_state = index;
        let state_dir: PathBuf = locked
            .runtime_root
            .join(format!("hooks-service-state-{index}"));
        let home_dir: PathBuf = state_dir.join("home");
        let runtime_dir: PathBuf = state_dir.join("runtime");
        std::fs::create_dir_all(home_dir.as_path()).expect("the state home folder is made");
        std::fs::create_dir_all(runtime_dir.as_path()).expect("the state runtime folder is made");
        let bundle_copy: PathBuf = state_dir.join("runner.mjs");
        std::fs::copy(locked.source_bundle.as_path(), bundle_copy.as_path())
            .expect("the state gets its own copy of the service bundle");
        let mut command: Command = Command::new(&start_node);
        command
            .arg(&bundle_copy)
            .args(["--port", port.to_string().as_str()])
            .env_clear()
            .env("PATH", std::env::var_os("PATH").expect("PATH is set"))
            .env("HOME", &home_dir)
            .env("XDG_RUNTIME_DIR", &runtime_dir)
            .env("MONOCHROMATIC_LOG_FILE", "off")
            .env("MONOCHROMATIC_LOG_CONSOLE", "stderr")
            .env("LANG", "C.UTF-8")
            .env("NO_COLOR", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit());
        return command;
    };
    // What: the per-state connect closure.
    // Why:  the shared check's new client reaches the service's loopback port with a bounded connect.
    let connect_state: Arc<Mutex<CheckState>> = Arc::clone(&state);
    let connect = move |time_left: Duration| -> io::Result<Box<dyn ServerConnection>> {
        match TcpStream::connect_timeout(&address, time_left) {
            Ok(stream) => return Ok(Box::new(stream) as Box<dyn ServerConnection>),
            Err(error) => {
                let mut locked: std::sync::MutexGuard<'_, CheckState> = connect_state
                    .lock()
                    .expect("the check state lock is not poisoned");
                let index: usize = locked.current_state;
                locked.heard[index] =
                    Some(Heard::ConnectFailed(format!("{:?}: {error}", error.kind())));
                return Err(error);
            }
        }
    };
    // What: the closure that reads what the server said to the new client.
    // Why:  it tells the shared check whether a word arrived and records the first response line for the report.
    let said_state: Arc<Mutex<CheckState>> = Arc::clone(&state);
    let said_something = move |connection: &mut dyn ServerConnection| -> ServerAnswer {
        let mut buffer: [u8; 512] = [0; 512];
        let result: io::Result<usize> = connection.read(&mut buffer);
        let mut locked: std::sync::MutexGuard<'_, CheckState> = said_state
            .lock()
            .expect("the check state lock is not poisoned");
        let index: usize = locked.current_state;
        return match result {
            Ok(0) => {
                locked.heard[index] = Some(Heard::Closed);
                ServerAnswer::ClosedWithoutWord
            }
            Ok(count) => {
                let text: String = String::from_utf8_lossy(&buffer[..count])
                    .lines()
                    .next()
                    .unwrap_or("")
                    .to_owned();
                locked.heard[index] = Some(Heard::Word(text));
                ServerAnswer::SaidSomething
            }
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::ConnectionReset | io::ErrorKind::BrokenPipe
                ) =>
            {
                locked.heard[index] = Some(Heard::Closed);
                ServerAnswer::ClosedWithoutWord
            }
            Err(_) => {
                locked.heard[index] = Some(Heard::Silent);
                ServerAnswer::SaidNothing
            }
        };
    };
    // What: the closure that occupies both judgment workers with a pipe read that never finishes.
    // Why:  the all-work-stuck state must have every worker busy before the new client is probed.
    let stick_state: Arc<Mutex<CheckState>> = Arc::clone(&state);
    let make_work_stick = move |time_left: Duration| -> io::Result<Box<dyn std::any::Any>> {
        let index: usize = {
            let locked: std::sync::MutexGuard<'_, CheckState> = stick_state
                .lock()
                .expect("the check state lock is not poisoned");
            locked.current_state
        };
        let state_dir: PathBuf = stick_state
            .lock()
            .expect("the check state lock is not poisoned")
            .runtime_root
            .join(format!("hooks-service-state-{index}"));
        let deadline: Instant = Instant::now() + time_left;
        let mut connections: Vec<TcpStream> = Vec::new();
        for number in 0..serves_at_once {
            let fifo: PathBuf = state_dir.join(format!("stuck-{number}.fifo"));
            make_fifo(fifo.as_path())?;
            let command: String = format!("bash {}", fifo.display());
            let request: Vec<u8> = post_request(port, event_json(command.as_str()).as_str());
            let mut stream: TcpStream = connect_until_open(&address, deadline)?;
            stream.set_write_timeout(Some(deadline.saturating_duration_since(Instant::now())))?;
            stream.write_all(&request)?;
            connections.push(stream);
        }
        std::thread::sleep(
            STUCK_WORK_PICKUP_WAIT.min(deadline.saturating_duration_since(Instant::now())),
        );
        return Ok(Box::new(connections) as Box<dyn std::any::Any>);
    };
    // What: the closure that replaces the runner file copy and waits until the service closes its door.
    // Why:
    //  the ending state is reached once the service has begun retiring and no longer accepts a new client.
    let end_state: Arc<Mutex<CheckState>> = Arc::clone(&state);
    let ask_to_end = move |time_left: Duration| -> io::Result<()> {
        let deadline: Instant = Instant::now() + time_left;
        let (index, state_dir, source_bundle_path): (usize, PathBuf, PathBuf) = {
            let locked: std::sync::MutexGuard<'_, CheckState> = end_state
                .lock()
                .expect("the check state lock is not poisoned");
            (
                locked.current_state,
                locked
                    .runtime_root
                    .join(format!("hooks-service-state-{}", locked.current_state)),
                locked.source_bundle.clone(),
            )
        };
        let bundle_copy: PathBuf = state_dir.join("runner.mjs");
        let replacement: PathBuf = state_dir.join("runner-replacement.mjs");
        std::fs::copy(source_bundle_path.as_path(), replacement.as_path())?;
        std::fs::rename(replacement.as_path(), bundle_copy.as_path())?;
        let closed_started: Instant = Instant::now();
        loop {
            match TcpStream::connect_timeout(
                &address,
                deadline.saturating_duration_since(Instant::now()),
            ) {
                Ok(stream) => {
                    drop(stream);
                    if Instant::now() >= deadline {
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            "the service kept taking connections after its runner file was replaced",
                        ));
                    }
                    std::thread::sleep(RETRY_PAUSE);
                }
                Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => {
                    let mut locked: std::sync::MutexGuard<'_, CheckState> = end_state
                        .lock()
                        .expect("the check state lock is not poisoned");
                    locked.ending_door_closed_after[index] = Some(closed_started.elapsed());
                    return Ok(());
                }
                Err(error) => {
                    if Instant::now() >= deadline {
                        return Err(error);
                    }
                    std::thread::sleep(RETRY_PAUSE);
                }
            }
        }
    };
    let server = ServerUnderCheck {
        start: &start,
        connect: &connect,
        first_words: first_words.as_slice(),
        said_something: &said_something,
        make_work_stick: &make_work_stick,
        ask_to_end: &ask_to_end,
        serves_at_once,
        bound: Some(check_bound),
        left_out_states: &[(NO_OPEN_FILE_IS_LEFT, NO_OPEN_FILE_LEFT_OUT_REASON)],
    };
    // What: outcomes of every state the shared check ran.
    // Why:  the test's report names every checked state's answer and time, whether green or red.
    let mut outcomes: Vec<(&'static str, ObservedOutcome)> = Vec::new();
    let mut observe = |state_name: &'static str, outcome: &ObservedOutcome| {
        outcomes.push((state_name, outcome.clone()));
    };
    let result: Result<(), String> =
        a_server_always_takes_connections_with_observer(server, &mut observe)
            .map_err(|error| return error.to_string());
    let locked: std::sync::MutexGuard<'_, CheckState> =
        state.lock().expect("the check state lock is not poisoned");
    let mut report: String = String::from("what a new hook heard in each checked state:");
    for (index, (state_name, outcome)) in outcomes.iter().enumerate() {
        report.push_str("\n  ");
        report.push_str(
            describe_state(index, state_name, outcome, locked.heard[index].as_ref()).as_str(),
        );
        if let Some(waited) = locked.ending_door_closed_after[index] {
            report.push_str(&format!(
                " (the door was already closed {waited:?} after the runner file was replaced)"
            ));
        }
    }
    report.push_str(&format!(
        "\n  left out {NO_OPEN_FILE_IS_LEFT:?}: {NO_OPEN_FILE_LEFT_OUT_REASON}"
    ));
    println!("{report}");
    if let Err(error) = result {
        panic!(
            "the hooks service stopped taking connections in at least one state:\n{error}\n\n{report}"
        );
    }
}
