//! The RFC 6455 HTTP opening handshake and its refusal responses.
//!
//! The listener reads one HTTP request head,
//! checks the secret and origin policy before upgrading,
//! and computes `Sec-WebSocket-Accept` with the RFC 6455 GUID.

/// Standard I/O traits and error kinds for the TCP stream.
use std::io::{
    ErrorKind,
    Read,
    Write,
};
/// The loopback TCP stream type.
use std::net::TcpStream;
/// The SHA-1 and base64 helpers used by the accept value.
use super::random_secret_and_identifiers::{
    base64_encode,
    sha1,
};

/// The RFC 6455 GUID appended to `Sec-WebSocket-Key`.
///
/// What:
///      `const WEBSOCKET_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";`.
/// Why:
///      `Sec-WebSocket-Accept` is base64(SHA-1(key + this constant)).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WEBSOCKET_GUID = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
/// ```
const WEBSOCKET_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

/// Largest HTTP upgrade request head accepted.
///
/// What:
///      `pub const MAXIMUM_HTTP_HEAD_BYTES: usize = 16_384;`.
/// Why:
///      A local handshake is a few hundred bytes;
///  the bound stops a client from growing the buffer without limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAXIMUM_HTTP_HEAD_BYTES = 16384;
/// ```
pub const MAXIMUM_HTTP_HEAD_BYTES: usize = 16_384;


/// The parsed HTTP request head of one opening handshake.
///
/// What:
///      `pub struct HttpRequest { pub method, pub target, pub headers }`.
///  Headers keep their original names and trimmed values.
/// Why:
///      The listener checks the path secret,
///  refuses an `Origin`,
///  and validates the WebSocket upgrade headers before replying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HttpRequest = { method: string; target: string; headers: [string, string][] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    /// Request method,
    /// expected to be `GET`.
    pub method: String,
    /// Request target,
    /// including any path and query.
    pub target: String,
    /// Header name and trimmed value pairs.
    pub headers: Vec<(String, String)>,
}

/// Header lookup on a parsed HTTP request.
impl HttpRequest {
    /// Finds the first header with a case-insensitive name.
    ///
    /// What:
    ///      `pub fn header(&self, name: &str) -> Option<&str>`.
    /// Why:
    ///      HTTP header names are case-insensitive and the draft's security check needs `Origin`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const header = (request, name) => request.headers.find(([k]) => k.toLowerCase() === name.toLowerCase())?.[1];
    /// ```
    #[must_use]
    pub fn header(
        &self,
        name: &str,
    ) -> Option<&str> {
        for (header_name, value) in &self.headers {
            if header_name.eq_ignore_ascii_case(name) {
                return Some(value.as_str());
            }
        }
        return None;
    }
}

/// Reads and parses the HTTP request head from one TCP stream.
///
/// What:
///      `pub fn read_http_request(stream: &mut TcpStream) -> Result<HttpRequest, String>`.
///  Reads until the `\r\n\r\n` terminator or `MAXIMUM_HTTP_HEAD_BYTES`,
///  requiring a request line with three parts and a colon in every header.
/// Why:
///      Every WebSocket opening handshake begins with one HTTP request head.
///
/// # Errors
///
/// Fails on a read error,
///  an oversized head,
///  invalid UTF-8,
///  or a malformed request line or header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readHttpRequest(stream: Socket): HttpRequest { ... }
/// ```
pub fn read_http_request(stream: &mut TcpStream) -> Result<HttpRequest, String> {
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunk: [u8; 1024] = [0; 1024];
    loop {
        if find_head_end(&buffer).is_some() {
            break;
        }
        match stream.read(&mut chunk) {
            Ok(0) => return Err("the client closed before sending a complete HTTP request".to_string()),
            Ok(count) => {
                buffer.extend_from_slice(&chunk[..count]);
                if buffer.len() > MAXIMUM_HTTP_HEAD_BYTES {
                    return Err(format!(
                        "the HTTP request head is longer than {MAXIMUM_HTTP_HEAD_BYTES} bytes"
                    ));
                }
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(format!("reading the HTTP request head: {error}")),
        }
    }
    let head_end = match find_head_end(&buffer) {
        Some(position) => position,
        None => return Err("the HTTP request head has no terminator".to_string()),
    };
    let head = match std::str::from_utf8(&buffer[..head_end]) {
        Ok(text) => text,
        Err(_) => return Err("the HTTP request head is not UTF-8".to_string()),
    };
    let mut lines = head.split("\r\n");
    let Some(request_line) = lines.next() else {
        return Err("the HTTP request has no request line".to_string());
    };
    let mut parts = request_line.split(' ');
    let Some(method) = parts.next() else {
        return Err("the HTTP request line has no method".to_string());
    };
    let Some(target) = parts.next() else {
        return Err("the HTTP request line has no target".to_string());
    };
    let Some(version) = parts.next() else {
        return Err("the HTTP request line has no version".to_string());
    };
    if parts.next().is_some() || !version.starts_with("HTTP/") {
        return Err(format!("malformed HTTP request line: {request_line}"));
    }
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else {
            return Err(format!("malformed HTTP header line: {line}"));
        };
        headers.push((name.trim().to_string(), value.trim().to_string()));
    }
    return Ok(HttpRequest {
        method: method.to_string(),
        target: target.to_string(),
        headers,
    });
}

