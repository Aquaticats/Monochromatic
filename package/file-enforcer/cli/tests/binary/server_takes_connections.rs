//! What:
//!  The shared check of the decision that no server may stop taking connections,
//! run against the real `file-enforcer` server and brought into all six states.
//! Why:
//!  Every client that reaches the server,
//!  whether the work is stuck,
//!  the server is full,
//!  out of files or threads,
//!  starting or ending,
//!  must be taken and told something within a short time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! aServerAlwaysTakesConnections({ start, connect, firstWords, saidSomething, makeWorkStick, askToEnd });
//! ```
#![cfg(target_os = "linux")]

/// The harness that gives each server its own scratch worktree and runtime folder.
use crate::support::Harness;
/// What:
///  The shared check and its records of a new client's answer.
/// Why:
///  The check starts a fresh real server for each of the six states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aServerAlwaysTakesConnections, ServerAnswer, ServerConnection, ServerUnderCheck } from 'a-server-always-takes-connections';
/// ```
use a_server_always_takes_connections::{
    ServerAnswer,
    ServerConnection,
    ServerUnderCheck,
    a_server_always_takes_connections,
};
/// What:
///  The message reader of the shared listener's answer.
/// Why:
///  The listener sends one message before the JSON-RPC lines,
///  saying it served,
///  is full or is ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::messages::read_message;
/// What:
///  The build identity and worktree identity the handshake carries.
/// Why:
///  The server speaks the shared greeting only after a valid handshake is ready to follow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildIdentity, worktreeIdentity } from 'monochromatic-file-enforcer/identity';
/// ```
use monochromatic_file_enforcer::identity::{
    build_identity,
    worktree_identity,
};
/// What:
///  The JSON object builder the handshake request uses.
/// Why:
///  Field order matters to the protocol's messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { object } from 'monochromatic-file-enforcer/json_build';
/// ```
use monochromatic_file_enforcer::json_build::object;
/// What:
///  The protocol version and the line builder of the JSON-RPC requests.
/// Why:
///  The probe's first words are a handshake followed by a run request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROTOCOL_VERSION, requestLine } from 'monochromatic-file-enforcer/rpc_protocol';
/// ```
use monochromatic_file_enforcer::rpc_protocol::{
    PROTOCOL_VERSION,
    request_line,
};
/// What:
///  A parsed JSON value.
/// Why:
///  The reply lines are JSON objects whose id tells the response apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;
/// What:
///  A value of any type,
///  kept alive as the check's guard.
/// Why:
///  The check holds the blocked work open until the state ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `unknown`.
/// ```
use std::any::Any;
/// What:
///  A text made into the byte string a C function reads.
/// Why:
///  Making the input FIFO names its path as a null-terminated C string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Buffer.from(path + '\0')`.
/// ```
use std::ffi::CString;
/// What:
///  An open file that keeps the FIFO's reader blocked.
/// Why:
///  An open writer with no bytes written keeps the server's run waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fs.openSync(fifo, 'w')`.
/// ```
use std::fs::File;
/// What:
///  The input and output traits and the failure type.
/// Why:
///  Reading a line,
///  writing a request and reporting a timeout all use them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`, `Readable`, `Writable`.
/// ```
use std::io::{
    self,
    Read,
    Write,
};
/// What:
///  Constructing an owned file from a raw descriptor.
/// Why:
///  The FIFO is opened with the C call to avoid blocking before the server reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new FileHandle(fd)`.
/// ```
use std::os::fd::FromRawFd;
/// What:
///  The bytes of an operating-system path.
/// Why:
///  The FIFO path is passed to the C call as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Buffer.from(path)`.
/// ```
use std::os::unix::ffi::OsStrExt;
/// What:
///  The file size and modification time of the server executable.
/// Why:
///  The handshake names the build identity the server computes from its own executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fs.statSync(path).size` and `mtimeMs`.
/// ```
use std::os::unix::fs::MetadataExt;
/// What:
///  A local Unix connection.
/// Why:
///  The probe connects to the server's socket file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `net.connect(path)`.
/// ```
use std::os::unix::net::UnixStream;
/// What:
///  A borrowed path.
/// Why:
///  The fixture paths are only read while the socket path is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `string`.
/// ```
use std::path::Path;
/// What:
///  A point in time and a length of time.
/// Why:
///  Every connect,
///  open and FIFO wait has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Date.now()` and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  How long one state's setup and probe waits.
/// Why:
///  A local answer arrives at once,
///  and a stuck server fails the check within this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_BOUND = 10_000;
/// ```
const STATE_BOUND: Duration = Duration::from_secs(10);
/// What:
///  How long the check waits between a failed connect and the next try.
/// Why:
///  The just-started state retries until the server binds its socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RETRY_PAUSE = 10;
/// ```
const RETRY_PAUSE: Duration = Duration::from_millis(10);
/// What:
///  The idle seconds given each started server.
/// Why:
///  The check kills the process itself and a short idle time would close the door during a state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDLE_SECONDS = '600';
/// ```
const IDLE_SECONDS: &str = "600";
/// What:
///  The answer the shared listener sends when it takes a connection.
/// Why:
///  The client consumes this message before the JSON-RPC lines begin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVED = 'served';
/// ```
const SERVED: &[u8] = b"served";

