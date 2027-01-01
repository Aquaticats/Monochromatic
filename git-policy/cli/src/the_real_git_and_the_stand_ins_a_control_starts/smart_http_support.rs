//! What:
//!  A minimal HTTP/1.1 server for tests that puts `git http-backend` (Git's own smart-HTTP CGI program) behind a loopback port.
//! Why:
//!  `git daemon` is not installed with Git here,
//! and a push over HTTP is the transport whose bytes the push meter cannot see
//!  (`libcurl` uses `send` and `recv`).
//! The server runs the real `git http-backend` for every request,
//! so the remote side of the push (`receive-pack`,
//! its hooks,
//! its keepalive) is Git's,
//! and only the HTTP framing is the test's:
//! one request per connection,
//! `Connection: close`,
//! a body with `Content-Length` or `chunked`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const server = await SmartHttp.start(projectRoot); await push(`http://127.0.0.1:${server.port}/remote.git`); server.stop();
//! ```
#![cfg(unix)]

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::bounded_query::real_git_within;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_answer::QueryAnswer;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_ending::QueryEnding;
use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{
    BufRead,
    BufReader,
    Read,
    Write,
};
use std::net::{
    TcpListener,
    TcpStream,
};
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
use std::thread::JoinHandle;

/// How long one `git http-backend` request of this server may run before it is given up on.
/// Why four times `FIXTURE_GIT_BOUND`:
///  this window is the control's own stand-in and never the code's promise,
///  so it is stated as a multiple of the bound the crate owes:
///  the longest a control makes a backend stay silent is 65 s
///  (`FORMER_LOW_SPEED_SECONDS` plus `PAST_THE_CUTOFF` in `starting_our_own_push_and_clearing_the_locks_before_it/push_slow_server_tests.rs`,
///  the control that proves a push waits past the low-speed cutoff),
///  and four times sixty is more than three times that silence and still under the harness's own five minutes,
///  so a backend that never answers fails this control by name before the harness ends the run.
const A_REQUEST_IS_GIVEN_UP_AT: std::time::Duration =
    std::time::Duration::from_secs(FIXTURE_GIT_BOUND.as_secs() * 4);

/// A running server:
/// the port it listens on,
/// and the thread that accepts.
pub(crate) struct SmartHttp {
    /// The loopback port,
    /// chosen by the system.
    port: u16,
    /// Set when the server is being stopped,
    /// so the accepting thread ends at the next connection.
    stopping: Arc<AtomicBool>,
    /// The thread that accepts connections and joins the threads that serve them.
    acceptor: Option<JoinHandle<()>>,
    /// How many connections the listener accepted so far,
    /// including the ones it reset before serving.
    connections: Arc<AtomicUsize>,
}

impl SmartHttp {
    /// Start serving the repositories under `project_root`.
    pub(crate) fn start(project_root: &Path) -> Self {
        return Self::start_after_resets(project_root, 0);
    }

    /// Start serving after resetting the first `resets` connections.
    ///
    /// What:
    ///  The first `resets` accepted connections are closed with a reset (zero linger),
    ///  and every later connection serves the repositories under `project_root`.
    /// Why:
    ///  A control of the wrapper's retry needs a remote that fails like the 2026-12-18 connection
    ///  and then answers,
    ///  all on one loopback port.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const server = SmartHttp.startAfterResets(projects, 1);
    /// ```
    pub(crate) fn start_after_resets(
        project_root: &Path,
        resets: u32,
    ) -> Self {
        let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("a loopback listener");
        let port: u16 = listener.local_addr().expect("its address").port();
        let stopping: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let flag: Arc<AtomicBool> = Arc::clone(&stopping);
        let connections: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let counted: Arc<AtomicUsize> = Arc::clone(&connections);
        let root: PathBuf = project_root.to_path_buf();
        let acceptor: JoinHandle<()> = std::thread::spawn(move || {
            let mut serving: Vec<JoinHandle<()>> = Vec::new();
            let mut reset: u32 = 0;
            for incoming in listener.incoming() {
                if flag.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(stream) = incoming else { continue };
                let _counted: usize = counted.fetch_add(1, Ordering::SeqCst);
                if reset < resets {
                    reset = reset.saturating_add(1);
                    reset_connection(&stream);
                    drop(stream);
                    continue;
                }
                let served_root: PathBuf = root.clone();
                serving.push(std::thread::spawn(move || {
                    serve(stream, served_root.as_path());
                }));
            }
            for thread in serving {
                let _ended = thread.join();
            }
        });
        return Self {
            port,
            stopping,
            acceptor: Some(acceptor),
            connections,
        };
    }

    /// The port the server listens on.
    pub(crate) fn port(&self) -> u16 {
        return self.port;
    }

    /// How many connections the listener accepted.
    pub(crate) fn connections(&self) -> usize {
        return self.connections.load(Ordering::SeqCst);
    }
}

/// Close one accepted connection with a reset instead of an ordinary close.
fn reset_connection(stream: &TcpStream) {
    use std::os::fd::AsRawFd as _;
    let linger: libc::linger = libc::linger {
        l_onoff: 1,
        l_linger: 0,
    };
    // SAFETY: the descriptor belongs to `stream` for this call, and `linger` is a fully initialized value of the
    //         type the option asks for.
    let _set: i32 = unsafe {
        libc::setsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_LINGER,
            std::ptr::from_ref(&linger).cast::<libc::c_void>(),
            std::mem::size_of::<libc::linger>() as libc::socklen_t,
        )
    };
}

