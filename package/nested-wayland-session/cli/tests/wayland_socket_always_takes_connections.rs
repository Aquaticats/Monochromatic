//! What:
//!  The real compositor's Wayland display socket answers a new client in each of the six states the decision record names,
//!  checked through the shared test harness with a real Wayland client program.
//! Why:
//!  The display server must take a connection and say something to it within a bound,
//!  whatever else the compositor is doing.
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
///  so this test supplies only what only this program knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aServerAlwaysTakesConnections } from 'a-server-always-takes-connections';
/// ```
use a_server_always_takes_connections::{
    ServerAnswer,
    ServerConnection,
    ServerUnderCheck,
    a_server_always_takes_connections,
};
/// What:
///  The compositor's wait for its event loop.
/// Why:
///  The real Wayland client's own timeout stays above it,
///  and the harness probe bound stays above the server's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EVENT_LOOP_WAIT_BOUND } from 'nested-wayland-session/control';
/// ```
use nested_wayland_session::control::EVENT_LOOP_WAIT_BOUND;
/// What:
///  Standard library items for the started program,
///  its sockets,
///  the real client program and bounded waits.
/// Why:
///  The check hands closures that build a command,
///  connect,
///  and run the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process'; import net from 'node:net';
/// ```
use std::{
    any::Any,
    fs,
    io::{
        self,
        Read,
        Write,
    },
    os::unix::net::UnixStream,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Stdio,
    },
    sync::{
        OnceLock,
        atomic::{
            AtomicU32,
            Ordering,
        },
    },
    time::{
        Duration,
        Instant,
    },
};

/// The hosted program's command,
/// a sleeper that stays alive until the check kills it.
const HOSTED_PROGRAM: &[&str] = &["/bin/sleep", "60"];

/// The fictional screen size for the headless software renderer.
const SCREEN_SIZE: &str = "400x300";

/// A sequence number that keeps each FIFO of one test run apart.
static FIFO_SEQUENCE: AtomicU32 = AtomicU32::new(0);

/// How long a connect retry sleeps while the compositor is still starting.
const CONNECT_RETRY_PAUSE: Duration = Duration::from_millis(10);

/// How long the harness waits for one new client to get a word.
///
/// What:
///  The event loop wait bound plus room for the refusal and the real client's own start.
/// Why:
///  The server answers a stuck event loop with its own protocol error before this bound passes.
const CHECK_BOUND: Duration = Duration::from_secs(EVENT_LOOP_WAIT_BOUND.as_secs() + 5);

/// How long the real Wayland client waits before reporting that the server said nothing.
///
/// What:
///  The event loop wait bound plus room for the refusal to arrive.
/// Why:
///  A green server answers before this passes,
///  and a red one reports silence without waiting out the harness bound.
const CLIENT_TIMEOUT: Duration = Duration::from_secs(EVENT_LOOP_WAIT_BOUND.as_secs() + 3);

/// How many silent and partial-message clients the harness opens before its probe.
///
/// What:
///  The compositor holds no fixed client places,
///  so this is a count large enough to show many silent clients do not block a new one.
/// Why:
///  The harness opens twice this many silent and partial clients plus a few more.
const CLIENTS_AT_ONCE: usize = 8;

/// The built real Wayland client,
/// compiled once in each test process from the fixture beside this test.
fn client_binary() -> PathBuf {
    static CLIENT: OnceLock<PathBuf> = OnceLock::new();
    if let Some(path) = CLIENT.get() {
        return path.clone();
    }
    let shared = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("nws-wayland-sync-client");
    let root = shared.join(std::process::id().to_string());
    fs::create_dir_all(&root).expect("creating the client build directory");
    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/wayland_sync_client.c");
    let built = root.join("wayland-sync-client");
    let status = Command::new("gcc")
        .arg("-O2")
        .arg(&fixture)
        .arg("-o")
        .arg(&built)
        .arg("-lwayland-client")
        .status()
        .expect("compiling the real Wayland client");
    assert!(
        status.success(),
        "compiling the real Wayland client failed: {status}"
    );
    let binary = shared.join("wayland-sync-client");
    fs::rename(&built, &binary).expect("moving the finished client into place");
    fs::remove_dir_all(&root).expect("removing the client build directory");
    let _ = CLIENT.set(binary.clone());
    return binary;
}

