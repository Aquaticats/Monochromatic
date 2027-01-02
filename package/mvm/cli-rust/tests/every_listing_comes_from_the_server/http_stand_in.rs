#![allow(dead_code)]
//! What:
//!     Runs one local HTTP stand-in that answers any request through a closure
//!     and can hold its first request until the test releases it.
//! Why:
//!     Google Cloud and Amazon listings reach their provider over HTTP,
//!     and the test checks which process opened the provider connection while the request waits.

/// Import the filesystem call that tests whether the release file exists.
/// What:
///     `std::fs::metadata` reports whether one path stands.
///     Its sibling `std::fs::read_to_string` also reads the file's bytes.
/// Why:
///     The stand-in waits for a release file the test writes after checking the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync } from 'node:fs';
/// ```
use std::fs;

/// Import the stream reading and writing calls of one HTTP connection.
/// What:
///     `Read::read` reads bytes from the client and `Write::write_all` sends the answer.
///     Their sibling `read_to_string` stops at bytes that are not UTF-8.
/// Why:
///     The stand-in reads each request's head and body and writes one response.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: socket.on('data') and socket.write().
/// ```
use std::io::{
    Read,
    Write,
};

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join platform path separators.
/// Why:
///     The release file's path is owned by the stand-in and shared with its workers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the listener and accepted stream types.
/// What:
///     `TcpListener` accepts connections and `TcpStream` reads and writes one.
///     Their sibling `UdpSocket` sends datagrams without connections.
/// Why:
///     The stand-in answers HTTP over TCP on a free loopback port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:net';
/// ```
use std::net::{
    TcpListener,
    TcpStream,
};

/// Import the shared flags,
/// count and request log.
/// What:
///     `Arc` shares one value across threads and `AtomicBool` and `AtomicUsize`
///     let those threads read and change one flag or count without a lock,
///     while `Mutex` guards the request list.
///     Their sibling `Rc` and `Cell` work on one thread only.
/// Why:
///     The test and the stand-in's worker threads read the gate,
///     the arrival flag,
/// the connection count and the request list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: module-level variables shared by callbacks.
/// ```
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicBool,
        AtomicUsize,
        Ordering,
    },
};

/// Import the thread handle and sleep used by the stand-in.
/// What:
///     `thread::spawn` starts a worker and `JoinHandle::join` waits for it.
///     Their sibling `thread::scope` lets a worker borrow the caller's data.
/// Why:
///     Each accepted connection is answered on a worker while the test checks the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the event loop.
/// ```
use std::thread;

/// Import the time span type of the accept loop's pause and the read timeout.
/// What:
///     `Duration` is a length of time with its unit in the type.
///     Its sibling `Instant` is a moment on a clock.
/// Why:
///     The non-blocking accept loop pauses briefly between polls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: milliseconds.
/// ```
use std::time::Duration;

/// One parsed HTTP request the stand-in answers.
/// What:
///     `target` holds the request path and query and `body` holds the request body text.
///     Their sibling is the request headers,
///     which this stand-in does not read past finding the body length.
/// Why:
///     Amazon chooses its answer by the body's `Action=...` field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HttpRequest = { target: string; body: string };
/// ```
pub(crate) struct HttpRequest {
    /// Path and query of the request line.
    pub(crate) target: String,
    /// Request body text,
    /// empty for a GET.
    pub(crate) body: String,
}

/// One running local HTTP stand-in.
/// What:
///     `HttpStandIn` owns the listener thread and the shared flags that let a test
///     hold the first request and see how many connections arrived.
/// Why:
///     The test proves the server opened the provider connection while the stand-in holds the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HttpStandIn {
///   readonly port: number; readonly release: string;
///   armGate(): void;
///   stop(): void;
/// }
/// ```
pub(crate) struct HttpStandIn {
    /// Port the listener bound on loopback.
    pub(crate) port: u16,
    /// File whose creation releases the held request.
    pub(crate) release: PathBuf,
    /// Whether the next request waits for the release file.
    gate: Arc<AtomicBool>,
    /// Whether the held request arrived.
    pub(crate) arrived: Arc<AtomicBool>,
    /// Number of connections accepted since the stand-in started.
    pub(crate) connections: Arc<AtomicUsize>,
    /// Request targets received since the stand-in started.
    pub(crate) requests: Arc<Mutex<Vec<String>>>,
    /// Flag that stops the accept loop and held workers.
    stop: Arc<AtomicBool>,
    /// Handle of the accept loop thread.
    handle: Option<thread::JoinHandle<()>>,
}

