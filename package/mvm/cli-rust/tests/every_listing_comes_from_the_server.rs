//! What:
//!     Runs every listing the Rust program answers itself with and without `MVM_SERVER=1`,
//!     walking the program's own provider list,
//!     and checks the answers match byte for byte and that the server answered each one.
//! Why:
//!     With `MVM_SERVER=1` every provider's `list` must come from the account's server,
//!     not from the client process,
//!     while a listing the client hands to TypeScript stays handed over by the client.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const backend of BACKEND_WORDS) for (const args of [['list'], ['list', '--prefix', 'mq-']]) expectSameAnswerThroughServer(backend, args);
//! ```

// What: `#![cfg(target_os = "linux")]` builds this test binary only on Linux.
// Why:  the test reads `/proc` to see which process opened the provider connection and started a stand-in.
#![cfg(target_os = "linux")]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Creates the made-up account number of the AWS credentials.
#[path = "writing_an_aws_stand_in/mod.rs"]
mod writing_an_aws_stand_in;

/// Holds the local HTTP stand-in for Google Cloud and Amazon.
#[path = "every_listing_comes_from_the_server/http_stand_in.rs"]
mod http_stand_in;

/// Builds one stand-in world for each provider.
#[path = "every_listing_comes_from_the_server/provider_worlds.rs"]
mod provider_worlds;

/// Import the helper that turns the logger's file sink off on one command.
use file_sink_off::with_file_sink_off;

/// Import the provider world builder and its proof kind.
use provider_worlds::{
    Proof,
    ProviderWorld,
    make_world,
};

/// Import the connection library's address builder and connect call.
/// What:
///     `address_for` names the account's server address and `connect` reaches it within a bound.
///     Their sibling `Connection` is one conversation with the server.
/// Why:
///     The test starts the server itself and waits until it accepts connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addressFor, connect } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::{
    address_for,
    connect,
};

/// Import the filesystem calls that build output files and read the parent log.
use std::fs;

