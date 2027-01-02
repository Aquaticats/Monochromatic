//! Close frames,
//! error-to-close mapping,
//! and the close handshake for one AT Driver connection.
//! Protocol failures send `1002`,
//! oversized frames and messages send `1009`,
//! invalid UTF-8 sends `1007`,
//! and application closes carry the queued code and a reason bounded to 123 bytes.
//! Every close is flushed and driven to completion on the raw `TcpStream`.

/// The bound-after-first-byte wrapper around the loopback TCP stream.
use super::tcp_connection_stream::TcpConnectionStream;
/// Standard I/O error kinds for timeout and shutdown handling.
use std::io;
/// The loopback stream shutdown mode.
use std::net::Shutdown;
/// The deadline and duration types for bounded close handshakes.
use std::time::{
    Duration,
    Instant,
};
/// Logging for close failures.
use tracing::warn;
/// The close codes,
/// close frame,
/// and UTF-8 reason type.
use tungstenite::protocol::frame::{
    CloseFrame,
    Utf8Bytes,
    coding::CloseCode,
};
/// The WebSocket owner,
/// protocol error,
/// and result types.
use tungstenite::{
    Error,
    WebSocket,
};

/// How long one connection's handshake read,
/// write,
/// or close handshake may block.
///
/// What:
///      `pub const CONNECTION_IO_TIMEOUT: Duration = Duration::from_secs(5);`.
/// Why:
///      A stalled local client must not hold a connection thread forever,
///  and the handshake is a few hundred bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECTION_IO_TIMEOUT_MS = 5000;
/// ```
pub const CONNECTION_IO_TIMEOUT: Duration = Duration::from_secs(5);

/// Largest UTF-8 close reason the 125-byte control frame payload allows after its two-byte code.
///
/// What:
///      `const MAXIMUM_CLOSE_REASON_BYTES: usize = 123;`.
/// Why:
///      RFC 6455 limits every control frame payload to 125 bytes;
///  two bytes hold the close code and the rest holds the reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAXIMUM_CLOSE_REASON_BYTES = 123;
/// ```
pub(super) const MAXIMUM_CLOSE_REASON_BYTES: usize = 123;

/// Truncates a close reason to the control-frame limit on a UTF-8 character boundary.
///
/// What:
///      `fn truncated_close_reason(reason: &str) -> String`.
/// Why:
///      A helper failure can carry a long message,
///  and a close frame over 125 bytes violates RFC 6455 and would fail to send.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const truncatedCloseReason = (reason: string) => {
///   const bytes = new TextEncoder().encode(reason); if (bytes.length <= 123) return reason;
///   let end = 0; for (const ch of reason) { const next = end + new TextEncoder().encode(ch).length; if (next > 123) break; end = next; }
///   return reason.slice(0, end);
/// };
/// ```
fn truncated_close_reason(reason: &str) -> String {
    let mut end: usize = 0;
    for character in reason.chars() {
        let width = character.len_utf8();
        if end + width > MAXIMUM_CLOSE_REASON_BYTES {
            break;
        }
        end += width;
    }
    return reason[..end].to_string();
}

/// Builds a close frame with the status code and a bounded UTF-8 reason.
///
/// What:
///      `pub(super) fn close_frame(code: u16, reason: &str) -> CloseFrame`.
/// Why:
///      `tungstenite` sends the code and reason together,
///  and this keeps every close within the control-frame limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const closeFrame = (code: number, reason: string) => ({ code, reason: truncatedCloseReason(reason) });
/// ```
pub(super) fn close_frame(
    code: u16,
    reason: &str,
) -> CloseFrame {
    return CloseFrame {
        code: CloseCode::from(code),
        reason: Utf8Bytes::from(truncated_close_reason(reason)),
    };
}

/// Whether an I/O error is only the poll timeout or an interrupted read.
///
/// What:
///      `pub(super) fn is_poll_timeout(error: &io::Error) -> bool`.
/// Why:
///      A read timeout must return to the loop so it can flush queued outbound messages,
///  while a real socket error ends the connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPollTimeout = (error: NodeJS.ErrnoException) =>
///   error.code === "EAGAIN" || error.code === "ETIMEDOUT" || error.code === "EINTR";
/// ```
pub(super) fn is_poll_timeout(error: &io::Error) -> bool {
    return matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted
    );
}