impl Drop for SmartHttp {
    /// Stop accepting:
    /// set the flag,
    /// make one connection so the blocked accept returns,
    /// and wait for the threads.
    fn drop(&mut self) {
        self.stopping.store(true, Ordering::SeqCst);
        let _woken = TcpStream::connect(("127.0.0.1", self.port));
        if let Some(acceptor) = self.acceptor.take() {
            let _ended = acceptor.join();
        }
    }
}

/// Read one chunked body:
/// size line in hexadecimal,
/// that many bytes and a line break,
/// until a chunk of size zero.
fn read_chunked(reader: &mut BufReader<TcpStream>) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::new();
    loop {
        let mut line: String = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            return body;
        }
        let size: usize =
            usize::from_str_radix(line.trim().split(';').next().unwrap_or("0"), 16).unwrap_or(0);
        if size == 0 {
            let mut trailer: String = String::new();
            let _read = reader.read_line(&mut trailer);
            return body;
        }
        let mut chunk: Vec<u8> = vec![0; size];
        if reader.read_exact(&mut chunk).is_err() {
            return body;
        }
        body.extend_from_slice(&chunk);
        let mut break_line: String = String::new();
        let _read = reader.read_line(&mut break_line);
    }
}

/// Serve one connection:
/// one request,
/// answered by `git http-backend`.
fn serve(
    stream: TcpStream,
    project_root: &Path,
) {
    let Ok(clone) = stream.try_clone() else {
        return;
    };
    let mut reader: BufReader<TcpStream> = BufReader::new(clone);
    let mut request_line: String = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    let mut parts = request_line.split_whitespace();
    let (Some(method), Some(target)) = (parts.next(), parts.next()) else {
        return;
    };
    let mut headers: HashMap<String, String> = HashMap::new();
    loop {
        let mut line: String = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_owned());
        }
    }
    if headers.get("expect").is_some_and(|value| {
        return value.eq_ignore_ascii_case("100-continue");
    }) {
        let mut writer: &TcpStream = &stream;
        let _sent = writer.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
    }
    let body: Vec<u8> = if headers.get("transfer-encoding").is_some_and(|value| {
        return value.contains("chunked");
    }) {
        read_chunked(&mut reader)
    } else {
        let length: usize = headers
            .get("content-length")
            .and_then(|value| {
                return value.parse::<usize>().ok();
            })
            .unwrap_or(0);
        let mut bytes: Vec<u8> = vec![0; length];
        if reader.read_exact(&mut bytes).is_err() {
            return;
        }
        bytes
    };
    let (path, query): (&str, &str) = target.split_once('?').unwrap_or((target, ""));
    // The CGI environment, as the pairs the bounded query takes.
    let mut environment: Vec<(OsString, OsString)> = vec![
        (OsString::from("PATH"), OsString::from("/usr/bin:/bin")),
        (OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1")),
        (
            OsString::from("GIT_CONFIG_GLOBAL"),
            OsString::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ),
        (
            OsString::from("GIT_PROJECT_ROOT"),
            project_root.as_os_str().to_os_string(),
        ),
        (OsString::from("GIT_HTTP_EXPORT_ALL"), OsString::from("1")),
        (OsString::from("REQUEST_METHOD"), OsString::from(method)),
        (OsString::from("PATH_INFO"), OsString::from(path)),
        (OsString::from("QUERY_STRING"), OsString::from(query)),
        (
            OsString::from("CONTENT_LENGTH"),
            OsString::from(body.len().to_string()),
        ),
        (OsString::from("REMOTE_ADDR"), OsString::from("127.0.0.1")),
    ];
    if let Some(kind) = headers.get("content-type") {
        environment.push((OsString::from("CONTENT_TYPE"), OsString::from(kind)));
    }
    if let Some(protocol) = headers.get("git-protocol") {
        environment.push((OsString::from("GIT_PROTOCOL"), OsString::from(protocol)));
    }
    // What:
    //  the backend is one query of real Git, so it goes through `real_git_within`: the request's body is written on a
    //  thread of the helper's own, both its pipes are drained beside it, and `A_REQUEST_IS_GIVEN_UP_AT` ends a backend
    //  that never answers.
    // Why not `spawn_owned` and `wait_with_output`:
    //  that wait had no end, so one request the hidden Git never finished held the server's thread for ever, and the
    //  helper's own start already owns the query's process group.
    let words: [OsString; 1] = [OsString::from("http-backend")];
    let answer: QueryAnswer = real_git_within(
        Path::new(REAL_GIT),
        None,
        environment.as_slice(),
        words.as_slice(),
        Some(body.as_slice()),
        A_REQUEST_IS_GIVEN_UP_AT,
    );
    if answer.ending != QueryEnding::Itself || answer.held_open {
        // The request the client made gets no answer, as a backend that ended at its bound answered none.
        return;
    }
    let output: Vec<u8> = answer.output.stdout;
    let split: usize = output
        .windows(4)
        .position(|window| {
            return window == b"\r\n\r\n";
        })
        .map_or(output.len(), |at| {
            return at;
        });
    let head: String = String::from_utf8_lossy(&output[..split]).into_owned();
    let payload: &[u8] = output.get(split + 4..).unwrap_or(&[]);
    let mut status: String = String::from("200 OK");
    let mut response_headers: String = String::new();
    for line in head.lines() {
        if let Some(value) = line.strip_prefix("Status:") {
            status = value.trim().to_owned();
        } else if !line.is_empty() {
            response_headers.push_str(line);
            response_headers.push_str("\r\n");
        }
    }
    let mut writer: &TcpStream = &stream;
    let _sent = writer.write_all(format!("HTTP/1.1 {status}\r\n{response_headers}Content-Length: {}\r\nConnection: close\r\n\r\n", payload.len()).as_bytes());
    let _payload_sent = writer.write_all(payload);
}