/// Import the owned path and owned text types.
/// What:
///     `PathBuf` owns a filesystem path and `String` owns UTF-8 text.
///     Their siblings `Path` and `&str` borrow those values.
/// Why:
///     Output file paths and read answer bytes are kept while the test compares them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the process builder,
/// child handle,
/// standard stream kinds and exit status.
/// What:
///     `Command` builds one program start,
///     `Child` is a started program,
///     `Stdio` wires its streams and `ExitStatus` holds its ending.
///     Their sibling `Output` holds both streams' bytes when they are pipes.
/// Why:
///     The client and server are started with output and error files and bounded waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess, type ExitStatus } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Import the atomic counter and ordering used for unique file names and flags.
/// What:
///     `AtomicUsize` gives each run its own output file number;
///     `Ordering::SeqCst` orders reads and writes of the shared flags.
///     Their sibling `Mutex` guards a whole value.
/// Why:
///     Each client run writes its own output and error files in the world's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextRun = 0;
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// Import the thread sleep and clock span types.
/// What:
///     `thread::sleep` pauses a polling loop and `Duration` is a length of time.
///     Their sibling `Instant` is a moment on the monotonic clock.
/// Why:
///     Waits for the server,
/// a client process and its closing files are all bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout and Date.now().
/// ```
use std::thread;
use std::time::{
    Duration,
    Instant,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// Environment variable that switches the server on.
const SERVER_SWITCH_ENV: &str = "MVM_SERVER";

/// Test-only environment variable that shortens the server's idle time.
const SERVER_IDLE_MS_ENV: &str = "MVM_TEST_SERVER_IDLE_MS";

/// Test-only environment variable that shortens the client's wait for the server.
const SERVER_WAIT_MS_ENV: &str = "MVM_TEST_SERVER_WAIT_MS";

/// Test-only environment variable that names the build the server and client compare.
const SERVER_BUILD_ID_ENV: &str = "MVM_TEST_SERVER_BUILD_ID";

/// The build identity both sides of one arm announce.
const SERVER_BUILD_ID: &str = "build-every-listing";

/// Longest one client run may take before the test ends it.
/// What:
///     `CLIENT_DEADLINE` is far above a listing over a local stand-in.
/// Why:
///     A broken server or stand-in must fail the case red instead of holding the suite.
const CLIENT_DEADLINE: Duration = Duration::from_secs(30);

/// Longest a leftover check waits for the server to close a client's files.
const CLOSE_DEADLINE: Duration = Duration::from_secs(5);

/// Next number handed to one client run's output files.
static NEXT_RUN: AtomicUsize = AtomicUsize::new(0);

/// One client run's status and the bytes it wrote to its files.
/// What:
///     `status` holds the exit code,
/// `stdout` and `stderr` hold the file bytes.
///     Their sibling is `Output`,
/// which reads pipes instead of files.
/// Why:
///     The test compares the answer with and without the server byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClientAnswer = { status: number | null; stdout: Uint8Array; stderr: Uint8Array };
/// ```
struct ClientAnswer {
    status: Option<i32>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

/// One client run's answer and the counts its server arm made.
/// What:
///     `answer` is the client's output,
/// `failure` names why the server proof failed,
///     and `programs` and `connections` are the provider work the arm counted.
///     Their sibling is `ClientAnswer` for the arm without a server.
/// Why:
///     One check reports both the byte comparison and whether the server really answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerArm = { answer: ClientAnswer; failure?: string; programs: number; connections: number };
/// ```
struct ServerArm {
    answer: ClientAnswer,
    failure: Option<String>,
    programs: usize,
    connections: usize,
}

/// What the run counters of one world read.
/// What:
///     `programs` counts stand-in parent log lines and `connections` counts accepted HTTP connections.
///     Their sibling is each provider's own stand-in command or HTTP stand-in.
/// Why:
///     The report states the listing's cost in programs started and connections made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkCount = { programs: number; connections: number };
/// ```
fn program_work(world: &ProviderWorld) -> (usize, usize) {
    if let Proof::ParentLog {
        log,
    } = &world.proof
    {
        let text: String = fs::read_to_string(log.as_path()).unwrap_or_default();
        let programs: usize = text.lines().filter(|line| return !line.is_empty()).count();
        return (programs, 0);
    }
    let http = world
        .http
        .as_ref()
        .expect("an HTTP world must hold its stand-in");
    return (0, http.connections.load(Ordering::SeqCst));
}

/// Build the command that runs the built program for one listing.
/// What:
///     `program_command` clears the inherited environment,
///     copies the world's entries and any extra entries,
///     and adds `--backend <backend>` and the listing words.
///     Its sibling is the server start,
/// which gets the same base environment.
/// Why:
///     Each world's home,
/// runtime folder,
/// stand-in and provider variables reach the program unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (world, backend, args, extraEnv) => spawn(BIN, ['--backend', backend, ...args], { env: { ...world.env, ...extraEnv } });
/// ```
fn program_command(
    world: &ProviderWorld,
    backend: &str,
    args: &[&str],
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command: Command = Command::new(BIN);
    command.args(["--backend", backend]);
    command.args(args);
    command.env_clear();
    for (name, value) in world.env.iter() {
        command.env(name, value);
    }
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return with_file_sink_off(command);
}

/// Start one `mvm` server in a world's runtime folder and wait until it accepts.
/// What:
///     `start_server` starts the built program with `--internal-mvm-server` in the background,
///     with the world's environment and the test build identity,
///     and waits within its bound for the server address to accept.
///     Its sibling `answer_on_server` is the client door that finds this server.
/// Why:
///     The test knows the server's process number and can inspect its children and open files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startServer(world) { const child = spawn(BIN, ['--internal-mvm-server'], { env: world.env }); waitConnect(addressFor('mvm', world.runtime)); return child; }
/// ```
fn start_server(world: &ProviderWorld) -> Child {
    let mut command: Command = Command::new(BIN);
    command.arg("--internal-mvm-server");
    command.env_clear();
    for (name, value) in world.env.iter() {
        command.env(name, value);
    }
    command.env(SERVER_IDLE_MS_ENV, "10000");
    command.env(SERVER_BUILD_ID_ENV, SERVER_BUILD_ID);
    command.current_dir("/");
    command.stdout(Stdio::null());
    command.stderr(Stdio::null());
    let mut child: Child = with_file_sink_off(command)
        .spawn()
        .expect("the server must start");
    let address =
        address_for("mvm", world.runtime.as_path()).expect("the server address must be built");
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if connect(&address, Duration::from_millis(100)).is_ok() {
            return child;
        }
        if child
            .try_wait()
            .expect("the server state must be readable")
            .is_some()
        {
            panic!("the server ended before it accepted a connection");
        }
        thread::sleep(Duration::from_millis(20));
    }
    let _ = child.kill();
    let _ = child.wait();
    panic!("the server must accept a connection before the deadline");
}

/// Run one client and wait for its exit within the bound.
/// What:
///     `wait_for_exit` calls `live` between looks,
///     answers the exit status when the child ends,
///     and kills and reports the child that outstays the deadline.
///     Its sibling is `run_client_answer`,
/// which adds the output files and reads them.
/// Why:
///     A client that hangs must fail the case instead of holding the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForExit(child, deadline, live) { while (Date.now() < deadline) { live(); if (child.exitCode !== null) return child.exitCode; sleep(5); } child.kill('SIGKILL'); throw new Error('client did not end'); }
/// ```
fn wait_for_exit(
    child: &mut Child,
    mut live: impl FnMut(),
) -> Result<Option<i32>, String> {
    let deadline: Instant = Instant::now() + CLIENT_DEADLINE;
    while Instant::now() < deadline {
        live();
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.code()),
            Ok(None) => {}
            Err(error) => return Err(format!("the client state could not be read: {error}")),
        }
        thread::sleep(Duration::from_millis(5));
    }
    let _ = child.kill();
    let _ = child.wait();
    return Err(String::from("the client did not end within its deadline"));
}

