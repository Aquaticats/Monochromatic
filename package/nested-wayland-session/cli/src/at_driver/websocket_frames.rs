//! RFC 6455 WebSocket frame reading and writing for the AT Driver connections.
//!
//! Client frames must be masked and within the message bound;
//! server frames are unmasked and final.
//! Close payloads carry a status code and a shortened reason.

/// Standard I/O traits and error kinds for the TCP stream.
use std::io::{
    ErrorKind,
    Read,
    Write,
};
/// The loopback TCP stream type.
use std::net::TcpStream;

/// Largest WebSocket message payload accepted.
///
/// What:
///      `pub const MAXIMUM_MESSAGE_BYTES: usize = 1_048_576;`.
/// Why:
///      AT Driver commands and events are small;
///  one megabyte bounds memory while accepting any realistic settings or key list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAXIMUM_MESSAGE_BYTES = 1024 * 1024;
/// ```
pub const MAXIMUM_MESSAGE_BYTES: usize = 1_048_576;

/// WebSocket continuation frame opcode.
pub const OPCODE_CONTINUATION: u8 = 0x0;
/// WebSocket text frame opcode.
pub const OPCODE_TEXT: u8 = 0x1;
/// WebSocket binary frame opcode.
pub const OPCODE_BINARY: u8 = 0x2;
/// WebSocket close control frame opcode.
pub const OPCODE_CLOSE: u8 = 0x8;
/// WebSocket ping control frame opcode.
pub const OPCODE_PING: u8 = 0x9;
/// WebSocket pong control frame opcode.
pub const OPCODE_PONG: u8 = 0xa;


/// One complete client frame read from the stream.
///
/// What:
///      `pub struct ClientFrame { pub fin: bool, pub opcode: u8, pub payload: Vec<u8> }`.
/// Why:
///      The connection loop reassembles data fragments and answers control frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClientFrame = { fin: boolean; opcode: number; payload: Buffer };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientFrame {
    /// Whether this is the final fragment of a message or a complete control frame.
    pub fin: bool,
    /// The four-bit opcode.
    pub opcode: u8,
    /// Unmasked payload bytes.
    pub payload: Vec<u8>,
}

/// Why reading one client frame failed.
///
/// What:
///      `pub enum FrameReadError { Closed, Protocol(String), TooLarge }`.
/// Why:
///      The connection loop maps protocol errors to close code 1002 and oversized messages to 1009.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FrameReadError = "closed" | { protocol: string } | "tooLarge";
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameReadError {
    /// The peer closed the TCP connection.
    Closed,
    /// The frame violated RFC 6455 framing rules.
    Protocol(
        /// Description of the violation.
        String,
    ),
    /// The frame announced a payload above `MAXIMUM_MESSAGE_BYTES`.
    TooLarge,
}

/// Reads one masked client frame from the stream.
///
/// What:
///      `pub fn read_client_frame(stream: &mut TcpStream) -> Result<ClientFrame, FrameReadError>`.
///  Validates reserved bits,
///  masking,
///  control-frame limits,
///  and the maximum payload size before allocating the payload.
/// Why:
///      Every client-to-server frame must be masked and bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readClientFrame(stream: Socket): ClientFrame | FrameReadError { ... }
/// ```
pub fn read_client_frame(stream: &mut TcpStream) -> Result<ClientFrame, FrameReadError> {
    let mut header: [u8; 2] = [0; 2];
    if let Err(error) = stream.read_exact(&mut header) {
        if error.kind() == ErrorKind::UnexpectedEof
            || error.kind() == ErrorKind::ConnectionReset
            || error.kind() == ErrorKind::BrokenPipe
        {
            return Err(FrameReadError::Closed);
        }
        return Err(FrameReadError::Protocol(format!(
            "reading a WebSocket frame header: {error}"
        )));
    }
    let fin = (header[0] & 0x80) != 0;
    let reserved = header[0] & 0x70;
    let opcode = header[0] & 0x0f;
    let masked = (header[1] & 0x80) != 0;
    let short_length = header[1] & 0x7f;
    if reserved != 0 {
        return Err(FrameReadError::Protocol(
            "a WebSocket frame has reserved bits set".to_string(),
        ));
    }
    if !masked {
        return Err(FrameReadError::Protocol(
            "a client WebSocket frame was not masked".to_string(),
        ));
    }
    let is_control = (opcode & 0x08) != 0;
    if is_control && (!fin || short_length > 125) {
        return Err(FrameReadError::Protocol(
            "a WebSocket control frame must be final and at most 125 bytes".to_string(),
        ));
    }
    let payload_length: u64 = if short_length < 126 {
        u64::from(short_length)
    } else if short_length == 126 {
        let mut extended: [u8; 2] = [0; 2];
        read_exact_or_closed(stream, &mut extended)?;
        u64::from(u16::from_be_bytes(extended))
    } else {
        let mut extended: [u8; 8] = [0; 8];
        read_exact_or_closed(stream, &mut extended)?;
        let length = u64::from_be_bytes(extended);
        if length & 0x8000_0000_0000_0000 != 0 {
            return Err(FrameReadError::Protocol(
                "a WebSocket frame length has its high bit set".to_string(),
            ));
        }
        length
    };
    if payload_length > MAXIMUM_MESSAGE_BYTES as u64 {
        return Err(FrameReadError::TooLarge);
    }
    let length = match usize::try_from(payload_length) {
        Ok(value) => value,
        Err(_) => {
            return Err(FrameReadError::Protocol(
                "frame length does not fit memory".to_string(),
            ));
        }
    };
    let mut mask: [u8; 4] = [0; 4];
    read_exact_or_closed(stream, &mut mask)?;
    let mut payload: Vec<u8> = vec![0; length];
    if length > 0 {
        read_exact_or_closed(stream, &mut payload)?;
        for index in 0..length {
            payload[index] ^= mask[index % 4];
        }
    }
    let known = matches!(
        opcode,
        OPCODE_CONTINUATION | OPCODE_TEXT | OPCODE_BINARY | OPCODE_CLOSE | OPCODE_PING | OPCODE_PONG
    );
    if !known {
        return Err(FrameReadError::Protocol(format!(
            "unknown WebSocket opcode 0x{opcode:x}"
        )));
    }
    return Ok(ClientFrame {
        fin,
        opcode,
        payload,
    });
}

