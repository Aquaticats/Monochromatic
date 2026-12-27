//! What:
//! Writes the one question to the user manager as a message of D-Bus,
//! and takes the answer apart again.
//! Why:
//! D-Bus is the way services of a Linux desktop talk to each other,
//! and each message is a row of bytes with fixed places.
//! Nothing here opens a socket or waits,
//! so all of it can be tested with bytes written by hand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function callBytes(serial: number): Uint8Array
//! export function readEnvironment(message: Uint8Array, bodyStart: number): string[] | undefined
//! ```

/// The D-Bus object path of the user manager.
const MANAGER_PATH: &str = "/org/freedesktop/systemd1";
/// The D-Bus interface that reads a property.
const PROPERTIES_INTERFACE: &str = "org.freedesktop.DBus.Properties";
/// The manager interface whose property is read.
const MANAGER_INTERFACE: &str = "org.freedesktop.systemd1.Manager";
/// The property that carries the manager's environment block.
const ENVIRONMENT_PROPERTY: &str = "Environment";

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
/// `pub(super) fn call_bytes(serial: u32) -> Vec<u8>` encodes `Properties.Get(org.freedesktop.systemd1.Manager, Environment)`.
/// Why:
/// The private socket answers the call only with the manager's destination name on it,
/// measured on systemd 262.3 on 2026-12-27.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const callBytes = (serial: number) => encodeMethodCall('/org/freedesktop/systemd1', 'org.freedesktop.DBus.Properties', 'Get', ['org.freedesktop.systemd1.Manager', 'Environment'], serial, 'org.freedesktop.systemd1');
/// ```
pub(super) fn call_bytes(serial: u32) -> Vec<u8> {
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
/// `pub(super) fn align_up(at: usize, boundary: usize) -> usize` answers the next offset at or after `at` on `boundary`.
/// Why:
/// Decoding a reply aligns values from the message's first byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const alignUp = (at: number, boundary: number) => Math.ceil(at / boundary) * boundary;
/// ```
pub(super) fn align_up(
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
/// `pub(super) fn read_u32(bytes: &[u8], at: usize) -> Option<u32>` reads one little-endian number.
/// Why:
/// Reply lengths and serials are read at checked offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readU32 = (bytes: Uint8Array, at: number): number | undefined => bytes.length >= at + 4 ? new DataView(bytes.buffer).getUint32(at, true) : undefined;
/// ```
pub(super) fn read_u32(
    bytes: &[u8],
    at: usize,
) -> Option<u32> {
    let slice: &[u8] = bytes.get(at..at.checked_add(4)?)?;
    return Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]));
}

/// What:
/// `pub(super) fn message_length(bytes: &[u8]) -> Option<usize>` is the whole size a D-Bus message says it has.
/// Why:
/// A socket read can hold part of a message or several messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function messageLength(bytes: Uint8Array): number | undefined { if (bytes.length < 16 || bytes[0] !== 0x6c) return undefined; const body = readU32(bytes, 4); const fields = readU32(bytes, 12); return alignUp(16 + fields, 8) + body; }
/// ```
pub(super) fn message_length(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < 16 || bytes[0] != b'l' {
        return None;
    }
    let body: usize = usize::try_from(read_u32(bytes, 4)?).ok()?;
    let fields: usize = usize::try_from(read_u32(bytes, 12)?).ok()?;
    let body_start: usize = align_up(16usize.checked_add(fields)?, 8);
    return body_start.checked_add(body);
}

/// What:
/// `pub(super) fn reply_serial_of(message: &[u8], fields_end: usize) -> Option<u32>` reads the serial a reply answers.
/// Why:
/// The manager can send other messages before the reply,
/// and only the matching serial is the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replySerialOf(message: Uint8Array, fieldsEnd: number): number | undefined { /* walk header fields until field code 5 */ }
/// ```
pub(super) fn reply_serial_of(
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
/// `pub(super) fn read_environment(message: &[u8], body_start: usize) -> Option<Vec<String>>` reads the `as` variant body
/// of `Properties.Get` for `Environment`.
/// Why:
/// The manager answers with a variant holding a list of `NAME=VALUE` strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readEnvironment(message: Uint8Array, bodyStart: number): string[] | undefined { /* variant 'as', array length, strings */ }
/// ```
pub(super) fn read_environment(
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