/// Build the two output file paths of one run and start the client with them.
/// What:
///     `spawn_client` numbers one pair of files inside `world`'s root,
///     creates them and starts `command` with them as standard output and error.
///     Its sibling is `read_answer`,
/// which reads the files after the client ends.
/// Why:
///     The test reads answer bytes and checks later that the server kept neither file open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnClient(world, command) { const n = nextRun++; const out = open(join(root, `out-${n}`), 'w'); const err = open(...); return { child: spawn(command, { stdio: ['ignore', out, err] }), out, err }; }
/// ```
fn spawn_client(
    world: &ProviderWorld,
    mut command: Command,
) -> (Child, PathBuf, PathBuf) {
    let number: usize = NEXT_RUN.fetch_add(1, Ordering::SeqCst);
    let out_path: PathBuf = world.root_path().join(format!("client-out-{number}"));
    let err_path: PathBuf = world.root_path().join(format!("client-err-{number}"));
    let out_file =
        fs::File::create(out_path.as_path()).expect("the client output file must be creatable");
    let err_file =
        fs::File::create(err_path.as_path()).expect("the client error file must be creatable");
    command.stdout(Stdio::from(out_file));
    command.stderr(Stdio::from(err_file));
    let child: Child = command.spawn().expect("the client program must start");
    return (child, out_path, err_path);
}

/// Read one finished client run's status and output files.
/// What:
///     `read_answer` reads both files into owned byte lists and pairs them with the exit status.
///     Its sibling is `spawn_client`,
/// which made the files.
/// Why:
///     The comparison checks exact bytes and the exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readAnswer = (status, out, err) => ({ status, stdout: readFileSync(out), stderr: readFileSync(err) });
/// ```
fn read_answer(
    status: Option<i32>,
    out_path: &Path,
    err_path: &Path,
) -> Result<ClientAnswer, String> {
    let stdout: Vec<u8> = fs::read(out_path)
        .map_err(|error| return format!("the client output file could not be read: {error}"))?;
    let stderr: Vec<u8> = fs::read(err_path)
        .map_err(|error| return format!("the client error file could not be read: {error}"))?;
    return Ok(ClientAnswer {
        status,
        stdout,
        stderr,
    });
}