/// Stop the stand-in when it leaves its scope.
/// What:
///     `impl Drop for HttpStandIn` stops the accept loop and joins its thread.
/// Why:
///     Every test case ends without leaving a listener thread behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// server.close();
/// ```
impl Drop for HttpStandIn {
    /// Stop the accept loop and join its thread.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Start one local HTTP stand-in on a free loopback port.
/// What:
///     `pub(crate) fn start` binds the listener,
///     starts the accept thread,
///     and answers every request through `handler`.
///     Its sibling is a stand-in that fails requests with fixed statuses.
/// Why:
///     Google Cloud and Amazon listings each need their own stand-in answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startHttpStandIn(release, handler) { const listener = listen(0); ... return { port, release, armGate, ... }; }
/// ```
pub(crate) fn start<F>(
    release: PathBuf,
    handler: F,
) -> HttpStandIn
where
    F: Fn(&HttpRequest) -> String + Send + Sync + 'static,
{
    // What: the listener bound to a loopback port chosen by the operating system.
    // Why:  no fixed port can collide with another test run.
    let listener: TcpListener =
        TcpListener::bind("127.0.0.1:0").expect("the HTTP stand-in must bind a free loopback port");
    // What: the chosen port read from the bound listener.
    // Why:  the program under test needs the URL carrying this port.
    let port: u16 = listener
        .local_addr()
        .expect("the HTTP stand-in must report its address")
        .port();
    listener
        .set_nonblocking(true)
        .expect("the HTTP stand-in listener must be non-blocking");
    // What: the flag stopping the accept loop when the stand-in drops.
    // Why:  dropping a test case must end its worker thread.
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    // What: the flag that holds the next request until the test releases it.
    // Why:  the test checks the server's open sockets while the request waits.
    let gate: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    // What: the marker the test reads when the held request arrived.
    // Why:  the test must not inspect sockets before a connection opened.
    let arrived: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    // What: the count of accepted connections.
    // Why:  the report counts provider connections with and without the server.
    let connections: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    // What: the request targets received so far.
    // Why:  a failed case can say which request reached the stand-in.
    let requests: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    // What: the handler shared by every connection worker.
    // Why:  each connection answers through the same test closure.
    let shared_handler: Arc<F> = Arc::new(handler);
    // What: the accept loop's copies of the shared state.
    // Why:  the thread needs owned handles to outlive this call.
    let accept_stop: Arc<AtomicBool> = Arc::clone(&stop);
    let accept_gate: Arc<AtomicBool> = Arc::clone(&gate);
    let accept_arrived: Arc<AtomicBool> = Arc::clone(&arrived);
    let accept_connections: Arc<AtomicUsize> = Arc::clone(&connections);
    let accept_requests: Arc<Mutex<Vec<String>>> = Arc::clone(&requests);
    let accept_release: PathBuf = release.clone();
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        while !accept_stop.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _address)) => {
                    accept_connections.fetch_add(1, Ordering::SeqCst);
                    let worker_stop: Arc<AtomicBool> = Arc::clone(&accept_stop);
                    let worker_gate: Arc<AtomicBool> = Arc::clone(&accept_gate);
                    let worker_arrived: Arc<AtomicBool> = Arc::clone(&accept_arrived);
                    let worker_requests: Arc<Mutex<Vec<String>>> = Arc::clone(&accept_requests);
                    let worker_release: PathBuf = accept_release.clone();
                    let worker_handler: Arc<F> = Arc::clone(&shared_handler);
                    thread::spawn(move || {
                        handle_connection(
                            stream,
                            worker_handler,
                            worker_stop,
                            worker_gate,
                            worker_arrived,
                            worker_requests,
                            worker_release,
                        );
                        return;
                    });
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
        return;
    });
    return HttpStandIn {
        port,
        release,
        gate,
        arrived,
        connections,
        requests,
        stop,
        handle: Some(handle),
    };
}