/// What:
///  The build identity the started executable reports.
/// Why:
///  The test process runs a different executable,
///  so its own `build_identity` names another file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serverBuildIdentity(): string
/// ```
fn server_build_identity() -> String {
    // The core library's version is the first field of the identity it computes for this test binary.
    let version = build_identity()
        .split(':')
        .next()
        .expect("an identity holds a version")
        .to_string();
    let executable: &Path = Path::new(env!("CARGO_BIN_EXE_file-enforcer"));
    let metadata = std::fs::metadata(executable).expect("the server executable has metadata");
    let modified = metadata.mtime_nsec() + metadata.mtime() * 1_000_000_000;
    return format!("{version}:{}:{modified}", metadata.len());
}

/// What:
///  The handshake line the server's own executable accepts for `root`.
/// Why:
///  The probe's first request must pass the handshake before its run request is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handshakeLine(root: string): string
/// ```
fn handshake_line(root: &Path) -> String {
    let worktree = worktree_identity(root).expect("the fixture root has an identity");
    let params = object(&[
        ("protocolVersion", Value::from(PROTOCOL_VERSION)),
        ("buildId", Value::from(server_build_identity())),
        ("worktree", worktree),
    ]);
    return request_line(1, "handshake", params);
}

/// What:
///  The run request line for `config` with request id `id`.
/// Why:
///  The probe's second request must do the server's serialized work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runLine(id: number, config: string): string
/// ```
fn run_line(
    id: u64,
    config: &Path,
) -> String {
    let params = object(&[
        ("mode", Value::from("check")),
        ("configPath", Value::from(config.display().to_string())),
    ]);
    return request_line(id, "run", params);
}