/// Run one listing without the server switch.
/// What:
///     `run_without_server` starts the built program for the provider's listing
///     and answers its status and bytes.
///     Its sibling `run_through_server` adds the server switch and the proof checks.
/// Why:
///     The server arm must print exactly this answer byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runWithoutServer(world, backend, args) { const { child, out, err } = spawnClient(world, programCommand(world, backend, args, [])); const status = await waitForExit(child, () => {}); return readAnswer(status, out, err); }
/// ```
fn run_without_server(
    world: &ProviderWorld,
    backend: &str,
    args: &[&str],
) -> Result<ClientAnswer, String> {
    let (mut child, out_path, err_path): (Child, PathBuf, PathBuf) =
        spawn_client(world, program_command(world, backend, args, &[]));
    let status: Option<i32> = wait_for_exit(&mut child, || {})?;
    return read_answer(status, &out_path, &err_path);
}

/// Run one listing through the server and check the server answered it.
/// What:
///     `run_through_server` starts the client with `MVM_SERVER=1` and the test build identity,
///     holds the HTTP stand-in's first request while it checks the server's TCP connection,
///     checks the stand-in parent log for process providers,
///     and checks the server keeps no child or client output file after the answer.
///     Its sibling is `run_without_server`,
/// whose bytes must match.
/// Why:
///     A listing answered locally would print the same bytes,
///     so the proof must see the server's process or connection doing the provider work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runThroughServer(world, backend, args, serverPid) { ... }
/// ```
fn run_through_server(
    world: &ProviderWorld,
    backend: &str,
    args: &[&str],
    server_pid: u32,
) -> Result<ServerArm, String> {
    let (programs_before, connections_before): (usize, usize) = program_work(world);
    let mut proof_failure: Option<String> = None;
    if let Some(http) = world.http.as_ref() {
        http.arm_gate();
    }
    let extra_env: [(&str, &str); 4] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "10000"),
        (SERVER_WAIT_MS_ENV, "10000"),
        (SERVER_BUILD_ID_ENV, SERVER_BUILD_ID),
    ];
    let (mut child, out_path, err_path): (Child, PathBuf, PathBuf) =
        spawn_client(world, program_command(world, backend, args, &extra_env));
    let mut http_released: bool = false;
    let mut http_checked: bool = false;
    let status_result: Result<Option<i32>, String> = wait_for_exit(&mut child, || {
        if let Some(http) = world.http.as_ref()
            && !http_checked
            && http.arrived.load(Ordering::SeqCst)
        {
            http_checked = true;
            if !server_has_tcp_connection_to(server_pid, http.port) {
                proof_failure = Some(String::from(
                    "the server held no TCP connection to the provider stand-in, so the client answered the listing itself",
                ));
            }
            let _ = fs::write(http.release.as_path(), "release");
            http_released = true;
        }
    });
    if let Some(http) = world.http.as_ref()
        && !http_released
    {
        let _ = fs::write(http.release.as_path(), "release");
    }
    let status: Option<i32> = status_result?;
    let answer: ClientAnswer = read_answer(status, &out_path, &err_path)?;
    let (programs_after, connections_after): (usize, usize) = program_work(world);
    let programs: usize = programs_after.saturating_sub(programs_before);
    let connections: usize = connections_after.saturating_sub(connections_before);
    if proof_failure.is_none() {
        proof_failure = match &world.proof {
            Proof::ParentLog {
                log,
            } => {
                let text: String = fs::read_to_string(log.as_path()).unwrap_or_default();
                let lines: Vec<&str> = text
                    .lines()
                    .filter(|line| return !line.is_empty())
                    .collect();
                let expected: String = server_pid.to_string();
                if lines.len() <= programs_before {
                    Some(String::from(
                        "the provider stand-in was never started during the server answer",
                    ))
                } else if lines[programs_before..]
                    .iter()
                    .any(|line| return *line != expected.as_str())
                {
                    Some(format!(
                        "the client started the provider stand-in instead of the server: parent numbers {:?}, server {server_pid}",
                        &lines[programs_before..]
                    ))
                } else {
                    None
                }
            }
            Proof::Http => {
                if http_checked {
                    None
                } else {
                    Some(String::from(
                        "the provider HTTP stand-in received no request during the server answer",
                    ))
                }
            }
        };
    }
    if proof_failure.is_none() {
        proof_failure = wait_until_nothing_left(server_pid, &out_path, &err_path);
    }
    return Ok(ServerArm {
        answer,
        failure: proof_failure,
        programs,
        connections,
    });
}

