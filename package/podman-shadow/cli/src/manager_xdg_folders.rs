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

/// How long the manager has to answer.
/// Why:
/// The answer is only a fallback to the usual places when it misses,
/// and the call of podman must not wait on a silent manager.
/// It rests on a real measurement of the question on 2026-12-27 in a container of this machine
/// (the CachyOS image,
/// systemd as the container's first process,
/// the user manager of the container's git user):
/// twenty questions over `/run/user/<uid>/systemd/private` took 0.853 to 1.713 ms,
/// median 0.887 ms
/// (`keep/manager-timing.log` of the run's scratch folder).
/// 200 ms is over a hundred times the slowest of them,
/// and a silent manager delays one call by no more than a fifth of a second.
const ANSWER_LIMIT: Duration = Duration::from_millis(200);

/// The D-Bus object path of the user manager.
const MANAGER_PATH: &str = "/org/freedesktop/systemd1";
/// The D-Bus interface that reads a property.
const PROPERTIES_INTERFACE: &str = "org.freedesktop.DBus.Properties";
/// The manager interface whose property is read.
const MANAGER_INTERFACE: &str = "org.freedesktop.systemd1.Manager";
/// The property that carries the manager's environment block.
const ENVIRONMENT_PROPERTY: &str = "Environment";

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
/// `fn pad(bytes: &mut Vec<u8>, boundary: usize)` pads a D-Bus message to the next aligned offset.
/// Why:
/// Every D-Bus value starts on its own boundary measured from the message's first byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pad(bytes: number[], boundary: number): void { while (bytes.length % boundary !== 0) bytes.push(0); }
/// ```
fn pad(
    bytes: &mut Vec<u8>,
    boundary: usize,
) {
    while bytes.len() % boundary != 0 {
        bytes.push(0);
    }
}

/// What:
/// `fn write_u32(bytes: &mut Vec<u8>, value: u32)` writes one little-endian D-Bus number.
/// Why:
/// Lengths,
/// serials and header lengths are all 32-bit little-endian fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeU32(bytes: number[], value: number): void { bytes.push(value & 255, ...); }
/// ```
fn write_u32(
    bytes: &mut Vec<u8>,
    value: u32,
) {
    pad(bytes, 4);
    bytes.extend(value.to_le_bytes());
}

/// What:
/// `fn write_string(bytes: &mut Vec<u8>, text: &str)` writes one D-Bus string.
/// Why:
/// The method's two arguments and header text fields share the string layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeString(bytes: number[], text: string): void { writeU32(bytes, text.length); bytes.push(...ascii, 0); }
/// ```
fn write_string(
    bytes: &mut Vec<u8>,
    text: &str,
) {
    let length: u32 = u32::try_from(text.len()).unwrap_or(u32::MAX);
    write_u32(bytes, length);
    bytes.extend(text.as_bytes());
    bytes.push(0);
}

/// What:
/// `fn write_signature(bytes: &mut Vec<u8>, text: &str)` writes one D-Bus signature (a short type name).
/// Why:
/// Header fields and variants carry a signature before their value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeSignature(bytes: number[], text: string): void { bytes.push(text.length, ...ascii, 0); }
/// ```
fn write_signature(
    bytes: &mut Vec<u8>,
    text: &str,
) {
    let length: u8 = u8::try_from(text.len()).unwrap_or(u8::MAX);
    bytes.push(length);
    bytes.extend(text.as_bytes());
    bytes.push(0);
}

/// What:
/// `fn write_field(bytes: &mut Vec<u8>, code: u8, kind: &str, value: &str)` writes one header field as a variant.
/// Why:
/// The path,
/// interface,
/// member and body signature are all header fields of a method call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeField(bytes: number[], code: number, kind: string, value: string): void { pad(bytes, 8); bytes.push(code); writeSignature(bytes, kind); kind === 'g' ? writeSignature(bytes, value) : writeString(bytes, value); }
/// ```
fn write_field(
    bytes: &mut Vec<u8>,
    code: u8,
    kind: &str,
    value: &str,
) {
    pad(bytes, 8);
    bytes.push(code);
    write_signature(bytes, kind);
    if kind == "g" {
        write_signature(bytes, value);
    } else {
        write_string(bytes, value);
    }
}

/// What:
/// `fn call_bytes(serial: u32) -> Vec<u8>` encodes `Properties.Get(org.freedesktop.systemd1.Manager, Environment)`.
/// Why:
/// The private socket answers the call only with the manager's destination name on it,
/// measured on systemd 262.3 on 2026-12-27.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const callBytes = (serial: number) => encodeMethodCall('/org/freedesktop/systemd1', 'org.freedesktop.DBus.Properties', 'Get', ['org.freedesktop.systemd1.Manager', 'Environment'], serial, 'org.freedesktop.systemd1');
/// ```
fn call_bytes(serial: u32) -> Vec<u8> {
    let mut message: Vec<u8> = vec![0; 16];
    write_field(&mut message, 1, "o", MANAGER_PATH);
    write_field(&mut message, 6, "s", "org.freedesktop.systemd1");
    write_field(&mut message, 2, "s", PROPERTIES_INTERFACE);
    write_field(&mut message, 3, "s", "Get");
    write_field(&mut message, 8, "g", "ss");
    let fields_length: u32 = u32::try_from(message.len() - 16).unwrap_or(u32::MAX);
    pad(&mut message, 8);
    let body_start: usize = message.len();
    write_string(&mut message, MANAGER_INTERFACE);
    write_string(&mut message, ENVIRONMENT_PROPERTY);
    let body_length: u32 = u32::try_from(message.len() - body_start).unwrap_or(u32::MAX);
    message[0] = b'l';
    message[1] = 1;
    message[2] = 0;
    message[3] = 1;
    message[4..8].copy_from_slice(&body_length.to_le_bytes());
    message[8..12].copy_from_slice(&serial.to_le_bytes());
    message[12..16].copy_from_slice(&fields_length.to_le_bytes());
    return message;
}

