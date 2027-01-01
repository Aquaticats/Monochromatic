//! What:
//!     Sends one HTTP or HTTPS GET request with a deadline and reads its whole answer.
//! Why:
//!     The Google Cloud listing reads Compute Engine over HTTPS and the tests over a local HTTP server,
//!     with the same timeout on Linux,
//!     macOS and Windows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Built in: fetch(url, { headers, signal: AbortSignal.timeout(ms) }).
//! ```

/// Import the shared TLS configuration builder and client connection.
use rustls::{
    ClientConfig,
    ClientConnection,
    RootCertStore,
    StreamOwned,
    pki_types::ServerName,
};
/// Import the buffered reader and stream traits.
/// What:
///     `BufRead` reads lines,
///     `BufReader` buffers,
///     `Read` reads bytes and `Write` writes them.
///     Their sibling is the socket type these traits are used on.
/// Why:
///     The transport reads the HTTP answer line by line and sends the request bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer and stream readers.
/// ```
use std::io::{
    BufRead,
    BufReader,
    Read,
    Write,
};
/// Import the TCP stream and address resolution.
/// What:
///     `TcpStream` is one connected socket and `ToSocketAddrs` resolves host names to addresses.
///     Their sibling is a UDP socket,
///     which does not deliver an HTTP answer reliably.
/// Why:
///     The transport connects one TCP socket per request with its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: net.connect.
/// ```
use std::net::{
    TcpStream,
    ToSocketAddrs,
};
/// Import the clock that bounds connecting,
/// writing and reading.
use std::time::{
    Duration,
    Instant,
};
/// Import the certificate list trusted for public HTTPS hosts.
use webpki_roots::TLS_SERVER_ROOTS;

/// What one GET request answered.
/// What:
///     `Response` holds the status and body,
///     `Timeout` says the deadline ended the request,
///     and `Failure` holds a connection error's words.
///     Its sibling is ureq's response and error pair.
/// Why:
///     The listing words timeouts and connection failures differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FetchOutcome = { kind: 'response'; status: number; body: string } | { kind: 'timeout' } | { kind: 'failure'; message: string };
/// ```
pub(crate) enum FetchOutcome {
    /// The server answered with one status and body.
    Response {
        /// HTTP status code.
        status: u16,
        /// Whole decoded response body.
        body: String,
    },
    /// The request's deadline passed.
    Timeout,
    /// The connection failed or the answer ended mid-body.
    Failure {
        /// Message of the connection failure.
        message: String,
    },
}

/// Break one `http://` or `https://` URL into its parts.
/// What:
///     `fn url_parts(url: &str) -> Option<(bool, String, u16, String)>` answers
///     whether it is HTTPS,
///     the host,
///     the port and the path with query.
///     Its sibling is the URL parser JavaScript's `new URL` implements.
/// Why:
///     The transport connects to the host and sends the path on the request line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const urlParts = (url: string) => { const u = new URL(url); return [u.protocol === 'https:', u.hostname, Number(u.port || (u.protocol === 'https:' ? 443 : 80)), u.pathname + u.search]; };
/// ```
fn url_parts(url: &str) -> Option<(bool, String, u16, String)> {
    // What: whether the URL asks for TLS.
    // Why:  https and http connect through different streams.
    let secure: bool = url.starts_with("https://");
    // What: the URL after its scheme.
    // Why:  the host and path follow the scheme.
    let rest: &str = match url.strip_prefix("https://") {
        Some(after) => after,
        None => match url.strip_prefix("http://") {
            Some(after) => after,
            None => return None,
        },
    };
    // What: the authority before the path, and the path with query.
    // Why:  the host and port are joined for connecting and the path goes on the request line.
    let (authority, path): (&str, String) = match rest.find('/') {
        Some(index) => (&rest[..index], rest[index..].to_owned()),
        None => (rest, String::from("/")),
    };
    // What: the host and optional port text.
    // Why:  an absent port takes the scheme's default.
    let (host, port): (String, u16) = match authority.find(':') {
        Some(index) => {
            let port_text: &str = &authority[index + 1..];
            let parsed: u16 = port_text.parse().ok()?;
            (authority[..index].to_owned(), parsed)
        }
        None => (authority.to_owned(), if secure { 443 } else { 80 }),
    };
    if host.is_empty() || port == 0 {
        return None;
    }
    return Some((secure, host, port, path));
}

/// Convert a read or write error into today's timeout or failure outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failureOf = (error) => error.name === 'TimeoutError' || error.name === 'AbortError' ? { kind: 'timeout' } : { kind: 'failure', message: String(error) };
/// ```
fn failure_of(error: std::io::Error) -> FetchOutcome {
    let timed_out: bool = matches!(
        error.kind(),
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
    );
    if timed_out {
        return FetchOutcome::Timeout;
    }
    return FetchOutcome::Failure {
        message: error.to_string(),
    };
}