/// What:
///  Reads one line from `reader` with the connection's timeout in force.
/// Why:
///  The probe reads the handshake reply before waiting for the run reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLine(reader: Readable): Uint8Array // empty on close
/// ```
fn read_one_line(reader: &mut dyn Read) -> io::Result<Vec<u8>> {
    let mut line: Vec<u8> = Vec::new();
    let mut byte: [u8; 1] = [0; 1];
    loop {
        match reader.read(&mut byte) {
            Ok(0) => return Ok(line),
            Ok(_) => {
                line.push(byte[0]);
                if byte[0] == b'\n' {
                    return Ok(line);
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
}

/// What:
///  Whether a read failure is the connection's timeout.
/// Why:
///  A timeout means the server accepted the connection but said no more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTimeout = (error: Error) => error.code === 'ETIMEDOUT' || error.code === 'EAGAIN';
/// ```
fn is_timeout(error: &io::Error) -> bool {
    return error.kind() == io::ErrorKind::WouldBlock
        || error.kind() == io::ErrorKind::TimedOut;
}

/// What:
///  Whether a read failure is the client's peer closing its side.
/// Why:
///  A reset or broken pipe before any byte is a connection closed without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isClosed = (error: Error) => error.code === 'ECONNRESET' || error.code === 'EPIPE';
/// ```
fn is_peer_closed(error: &io::Error) -> bool {
    return error.kind() == io::ErrorKind::ConnectionReset
        || error.kind() == io::ErrorKind::BrokenPipe;
}

/// What:
///  Reads a new client's answer and says whether the server answered its run request.
/// Why:
///  The shared listener's greeting or refusal starts with a field count,
///  not `{`,
///  while an old server's handshake reply starts with `{` and is not yet the run's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function saidSomething(connection: ServerConnection): ServerAnswer
/// ```
fn said_something(connection: &mut dyn ServerConnection) -> ServerAnswer {
    let mut first: [u8; 1] = [0; 1];
    match connection.read(&mut first) {
        Ok(0) => return ServerAnswer::ClosedWithoutWord,
        Ok(_) => {}
        Err(error) if is_peer_closed(&error) => return ServerAnswer::ClosedWithoutWord,
        Err(error) if is_timeout(&error) => return ServerAnswer::SaidNothing,
        Err(_) => return ServerAnswer::ClosedWithoutWord,
    }
    if first[0] != b'{' {
        return ServerAnswer::SaidSomething;
    }
    let mut line: Vec<u8> = vec![first[0]];
    loop {
        let rest = match read_one_line(connection) {
            Ok(rest) => rest,
            Err(error) if is_timeout(&error) => return ServerAnswer::SaidNothing,
            Err(error) if is_peer_closed(&error) => return ServerAnswer::ClosedWithoutWord,
            Err(_) => return ServerAnswer::ClosedWithoutWord,
        };
        if rest.is_empty() {
            return ServerAnswer::ClosedWithoutWord;
        }
        line.extend_from_slice(&rest);
        let Ok(message) = serde_json::from_slice::<Value>(&line) else {
            return ServerAnswer::SaidSomething;
        };
        if message["id"].as_u64() == Some(2) {
            return ServerAnswer::SaidSomething;
        }
        if message["id"].as_u64() != Some(1) {
            return ServerAnswer::SaidSomething;
        }
        line.clear();
    }
}

/// What:
///  The time left until `deadline`,
///  or a timeout failure.
/// Why:
///  Every connect,
///  write and wait in one state shares the check's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remaining(deadline: number): number // throws when the bound passed
/// ```
fn remaining(deadline: Instant) -> io::Result<Duration> {
    match deadline.checked_duration_since(Instant::now()) {
        Some(left) if !left.is_zero() => return Ok(left),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the state's bound ran out",
            ));
        }
    }
}

/// What:
///  Connects to the server before `deadline` and reads the shared listener's served answer.
/// Why:
///  A new client of the mended server must first consume the library's greeting message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectWithGreeting(socket: string, deadline: number): Socket
/// ```
fn connect_with_greeting(
    socket: &Path,
    deadline: Instant,
) -> io::Result<UnixStream> {
    loop {
        let left = remaining(deadline)?;
        match UnixStream::connect(socket) {
            Ok(mut stream) => {
                stream.set_read_timeout(Some(left))?;
                let greeting = read_message(&mut stream)?;
                stream.set_read_timeout(None)?;
                let Some(fields) = greeting else {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "the server closed before greeting the connection",
                    ));
                };
                if fields.len() != 1 || fields[0].as_slice() != SERVED {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "the server did not answer served",
                    ));
                }
                return Ok(stream);
            }
            Err(error) => {
                if Instant::now() >= deadline {
                    return Err(error);
                }
                std::thread::sleep(RETRY_PAUSE.min(left));
            }
        }
    }
}

/// What:
///  Opens the FIFO for writing once the server has opened its reading end.
/// Why:
///  The server's run blocks on the FIFO while holding the run lock,
///  and the open writer with no bytes written keeps it blocked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFifoWriter(fifo: string, deadline: number): File
/// ```
fn open_fifo_writer(
    fifo: &Path,
    deadline: Instant,
) -> io::Result<File> {
    let name = CString::new(fifo.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "the FIFO path has a null"))?;
    loop {
        let left = remaining(deadline)?;
        // SAFETY: `name` is a live null-terminated path and the flags name no memory.
        let descriptor = unsafe {
            libc::open(
                name.as_ptr(),
                libc::O_WRONLY | libc::O_NONBLOCK | libc::O_CLOEXEC,
            )
        };
        if descriptor >= 0 {
            // SAFETY: the descriptor was just opened and is owned by this call only.
            return Ok(unsafe { File::from_raw_fd(descriptor) });
        }
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::ENXIO)
            && error.raw_os_error() != Some(libc::ENOENT)
        {
            return Err(error);
        }
        std::thread::sleep(RETRY_PAUSE.min(left));
    }
}

/// What:
///  Brings the server's only serialized work to a stop on a FIFO source.
/// Why:
///  The run holds the run lock until the test's guard drops the FIFO writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeWorkStick(bound: number): File
/// ```
fn make_work_stick(
    socket: &Path,
    handshake: &str,
    blocking_config: &Path,
    fifo: &Path,
    time_left: Duration,
) -> io::Result<Box<dyn Any>> {
    let deadline = Instant::now() + time_left;
    let mut stream = connect_with_greeting(socket, deadline)?;
    stream.set_write_timeout(Some(remaining(deadline)?))?;
    let requests = format!("{handshake}{}", run_line(2, blocking_config));
    stream.write_all(requests.as_bytes())?;
    let writer = open_fifo_writer(fifo, deadline)?;
    return Ok(Box::new(writer) as Box<dyn Any>);
}

