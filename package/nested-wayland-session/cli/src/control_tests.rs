//! Tests for the control thread's acceptance loop.

use std::{
    io::{
        BufRead,
        BufReader,
        Write,
    },
    os::unix::net::{
        UnixListener,
        UnixStream,
    },
    path::PathBuf,
    time::Duration,
};

/// The control-request channel type,
/// the channel constructor,
/// and the control thread.
use super::{
    ControlRequest,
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
        .spawn(move || control_thread(listener, sender))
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