/// Finds the end index of the `\r\n\r\n` header terminator.
///
/// What:
///      `fn find_head_end(buffer: &[u8]) -> Option<usize>`.
/// Why:
///      The request head is the bytes before the blank line,
///  excluding the terminator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const headEnd = (buffer: Buffer) => { const i = buffer.indexOf("\r\n\r\n"); return i < 0 ? undefined : i; };
/// ```
fn find_head_end(buffer: &[u8]) -> Option<usize> {
    if buffer.len() < 4 {
        return None;
    }
    let mut index = 0;
    while index + 4 <= buffer.len() {
        if buffer[index] == b'\r'
            && buffer[index + 1] == b'\n'
            && buffer[index + 2] == b'\r'
            && buffer[index + 3] == b'\n'
        {
            return Some(index);
        }
        index += 1;
    }
    return None;
}

/// Computes the `Sec-WebSocket-Accept` value for a client key.
///
/// What:
///      `pub fn websocket_accept(key: &str) -> String`.
/// Why:
///      RFC 6455 requires this exact derivation before a client accepts the upgrade.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const websocketAccept = (key: string) => base64(sha1(key + WEBSOCKET_GUID));
/// ```
#[must_use]
pub fn websocket_accept(key: &str) -> String {
    let mut input: Vec<u8> = Vec::with_capacity(key.len() + WEBSOCKET_GUID.len());
    input.extend_from_slice(key.as_bytes());
    input.extend_from_slice(WEBSOCKET_GUID.as_bytes());
    let digest = sha1(&input);
    return base64_encode(&digest);
}

/// Writes a plain HTTP refusal response and closes the write side.
///
/// What:
///      `pub fn write_http_refusal(stream: &mut TcpStream, status: &str, body: &str) -> std::io::Result<()>`.
/// Why:
///      A refused handshake must not look like a WebSocket upgrade to any client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeHttpRefusal = (stream, status, body) => stream.end(`HTTP/1.1 ${status}\r\n...\r\n\r\n${body}`);
/// ```
pub fn write_http_refusal(
    stream: &mut TcpStream,
    status: &str,
    body: &str,
) -> std::io::Result<()> {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len(),
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    let _ = stream.shutdown(std::net::Shutdown::Both);
    return Ok(());
}

/// Writes the `101 Switching Protocols` response for an accepted handshake.
///
/// What:
///      `pub fn write_upgrade_accept(stream: &mut TcpStream, accept: &str) -> std::io::Result<()>`.
/// Why:
///      The client checks `Sec-WebSocket-Accept` before sending frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeUpgradeAccept = (stream, accept) => stream.write(
///   "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: " + accept + "\r\n\r\n");
/// ```
pub fn write_upgrade_accept(
    stream: &mut TcpStream,
    accept: &str,
) -> std::io::Result<()> {
    let response = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    return Ok(());
}