/// Finds the `wayland-N` socket the compositor bound in `runtime`.
fn wayland_socket(runtime: &Path) -> Option<PathBuf> {
    for listed in fs::read_dir(runtime).ok()? {
        let entry = listed.ok()?;
        let name = entry.file_name();
        let text = name.to_string_lossy();
        if text.starts_with("wayland-") && !text.ends_with(".lock") {
            return Some(entry.path());
        }
    }
    return None;
}

/// Removes a previous state's Wayland socket and lock files from `runtime`.
///
/// What:
///  A killed server leaves `wayland-N` and its lock behind,
///  and auto-picking would otherwise bind a new name.
/// Why:
///  Each state starts fresh on `wayland-1`,
///  so the client and the connect probe find the same socket.
fn clear_wayland_sockets(runtime: &Path) {
    let entries = match fs::read_dir(runtime) {
        Ok(entries) => entries,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name.to_string_lossy().starts_with("wayland-") {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// The private runtime folder that holds the sockets and FIFO paths of one test.
///
/// What:
///  A folder under the test process's short runtime directory,
///  removed when dropped.
/// Why:
///  A Unix socket path must fit the kernel's address limit,
///  and the FIFO is disposable with the test.
struct Scratch {
    /// The directory that holds the Wayland socket,
    /// the control socket and the FIFO files.
    directory: PathBuf,
}

impl Scratch {
    /// Creates the short private directory for this test process.
    fn new() -> io::Result<Scratch> {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR")
            .ok_or_else(|| return io::Error::other("XDG_RUNTIME_DIR is not set"))?;
        let directory = PathBuf::from(runtime).join("w");
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory)?;
        return Ok(Scratch {
            directory,
        });
    }

    /// Path of the compositor's control socket.
    fn control_socket(&self) -> PathBuf {
        return self.directory.join("c");
    }
}

impl Drop for Scratch {
    /// Removes the runtime folder and everything inside it.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}

/// Connects to `path` before `deadline`,
/// retrying while the compositor binds its socket.
fn connect_path_before(
    path: &Path,
    deadline: Instant,
) -> io::Result<UnixStream> {
    loop {
        if let Ok(stream) = UnixStream::connect(path) {
            return Ok(stream);
        }
        let now = Instant::now();
        if now >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("no socket appeared at {} before the bound", path.display()),
            ));
        }
        let left = deadline.saturating_duration_since(now);
        std::thread::sleep(left.min(CONNECT_RETRY_PAUSE));
    }
}

/// Connects to the compositor's Wayland socket before `deadline`,
/// retrying while the compositor binds it.
fn connect_before(
    runtime: &Path,
    deadline: Instant,
) -> io::Result<UnixStream> {
    loop {
        let found = wayland_socket(runtime);
        if let Some(path) = found
            && let Ok(stream) = UnixStream::connect(path)
        {
            return Ok(stream);
        }
        let now = Instant::now();
        if now >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "no Wayland socket appeared before the bound",
            ));
        }
        let left = deadline.saturating_duration_since(now);
        std::thread::sleep(left.min(CONNECT_RETRY_PAUSE));
    }
}

/// Runs the real Wayland client against `runtime` and maps what it met.
fn what_the_wayland_client_met(runtime: &Path) -> ServerAnswer {
    let socket = match wayland_socket(runtime) {
        Some(path) => path,
        None => return ServerAnswer::SaidNothing,
    };
    let name = match socket.file_name() {
        Some(name) => name.to_os_string(),
        None => return ServerAnswer::SaidNothing,
    };
    let timeout_millis = CLIENT_TIMEOUT.as_millis().to_string();
    let started = Command::new(client_binary())
        .arg(timeout_millis)
        .env("XDG_RUNTIME_DIR", runtime)
        .env("WAYLAND_DISPLAY", name)
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DISPLAY")
        .env_remove("XAUTHORITY")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .stdin(Stdio::null())
        .status();
    let status = match started {
        Ok(ended) => ended,
        Err(error) => panic!("running the real Wayland client failed: {error}"),
    };
    return match status.code() {
        Some(0) | Some(3) => ServerAnswer::SaidSomething,
        Some(4) => ServerAnswer::SaidNothing,
        _ => ServerAnswer::ClosedWithoutWord,
    };
}