/// Read one HTTP/1.1 response from a reader.
/// What:
///     `fn read_response<R: BufRead>(reader: &mut R) -> Result<(u16, String), std::io::Error>`
///     reads the status line and headers,
///     then the body by chunked encoding,
///     content length or connection close.
///     Its sibling is the HTTP parser ureq uses.
/// Why:
///     Compute Engine answers with JSON bodies and a chunked or sized length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readResponse(reader) { ... }
/// ```
fn read_response<R: BufRead>(reader: &mut R) -> Result<(u16, String), std::io::Error> {
    // What: the status line of the answer.
    // Why:  its middle word is the HTTP status code.
    let mut status_line: String = String::new();
    let read: usize = reader.read_line(&mut status_line)?;
    if read == 0 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            "connection closed before the answer",
        ));
    }
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|word| {
            return word.parse::<u16>().ok();
        })
        .unwrap_or(0);
    // What: whether the body arrives in chunks.
    // Why:  chunked bodies have no content length.
    let mut chunked: bool = false;
    // What: the declared body length, or nothing for connection-close bodies.
    // Why:  a sized body is read exactly that many bytes.
    let mut content_length: Option<usize> = None;
    loop {
        let mut line: String = String::new();
        let count: usize = reader.read_line(&mut line)?;
        if count == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let lowered: String = name.trim().to_ascii_lowercase();
        let trimmed: &str = value.trim();
        if lowered == "transfer-encoding" && trimmed.to_ascii_lowercase().contains("chunked") {
            chunked = true;
        }
        if lowered == "content-length" {
            content_length = trimmed.parse::<usize>().ok();
        }
    }
    // What: the decoded response body text.
    // Why:  the caller parses it as JSON or quotes it in a refusal.
    let mut body: Vec<u8> = Vec::new();
    if chunked {
        loop {
            let mut size_line: String = String::new();
            let count: usize = reader.read_line(&mut size_line)?;
            if count == 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "chunked answer ended before its last chunk",
                ));
            }
            let size_text: &str = size_line.trim().split(';').next().unwrap_or("").trim();
            let size: usize = usize::from_str_radix(size_text, 16).map_err(|_| {
                return std::io::Error::new(std::io::ErrorKind::InvalidData, "bad chunk size");
            })?;
            if size == 0 {
                loop {
                    let mut trailer: String = String::new();
                    let trailer_count: usize = reader.read_line(&mut trailer)?;
                    if trailer_count == 0 || trailer == "\r\n" || trailer == "\n" {
                        break;
                    }
                }
                break;
            }
            let mut chunk: Vec<u8> = vec![0; size];
            reader.read_exact(&mut chunk)?;
            body.extend_from_slice(chunk.as_slice());
            let mut ending: String = String::new();
            reader.read_line(&mut ending)?;
        }
    } else if let Some(length) = content_length {
        let mut sized: Vec<u8> = vec![0; length];
        reader.read_exact(&mut sized)?;
        body.extend_from_slice(sized.as_slice());
    } else {
        reader.read_to_end(&mut body)?;
    }
    return Ok((
        status,
        String::from_utf8_lossy(body.as_slice()).into_owned(),
    ));
}

/// Write one request and read its answer over one open stream.
/// What:
///     `fn exchange<S: Read + Write>(stream, host, path, headers, deadline) -> FetchOutcome`
///     sends the GET request and reads the response before the deadline.
///     Its sibling is the plain and TLS branch that opens the stream.
/// Why:
///     Both schemes share the same request text and response reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exchange(stream, host, path, headers, deadline) { ... }
/// ```
fn exchange<S: Read + Write>(
    stream: &mut S,
    host: &str,
    path: &str,
    headers: &[(&str, &str)],
    deadline: Instant,
) -> FetchOutcome {
    if Instant::now() >= deadline {
        return FetchOutcome::Timeout;
    }
    // What: the request head sent for one GET.
    // Why:  the listing only reads JSON and closes the connection after the answer.
    let mut request: String =
        format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n");
    for (name, value) in headers {
        request.push_str(format!("{name}: {value}\r\n").as_str());
    }
    request.push_str("\r\n");
    if let Err(error) = stream.write_all(request.as_bytes()) {
        return failure_of(error);
    }
    if let Err(error) = stream.flush() {
        return failure_of(error);
    }
    // What: the buffered reader over the answer bytes.
    // Why:  headers are read line by line and the body by length or chunk.
    let mut reader = BufReader::new(stream);
    return match read_response(&mut reader) {
        Ok((status, body)) => FetchOutcome::Response {
            status,
            body,
        },
        Err(error) => failure_of(error),
    };
}