/// Read one HTTP request and answer it through the stand-in's handler.
/// What:
///     `fn handle_connection` reads the request head and content-length body,
///     records its target,
///     holds the request while the gate is armed,
///     and writes one `200` answer with the handler's body.
/// Why:
///     Google Cloud and Amazon listings only need a successful answer and a way to pause it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleConnection(stream, handler, stop, gate, arrived, requests, release) { ... }
/// ```
fn handle_connection<F>(
    mut stream: TcpStream,
    handler: Arc<F>,
    stop: Arc<AtomicBool>,
    gate: Arc<AtomicBool>,
    arrived: Arc<AtomicBool>,
    requests: Arc<Mutex<Vec<String>>>,
    release: PathBuf,
) where
    F: Fn(&HttpRequest) -> String + Send + Sync + 'static,
{
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    // What: bytes read from the connection so far.
    // Why:  a request head may arrive in several pieces.
    let mut buffer: Vec<u8> = Vec::new();
    // What: one read's scratch buffer.
    // Why:  `Read::read` writes into a fixed slice.
    let mut chunk: [u8; 1024] = [0; 1024];
    loop {
        let header_end: Option<usize> = buffer
            .windows(4)
            .position(|window| return window == b"\r\n\r\n");
        if header_end.is_some() {
            break;
        }
        match stream.read(&mut chunk) {
            Ok(0) => return,
            Ok(count) => buffer.extend_from_slice(&chunk[..count]),
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(_) => return,
        }
    }
    // What: the index just after the blank line ending the headers.
    // Why:  the request line and headers end there and the body follows.
    let split: usize = match buffer
        .windows(4)
        .position(|window| return window == b"\r\n\r\n")
    {
        Some(index) => index + 4,
        None => return,
    };
    // What: the header block decoded lossily as text.
    // Why:  same-line fields are read as ASCII text.
    let head: String = String::from_utf8_lossy(&buffer[..split]).into_owned();
    // What: the request target, the second word of the request line.
    // Why:  the stand-in handler reads the path and query from it.
    let target: String = head
        .lines()
        .next()
        .and_then(|line| return line.split_whitespace().nth(1))
        .unwrap_or("")
        .to_owned();
    // What: the content-length value from the headers, zero when absent.
    // Why:  a POST body is read only up to that byte count.
    let length: usize = head
        .lines()
        .skip(1)
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            if name.trim().eq_ignore_ascii_case("content-length") {
                return value.trim().parse::<usize>().ok();
            }
            return None;
        })
        .unwrap_or(0);
    // What: bytes of the request body read after the header block.
    // Why:  the Amazon request body names its action.
    let mut body_bytes: Vec<u8> = buffer[split..].to_vec();
    while body_bytes.len() < length {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => body_bytes.extend_from_slice(&chunk[..count]),
            Err(_) => break,
        }
    }
    // What: the request body as text, limited to its declared length.
    // Why:  the handler matches `Action=...` against it.
    let body: String =
        String::from_utf8_lossy(&body_bytes[..body_bytes.len().min(length)]).into_owned();
    {
        let mut stored = requests
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        stored.push(target.clone());
    }
    if gate.swap(false, Ordering::SeqCst) {
        arrived.store(true, Ordering::SeqCst);
        while !release.exists() && !stop.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(5));
        }
    }
    // What: the request record handed to the provider handler.
    // Why:  each provider decides its response from the target and body.
    let request: HttpRequest = HttpRequest {
        target,
        body,
    };
    // What: the response body text from the handler.
    // Why:  the program under test parses it as the provider's answer.
    let response_body: String = handler(&request);
    // What: the complete HTTP/1.1 response with connection close.
    // Why:  each stand-in connection carries one answer and closes.
    let response: String = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response_body}",
        response_body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

/// Whether the release file still stands.
/// What:
///     `pub(crate) fn path_stands` answers whether `path` exists.
///     Its sibling is `fs::remove_file`.
/// Why:
///     A test removes a stale release file before arming the gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathStands = (path) => existsSync(path);
/// ```
pub(crate) fn path_stands(path: &Path) -> bool {
    return fs::metadata(path).is_ok();
}

/// Arm the gate for the next request and clear the arrival marker.
/// What:
///     `pub(crate) fn arm_gate` removes a stale release file,
///     clears `arrived` and sets `gate`.
///     Its sibling is the request worker that consumes the gate.
/// Why:
///     Each server arm holds exactly one provider request until the test inspects the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const armGate = (standIn) => { rmSync(standIn.release, { force: true }); standIn.arrived = false; standIn.gate = true; };
/// ```
impl HttpStandIn {
    /// Arm the gate for the next request.
    pub(crate) fn arm_gate(&self) {
        let _ = fs::remove_file(self.release.as_path());
        self.arrived.store(false, Ordering::SeqCst);
        self.gate.store(true, Ordering::SeqCst);
    }
}