/// A fresh compositor's Wayland display socket takes a new client and says something in every state.
///
/// What:
///  Runs the shared six-state check against the built compositor binary,
///  with a real Wayland client as the new program.
/// Why:
///  One real run shows the Wayland door keeps answering in every state the decision record names.
#[test]
fn the_wayland_socket_takes_a_new_client_in_each_of_the_six_states() {
    let scratch = match Scratch::new() {
        Ok(value) => value,
        Err(error) => panic!("could not make the test runtime folder: {error}"),
    };
    let runtime = scratch.directory.clone();
    let connect_runtime = runtime.clone();
    let control_socket = scratch.control_socket();
    let start_socket = control_socket.clone();
    let end_socket = control_socket.clone();
    let work_socket = control_socket.clone();
    let work_directory = runtime.clone();
    let start_runtime = runtime.clone();
    let start = move || -> Command {
        clear_wayland_sockets(&start_runtime);
        let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
        command
            .args([
                "--headless",
                "--gpu",
                "software",
                "--size",
                SCREEN_SIZE,
                "--socket",
            ])
            .arg(&start_socket)
            .arg("--");
        command.args(HOSTED_PROGRAM);
        command
            .env("XDG_RUNTIME_DIR", &start_runtime)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .env_remove("DISPLAY")
            .env_remove("XAUTHORITY")
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET")
            .env_remove("DBUS_SESSION_BUS_ADDRESS")
            .env_remove("DBUS_STARTER_ADDRESS")
            .env_remove("DBUS_STARTER_BUS_TYPE");
        return command;
    };
    let connect = move |time_left: Duration| -> io::Result<Box<dyn ServerConnection>> {
        let deadline = Instant::now() + time_left;
        let stream = connect_before(&connect_runtime, deadline)?;
        return Ok(Box::new(stream) as Box<dyn ServerConnection>);
    };
    let said_something = move |_connection: &mut dyn ServerConnection| -> ServerAnswer {
        return what_the_wayland_client_met(&runtime);
    };
    let make_work_stick = move |time_left: Duration| -> io::Result<Box<dyn Any>> {
        let number = FIFO_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let fifo = work_directory.join(format!("f{number}"));
        let created = Command::new("mkfifo").arg(&fifo).status()?;
        if !created.success() {
            return Err(io::Error::other(format!(
                "making the blocking FIFO {} failed: {created}",
                fifo.display()
            )));
        }
        let deadline = Instant::now() + time_left;
        let mut stream = connect_path_before(&work_socket, deadline)?;
        let left = deadline.saturating_duration_since(Instant::now());
        stream.set_write_timeout(Some(left))?;
        stream.write_all(format!("screenshot {}\n", fifo.display()).as_bytes())?;
        return Ok(Box::new(()) as Box<dyn Any>);
    };
    let ask_to_end = move |time_left: Duration| -> io::Result<()> {
        let deadline = Instant::now() + time_left;
        let mut stream = connect_path_before(&end_socket, deadline)?;
        stream.set_write_timeout(Some(time_left))?;
        stream.set_read_timeout(Some(time_left))?;
        stream.write_all(b"quit\n")?;
        let mut answer = [0u8; 8];
        let read = stream.read(&mut answer).map_err(|error| {
            return io::Error::new(
                error.kind(),
                format!("the server did not answer the ending request before the bound: {error}"),
            );
        })?;
        if read == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the server said nothing before closing the ending request",
            ));
        }
        return Ok(());
    };
    let server = ServerUnderCheck {
        start: &start,
        connect: &connect,
        first_words: &[],
        said_something: &said_something,
        make_work_stick: &make_work_stick,
        ask_to_end: &ask_to_end,
        serves_at_once: CLIENTS_AT_ONCE,
        bound: Some(CHECK_BOUND),
        left_out_states: &[],
    };
    if let Err(error) = a_server_always_takes_connections(server) {
        panic!("the Wayland socket did not take a new client in every state:\n{error}");
    }
}
