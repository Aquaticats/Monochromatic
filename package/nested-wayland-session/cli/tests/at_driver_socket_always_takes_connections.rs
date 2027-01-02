//! What:
//!  The real compositor's AT Driver WebSocket door answers a new client in each of the six states the decision record names,
//!  checked through the shared test harness,
//!  and a silent client stays connected while a partial request is answered.
//! Why:
//!  The AT Driver server must take a connection and say something to it within a bound,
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
///  The server's handshake bound and the compositor's wait for its event loop.
/// Why:
///  The test's own waits and the shared check's bound derive from these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONNECTION_IO_TIMEOUT } from 'nested-wayland-session/at-driver';
/// import { EVENT_LOOP_WAIT_BOUND } from 'nested-wayland-session/control';
/// ```
use nested_wayland_session::at_driver::CONNECTION_IO_TIMEOUT;
use nested_wayland_session::control::EVENT_LOOP_WAIT_BOUND;
/// What:
///  The screen reader startup bound.
/// Why:
///  Retrying the control and AT Driver connections while the session starts stays within it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ORCA_READY_BOUND } from 'nested-wayland-session/orca-process';
/// ```
use nested_wayland_session::orca_process::ORCA_READY_BOUND;
/// What:
///  Standard library items for the started program,
///  its sockets,
///  files,
///  processes and bounded waits.
/// Why:
///  The check hands closures that build a command,
///  connect,
///  send and read bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process'; import net from 'node:net';
/// ```
use std::{
    any::Any,
    collections::BTreeSet,
    fs::{
        self,
        File,
    },
    io::{
        self,
        Read,
        Write,
    },
    net::{
        Ipv4Addr,
        TcpListener,
        TcpStream,
    },
    os::unix::{
        net::UnixStream,
        process::CommandExt,
    },
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Stdio,
    },
    sync::{
        Arc,
        Mutex,
        MutexGuard,
        PoisonError,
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

/// The first bytes of a WebSocket opening request the shared check sends.
const FIRST_WORDS: &[u8] = b"GET /";

/// How long the harness waits for one new client to get a word.
///
/// What:
///  The event loop wait bound plus room for the refusal and the command reply.
/// Why:
///  The server answers a stuck event loop with its own refusal before this bound passes.
const CHECK_BOUND: Duration = Duration::from_secs(EVENT_LOOP_WAIT_BOUND.as_secs() + 5);

/// How many silent and partial clients the harness opens before its probe.
///
/// What:
///  The endpoint holds no fixed client places,
///  so this is a count large enough to show many silent clients do not block a new one.
/// Why:
///  The harness opens twice this many silent and partial clients plus a few more.
const CLIENTS_AT_ONCE: usize = 8;

/// How long a connect retry sleeps while the compositor is still starting.
const CONNECT_RETRY_PAUSE: Duration = Duration::from_millis(10);

/// How many retry pauses the test allows after Orca reports ready for the hosted child to spawn.
/// The startup timer polls every 20 ms (screen_reader_startup.rs),
/// and fifty 10 ms pauses cover a loaded machine before the file limit is lowered.
const HOSTED_CHILD_SPAWN_PAUSES: u32 = 50;

/// How long a test waits before speaking on a silent client,
///  just past the handshake read bound the old server used from the accept.
const SPEAK_AFTER_PAUSE: Duration =
    Duration::from_millis(CONNECTION_IO_TIMEOUT.as_millis() as u64 + 500);

/// A sequence number that keeps each log file and FIFO of one test run apart.
static SEQUENCE: AtomicU32 = AtomicU32::new(0);

/// The port,
/// log file,
/// and control socket of the session the harness started last.
struct RunningSession {
    /// The loopback port the AT Driver listens on.
    port: u16,
    /// The file holding the session's stderr and its AT Driver URL.
    log_path: PathBuf,
    /// The compositor's control socket path.
    control_socket: PathBuf,
}

/// Asks the control socket for Orca's version until it reports ready before `deadline`.
///
/// What:
///  Polls `orca version` on one control connection and waits a startup poll after `ok version=`.
/// Why:
///  The session spawns its hosted child only after Orca reports ready,
///  and a host client arriving before that runs with every file descriptor taken would make the spawn fail.
fn wait_for_orca_ready(
    control_socket: &Path,
    deadline: Instant,
) {
    let Ok(mut stream) = UnixStream::connect(control_socket) else {
        return;
    };
    let _ = stream.set_read_timeout(Some(CONNECTION_IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(CONNECTION_IO_TIMEOUT));
    loop {
        if stream.write_all(b"orca version\n").is_err() {
            return;
        }
        let mut line: Vec<u8> = Vec::new();
        let mut byte = [0_u8; 1];
        loop {
            match stream.read(&mut byte) {
                Ok(0) => return,
                Ok(_) => {
                    if byte[0] == b'\n' {
                        break;
                    }
                    if line.len() < 1024 {
                        line.push(byte[0]);
                    }
                }
                Err(_) => return,
            }
        }
        if String::from_utf8_lossy(&line).starts_with("ok version=") {
            std::thread::sleep(CONNECT_RETRY_PAUSE * HOSTED_CHILD_SPAWN_PAUSES);
            return;
        }
        if Instant::now() >= deadline {
            return;
        }
        std::thread::sleep(CONNECT_RETRY_PAUSE);
    }
}

/// The private runtime folder that holds the sockets and FIFO paths of one test.
///
/// What:
///  A folder under the test process's short runtime directory,
///  removed when dropped.
/// Why:
///  A Unix socket path must fit the kernel's address limit,
///  and the FIFO and logs are disposable with the test.
struct Scratch {
    /// The directory that holds the control socket and FIFO files.
    directory: PathBuf,
}

impl Scratch {
    /// Creates the short private directory for this test process.
    fn new(name: &str) -> io::Result<Scratch> {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR")
            .ok_or_else(|| return io::Error::other("XDG_RUNTIME_DIR is not set"))?;
        let directory = PathBuf::from(runtime).join(format!("a-{name}"));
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

/// Locks the running session state,
/// recovering from a panic in an earlier holder.
fn held(state: &Mutex<RunningSession>) -> MutexGuard<'_, RunningSession> {
    return state.lock().unwrap_or_else(PoisonError::into_inner);
}

/// Picks a free loopback port and releases it for the session to bind.
fn free_loopback_port() -> io::Result<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    drop(listener);
    return Ok(port);
}

/// Removes a previous state's Wayland socket and lock files from `runtime`.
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

/// Reads the session secret from the AT Driver URL the program logged.
fn secret_in(log_path: &Path) -> Option<String> {
    let text = fs::read_to_string(log_path).ok()?;
    let marker = "ws://127.0.0.1:";
    let at = text.find(marker)?;
    let rest = &text[at + marker.len()..];
    let path_start = rest.find('/')?;
    let path_rest = &rest[path_start + 1..];
    let path_end = path_rest.find("/session")?;
    return Some(path_rest[..path_end].to_string());
}

/// Waits for the session secret to appear in the log before `deadline`.
fn secret_before(
    log_path: &Path,
    deadline: Instant,
) -> Option<String> {
    loop {
        if let Some(secret) = secret_in(log_path) {
            return Some(secret);
        }
        let now = Instant::now();
        if now >= deadline {
            return None;
        }
        let left = deadline.saturating_duration_since(now);
        std::thread::sleep(left.min(CONNECT_RETRY_PAUSE));
    }
}

/// Connects to `path` before `deadline`,
/// retrying while the compositor starts.
fn connect_unix_before(
    path: &Path,
    deadline: Instant,
) -> io::Result<UnixStream> {
    loop {
        match UnixStream::connect(path) {
            Ok(stream) => return Ok(stream),
            Err(error) => {
                let now = Instant::now();
                if now >= deadline {
                    return Err(error);
                }
                let left = deadline.saturating_duration_since(now);
                std::thread::sleep(left.min(CONNECT_RETRY_PAUSE));
            }
        }
    }
}

/// The loopback TCP client the shared check measures.
struct TcpConnection {
    /// The connected loopback stream.
    stream: TcpStream,
}

impl Read for TcpConnection {
    /// Reads bytes from the loopback stream.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        return self.stream.read(buffer);
    }
}

impl Write for TcpConnection {
    /// Writes bytes to the loopback stream.
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> io::Result<usize> {
        return self.stream.write(buffer);
    }

    /// Flushes the loopback stream.
    fn flush(&mut self) -> io::Result<()> {
        return self.stream.flush();
    }
}

impl ServerConnection for TcpConnection {
    /// Bounds how long a read from this connection waits.
    fn set_read_timeout(
        &mut self,
        timeout: Duration,
    ) -> io::Result<()> {
        return self.stream.set_read_timeout(Some(timeout));
    }

    /// Bounds how long a write to this connection waits.
    fn set_write_timeout(
        &mut self,
        timeout: Duration,
    ) -> io::Result<()> {
        return self.stream.set_write_timeout(Some(timeout));
    }
}

/// Reads an HTTP response head from `reader` up to its blank line.
fn read_http_head<R: Read + ?Sized>(reader: &mut R) -> io::Result<Vec<u8>> {
    let mut head = Vec::new();
    let mut byte = [0_u8; 1];
    loop {
        let read = reader.read(&mut byte)?;
        if read == 0 {
            return Ok(head);
        }
        head.push(byte[0]);
        if head.windows(4).any(|window| return window == b"\r\n\r\n") || head.len() > 16_384 {
            return Ok(head);
        }
    }
}

/// Reads the numeric HTTP status from a response head.
fn status_of(head: &[u8]) -> Option<u16> {
    let text = String::from_utf8_lossy(head);
    let mut fields = text.lines().next()?.split_whitespace();
    let _http = fields.next()?;
    let status = fields.next()?;
    return status.parse::<u16>().ok();
}

/// Maps a read failure to what the new client met.
fn answer_for_read_error(error: &io::Error) -> ServerAnswer {
    if matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted
    ) {
        return ServerAnswer::SaidNothing;
    }
    if matches!(
        error.kind(),
        io::ErrorKind::ConnectionReset | io::ErrorKind::BrokenPipe | io::ErrorKind::UnexpectedEof
    ) {
        return ServerAnswer::ClosedWithoutWord;
    }
    return ServerAnswer::SaidNothing;
}