/// Reads exactly one frame part,
///  mapping a peer disconnect to `FrameReadError::Closed`.
///
/// What:
///      `fn read_exact_or_closed(stream: &mut TcpStream, buffer: &mut [u8]) -> Result<(), FrameReadError>`.
/// Why:
///      A closed peer partway through a frame is a disconnect rather than a protocol violation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readExactOrClosed(stream, length) { ... }
/// ```
fn read_exact_or_closed(
    stream: &mut TcpStream,
    buffer: &mut [u8],
) -> Result<(), FrameReadError> {
    if let Err(error) = stream.read_exact(buffer) {
        if error.kind() == ErrorKind::UnexpectedEof
            || error.kind() == ErrorKind::ConnectionReset
            || error.kind() == ErrorKind::BrokenPipe
        {
            return Err(FrameReadError::Closed);
        }
        return Err(FrameReadError::Protocol(format!(
            "reading a WebSocket frame payload: {error}"
        )));
    }
    return Ok(());
}

/// Writes one unmasked server frame.
///
/// What:
///      `pub fn write_server_frame(stream: &mut TcpStream, opcode: u8, payload: &[u8]) -> std::io::Result<()>`.
/// Why:
///      RFC 6455 requires server frames to be unmasked and final.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeServerFrame(stream, opcode, payload) { stream.write(encodeFrame(opcode, payload)); }
/// ```
pub fn write_server_frame(
    stream: &mut TcpStream,
    opcode: u8,
    payload: &[u8],
) -> std::io::Result<()> {
    let mut header: Vec<u8> = Vec::with_capacity(10);
    header.push(0x80 | opcode);
    let length = payload.len();
    if length <= 125 {
        header.push(length as u8);
    } else if length <= 65_535 {
        header.push(126);
        header.extend_from_slice(&(length as u16).to_be_bytes());
    } else {
        header.push(127);
        header.extend_from_slice(&(length as u64).to_be_bytes());
    }
    stream.write_all(&header)?;
    if !payload.is_empty() {
        stream.write_all(payload)?;
    }
    stream.flush()?;
    return Ok(());
}

/// Builds the payload of a close frame with a status code and short reason.
///
/// What:
///      `pub fn close_payload(code: u16, reason: &str) -> Vec<u8>`.
/// Why:
///      Close code 1011 with the broken helper's name tells the client why the endpoint closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const closePayload = (code: number, reason: string) =>
///   Buffer.concat([Buffer.from([code >> 8, code & 0xff]), Buffer.from(reason, "utf8").subarray(0, 123)]);
/// ```
#[must_use]
pub fn close_payload(
    code: u16,
    reason: &str,
) -> Vec<u8> {
    let mut payload: Vec<u8> = Vec::with_capacity(125);
    payload.extend_from_slice(&code.to_be_bytes());
    let mut used: usize = 0;
    for character in reason.chars() {
        let width = character.len_utf8();
        if used + width > 123 {
            break;
        }
        let mut encoded: [u8; 4] = [0; 4];
        let bytes = character.encode_utf8(&mut encoded);
        payload.extend_from_slice(bytes.as_bytes());
        used += width;
    }
    return payload;
}

/// Extracts a peer's close status code from a close payload.
///
/// What:
///      `pub fn peer_close_code(payload: &[u8]) -> u16`.
/// Why:
///      A closing handshake normally echoes the peer's code or answers 1000.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const peerCloseCode = (payload: Buffer) => payload.length >= 2 ? payload.readUInt16BE(0) : 1000;
/// ```
#[must_use]
pub fn peer_close_code(payload: &[u8]) -> u16 {
    if payload.len() >= 2 {
        return u16::from_be_bytes([payload[0], payload[1]]);
    }
    return 1000;
}

/// Unit tests for the WebSocket frame helpers.
#[cfg(test)]
#[path = "websocket_frames_tests.rs"]
mod tests;