/// What:
/// `fn align_up(at: usize, boundary: usize) -> usize` answers the next offset at or after `at` on `boundary`.
/// Why:
/// Decoding a reply aligns values from the message's first byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const alignUp = (at: number, boundary: number) => Math.ceil(at / boundary) * boundary;
/// ```
fn align_up(
    at: usize,
    boundary: usize,
) -> usize {
    let remainder: usize = at % boundary;
    if remainder == 0 {
        return at;
    }
    return at + boundary - remainder;
}

/// What:
/// `fn read_u32(bytes: &[u8], at: usize) -> Option<u32>` reads one little-endian number.
/// Why:
/// Reply lengths and serials are read at checked offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readU32 = (bytes: Uint8Array, at: number): number | undefined => bytes.length >= at + 4 ? new DataView(bytes.buffer).getUint32(at, true) : undefined;
/// ```
fn read_u32(
    bytes: &[u8],
    at: usize,
) -> Option<u32> {
    let slice: &[u8] = bytes.get(at..at.checked_add(4)?)?;
    return Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]));
}

/// What:
/// `fn message_length(bytes: &[u8]) -> Option<usize>` is the whole size a D-Bus message says it has.
/// Why:
/// A socket read can hold part of a message or several messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function messageLength(bytes: Uint8Array): number | undefined { if (bytes.length < 16 || bytes[0] !== 0x6c) return undefined; const body = readU32(bytes, 4); const fields = readU32(bytes, 12); return alignUp(16 + fields, 8) + body; }
/// ```
fn message_length(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < 16 || bytes[0] != b'l' {
        return None;
    }
    let body: usize = usize::try_from(read_u32(bytes, 4)?).ok()?;
    let fields: usize = usize::try_from(read_u32(bytes, 12)?).ok()?;
    let body_start: usize = align_up(16usize.checked_add(fields)?, 8);
    return body_start.checked_add(body);
}

/// What:
/// `fn reply_serial_of(message: &[u8], fields_end: usize) -> Option<u32>` reads the serial a reply answers.
/// Why:
/// The manager can send other messages before the reply,
/// and only the matching serial is the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replySerialOf(message: Uint8Array, fieldsEnd: number): number | undefined { /* walk header fields until field code 5 */ }
/// ```
fn reply_serial_of(
    message: &[u8],
    fields_end: usize,
) -> Option<u32> {
    let mut at: usize = 16;
    while at < fields_end {
        at = align_up(at, 8);
        let code: u8 = *message.get(at)?;
        let signature_length: usize = usize::from(*message.get(at.checked_add(1)?)?);
        let kind_at: usize = at.checked_add(2)?;
        let kind: u8 = *message.get(kind_at)?;
        let value_at: usize = kind_at.checked_add(signature_length)?.checked_add(1)?;
        match kind {
            b's' | b'o' => {
                let start: usize = align_up(value_at, 4);
                let length: usize = usize::try_from(read_u32(message, start)?).ok()?;
                let end: usize = start.checked_add(4)?.checked_add(length)?;
                if *message.get(end)? != 0 {
                    return None;
                }
                at = end.checked_add(1)?;
            }
            b'g' => {
                let length: usize = usize::from(*message.get(value_at)?);
                let end: usize = value_at.checked_add(1)?.checked_add(length)?;
                if *message.get(end)? != 0 {
                    return None;
                }
                at = end.checked_add(1)?;
            }
            b'u' => {
                let number_at: usize = align_up(value_at, 4);
                if code == 5 {
                    return read_u32(message, number_at);
                }
                at = number_at.checked_add(4)?;
            }
            _ => return None,
        }
    }
    return None;
}

/// What:
/// `fn read_environment(message: &[u8], body_start: usize) -> Option<Vec<String>>` reads the `as` variant body
/// of `Properties.Get` for `Environment`.
/// Why:
/// The manager answers with a variant holding a list of `NAME=VALUE` strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readEnvironment(message: Uint8Array, bodyStart: number): string[] | undefined { /* variant 'as', array length, strings */ }
/// ```
fn read_environment(
    message: &[u8],
    body_start: usize,
) -> Option<Vec<String>> {
    let mut at: usize = body_start;
    let signature_length: usize = usize::from(*message.get(at)?);
    at = at.checked_add(1)?;
    let signature: &[u8] = message.get(at..at.checked_add(signature_length)?)?;
    if signature != b"as" {
        return None;
    }
    at = at.checked_add(signature_length)?;
    if *message.get(at)? != 0 {
        return None;
    }
    at = align_up(at.checked_add(1)?, 4);
    let array_length: usize = usize::try_from(read_u32(message, at)?).ok()?;
    at = align_up(at.checked_add(4)?, 4);
    let end: usize = at.checked_add(array_length)?;
    if end > message.len() {
        return None;
    }
    let mut values: Vec<String> = Vec::new();
    while at < end {
        at = align_up(at, 4);
        let length: usize = usize::try_from(read_u32(message, at)?).ok()?;
        at = at.checked_add(4)?;
        let text: &[u8] = message.get(at..at.checked_add(length)?)?;
        if *message.get(at.checked_add(length)?)? != 0 {
            return None;
        }
        values.push(String::from_utf8_lossy(text).into_owned());
        at = at.checked_add(length)?.checked_add(1)?;
    }
    return Some(values);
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
