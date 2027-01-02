//! One loopback TCP stream whose read bound starts with the first byte of a message.
//!
//! Sharing one descriptor keeps the handshake,
//! the refusal fallback,
//! and the connection loop on the same socket without a second open file.

/// The bound applied after the first byte of a message arrives.
use super::websocket_close::CONNECTION_IO_TIMEOUT;
/// Standard input,
/// output,
/// and error kinds.
use std::io::{
    self,
    Read,
    Write,
};
/// The loopback stream and its shutdown mode.
use std::net::{
    Shutdown,
    TcpStream,
};
/// Shared ownership of the one loopback descriptor.
use std::sync::Arc;
/// The length of one bounded message read or write.
use std::time::Duration;

/// One loopback stream whose read bound starts with the first byte of a message.
///
/// What:
///      `struct TcpConnectionStream { stream: Arc<TcpStream>, first_byte_seen: bool }`.
///  Shares one loopback descriptor between the handshake,
///  the refusal fallback,
///  and the connection loop without duplicating its descriptor.
/// Why:
///      A silent client may speak much later,
///  so the handshake waits for its first byte without a bound,
///  and only then applies `CONNECTION_IO_TIMEOUT` to the rest of the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TcpConnectionStream {
///   stream: TcpStream; firstByteSeen = false;
///   read(buffer: Uint8Array): number {
///     const count = this.stream.read(buffer);
///     if (!this.firstByteSeen && count > 0) { this.firstByteSeen = true; this.stream.setReadTimeout(CONNECTION_IO_TIMEOUT); }
///     return count;
///   }
/// }
/// ```
pub(super) struct TcpConnectionStream {
    /// The shared loopback stream descriptor.
    stream: Arc<TcpStream>,
    /// Whether the first byte of the current message has arrived.
    first_byte_seen: bool,
    /// Bytes read since the last time the message loop looked for progress.
    received_bytes: usize,
}

/// Methods on the wrapper that control timeouts and shutdown.
///
/// What:
///      The inherent methods keep the same timeout and shutdown calls the connection helpers made on `TcpStream`.
/// Why:
///      `tungstenite` owns the wrapper while the refusal path keeps a shared copy of the same descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TcpConnectionStream { setReadTimeout(timeout); shutdown(how); }
/// ```
impl TcpConnectionStream {
    /// Wraps the shared loopback stream and bounds reads after the first byte.
    ///
    /// What:
    ///      `pub(super) fn new(stream: Arc<TcpStream>) -> Self`.
    /// Why:
    ///      The first read waits without a bound so a silent client is never cut;
    ///  later reads share the socket's short bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const newTcpConnectionStream = (stream) => ({ stream, firstByteSeen: false });
    /// ```
    pub(super) fn new(stream: Arc<TcpStream>) -> Self {
        return Self {
            stream,
            first_byte_seen: false,
            received_bytes: 0,
        };
    }

    /// Wraps a stream whose read timeout the caller already set.
    ///
    /// What:
    ///      `pub(super) fn already_bounded(stream: Arc<TcpStream>) -> Self`.
    /// Why:
    ///      The accepting thread's refusal path already bounded the whole handshake,
    ///  so its wrapper must not clear that bound before the first byte.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const alreadyBounded = (stream) => ({ stream, firstByteSeen: true });
    /// ```
    pub(super) fn already_bounded(stream: Arc<TcpStream>) -> Self {
        return Self {
            stream,
            first_byte_seen: true,
            received_bytes: 0,
        };
    }

    /// Takes the byte count since the message loop last checked for progress.
    ///
    /// What:
    ///      `pub(super) fn take_received_bytes(&mut self) -> usize`.
    /// Why:
    ///      The message loop starts its `CONNECTION_IO_TIMEOUT` when bytes of a frame arrive
    ///  and clears it when a complete message arrives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const takeReceivedBytes = (self) => { const count = self.receivedBytes; self.receivedBytes = 0; return count; };
    /// ```
    pub(super) fn take_received_bytes(&mut self) -> usize {
        let count = self.received_bytes;
        self.received_bytes = 0;
        return count;
    }

    /// Bounds how long a read from this stream waits.
    ///
    /// What:
    ///      `pub(super) fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()>`.
    /// Why:
    ///      The connection loop switches to its short outbound-poll interval after the handshake.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const setReadTimeout = (self, timeout) => self.stream.setReadTimeout(timeout);
    /// ```
    pub(super) fn set_read_timeout(
        &self,
        timeout: Option<Duration>,
    ) -> io::Result<()> {
        return self.stream.set_read_timeout(timeout);
    }

    /// Shuts down the shared loopback stream.
    ///
    /// What:
    ///      `pub(super) fn shutdown(&self, how: Shutdown) -> io::Result<()>`.
    /// Why:
    ///      The close handshake ends the socket the same way as before the wrapper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const shutdown = (self, how) => self.stream.shutdown(how);
    /// ```
    pub(super) fn shutdown(
        &self,
        how: Shutdown,
    ) -> io::Result<()> {
        return self.stream.shutdown(how);
    }
}

/// Reads through the wrapper and starts the message bound at its first byte.
///
/// What:
///      `Read` is the byte-input trait `tungstenite` calls while decoding a handshake or frame.
/// Why:
///      The first read must stay unbounded while later reads of a begun message stay bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node streams are event-driven; read() pulls bytes from the socket.
/// ```
impl Read for TcpConnectionStream {
    /// Reads bytes and bounds the message after its first byte.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        let mut reader: &TcpStream = self.stream.as_ref();
        match reader.read(buffer) {
            Ok(count) => {
                self.received_bytes = self.received_bytes.saturating_add(count);
                if count != 0 && !self.first_byte_seen {
                    self.first_byte_seen = true;
                    self.stream.set_read_timeout(Some(CONNECTION_IO_TIMEOUT))?;
                }
                return Ok(count);
            }
            Err(error) if error.kind() == io::ErrorKind::TimedOut => {
                return Err(io::Error::new(io::ErrorKind::WouldBlock, error));
            }
            Err(error) => return Err(error),
        }
    }
}

/// Writes through the wrapper to the shared loopback stream.
///
/// What:
///      `Write` is the byte-output trait `tungstenite` calls for responses and frames.
/// Why:
///      The handshake and close frames must use the same descriptor the connection owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node streams are event-driven; write() pushes bytes to the socket.
/// ```
impl Write for TcpConnectionStream {
    /// Writes bytes to the shared loopback stream.
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> io::Result<usize> {
        let mut writer: &TcpStream = self.stream.as_ref();
        return writer.write(buffer);
    }

    /// Flushes the shared loopback stream.
    fn flush(&mut self) -> io::Result<()> {
        let mut writer: &TcpStream = self.stream.as_ref();
        return writer.flush();
    }
}
