//! What:
//! The four XDG folders the account's user manager uses,
//! asked over the manager's own private socket without starting a program.
//! Why:
//! A call of Podman that uses other XDG folders than the manager's service would clean is not the person's own storage.
//! When the manager cannot be asked,
//! the caller falls back to the usual places.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function askTheAccountsManager(uid: number): ManagerXdgFolders | undefined
//! ```

/// Import the I/O traits and error kind used while waiting for an answer.
use std::io::{
    self,
    Read,
    Write,
};
/// Import the file metadata check that tells a socket from a plain file.
use std::os::unix::fs::FileTypeExt;
/// Import the Unix stream socket and its read/write helpers.
use std::os::unix::net::UnixStream;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the wall-clock bound of one exchange.
use std::time::{
    Duration,
    Instant,
};

/// What:
/// The writing and reading of the messages,
/// in a file of its own.
/// Why:
/// This file holds the conversation:
/// it opens the socket,
/// logs in and waits for the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as messages from './manager_xdg_folders/messages_of_the_session_bus';
/// ```
mod messages_of_the_session_bus;

/// What:
/// What the conversation needs of those messages.
/// Why:
/// It sends one question,
/// has to know where a message ends and whether it answers that question,
/// and hands on the environment in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { alignUp, callBytes, messageLength, readEnvironment, readU32, replySerialOf } from './manager_xdg_folders/messages_of_the_session_bus';
/// ```
use self::messages_of_the_session_bus::{
    align_up,
    call_bytes,
    message_length,
    read_environment,
    read_u32,
    reply_serial_of,
};

/// How long the manager has to answer.
/// Why:
/// The answer is only a fallback to the usual places when it misses,
/// and the call of podman must not wait on a silent manager.
/// It rests on a real measurement of the question on 2026-12-27 in a container of this machine
/// (the CachyOS image,
/// systemd as the container's first process,
/// the user manager of the container's git user):
/// twenty questions over `/run/user/<uid>/systemd/private` took 0.803 to 1.678 ms,
/// median 0.953 ms
/// (the run's scratch log `keep/manager-timing.log`).
/// 200 ms is over a hundred times the slowest of them,
/// and a silent manager delays one call by no more than a fifth of a second.
const ANSWER_LIMIT: Duration = Duration::from_millis(200);

/// What:
/// `ManagerXdgFolders` holds the manager's four XDG folder values when it names them.
/// Why:
/// `None` for one field means the manager leaves that folder at the usual place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManagerXdgFolders = { dataHome?: string; configHome?: string; stateHome?: string; runtimeDir?: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ManagerXdgFolders {
    /// The manager's `XDG_DATA_HOME`.
    pub data_home: Option<PathBuf>,
    /// The manager's `XDG_CONFIG_HOME`.
    pub config_home: Option<PathBuf>,
    /// The manager's `XDG_STATE_HOME`.
    pub state_home: Option<PathBuf>,
    /// The manager's `XDG_RUNTIME_DIR`.
    pub runtime_dir: Option<PathBuf>,
}

/// What:
/// `fn read_line(stream: &mut UnixStream, deadline: Instant) -> Option<String>` reads one CRLF-terminated
/// login answer within the deadline.
/// Why:
/// The D-Bus login starts with one text line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLine(stream: UnixStream, deadline: number): string | undefined { /* read bytes until CRLF, bounded */ }
/// ```
fn read_line(
    stream: &mut UnixStream,
    deadline: Instant,
) -> Option<String> {
    let mut answer: Vec<u8> = Vec::new();
    let mut byte: [u8; 1] = [0; 1];
    while !answer.ends_with(b"\r\n") && answer.len() < 512 {
        let left: Duration = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return None;
        }
        let _ = stream.set_read_timeout(Some(left));
        match stream.read(&mut byte) {
            Ok(0) => return None,
            Ok(_) => answer.push(byte[0]),
            Err(_) => return None,
        }
    }
    let text: String = String::from_utf8_lossy(&answer).into_owned();
    return text.lines().next().map(str::to_string);
}

/// What:
/// `LOGIN_SETTLE: Duration = Duration::from_millis(1)` is the pause after the D-Bus `BEGIN` line before the call.
/// Why:
/// systemd's private socket passes the login line to its parser and drops bytes that arrived in the same read;
/// measured on 2026-12-27 in a container with systemd as its first process,
/// sending `BEGIN` and the call in one write timed out after one second,
/// while two writes with the pause answered in 0.803 to 1.678 ms.
/// It costs one pause only when the manager is asked,
/// which is once per checkout per day,
/// and it lies inside the same 200 ms bound.
const LOGIN_SETTLE: Duration = Duration::from_millis(1);

/// What:
/// `fn authenticate(stream: &mut UnixStream, uid: u32, deadline: Instant) -> bool` performs the D-Bus
/// EXTERNAL login.
/// Why:
/// The private manager socket requires the caller's own user id before messages,
/// and the pause after `BEGIN` lets the manager read the login line before any message arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function authenticate(stream: UnixStream, uid: number, deadline: number): boolean { send `\0AUTH EXTERNAL <hex uid>\r\n`, require `OK`, send `BEGIN\r\n`, wait `LOGIN_SETTLE`; }
/// ```
fn authenticate(
    stream: &mut UnixStream,
    uid: u32,
    deadline: Instant,
) -> bool {
    let mut token: String = String::new();
    for byte in uid.to_string().bytes() {
        token.push_str(&format!("{byte:02x}"));
    }
    let request: String = format!("\0AUTH EXTERNAL {token}\r\n");
    if stream.write_all(request.as_bytes()).is_err() || stream.flush().is_err() {
        return false;
    }
    let Some(answer) = read_line(stream, deadline) else {
        return false;
    };
    if !answer.starts_with("OK ") {
        return false;
    }
    if stream.write_all(b"BEGIN\r\n").is_err() || stream.flush().is_err() {
        return false;
    }
    // What: `sleep` waits one millisecond after the login line.
    // Why: the manager drops a message that arrives in the same read as `BEGIN`.
    std::thread::sleep(LOGIN_SETTLE);
    return true;
}