/// What:
///  Asks the running server to end and waits until its socket file is gone.
/// Why:
///  The next new client then meets a server that is ending or a closed door.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askToEnd(socket: string, handshake: string, bound: number): void
/// ```
fn ask_to_end(
    socket: &Path,
    handshake: &str,
    time_left: Duration,
) -> io::Result<()> {
    let deadline = Instant::now() + time_left;
    let mut stream = connect_with_greeting(socket, deadline)?;
    set_both_timeouts(&stream, remaining(deadline)?)?;
    let shutdown = request_line(3, "shutdown", Value::Null);
    stream.write_all(format!("{handshake}{shutdown}").as_bytes())?;
    let first = read_one_line(&mut stream)?;
    let second = read_one_line(&mut stream)?;
    if first.is_empty() || second.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "the server closed before answering the ending request",
        ));
    }
    while std::fs::symlink_metadata(socket).is_ok() {
        let left = remaining(deadline)?;
        std::thread::sleep(RETRY_PAUSE.min(left));
    }
    return Ok(());
}

/// What:
///  Sets the timeout of both a read and a write on a Unix stream.
/// Why:
///  One call bounds the ending request's answer wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// socket.setTimeout(ms);
/// ```
fn set_both_timeouts(
    stream: &UnixStream,
    timeout: Duration,
) -> io::Result<()> {
    stream.set_read_timeout(Some(timeout))?;
    return stream.set_write_timeout(Some(timeout));
}

/// What:
///  Checks that the real server takes a new client in all six states.
/// Why:
///  The decision applies to every server of the repository,
///  and the shared check starts a fresh process for each state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('takes a new client in every state', () => { ... });
/// ```
#[test]
fn the_server_takes_a_new_client_in_every_state() {
    let harness = Harness::new();
    let root = harness.repo.path().to_path_buf();
    let blocking_config = root.join("blocking.config.jsonc");
    let fifo = root.join("blocking-source");
    harness.write(
        "file-enforcer.config.jsonc",
        r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": ["x"]}]}"#,
    );
    harness.write(
        "blocking.config.jsonc",
        r#"{"rules": [{"kind": "concat", "id": "b", "output": "blocked.txt", "parts": [{"file": "blocking-source"}]}]}"#,
    );
    let fifo_name = CString::new(fifo.as_os_str().as_bytes()).expect("the FIFO path has no null");
    // SAFETY: `fifo_name` is a live null-terminated path and the mode names only permissions.
    let made = unsafe { libc::mkfifo(fifo_name.as_ptr(), 0o600) };
    assert_eq!(
        made,
        0,
        "the blocking input FIFO is made: {}",
        io::Error::last_os_error()
    );
    let socket = harness.runtime.path().join("shared-check.sock");
    let root_text = root.display().to_string();
    let socket_text = socket.display().to_string();
    let config = root.join("file-enforcer.config.jsonc");
    let handshake = handshake_line(&root);
    let first_words = format!("{handshake}{}", run_line(2, &config));
    let start = || -> std::process::Command {
        return harness.command(&[
            "serve",
            "--root",
            &root_text,
            "--socket",
            &socket_text,
            "--idle-seconds",
            IDLE_SECONDS,
        ]);
    };
    let connect_socket = socket.clone();
    let connect = move |_time_left: Duration| -> io::Result<Box<dyn ServerConnection>> {
        let stream = UnixStream::connect(&connect_socket)?;
        return Ok(Box::new(stream) as Box<dyn ServerConnection>);
    };
    let stick_socket = socket.clone();
    let stick_handshake = handshake.clone();
    let stick_config = blocking_config.clone();
    let stick_fifo = fifo.clone();
    let make_stick = move |time_left: Duration| -> io::Result<Box<dyn Any>> {
        return make_work_stick(
            &stick_socket,
            &stick_handshake,
            &stick_config,
            &stick_fifo,
            time_left,
        );
    };
    let end_socket = socket.clone();
    let end_handshake = handshake.clone();
    let ask_end = move |time_left: Duration| -> io::Result<()> {
        return ask_to_end(&end_socket, &end_handshake, time_left);
    };
    let server = ServerUnderCheck {
        start: &start,
        connect: &connect,
        first_words: first_words.as_bytes(),
        said_something: &said_something,
        make_work_stick: &make_stick,
        ask_to_end: &ask_end,
        serves_at_once: 4,
        bound: Some(STATE_BOUND),
    };
    a_server_always_takes_connections(server).expect("the server always takes connections");
}