/// Sends one masked text WebSocket frame carrying a command that needs the compositor.
fn send_probe_command(connection: &mut dyn ServerConnection) -> io::Result<()> {
    let payload = b"{\"id\":1,\"method\":\"settings.getSupportedSettings\"}";
    let mask = [0x11_u8, 0x22, 0x33, 0x44];
    let mut frame = Vec::with_capacity(payload.len() + 6);
    frame.push(0x81);
    if payload.len() <= 125 {
        frame.push(0x80 | payload.len() as u8);
    } else {
        frame.push(0x80 | 126);
        frame.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    }
    frame.extend_from_slice(&mask);
    for (index, byte) in payload.iter().enumerate() {
        frame.push(byte ^ mask[index % 4]);
    }
    connection.write_all(&frame)?;
    connection.flush()?;
    return Ok(());
}

/// Reads one unmasked WebSocket frame from the server.
fn read_server_frame(connection: &mut dyn ServerConnection) -> io::Result<()> {
    let mut header = [0_u8; 2];
    connection.read_exact(&mut header)?;
    let mut length = usize::from(header[1] & 0x7f);
    if length == 126 {
        let mut extended = [0_u8; 2];
        connection.read_exact(&mut extended)?;
        length = usize::from(u16::from_be_bytes(extended));
    } else if length == 127 {
        let mut extended = [0_u8; 8];
        connection.read_exact(&mut extended)?;
        length = usize::try_from(u64::from_be_bytes(extended)).unwrap_or(0);
    }
    let mut payload = vec![0_u8; length];
    if length != 0 {
        connection.read_exact(&mut payload)?;
    }
    return Ok(());
}

