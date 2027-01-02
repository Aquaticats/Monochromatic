//! Tests for the control thread's acceptance loop.

use std::{
    io::{
        BufRead,
        BufReader,
        Read,
        Write,
    },
    os::unix::net::{
        UnixListener,
        UnixStream,
    },
    path::PathBuf,
    sync::{
        Arc,
        atomic::AtomicBool,
    },
    time::Duration,
};

/// The control-request channel type,
/// the channel constructor,
/// and the control thread.
use super::{
    CLIENT_IO_BOUND,
    ControlRequest,
    MAX_CONVERSATIONS,
    channel,
    control_thread,
};

/// A disposable directory removed at the end of the test.
struct Scratch {
    /// Directory that holds the socket this test binds.
    directory: PathBuf,
}

impl Scratch {
    /// Create an empty directory named after the test in the short runtime directory,
    ///  where a Unix socket path fits.
    fn new(name: &str) -> Scratch {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR")
            .expect("XDG_RUNTIME_DIR holds the short socket directory");
        let directory =
            PathBuf::from(runtime).join(format!("nws-control-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("creating the scratch directory");
        return Scratch {
            directory,
        };
    }

    /// Path of the control socket this test creates.
    fn socket(&self) -> PathBuf {
        return self.directory.join("control.sock");
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

/// How long the test lets the control thread meet the nonblocking accept error.
///
/// What:
///      `const ERROR_SETTLE: Duration = Duration::from_millis(100);`.
///  Ten times the thread's retry pause,
///  so at least one accept error happened.
/// Why:
///       Without the pause a fixed thread might not have called accept before the listener was switched back to blocking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_SETTLE = 100; // ms
/// ```
const ERROR_SETTLE: Duration = Duration::from_millis(100);

/// Time allowed for the waiting client to read its reply.
const REPLY_LIMIT: Duration = Duration::from_secs(5);

/// How long a test waits for a silent client's close line,
///  twice the server's silence bound.
const QUIET_CLIENT_REPLY_LIMIT: Duration = Duration::from_secs(CLIENT_IO_BOUND.as_secs() * 2);

/// How long a test waits for a reply that must arrive at once,
///  shorter than the server's silence bound.
const QUICK_REPLY_LIMIT: Duration = Duration::from_secs(2);

/// A nonblocking listener produces a transient accept error;
///  the control thread must keep accepting and serve the next client.
#[test]
fn accept_error_does_not_end_the_control_thread() {
    let scratch = Scratch::new("accept-retry");
    let path = scratch.socket();
    let listener = UnixListener::bind(&path).expect("binding the control socket");
    // Keep a duplicate descriptor to restore blocking mode on the shared open file description.
    let flag_handle = listener.try_clone().expect("cloning the listener handle");
    listener
        .set_nonblocking(true)
        .expect("making the listener nonblocking");
    let (sender, receiver) = channel::<ControlRequest>();
    // Dropping the receiver makes a forwarded request answer "compositor is shutting down",
    // which proves the connection was served without an event loop.
    drop(receiver);
    let _control_thread = std::thread::Builder::new()
        .name("nws-control-test".to_string())
        .spawn(move || {
            control_thread(listener, sender, Arc::new(AtomicBool::new(false)))
        })
        .expect("spawning the control thread");

    // Let the accept loop meet the WouldBlock error the nonblocking listener reports.
    std::thread::sleep(ERROR_SETTLE);
    flag_handle
        .set_nonblocking(false)
        .expect("restoring a blocking accept");

    let mut client = UnixStream::connect(&path).expect("connecting to the control socket");
    client
        .set_read_timeout(Some(REPLY_LIMIT))
        .expect("setting the client read limit");
    client
        .write_all(b"ping\n")
        .expect("sending the client's ping");
    let mut reader = BufReader::new(client);
    let mut reply = String::new();
    reader
        .read_line(&mut reply)
        .expect("reading the client's reply");
    assert!(
        reply.starts_with("err compositor is shutting down"),
        "unexpected reply after the accept error: {reply:?}"
    );
}

/// Starts a control thread whose event loop receiver is already dropped.
fn control_thread_without_event_loop(scratch: &Scratch) -> PathBuf {
    let path = scratch.socket();
    let listener = UnixListener::bind(&path).expect("binding the control socket");
    let (sender, receiver) = channel::<ControlRequest>();
    drop(receiver);
    let _control_thread = std::thread::Builder::new()
        .name("nws-control-test".to_string())
        .spawn(move || {
            control_thread(listener, sender, Arc::new(AtomicBool::new(false)))
        })
        .expect("spawning the control thread");
    return path;
}

/// A silent or partial client does not stop a new client from being served.
#[test]
fn a_silent_or_partial_client_does_not_stop_a_new_client_being_served() {
    let scratch = Scratch::new("quiet-does-not-block");
    let path = control_thread_without_event_loop(&scratch);
    let _silent = UnixStream::connect(&path).expect("connecting the silent client");
    let mut partial = UnixStream::connect(&path).expect("connecting the partial client");
    partial
        .write_all(b"pi")
        .expect("sending half a request line");
    let mut probe = UnixStream::connect(&path).expect("connecting the probe client");
    probe
        .set_read_timeout(Some(QUICK_REPLY_LIMIT))
        .expect("bounding the probe read");
    probe
        .write_all(b"ping\n")
        .expect("sending the probe's ping");
    let mut reader = BufReader::new(probe);
    let mut reply = String::new();
    if let Err(error) = reader.read_line(&mut reply) {
        panic!("a new client got no reply while silent and partial clients were held: {error}");
    }
    assert!(
        reply.starts_with("err compositor is shutting down"),
        "unexpected probe reply: {reply:?}"
    );
}

/// Sends one `ping` and reads the answer of a session without an event loop.
fn answer_to_a_ping(stream: &mut UnixStream) -> String {
    stream
        .set_read_timeout(Some(QUICK_REPLY_LIMIT))
        .expect("bounding the client read");
    stream.write_all(b"ping\n").expect("sending the ping");
    let mut answer = String::new();
    BufReader::new(stream)
        .read_line(&mut answer)
        .expect("a client that speaks is answered");
    return answer;
}

/// A client that stops mid-line is closed with a line after the bound.
/// One that only says nothing can ask later,
/// because somebody who types requests by hand thinks longer than any bound,
/// and it makes room only when another client needs its place.
#[test]
fn a_half_said_line_is_closed_after_the_bound_and_a_silent_client_only_makes_room() {
    let scratch = Scratch::new("quiet-makes-room");
    let path = control_thread_without_event_loop(&scratch);
    let mut partial = UnixStream::connect(&path).expect("connecting the partial client");
    partial
        .set_read_timeout(Some(QUIET_CLIENT_REPLY_LIMIT))
        .expect("bounding the partial client read");
    partial
        .write_all(b"pi")
        .expect("sending half a request line");
    let mut silent: Vec<UnixStream> = Vec::new();
    for _index in 1..MAX_CONVERSATIONS {
        silent.push(UnixStream::connect(&path).expect("connecting a silent client"));
    }
    let mut closing_line = String::new();
    BufReader::new(&mut partial)
        .read_line(&mut closing_line)
        .expect("the partial client hears a line after the bound");
    assert!(
        closing_line.starts_with("err incomplete request line"),
        "unexpected line for the partial client: {closing_line:?}"
    );
    // The bound is over, and every silent client still stands: the last one asks now.
    let mut last = silent.pop().expect("a silent client");
    assert!(
        answer_to_a_ping(&mut last).starts_with("err compositor is shutting down"),
        "a client was not served after a long silence"
    );
    // The partial client's place is taken by the first new client, and the second needs a silent one's.
    std::thread::sleep(CLIENT_IO_BOUND);
    let mut newcomers: Vec<UnixStream> = Vec::new();
    for _index in 0..2 {
        let mut newcomer = UnixStream::connect(&path).expect("connecting a new client");
        assert!(
            answer_to_a_ping(&mut newcomer).starts_with("err compositor is shutting down"),
            "a new client was not served beside silent ones"
        );
        newcomers.push(newcomer);
    }
    let longest_silent = silent.first_mut().expect("the client silent longest");
    longest_silent
        .set_read_timeout(Some(QUICK_REPLY_LIMIT))
        .expect("bounding the silent client read");
    let mut farewell = String::new();
    BufReader::new(longest_silent)
        .read_line(&mut farewell)
        .expect("the client that makes room hears why");
    assert!(
        farewell.starts_with("err session busy"),
        "unexpected line for the client that made room: {farewell:?}"
    );
}

/// A client above the conversation cap hears that the session is busy and is closed.
#[test]
fn clients_above_the_conversation_cap_are_told_the_session_is_busy_and_closed() {
    let scratch = Scratch::new("at-capacity");
    let path = control_thread_without_event_loop(&scratch);
    let mut held = Vec::with_capacity(MAX_CONVERSATIONS);
    for _index in 0..MAX_CONVERSATIONS {
        held.push(UnixStream::connect(&path).expect("connecting a silent client up to the cap"));
    }
    let mut extra = UnixStream::connect(&path).expect("connecting above the cap");
    extra
        .set_read_timeout(Some(QUICK_REPLY_LIMIT))
        .expect("bounding the extra client read");
    extra
        .write_all(b"ping\n")
        .expect("sending the extra client's ping");
    let mut reader = BufReader::new(&extra);
    let mut reply = String::new();
    if let Err(error) = reader.read_line(&mut reply) {
        panic!("a client above the conversation cap got no reply: {error}");
    }
    assert!(
        reply.starts_with("err session busy"),
        "unexpected reply above the cap: {reply:?}"
    );
    let mut tail = [0u8; 1];
    match reader.read(&mut tail) {
        Ok(0) => {}
        Ok(_) => panic!("the busy client received more than its refusal line"),
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::BrokenPipe
            ) => {}
        Err(error) => panic!("reading the closed busy connection failed: {error}"),
    }
}