/// Check whether one process holds a TCP socket connected to a port.
/// What:
///     `server_has_tcp_connection_to` collects the socket inodes in the process's descriptor table
///     and matches them against `/proc/<pid>/net/tcp` lines whose remote port is `port`.
///     Its sibling `open_files_of` lists the process's open paths.
/// Why:
///     The test proves the server,
/// not the client,
/// opened the provider HTTP connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serverHasConnectionTo = (pid, port) => { ... };
/// ```
fn server_has_tcp_connection_to(
    process: u32,
    port: u16,
) -> bool {
    let Ok(entries) = fs::read_dir(format!("/proc/{process}/fd")) else {
        return false;
    };
    let mut inodes: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        if let Ok(target) = fs::read_link(entry.path()) {
            let text: String = target.to_string_lossy().into_owned();
            if let Some(rest) = text.strip_prefix("socket:[")
                && let Some(inode) = rest.strip_suffix(']')
            {
                inodes.push(inode.to_owned());
            }
        }
    }
    if inodes.is_empty() {
        return false;
    }
    let Ok(table) = fs::read_to_string(format!("/proc/{process}/net/tcp")) else {
        return false;
    };
    for line in table.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 10 {
            continue;
        }
        let Some((_address, port_hex)) = fields[2].split_once(':') else {
            continue;
        };
        let Ok(remote_port) = u16::from_str_radix(port_hex, 16) else {
            continue;
        };
        if remote_port == port && inodes.iter().any(|inode| return inode == fields[9]) {
            return true;
        }
    }
    return false;
}

/// List every path open in one process.
/// What:
///     `open_files_of` reads each descriptor link in `/proc/<pid>/fd`.
///     Its sibling `children_of` lists the process's child process numbers.
/// Why:
///     The test checks the server closed the client's output and error files after the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openFilesOf = (pid) => readdirSync(`/proc/${pid}/fd`).map((fd) => readlinkSync(`/proc/${pid}/fd/${fd}`));
/// ```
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

/// List every child process of one process.
/// What:
///     `children_of` walks `/proc` and reads each process's parent number from its stat line.
///     Its sibling `open_files_of` lists the process's open paths.
/// Why:
///     The test checks no provider program the server started is left after the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const childrenOf = (pid) => readdirSync('/proc').filter((name) => ppidOf(Number(name)) === pid);
/// ```
fn children_of(parent: u32) -> Vec<u32> {
    let mut children: Vec<u32> = Vec::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return children;
    };
    for entry in entries.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let Ok(process) = name.parse::<u32>() else {
            continue;
        };
        let Ok(stat) = fs::read_to_string(format!("/proc/{process}/stat")) else {
            continue;
        };
        let Some(close) = stat.rfind(')') else {
            continue;
        };
        let Some(ppid_text) = stat[close + 2..].split_whitespace().nth(1) else {
            continue;
        };
        if ppid_text.parse::<u32>() == Ok(parent) {
            children.push(process);
        }
    }
    return children;
}