/// Builds the full HTTP upgrade request once the secret is known.
fn upgrade_request(
    secret: &str,
    port: u16,
) -> String {
    return format!(
        "{secret}/session HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
}

/// The value the shared check probes each state with.
fn mount_session_command(
    runtime: &Path,
    control_socket: &Path,
    port: u16,
    log_file: File,
) -> Command {
    clear_wayland_sockets(runtime);
    let _ = fs::remove_file(control_socket);
    let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
    command
        .args([
            "--headless",
            "--gpu",
            "software",
            "--size",
            SCREEN_SIZE,
            "--screen-reader",
            "orca",
        ])
        .args(["--at-driver"])
        .arg(port.to_string())
        .arg("--socket")
        .arg(control_socket)
        .arg("--");
    command.args(HOSTED_PROGRAM);
    command
        .env("XDG_RUNTIME_DIR", runtime)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log_file))
        .env_remove("DISPLAY")
        .env_remove("XAUTHORITY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("DBUS_STARTER_ADDRESS")
        .env_remove("DBUS_STARTER_BUS_TYPE");
    return command;
}

/// A fresh compositor's AT Driver door takes a new client and says something in every state.
///
/// What:
///  Runs the shared six-state check against the built compositor binary.
/// Why:
///  One real run shows the handshake,
///  refusal and event-loop wait keep a new client from sitting in front of a door nobody opens.
#[test]
fn the_at_driver_door_takes_a_new_client_in_each_of_the_six_states() {
    let scratch = match Scratch::new("shared") {
        Ok(value) => value,
        Err(error) => panic!("could not make the test runtime folder: {error}"),
    };
    let runtime = scratch.directory.clone();
    let start_runtime = runtime.clone();
    let start_socket = scratch.control_socket();
    let work_socket = scratch.control_socket();
    let end_socket = scratch.control_socket();
    let work_runtime = runtime.clone();
    let state = Arc::new(Mutex::new(RunningSession {
        port: 0,
        log_path: PathBuf::new(),
        control_socket: PathBuf::new(),
    }));
    let start_state = Arc::clone(&state);
    let connect_state = Arc::clone(&state);
    let said_state = Arc::clone(&state);
    let start = move || -> Command {
        let port = free_loopback_port().expect("picking a free loopback port");
        let number = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let log_path = start_runtime.join(format!("session-{number}.log"));
        let log_file = File::create(&log_path).expect("creating the session log");
        {
            let mut running = held(&start_state);
            running.port = port;
            running.log_path = log_path;
            running.control_socket = start_socket.clone();
        }
        return mount_session_command(&start_runtime, &start_socket, port, log_file);
    };
    let connect = move |time_left: Duration| -> io::Result<Box<dyn ServerConnection>> {
        let deadline = Instant::now() + time_left;
        let port = held(&connect_state).port;
        loop {
            match TcpStream::connect((Ipv4Addr::LOCALHOST, port)) {
                Ok(stream) => {
                    return Ok(Box::new(TcpConnection {
                        stream,
                    }) as Box<dyn ServerConnection>);
                }
                Err(error) => {
                    let now = Instant::now();
                    if now >= deadline {
                        return Err(error);
                    }
                    let left = deadline.saturating_duration_since(now);
                    std::thread::sleep(left.min(CONNECT_RETRY_PAUSE));
                }
            }
        }
    };
    let said_something = move |connection: &mut dyn ServerConnection| -> ServerAnswer {
        let (port, log_path, control_socket) = {
            let running = held(&said_state);
            (
                running.port,
                running.log_path.clone(),
                running.control_socket.clone(),
            )
        };
        let secret = match secret_before(&log_path, Instant::now() + EVENT_LOOP_WAIT_BOUND) {
            Some(secret) => secret,
            None => return ServerAnswer::SaidNothing,
        };
        let rest = upgrade_request(&secret, port);
        if connection.write_all(rest.as_bytes()).is_err() {
            return ServerAnswer::ClosedWithoutWord;
        }
        let head = match read_http_head(connection) {
            Ok(head) => head,
            Err(error) => return answer_for_read_error(&error),
        };
        if head.is_empty() {
            return ServerAnswer::ClosedWithoutWord;
        }
        if status_of(&head) != Some(101) {
            return ServerAnswer::SaidSomething;
        }
        wait_for_orca_ready(&control_socket, Instant::now() + EVENT_LOOP_WAIT_BOUND);
        if let Err(error) = send_probe_command(connection) {
            return answer_for_read_error(&error);
        }
        match read_server_frame(connection) {
            Ok(()) => return ServerAnswer::SaidSomething,
            Err(error) => return answer_for_read_error(&error),
        }
    };
    let make_work_stick = move |time_left: Duration| -> io::Result<Box<dyn Any>> {
        let number = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let fifo = work_runtime.join(format!("f{number}"));
        let created = Command::new("mkfifo").arg(&fifo).status()?;
        if !created.success() {
            return Err(io::Error::other(format!(
                "making the blocking FIFO {} failed: {created}",
                fifo.display()
            )));
        }
        let deadline = Instant::now() + time_left;
        let mut stream = connect_unix_before(&work_socket, deadline)?;
        let left = deadline.saturating_duration_since(Instant::now());
        stream.set_write_timeout(Some(left))?;
        stream.write_all(format!("screenshot {}\n", fifo.display()).as_bytes())?;
        return Ok(Box::new(()) as Box<dyn Any>);
    };
    let ask_to_end = move |time_left: Duration| -> io::Result<()> {
        let deadline = Instant::now() + time_left;
        let mut stream = connect_unix_before(&end_socket, deadline)?;
        let left = deadline.saturating_duration_since(Instant::now());
        stream.set_write_timeout(Some(left))?;
        stream.set_read_timeout(Some(time_left))?;
        stream.write_all(b"quit\n")?;
        let mut answer = [0_u8; 8];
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
        first_words: FIRST_WORDS,
        said_something: &said_something,
        make_work_stick: &make_work_stick,
        ask_to_end: &ask_to_end,
        serves_at_once: CLIENTS_AT_ONCE,
        bound: Some(CHECK_BOUND),
        left_out_states: &[],
    };
    if let Err(error) = a_server_always_takes_connections(server) {
        let mut logs: Vec<(String, String)> = Vec::new();
        if let Ok(entries) = fs::read_dir(&runtime) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !name.starts_with("session-") || !name.ends_with(".log") {
                    continue;
                }
                let log = fs::read_to_string(entry.path()).unwrap_or_default();
                let lines: Vec<&str> = log.lines().collect();
                let first_shown = lines.len().saturating_sub(20);
                logs.push((name, lines[first_shown..].join("\n")));
            }
        }
        logs.sort_by(|left, right| return left.0.cmp(&right.0));
        let mut tails: String = String::new();
        for (name, tail) in logs {
            tails.push_str(&format!("--- {name}\n{tail}\n"));
        }
        panic!(
            "the AT Driver door did not take a new client in every state:\n{error}\nsession log tails:\n{tails}"
        );
    }
}