/// Maps a protocol read error to the close code and reason the endpoint sends.
///
/// What:
///      `pub(super) fn close_for_read_error(error: &Error) -> Option<(CloseCode, &'static str)>`.
/// Why:
///      An oversized frame or message closes with `1009`,
///  invalid UTF-8 closes with `1007`,
///  and every other protocol violation closes with `1002`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const closeForReadError = (error: Error) =>
///   error.kind === "Capacity" ? [1009, "message too large"]
///   : error.kind === "Utf8" ? [1007, "text message is not UTF-8"]
///   : error.kind === "Protocol" ? [1002, "protocol error"] : undefined;
/// ```
pub(super) fn close_for_read_error(error: &Error) -> Option<(CloseCode, &'static str)> {
    return match error {
        Error::Capacity(_) => Some((CloseCode::Size, "message too large")),
        Error::Utf8(_) => Some((CloseCode::Invalid, "text message is not UTF-8")),
        Error::Protocol(_) => Some((CloseCode::Protocol, "protocol error")),
        _ => None,
    };
}

/// Sends one close frame on the owned stream and flushes it.
///
/// What:
///      `pub(super) fn send_close(websocket, code, reason)`.
/// Why:
///      The vetting record requires the endpoint to send its `1009`,
///  `1007`,
/// or `1002` close frame before dropping a failed connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sendClose = (websocket, code, reason) => websocket.close(closeFrame(code, reason));
/// ```
pub(super) fn send_close(
    websocket: &mut WebSocket<TcpConnectionStream>,
    code: CloseCode,
    reason: &str,
) {
    let frame = close_frame(u16::from(code), reason);
    match websocket.close(Some(frame)) {
        Ok(()) => {}
        Err(Error::ConnectionClosed | Error::AlreadyClosed) => {}
        Err(close_error) => {
            warn!("failed to send an AT Driver close frame: {close_error}");
        }
    }
}

/// Drives the close handshake on the raw stream until it finishes or the deadline passes.
///
/// What:
///      `pub(super) fn drive_close_handshake(websocket, deadline)`.
/// Why:
///      Reading and flushing after a close frame completes the handshake,
///  and replacing the read timeout with the deadline bounds a peer that never replies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const driveCloseHandshake = async (websocket, deadline) => {
///   while (Date.now() < deadline) {
///     try { await websocket.read(); } catch (error) {
///       if (error.kind === "wouldBlock") continue; return;
///     }
///   }
/// };
/// ```
pub(super) fn drive_close_handshake(
    websocket: &mut WebSocket<TcpConnectionStream>,
    deadline: Instant,
) {
    loop {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        let remaining = deadline.duration_since(now);
        if let Err(timeout_error) = websocket
            .get_mut()
            .set_read_timeout(Some(remaining.max(Duration::from_millis(1))))
        {
            warn!("failed to bound the AT Driver close handshake: {timeout_error}");
            break;
        }
        match websocket.read() {
            Ok(_message) => {}
            Err(Error::ConnectionClosed | Error::AlreadyClosed) => break,
            Err(Error::Io(io_error)) if is_poll_timeout(&io_error) => {}
            Err(_close_error) => break,
        }
    }
    let _ = websocket.get_mut().shutdown(Shutdown::Both);
}

/// Sends a close frame and then drives the close handshake.
///
/// What:
///      `pub(super) fn close_and_finish(websocket, code, reason)`.
/// Why:
///      One call covers an error close and an application close,
///  so both flush and finish on the raw `TcpStream`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const closeAndFinish = (websocket, code, reason) => {
///   sendClose(websocket, code, reason); driveCloseHandshake(websocket, Date.now() + 5000);
/// };
/// ```
pub(super) fn close_and_finish(
    websocket: &mut WebSocket<TcpConnectionStream>,
    code: CloseCode,
    reason: &str,
) {
    send_close(websocket, code, reason);
    drive_close_handshake(websocket, Instant::now() + CONNECTION_IO_TIMEOUT);
}