/// Wait until the server holds none of the client's files and has no child left.
/// What:
///     `wait_until_nothing_left` polls for up to `CLOSE_DEADLINE` until both client files are closed,
///     the server has no child process,
///     and its working folder is `/`.
///     Its sibling `open_files_of` and `children_of` read those facts.
/// Why:
///     A listing must leave no open file,
///     folder or child program in the server once its answer is out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitUntilNothingLeft = (pid, out, err) => { ... };
/// ```
fn wait_until_nothing_left(
    server_pid: u32,
    out_path: &Path,
    err_path: &Path,
) -> Option<String> {
    let deadline: Instant = Instant::now() + CLOSE_DEADLINE;
    loop {
        let held: Vec<PathBuf> = open_files_of(server_pid);
        let children: Vec<u32> = children_of(server_pid);
        let cwd: String = fs::read_link(format!("/proc/{server_pid}/cwd"))
            .map(|path| return path.to_string_lossy().into_owned())
            .unwrap_or_default();
        let holds_file: bool = held
            .iter()
            .any(|target| return target == out_path || target == err_path);
        if !holds_file && children.is_empty() && cwd == "/" {
            return None;
        }
        if Instant::now() >= deadline {
            return Some(format!(
                "the server kept something after its answer: files held {held:?}, children {children:?}, working folder {cwd:?}"
            ));
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// Check one provider's listing with and without the server.
/// What:
///     `check_listing` builds two fresh worlds for the provider,
///     runs the listing without the server in one and through a started server in the other,
///     and answers a measurement line or the failure that names the mismatch.
///     Its sibling is the test that walks every provider word.
/// Why:
///     Each provider needs its own stand-in and a fresh state for each arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkListing = (backend, args) => { ... return { line } or { failure }; };
/// ```
fn check_listing(
    backend: &str,
    args: &[&str],
) -> Result<String, String> {
    let base_world: ProviderWorld = make_world(backend);
    let baseline: ClientAnswer = run_without_server(&base_world, backend, args)?;
    let (base_programs, base_connections): (usize, usize) = program_work(&base_world);
    drop(base_world);
    let world: ProviderWorld = make_world(backend);
    let mut server: Child = start_server(&world);
    let server_pid: u32 = server.id();
    let arm_result: Result<ServerArm, String> =
        run_through_server(&world, backend, args, server_pid);
    let _ = server.kill();
    let _ = server.wait();
    let arm: ServerArm = arm_result?;
    if let Some(failure) = arm.failure {
        return Err(format!("{backend} {:?}: {failure}", args));
    }
    if baseline.status != arm.answer.status
        || baseline.stdout != arm.answer.stdout
        || baseline.stderr != arm.answer.stderr
    {
        return Err(format!(
            "{backend} {:?}: the server answer differs: baseline status={:?} stdout={:?} stderr={:?}; server status={:?} stdout={:?} stderr={:?}",
            args,
            baseline.status,
            String::from_utf8_lossy(baseline.stdout.as_slice()),
            String::from_utf8_lossy(baseline.stderr.as_slice()),
            arm.answer.status,
            String::from_utf8_lossy(arm.answer.stdout.as_slice()),
            String::from_utf8_lossy(arm.answer.stderr.as_slice()),
        ));
    }
    return Ok(format!(
        "{backend} {:?}: without server programs={base_programs} connections={base_connections}; with server provider programs={} connections={} plus 1 server process",
        args, arm.programs, arm.connections
    ));
}

/// Every listing the Rust program answers comes from the server byte for byte.
/// What:
///     `every_listing_comes_from_the_server` walks `BACKEND_WORDS`
///     and both `list` and `list --prefix mq-` for each,
///     collecting every provider's failure before asserting none failed.
/// Why:
///     One test covers every provider the dispatcher names,
///     and a red run names every provider that still answers in the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers every listing through the server', () => { const failures = []; for (const backend of BACKEND_WORDS) for (const args of [['list'], ['list', '--prefix', 'mq-']]) { try { console.log(checkListing(backend, args)); } catch (e) { failures.push(e.message); } } expect(failures).toEqual([]); });
/// ```
#[test]
fn every_listing_comes_from_the_server() {
    let mut failures: Vec<String> = Vec::new();
    let mut measurements: Vec<String> = Vec::new();
    for backend in monochromatic_mvm::provider_words::BACKEND_WORDS {
        let commands: [Vec<&str>; 2] = [vec!["list"], vec!["list", "--prefix", "mq-"]];
        for args in commands.iter() {
            match check_listing(backend, args.as_slice()) {
                Ok(line) => measurements.push(line),
                Err(failure) => failures.push(failure),
            }
        }
    }
    for line in measurements.iter() {
        println!("{line}");
    }
    assert!(
        failures.is_empty(),
        "listings the server did not answer:\n{}",
        failures.join("\n")
    );
}

/// The path of one world's server log file.
/// What:
///     `server_log_path` joins the runtime folder and the logger's fixed folder and file name.
///     Its sibling is `answer_on_server`,
///     which starts the server there.
/// Why:
///     The file stands only once a client asked the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serverLogPath = (world) => join(world.runtime, 'monochromatic-mvm', 'mvm-server.log');
/// ```
fn server_log_path(world: &ProviderWorld) -> PathBuf {
    return world
        .runtime
        .join("monochromatic-mvm")
        .join("mvm-server.log");
}

/// Wait until one condition holds or the bound passes.
/// What:
///     `wait_until` polls `condition` every ten milliseconds,
///     until it answers true or ten seconds pass.
///     Its sibling `wait_for_exit` waits on one child process instead.
/// Why:
///     A started program's file or marker appears after the test starts waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitUntil = (condition) => { const deadline = Date.now() + 10000; while (Date.now() < deadline) { if (condition()) return; sleep(10); } throw new Error('condition did not hold'); };
/// ```
fn wait_until(
    mut condition: impl FnMut() -> bool,
    label: &str,
) {
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if condition() {
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
    panic!("the condition did not hold in time: {label}");
}

/// Read every parent process number one trap log holds.
/// What:
///     `parent_lines` reads the log's lines without blank ones.
///     Its sibling is the trap `node` script that appends one line per hand-over.
/// Why:
///     The parent number proves whether the client or the server started the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parentLines = (path) => readFileSync(path, 'utf8').split('\n').filter(Boolean);
/// ```
fn parent_lines(path: &Path) -> Vec<String> {
    let text: String = fs::read_to_string(path).unwrap_or_default();
    return text
        .lines()
        .filter(|line| return !line.is_empty())
        .map(str::to_owned)
        .collect();
}

/// A listing the provider hands over stays handed over by the client.
/// What:
///     `a_listing_the_client_hands_over_does_not_run_in_the_server` runs a verbose Beam listing
///     and an `auto` listing with the server switch on,
///     and checks the trap `node` the hand-over reaches was replaced by the client itself.
///     Its sibling is the test proving provider listings come from the server.
/// Why:
///     The switch must not make the server answer a call the provider hands to TypeScript,
///     and `auto` lists nothing the Rust program answers itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over verbose and auto listings from the client', () => { ... });
/// ```
#[test]
fn a_listing_the_client_hands_over_does_not_run_in_the_server() {
    let test_pid: String = std::process::id().to_string();
    let beam_world: ProviderWorld = make_world("beam");
    let extra_env: [(&str, &str); 4] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "500"),
        (SERVER_WAIT_MS_ENV, "10000"),
        (SERVER_BUILD_ID_ENV, SERVER_BUILD_ID),
    ];
    let (mut child, _out_path, err_path): (Child, PathBuf, PathBuf) = spawn_client(
        &beam_world,
        program_command(&beam_world, "beam", &["--verbose", "list"], &extra_env),
    );
    let status: Option<i32> =
        wait_for_exit(&mut child, || {}).expect("the verbose client must end");
    assert_eq!(
        status,
        Some(23),
        "the verbose listing must reach the trap node: {:?}",
        fs::read_to_string(err_path.as_path())
    );
    assert!(
        server_log_path(&beam_world).exists(),
        "the verbose listing must first ask the account server"
    );
    let node_parents: Vec<String> =
        parent_lines(beam_world.root_path().join("node-parents.log").as_path());
    assert_eq!(
        node_parents,
        vec![test_pid.clone()],
        "the client itself must become the handed-over program"
    );
    let provider_parents: Vec<String> = match &beam_world.proof {
        Proof::ParentLog {
            log,
        } => parent_lines(log.as_path()),
        Proof::Http => Vec::new(),
    };
    assert!(
        provider_parents.is_empty(),
        "the server must not start the provider program for a handed-over listing: {provider_parents:?}"
    );
    let auto_world: ProviderWorld = make_world("beam");
    let (mut auto_child, _auto_out, _auto_err): (Child, PathBuf, PathBuf) = spawn_client(
        &auto_world,
        program_command(&auto_world, "auto", &["list"], &extra_env),
    );
    let auto_status: Option<i32> =
        wait_for_exit(&mut auto_child, || {}).expect("the auto client must end");
    assert_eq!(auto_status, Some(23), "an auto listing is handed over");
    assert!(
        !server_log_path(&auto_world).exists(),
        "an auto listing that Rust does not answer must not start a server"
    );
    let auto_parents: Vec<String> =
        parent_lines(auto_world.root_path().join("node-parents.log").as_path());
    assert_eq!(
        auto_parents,
        vec![test_pid],
        "the client itself must become the handed-over auto listing"
    );
    thread::sleep(Duration::from_millis(700));
}

/// A provider that hangs takes one place and leaves the server answering.
/// What:
///     `a_hanging_provider_takes_one_place_and_not_the_server` holds one Google Cloud request in the stand-in,
///     runs a second listing through the same server meanwhile,
///     then releases the first and checks both answers and the server's cleanup.
///     Its sibling is the test comparing every provider's answer.
/// Why:
///     One slow or hung provider must hold only its own connection place,
///     not the whole server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers beside a hanging provider', () => { ... });
/// ```
#[test]
fn a_hanging_provider_takes_one_place_and_not_the_server() {
    let world: ProviderWorld = make_world("gcloud");
    let http = world
        .http
        .as_ref()
        .expect("the gcloud world must hold its HTTP stand-in");
    let mut server: Child = start_server(&world);
    let server_pid: u32 = server.id();
    let extra_env: [(&str, &str); 4] = [
        (SERVER_SWITCH_ENV, "1"),
        (SERVER_IDLE_MS_ENV, "10000"),
        (SERVER_WAIT_MS_ENV, "10000"),
        (SERVER_BUILD_ID_ENV, SERVER_BUILD_ID),
    ];
    http.arm_gate();
    let (mut hanging, hanging_out, hanging_err): (Child, PathBuf, PathBuf) = spawn_client(
        &world,
        program_command(&world, "gcloud", &["list"], &extra_env),
    );
    wait_until(
        || return http.arrived.load(Ordering::SeqCst),
        "the held provider request must arrive",
    );
    let address =
        address_for("mvm", world.runtime.as_path()).expect("the server address must be built");
    let _ = connect(&address, Duration::from_millis(200))
        .expect("the server must still be accepting connections");
    assert!(
        server_has_tcp_connection_to(server_pid, http.port),
        "the server must hold the hung provider connection"
    );
    let (mut second, second_out, second_err): (Child, PathBuf, PathBuf) = spawn_client(
        &world,
        program_command(&world, "gcloud", &["list"], &extra_env),
    );
    let second_status: Option<i32> =
        wait_for_exit(&mut second, || {}).expect("the second listing must end beside the hung one");
    assert_eq!(second_status, Some(0));
    let second_answer: ClientAnswer = read_answer(second_status, &second_out, &second_err)
        .expect("the second answer must be readable");
    assert_eq!(
        String::from_utf8_lossy(second_answer.stderr.as_slice()),
        "no VMs found\n",
        "the second listing must be answered while the first hangs"
    );
    assert!(
        hanging
            .try_wait()
            .expect("the hanging client state must be readable")
            .is_none(),
        "the hung listing must still be waiting while the second is answered"
    );
    let requests = http
        .requests
        .lock()
        .unwrap_or_else(|error| return error.into_inner());
    assert!(
        requests.len() >= 2,
        "the second listing must reach the provider while the first hangs: {requests:?}"
    );
    drop(requests);
    fs::write(http.release.as_path(), "release").expect("the release file must be writable");
    let hanging_status: Option<i32> = wait_for_exit(&mut hanging, || {})
        .expect("the hung listing must end after its request is released");
    let hung_answer: ClientAnswer = read_answer(hanging_status, &hanging_out, &hanging_err)
        .expect("the hung answer must be readable");
    assert_eq!(hanging_status, Some(0));
    assert_eq!(
        String::from_utf8_lossy(hung_answer.stderr.as_slice()),
        "no VMs found\n"
    );
    assert_eq!(
        wait_until_nothing_left(server_pid, &hanging_out, &hanging_err),
        None
    );
    assert_eq!(
        wait_until_nothing_left(server_pid, &second_out, &second_err),
        None
    );
    let _ = server.kill();
    let _ = server.wait();
}