/// A child session process killed with its process group when the test ends.
struct ChildGuard {
    /// The running session process.
    child: std::process::Child,
}

impl Drop for ChildGuard {
    /// Kills the process group and reaps the child.
    fn drop(&mut self) {
        let group = self.child.id() as libc::pid_t;
        // SAFETY: `killpg` signals the process group this guard started.
        let _ = unsafe { libc::killpg(group, libc::SIGKILL) };
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A silent client stays connected and a partial request is answered within the bound.
///
/// What:
///  Starts the built compositor,
///  opens one silent client and one client that sent only part of its HTTP request,
///  then speaks on the silent client after the old handshake bound.
/// Why:
///  Only a bound that starts at the first byte of a message keeps a silent program alive,
///  and a request that began but stopped still hears an HTTP answer.
#[test]
fn a_silent_client_stays_connected_and_a_partial_request_hears_an_answer() {
    let scratch = match Scratch::new("quiet") {
        Ok(value) => value,
        Err(error) => panic!("could not make the test runtime folder: {error}"),
    };
    let runtime = scratch.directory.clone();
    let control_socket = scratch.control_socket();
    let port = free_loopback_port().expect("picking a free loopback port");
    let number = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let log_path = runtime.join(format!("quiet-{number}.log"));
    let log_file = File::create(&log_path).expect("creating the session log");
    let mut command = mount_session_command(&runtime, &control_socket, port, log_file);
    command.process_group(0);
    let child = command.spawn().expect("starting the compositor session");
    let _guard = ChildGuard {
        child,
    };
    let secret = match secret_before(&log_path, Instant::now() + ORCA_READY_BOUND) {
        Some(secret) => secret,
        None => panic!("the session did not log its AT Driver URL before the startup bound"),
    };
    let deadline = Instant::now() + ORCA_READY_BOUND;
    let mut silent = loop {
        match TcpStream::connect((Ipv4Addr::LOCALHOST, port)) {
            Ok(stream) => break stream,
            Err(error) => {
                if Instant::now() >= deadline {
                    panic!("the AT Driver port did not start listening: {error}");
                }
                std::thread::sleep(CONNECT_RETRY_PAUSE);
            }
        }
    };
    let mut partial =
        TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("connecting the partial client");
    partial
        .write_all(FIRST_WORDS)
        .expect("sending the start of the partial request");
    std::thread::sleep(SPEAK_AFTER_PAUSE);
    partial
        .set_read_timeout(Some(CONNECTION_IO_TIMEOUT))
        .expect("bounding the partial client read");
    let partial_head = read_http_head(&mut partial).expect("reading the partial client's answer");
    assert!(
        status_of(&partial_head).is_some_and(|status| return (400..500).contains(&status)),
        "a partial request must hear an HTTP refusal: {:?}",
        String::from_utf8_lossy(&partial_head)
    );
    silent
        .set_read_timeout(Some(CONNECTION_IO_TIMEOUT))
        .expect("bounding the silent client read");
    let request = format!("GET /{}", upgrade_request(&secret, port));
    if silent.write_all(request.as_bytes()).is_err() {
        panic!("the silent client was cut before it spoke");
    }
    let silent_head = read_http_head(&mut silent).expect("reading the silent client's handshake");
    assert_eq!(
        status_of(&silent_head),
        Some(101),
        "a silent client that speaks later must still complete its handshake: {:?}",
        String::from_utf8_lossy(&silent_head)
    );
}

/// The files a process holds open,
/// by descriptor number.
///
/// What:
///  Reads `/proc/<pid>/fd` and parses each entry's name as a number.
/// Why:
///  The open-file limit bounds descriptor numbers,
///  so the test names the one free number below the limit it sets.
fn open_descriptor_numbers(pid: u32) -> BTreeSet<u64> {
    let mut open: BTreeSet<u64> = BTreeSet::new();
    for listed in fs::read_dir(format!("/proc/{pid}/fd")).expect("reading the server's descriptors")
    {
        let entry = listed.expect("reading one server descriptor entry");
        if let Some(number) = entry
            .file_name()
            .to_str()
            .and_then(|text| return text.parse::<u64>().ok())
        {
            open.insert(number);
        }
    }
    return open;
}

/// The soft open-file limit that leaves exactly one descriptor number free below it.
///
/// What:
///  Counts upward until it finds the one number under the returned limit that the server lacks.
/// Why:
///  One free place lets the server accept the client that fills its table.
fn limit_leaving_one_free_place(open: &BTreeSet<u64>) -> u64 {
    let mut free: usize = 0;
    let mut limit: u64 = 0;
    while free < 1 {
        if !open.contains(&limit) {
            free += 1;
        }
        limit += 1;
    }
    return limit;
}

/// Sets one running process's soft open-file limit through `prlimit`.
///
/// What:
///  Reads the hard limit and writes the smaller soft limit.
/// Why:
///  The server's table fills without touching this test process's own descriptors.
fn set_open_file_limit(
    pid: u32,
    limit: u64,
) {
    let target = pid as libc::pid_t;
    let mut current = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `prlimit` reads the limit into the local `current` and changes nothing.
    let read = unsafe {
        libc::prlimit(
            target,
            libc::RLIMIT_NOFILE,
            std::ptr::null(),
            &raw mut current,
        )
    };
    assert_eq!(read, 0, "the server's open-file limit can be read");
    let wanted = libc::rlimit {
        rlim_cur: libc::rlim_t::try_from(limit)
            .expect("the limit fits in the platform's limit type")
            .min(current.rlim_max),
        rlim_max: current.rlim_max,
    };
    // SAFETY: `prlimit` writes the local `wanted` as the server's soft limit.
    let written = unsafe {
        libc::prlimit(
            target,
            libc::RLIMIT_NOFILE,
            &raw const wanted,
            std::ptr::null_mut(),
        )
    };
    assert_eq!(written, 0, "the server's open-file limit can be lowered");
}

/// How many processor clock ticks a process has used.
///
/// What:
///  Reads the user and system times from `/proc/<pid>/stat` after the command name.
/// Why:
///  A full door that gives its reserve up in a loop burns processor time while no client waits.
fn process_cpu_ticks(pid: u32) -> u64 {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).expect("reading the server's stat");
    let (_name, rest) = stat
        .rsplit_once(") ")
        .expect("the stat names its command in parentheses");
    let fields: Vec<&str> = rest.split_whitespace().collect();
    let user_ticks: u64 = fields[11].parse().expect("the user time is a number");
    let system_ticks: u64 = fields[12].parse().expect("the system time is a number");
    return user_ticks + system_ticks;
}

/// A full AT Driver door waits for a client without spending the processor.
///
/// What:
///  Starts a session,
///  lowers its open-file limit until one descriptor place is free,
///  fills that place with a silent client,
///  and measures how much processor time the accept loop spends while no client waits.
/// Why:
///  Linux answers `accept` with `EMFILE` before it looks whether a client waits,
///  so a door that gives its reserve up on every pass spins with nothing to do.
#[test]
fn a_full_at_driver_door_waits_for_a_client_without_spending_the_processor() {
    let scratch = Scratch::new("full-waits").expect("making the test runtime folder");
    let runtime = scratch.directory.clone();
    let control_socket = scratch.control_socket();
    let port = free_loopback_port().expect("picking a free loopback port");
    let number = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let log_path = runtime.join(format!("full-{number}.log"));
    let log_file = File::create(&log_path).expect("creating the session log");
    let mut command = mount_session_command(&runtime, &control_socket, port, log_file);
    command.process_group(0);
    let child = command.spawn().expect("starting the compositor session");
    let guard = ChildGuard {
        child,
    };
    let deadline = Instant::now() + ORCA_READY_BOUND;
    let probe = loop {
        match TcpStream::connect((Ipv4Addr::LOCALHOST, port)) {
            Ok(stream) => break stream,
            Err(error) => {
                if Instant::now() >= deadline {
                    panic!("the AT Driver port did not start listening: {error}");
                }
                std::thread::sleep(CONNECT_RETRY_PAUSE);
            }
        }
    };
    drop(probe);
    wait_for_orca_ready(&control_socket, Instant::now() + ORCA_READY_BOUND);
    std::thread::sleep(Duration::from_millis(200));
    let pid = guard.child.id();
    let open = open_descriptor_numbers(pid);
    let limit = limit_leaving_one_free_place(&open);
    set_open_file_limit(pid, limit);
    let _client = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .expect("connecting the one client the free place takes");
    std::thread::sleep(Duration::from_millis(200));
    let before = process_cpu_ticks(pid);
    std::thread::sleep(Duration::from_millis(500));
    let after = process_cpu_ticks(pid);
    let spent = after.saturating_sub(before);
    assert!(
        spent <= 3,
        "the AT Driver door spent {spent} processor ticks in 500 ms while no client waited, so it gave its reserve up in a loop"
    );
}