/// What:
/// `fn query(socket: &Path, uid: u32) -> Option<Vec<String>>` connects,
/// logs in,
/// asks the manager for its environment and waits for the matching reply.
/// Why:
/// Every step is bounded by one deadline and any failure means the manager could not be told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function query(socket: string, uid: number): string[] | undefined { /* connect, auth, send callBytes(1), read messages until reply serial 1 */ }
/// ```
fn query(
    socket: &Path,
    uid: u32,
) -> Option<Vec<String>> {
    let metadata = std::fs::metadata(socket).ok()?;
    if !metadata.file_type().is_socket() {
        return None;
    }
    let deadline: Instant = Instant::now() + ANSWER_LIMIT;
    let mut stream: UnixStream = UnixStream::connect(socket).ok()?;
    let connect_left: Duration = deadline.saturating_duration_since(Instant::now());
    if connect_left.is_zero() {
        return None;
    }
    let _ = stream.set_read_timeout(Some(connect_left));
    let _ = stream.set_write_timeout(Some(connect_left));
    if !authenticate(&mut stream, uid, deadline) {
        return None;
    }
    let serial: u32 = 1;
    if stream.write_all(&call_bytes(serial)).is_err() || stream.flush().is_err() {
        return None;
    }
    let mut buffer: Vec<u8> = Vec::new();
    loop {
        if let Some(total) = message_length(&buffer)
            && buffer.len() >= total
        {
            let message: &[u8] = buffer.get(..total)?;
            let kind: u8 = *message.get(1)?;
            let fields_length: usize = usize::try_from(read_u32(message, 12)?).ok()?;
            let fields_end: usize = 16usize.checked_add(fields_length)?;
            let body_start: usize = align_up(fields_end, 8);
            let reply_serial: Option<u32> = reply_serial_of(message, fields_end);
            if reply_serial == Some(serial) {
                if kind == 3 {
                    return None;
                }
                if kind != 2 {
                    return None;
                }
                if message.len() < body_start {
                    return None;
                }
                return read_environment(message, body_start);
            }
            buffer.drain(..total);
            continue;
        }
        if buffer.len() >= (1 << 20) {
            return None;
        }
        let read_left: Duration = deadline.saturating_duration_since(Instant::now());
        if read_left.is_zero() {
            return None;
        }
        let _ = stream.set_read_timeout(Some(read_left));
        let mut chunk: [u8; 4096] = [0; 4096];
        match stream.read(&mut chunk) {
            Ok(0) => return None,
            Ok(count) => {
                if let Some(part) = chunk.get(..count) {
                    buffer.extend_from_slice(part);
                }
            }
            Err(error)
                if error.kind() == io::ErrorKind::WouldBlock
                    || error.kind() == io::ErrorKind::TimedOut =>
            {
                return None;
            }
            Err(_) => return None,
        }
    }
}

/// What:
/// `pub fn ask_the_accounts_manager_at(socket: &Path, uid: u32) -> Option<ManagerXdgFolders>` asks the user
/// manager that listens on `socket` for the XDG folders in its environment.
/// Why:
/// The caller needs the manager's own XDG values to compare with the process's environment,
/// and the tests point this at a socket of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function askTheAccountsManagerAt(socket: string, uid: number): ManagerXdgFolders | undefined { const entries = query(socket, uid); ... }
/// ```
pub fn ask_the_accounts_manager_at(
    socket: &Path,
    uid: u32,
) -> Option<ManagerXdgFolders> {
    let entries: Vec<String> = query(socket, uid)?;
    let mut folders: ManagerXdgFolders = ManagerXdgFolders::default();
    for entry in entries {
        let Some((name, value)) = entry.split_once('=') else {
            continue;
        };
        if value.is_empty() {
            continue;
        }
        let path: PathBuf = PathBuf::from(value);
        match name {
            "XDG_DATA_HOME" => folders.data_home = Some(path),
            "XDG_CONFIG_HOME" => folders.config_home = Some(path),
            "XDG_STATE_HOME" => folders.state_home = Some(path),
            "XDG_RUNTIME_DIR" => folders.runtime_dir = Some(path),
            _ => {}
        }
    }
    return Some(folders);
}

/// What:
/// `pub fn ask_the_accounts_manager(uid: u32) -> Option<ManagerXdgFolders>` asks the user manager of `uid`
/// over its private socket.
/// Why:
/// The caller needs the manager's own XDG values to compare with the process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function askTheAccountsManager(uid: number): ManagerXdgFolders | undefined { return askTheAccountsManagerAt(`/run/user/${uid}/systemd/private`, uid); }
/// ```
pub fn ask_the_accounts_manager(uid: u32) -> Option<ManagerXdgFolders> {
    let socket: PathBuf = PathBuf::from(format!("/run/user/{uid}/systemd/private"));
    return ask_the_accounts_manager_at(&socket, uid);
}

/// The tests of the D-Bus reply reader.
#[cfg(test)]
#[path = "manager_xdg_folders_tests.rs"]
mod manager_xdg_folders_tests;