/// Build the shared TLS client configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tlsConfig = () => new ClientConfig(...webpkiRoots);
/// ```
fn tls_config() -> Result<ClientConfig, String> {
    // What: the certificate store holding the public roots.
    // Why:  Google Cloud's certificate chains to one of these roots.
    let mut roots: RootCertStore = RootCertStore::empty();
    roots.extend(TLS_SERVER_ROOTS.iter().cloned());
    // What: the protocol-version builder with the aws-lc-rs provider.
    // Why:  the same provider the repository's other HTTPS clients use.
    let versions = ClientConfig::builder_with_provider(std::sync::Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .map_err(|error| {
        return error.to_string();
    })?;
    // What: the client configuration with no client certificate.
    // Why:  Compute Engine authenticates the bearer token, not a client certificate.
    return Ok(versions.with_root_certificates(roots).with_no_client_auth());
}

/// Send one GET request from the start to its deadline.
/// What:
///     `pub(crate) fn get(url, headers, timeout_ms) -> FetchOutcome` resolves and connects to the host,
///     wraps HTTPS in TLS,
///     and returns the status and body or today's timeout or failure.
///     Its sibling is today's `fetch` call in `sendRequest`.
/// Why:
///     One request answers one page of a Google Cloud list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function get(url, headers, timeoutMs): Promise<FetchOutcome> { ... }
/// ```
pub(crate) fn get(
    url: &str,
    headers: &[(&str, &str)],
    timeout_ms: u64,
) -> FetchOutcome {
    let Some((secure, host, port, path)) = url_parts(url) else {
        return FetchOutcome::Failure {
            message: String::from("the URL is not an http or https address"),
        };
    };
    // What: the moment the whole request's deadline passes.
    // Why:  connecting, TLS, sending and reading share one budget.
    let deadline: Instant = Instant::now() + Duration::from_millis(timeout_ms.max(1));
    // What: the host's resolved addresses.
    // Why:  a connect attempt tries each with the remaining time.
    let addresses = match (host.as_str(), port).to_socket_addrs() {
        Ok(addresses) => addresses,
        Err(error) => {
            return FetchOutcome::Failure {
                message: error.to_string(),
            };
        }
    };
    // What: the connected TCP stream, or the last connect failure.
    // Why:  an address that refuses is tried next while time remains.
    let mut connected: Option<TcpStream> = None;
    let mut last_error: String = String::from("no address was tried");
    for address in addresses {
        let remaining: Duration = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return FetchOutcome::Timeout;
        }
        match TcpStream::connect_timeout(&address, remaining) {
            Ok(stream) => {
                connected = Some(stream);
                break;
            }
            Err(error) => {
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) {
                    return FetchOutcome::Timeout;
                }
                last_error = error.to_string();
            }
        }
    }
    let Some(mut tcp) = connected else {
        return FetchOutcome::Failure {
            message: last_error,
        };
    };
    let remaining_after_connect: Duration = deadline.saturating_duration_since(Instant::now());
    if remaining_after_connect.is_zero() {
        return FetchOutcome::Timeout;
    }
    if let Err(error) = tcp.set_read_timeout(Some(remaining_after_connect)) {
        return failure_of(error);
    }
    if let Err(error) = tcp.set_write_timeout(Some(remaining_after_connect)) {
        return failure_of(error);
    }
    // What: the Host header, with the port when it is not the scheme's default.
    // Why:  servers and TLS name the same host the URL named.
    let host_header: String = if (secure && port != 443) || (!secure && port != 80) {
        format!("{host}:{port}")
    } else {
        host.clone()
    };
    if !secure {
        return exchange(
            &mut tcp,
            host_header.as_str(),
            path.as_str(),
            headers,
            deadline,
        );
    }
    // What: the TLS client configuration, or the failure to build it.
    // Why:  HTTPS requests need the public root store.
    let config: ClientConfig = match tls_config() {
        Ok(config) => config,
        Err(message) => {
            return FetchOutcome::Failure {
                message,
            };
        }
    };
    // What: the server name checked in the certificate.
    // Why:  TLS verifies the certificate names the request's host.
    let server_name = match ServerName::try_from(host.clone()) {
        Ok(name) => name,
        Err(error) => {
            return FetchOutcome::Failure {
                message: error.to_string(),
            };
        }
    };
    // What: the TLS connection.
    // Why:  it wraps the TCP stream and performs the handshake on first read or write.
    let connection = match ClientConnection::new(std::sync::Arc::new(config), server_name) {
        Ok(connection) => connection,
        Err(error) => {
            return FetchOutcome::Failure {
                message: error.to_string(),
            };
        }
    };
    // What: the TLS stream over the connected socket.
    // Why:  the shared exchange writes and reads through it unchanged.
    let mut tls = StreamOwned::new(connection, tcp);
    return exchange(
        &mut tls,
        host_header.as_str(),
        path.as_str(),
        headers,
        deadline,
    );
}
