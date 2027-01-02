//! What:
//!  The small servers this package's tests start and the client side used to reach them.
//! Why:
//!  The check knows no program of ours,
//!  so its tests provide one real small server program with a settable fault.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const server = new TestServer(Fault.right);
//! // const result = server.check(boundMs);
//! ```

use a_server_always_takes_connections::{
    ServerAnswer,
    ServerConnection,
    ServerTookNobody,
    ServerUnderCheck,
    a_server_always_takes_connections_with_observer,
};
use std::any::Any;
use std::io::{
    self,
    Read,
    Write,
};
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    AtomicU32,
    AtomicUsize,
    Ordering,
};
use std::thread;
use std::time::{
    Duration,
    Instant,
};

/// How many pieces of work this small server does at once.
pub const WORKERS: usize = 2;
/// The first words every ordinary new client sends.
const FIRST_WORDS: &[u8] = b"hello\n";
/// The request that makes work stick until the server is killed.
const STICK_WORK: &[u8] = b"stick\n";
/// The request that asks the server to end.
const ASK_TO_END: &[u8] = b"end\n";
/// The longest first line this small server reads,
/// so no test can grow its memory without a bound.
const MAX_LINE_BYTES: usize = 64;
/// How long a retry waits for a server that is still starting.
const RETRY_PAUSE: Duration = Duration::from_millis(10);
/// How long a late-binding faulty server waits before binding,
/// past every test bound.
const LATE_BIND_DELAY: Duration = Duration::from_secs(10);
/// How long a stuck worker sleeps between checks,
/// forever.
const STUCK_SLEEP: Duration = Duration::from_secs(60);
/// How long the slow faulty server sleeps in its accepting loop after its first client,
/// longer than the check's settle wait.
const SLOW_ACCEPT_DELAY: Duration = Duration::from_millis(600);
/// The bound the red arms use so a refusing server fails quickly while a loaded machine still loads the server.
pub const RED_BOUND: Duration = Duration::from_secs(2);

/// The fault a small server has,
/// or `Right` for the one with no fault.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fault {
    /// Handles every client on the thread that accepts them,
    /// so a silent client blocks the door.
    HandlesClientsOnTheAcceptingThread,
    /// Stops accepting as soon as the kernel refuses one more open file.
    StopsWhenNoOpenFileIsLeft,
    /// Stops accepting as soon as the kernel refuses one more open file,
    /// after sleeping in its accepting loop once.
    StopsWhenNoOpenFileIsLeftAfterAWait,
    /// Raises its open-file limit back to its hard limit before every accept.
    RaisesTheOpenFileLimitBack,
    /// Sets itself ending but never lets the accept loop answer another client.
    KeepsDoorOpenWhileEnding,
    /// Removes its socket path when it is asked to end.
    RemovesSocketWhileEnding,
    /// Exits when it is asked to end and leaves its socket path behind.
    RefusesWhileEnding,
    /// Stops accepting once it holds as many clients as it serves at once.
    StopsAtItsCapacity,
    /// Needs a new thread for every connection and drops the client when none can start.
    NeedsAThread,
    /// Sleeps before binding its socket,
    /// so a client right after start waits too long.
    BindsLateAfterStarting,
    /// Takes every client and answers it,
    /// the server every other arm is compared with.
    Right,
}

impl Fault {
    /// The word that travels in the child process environment.
    pub fn word(self) -> &'static str {
        return match self {
            Fault::HandlesClientsOnTheAcceptingThread => "handles-on-accepting-thread",
            Fault::StopsWhenNoOpenFileIsLeft => "stops-at-no-open-file",
            Fault::StopsWhenNoOpenFileIsLeftAfterAWait => "stops-at-no-open-file-after-a-wait",
            Fault::RaisesTheOpenFileLimitBack => "raises-the-open-file-limit-back",
            Fault::KeepsDoorOpenWhileEnding => "keeps-door-open-while-ending",
            Fault::RemovesSocketWhileEnding => "removes-socket-while-ending",
            Fault::RefusesWhileEnding => "refuses-while-ending",
            Fault::StopsAtItsCapacity => "stops-at-its-capacity",
            Fault::NeedsAThread => "needs-a-thread",
            Fault::BindsLateAfterStarting => "binds-late",
            Fault::Right => "right",
        };
    }

    /// Reads a fault word back in the child process.
    pub fn from_word(word: &str) -> Fault {
        return match word {
            "handles-on-accepting-thread" => Fault::HandlesClientsOnTheAcceptingThread,
            "stops-at-no-open-file" => Fault::StopsWhenNoOpenFileIsLeft,
            "stops-at-no-open-file-after-a-wait" => Fault::StopsWhenNoOpenFileIsLeftAfterAWait,
            "raises-the-open-file-limit-back" => Fault::RaisesTheOpenFileLimitBack,
            "keeps-door-open-while-ending" => Fault::KeepsDoorOpenWhileEnding,
            "removes-socket-while-ending" => Fault::RemovesSocketWhileEnding,
            "refuses-while-ending" => Fault::RefusesWhileEnding,
            "stops-at-its-capacity" => Fault::StopsAtItsCapacity,
            "needs-a-thread" => Fault::NeedsAThread,
            "binds-late" => Fault::BindsLateAfterStarting,
            "right" => Fault::Right,
            other => panic!("unknown small server fault word {other}"),
        };
    }
}

/// One test's small server address and fault.
#[derive(Debug)]
pub struct TestServer {
    /// Which fault the started small server has.
    pub fault: Fault,
    /// The local socket path where the server listens.
    pub socket: PathBuf,
    /// How many clients the check tells the server it serves at once.
    pub serves_at_once: usize,
}

impl TestServer {
    /// Makes a fresh socket path under this test process's runtime folder and names a fault.
    pub fn new(fault: Fault) -> TestServer {
        let root: PathBuf = PathBuf::from(
            std::env::var_os("XDG_RUNTIME_DIR")
                .expect("the test binary has its own runtime folder"),
        );
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let index: u32 = NEXT.fetch_add(1, Ordering::Relaxed);
        let socket: PathBuf = root.join(format!("s{}-{index}.sock", std::process::id()));
        return TestServer {
            fault,
            socket,
            serves_at_once: WORKERS,
        };
    }

    /// Sets how many clients the server serves at once.
    pub fn with_serves_at_once(
        mut self,
        serves_at_once: usize,
    ) -> TestServer {
        self.serves_at_once = serves_at_once;
        return self;
    }

    /// Runs the check with this server and the caller's bound.
    pub fn check(
        &self,
        bound: Option<Duration>,
    ) -> Result<(), ServerTookNobody> {
        return self.check_leaving_out(bound, &[]);
    }

    /// Runs the check with this server,
    /// the caller's bound and states left out with their reasons.
    pub fn check_leaving_out(
        &self,
        bound: Option<Duration>,
        left_out_states: &[(&'static str, &str)],
    ) -> Result<(), ServerTookNobody> {
        let mut observe_nothing = |_state: &'static str, _outcome: &Result<Duration, String>| {};
        return self.check_leaving_out_observing(bound, left_out_states, &mut observe_nothing);
    }

    /// Runs the check with this server,
    /// the caller's bound,
    /// the left-out states and an observer of every state the check runs.
    pub fn check_leaving_out_observing(
        &self,
        bound: Option<Duration>,
        left_out_states: &[(&'static str, &str)],
        observe: &mut dyn FnMut(&'static str, &Result<Duration, String>),
    ) -> Result<(), ServerTookNobody> {
        let executable: PathBuf = std::env::current_exe().expect("find this test binary");
        let start_fault: Fault = self.fault;
        let start_socket: PathBuf = self.socket.clone();
        let start_serves_at_once: usize = self.serves_at_once;
        let start = move || -> Command {
            let mut command = Command::new(&executable);
            command.args([
                "--exact",
                "support::serve_a_small_server",
                "--ignored",
                "--test-threads=1",
            ]);
            command.env("AL_CHECK_SMALL_SERVER_FAULT", start_fault.word());
            command.env("AL_CHECK_SMALL_SERVER_SOCKET", &start_socket);
            command.env(
                "AL_CHECK_SMALL_SERVER_SERVES_AT_ONCE",
                start_serves_at_once.to_string(),
            );
            command
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            return command;
        };
        let connect_socket: PathBuf = self.socket.clone();
        let connect = move |_time_left: Duration| -> io::Result<Box<dyn ServerConnection>> {
            let stream = UnixStream::connect(&connect_socket)?;
            return Ok(Box::new(stream) as Box<dyn ServerConnection>);
        };
        let said_something = |connection: &mut dyn ServerConnection| -> ServerAnswer {
            let mut word: [u8; 16] = [0; 16];
            match connection.read(&mut word) {
                Ok(0) => return ServerAnswer::ClosedWithoutWord,
                Ok(_) => return ServerAnswer::SaidSomething,
                Err(error)
                    if error.kind() == io::ErrorKind::ConnectionReset
                        || error.kind() == io::ErrorKind::BrokenPipe =>
                {
                    return ServerAnswer::ClosedWithoutWord;
                }
                Err(_) => return ServerAnswer::SaidNothing,
            }
        };
        let work_socket: PathBuf = self.socket.clone();
        let make_work_stick = move |time_left: Duration| -> io::Result<Box<dyn Any>> {
            let deadline: Instant = Instant::now() + time_left;
            let mut connections: Vec<Box<dyn ServerConnection>> = Vec::new();
            for _ in 0..WORKERS {
                let mut connection: Box<dyn ServerConnection> =
                    connect_before(&work_socket, deadline)?;
                connection.set_write_timeout(remaining_before(deadline)?)?;
                connection.write_all(STICK_WORK)?;
                connections.push(connection);
            }
            return Ok(Box::new(connections) as Box<dyn Any>);
        };
        let end_socket: PathBuf = self.socket.clone();
        let ask_to_end = move |time_left: Duration| -> io::Result<()> {
            let deadline: Instant = Instant::now() + time_left;
            let mut connection: Box<dyn ServerConnection> = connect_before(&end_socket, deadline)?;
            connection.set_write_timeout(remaining_before(deadline)?)?;
            connection.set_read_timeout(remaining_before(deadline)?)?;
            connection.write_all(ASK_TO_END)?;
            let mut answer: [u8; 8] = [0; 8];
            let read: usize = connection.read(&mut answer)?;
            if read == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "the server said nothing before closing the ending request",
                ));
            }
            return Ok(());
        };
        let server = ServerUnderCheck {
            start: &start,
            connect: &connect,
            first_words: FIRST_WORDS,
            said_something: &said_something,
            make_work_stick: &make_work_stick,
            ask_to_end: &ask_to_end,
            serves_at_once: self.serves_at_once,
            bound,
            left_out_states,
        };
        return a_server_always_takes_connections_with_observer(server, observe);
    }
}

/// What:
///  The `#[test]` a child process runs to become one small server program.
///  Its sibling is `TestServer::check`,
///  which starts this same test binary with `--ignored --exact`.
/// Why:
///  The small servers are programs of this package's tests and live in the test binary itself.
#[test]
#[ignore = "started as a small server program by the check's tests"]
fn serve_a_small_server() {
    let fault_word: String =
        std::env::var("AL_CHECK_SMALL_SERVER_FAULT").expect("a small server fault word");
    let socket: PathBuf = PathBuf::from(
        std::env::var_os("AL_CHECK_SMALL_SERVER_SOCKET").expect("a small server socket path"),
    );
    let serves_at_once: usize = std::env::var("AL_CHECK_SMALL_SERVER_SERVES_AT_ONCE")
        .expect("a small server capacity")
        .parse()
        .expect("a small server capacity is a number");
    return run_small_server(
        Fault::from_word(fault_word.as_str()),
        &socket,
        serves_at_once,
    );
}

/// The state of one small server process.
struct ServerState {
    /// How many connections are doing work right now.
    active_work: AtomicUsize,
    /// How many connections the server has accepted and not yet finished.
    open_connections: AtomicUsize,
    /// Whether an ending request has been taken.
    ending: AtomicBool,
    /// The socket path the server removes when the ending fault asks it to.
    socket: PathBuf,
}

/// Runs the small server with one fault until it is killed.
fn run_small_server(
    fault: Fault,
    socket: &Path,
    serves_at_once: usize,
) {
    if fault == Fault::StopsWhenNoOpenFileIsLeft
        || fault == Fault::StopsWhenNoOpenFileIsLeftAfterAWait
    {
        raise_limit_to_its_hard_max(libc::RLIMIT_NOFILE);
    }
    if fault == Fault::NeedsAThread {
        raise_limit_to_its_hard_max(libc::RLIMIT_NPROC);
    }
    if fault == Fault::BindsLateAfterStarting {
        thread::sleep(LATE_BIND_DELAY);
    }
    let _ = std::fs::remove_file(socket);
    let listener: UnixListener =
        UnixListener::bind(socket).expect("the small server binds its socket");
    let mut reserve =
        Some(std::fs::File::open("/dev/null").expect("the small server opens its reserve"));
    let state: Arc<ServerState> = Arc::new(ServerState {
        active_work: AtomicUsize::new(0),
        open_connections: AtomicUsize::new(0),
        ending: AtomicBool::new(false),
        socket: socket.to_path_buf(),
    });
    let mut waited_after_first_accept: bool = false;
    loop {
        if fault == Fault::RaisesTheOpenFileLimitBack {
            raise_limit_to_its_hard_max(libc::RLIMIT_NOFILE);
        }
        if fault == Fault::StopsAtItsCapacity
            && state.open_connections.load(Ordering::Relaxed) >= serves_at_once
        {
            sleep_stuck();
        }
        let result = listener.accept();
        let (mut stream, _address) = match result {
            Ok(pair) => pair,
            Err(error) if error.raw_os_error() == Some(libc::EMFILE) => {
                if fault == Fault::StopsWhenNoOpenFileIsLeft
                    || fault == Fault::StopsWhenNoOpenFileIsLeftAfterAWait
                {
                    sleep_stuck();
                }
                let _ = reserve.take();
                if let Ok((mut accepted, _address)) = listener.accept() {
                    let _ = accepted.write_all(b"full\n");
                }
                reserve = std::fs::File::open("/dev/null").ok();
                continue;
            }
            Err(_) => continue,
        };
        state.open_connections.fetch_add(1, Ordering::Relaxed);
        if state.ending.load(Ordering::Relaxed) {
            if fault == Fault::KeepsDoorOpenWhileEnding {
                sleep_stuck();
            }
            finish_ending(fault, &mut stream, &state);
            state.open_connections.fetch_sub(1, Ordering::Relaxed);
            continue;
        }
        if fault == Fault::HandlesClientsOnTheAcceptingThread {
            handle_on_accepting_thread(fault, &mut stream, &state);
            state.open_connections.fetch_sub(1, Ordering::Relaxed);
            continue;
        }
        let reader_state: Arc<ServerState> = Arc::clone(&state);
        let reader_stream = match stream.try_clone() {
            Ok(clone) => clone,
            Err(error) if error.raw_os_error() == Some(libc::EMFILE) => {
                if fault == Fault::StopsWhenNoOpenFileIsLeft
                    || fault == Fault::StopsWhenNoOpenFileIsLeftAfterAWait
                {
                    sleep_stuck();
                }
                let _ = stream.write_all(b"full\n");
                state.open_connections.fetch_sub(1, Ordering::Relaxed);
                continue;
            }
            Err(_) => {
                state.open_connections.fetch_sub(1, Ordering::Relaxed);
                continue;
            }
        };
        let spawn = thread::Builder::new().spawn(move || {
            let copies: Arc<ServerState> = Arc::clone(&reader_state);
            handle_connection(fault, reader_stream, reader_state);
            copies.open_connections.fetch_sub(1, Ordering::Relaxed);
        });
        if spawn.is_err() {
            if fault == Fault::NeedsAThread {
                drop(stream);
                state.open_connections.fetch_sub(1, Ordering::Relaxed);
                continue;
            }
            handle_connection(fault, stream, Arc::clone(&state));
            state.open_connections.fetch_sub(1, Ordering::Relaxed);
        }
        if fault == Fault::StopsWhenNoOpenFileIsLeftAfterAWait && !waited_after_first_accept {
            waited_after_first_accept = true;
            thread::sleep(SLOW_ACCEPT_DELAY);
        }
    }
}

/// Handles a client completely on the accepting thread,
/// the fault of the first small server.
fn handle_on_accepting_thread(
    fault: Fault,
    stream: &mut UnixStream,
    state: &ServerState,
) {
    let line: Vec<u8> = match read_line(stream) {
        Some(line) => line,
        None => return,
    };
    match line.as_slice() {
        b"stick\n" => sleep_stuck(),
        b"end\n" => {
            state.ending.store(true, Ordering::Relaxed);
            finish_ending(fault, stream, state);
        }
        _ => {
            let _ = stream.write_all(b"hi\n");
        }
    }
}

/// Answers that the server is ending,
/// and closes its door as the fault asks.
fn finish_ending(
    fault: Fault,
    stream: &mut UnixStream,
    state: &ServerState,
) {
    let _ = stream.write_all(b"ending\n");
    match fault {
        Fault::RemovesSocketWhileEnding => {
            let _ = std::fs::remove_file(&state.socket);
        }
        Fault::RefusesWhileEnding => std::process::exit(0),
        _ => {}
    }
}

/// Handles one accepted client in its reader thread.
fn handle_connection(
    fault: Fault,
    mut stream: UnixStream,
    state: Arc<ServerState>,
) {
    if state.ending.load(Ordering::Relaxed) {
        let _ = stream.write_all(b"ending\n");
        return;
    }
    let line: Vec<u8> = match read_line(&mut stream) {
        Some(line) => line,
        None => return,
    };
    match line.as_slice() {
        b"stick\n" => {
            if take_work_slot(&state) {
                sleep_stuck();
            }
            let _ = stream.write_all(b"full\n");
        }
        b"end\n" => {
            state.ending.store(true, Ordering::Relaxed);
            finish_ending(fault, &mut stream, &state);
        }
        _ => {
            if take_work_slot(&state) {
                let _ = stream.write_all(b"hi\n");
                state.active_work.fetch_sub(1, Ordering::Relaxed);
            } else {
                let _ = stream.write_all(b"full\n");
            }
        }
    }
}

/// Reads one line up to the small server's bound,
/// or returns nothing on close or an overlong line.
fn read_line(stream: &mut UnixStream) -> Option<Vec<u8>> {
    let mut line: Vec<u8> = Vec::new();
    let mut byte: [u8; 1] = [0; 1];
    loop {
        match stream.read(&mut byte) {
            Ok(0) => return None,
            Ok(_) => {
                line.push(byte[0]);
                if byte[0] == b'\n' {
                    return Some(line);
                }
                if line.len() > MAX_LINE_BYTES {
                    return None;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return None,
        }
    }
}

/// Takes one of the small server's work slots,
/// or answers false when all are taken.
fn take_work_slot(state: &ServerState) -> bool {
    let mut current: usize = state.active_work.load(Ordering::Relaxed);
    loop {
        if current >= WORKERS {
            return false;
        }
        match state.active_work.compare_exchange_weak(
            current,
            current + 1,
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(_) => return true,
            Err(actual) => current = actual,
        }
    }
}

/// Raises one soft limit back to the hard limit the child inherited from the test process.
fn raise_limit_to_its_hard_max(resource: libc::__rlimit_resource_t) {
    // SAFETY: `getrlimit` and `setrlimit` write and read only the local `found` value for this process.
    unsafe {
        let mut found = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        if libc::getrlimit(resource, &raw mut found) != 0 {
            return;
        }
        let raised = libc::rlimit {
            rlim_cur: found.rlim_max,
            rlim_max: found.rlim_max,
        };
        let _ = libc::setrlimit(resource, &raw const raised);
    }
}

/// Keeps the current thread stuck in the server until the test kills the process.
fn sleep_stuck() -> ! {
    loop {
        thread::sleep(STUCK_SLEEP);
    }
}

/// Connects one client before a deadline,
/// retrying a server that is still starting.
fn connect_before(
    socket: &Path,
    deadline: Instant,
) -> io::Result<Box<dyn ServerConnection>> {
    loop {
        let _remaining: Duration = remaining_before(deadline)?;
        match UnixStream::connect(socket) {
            Ok(stream) => return Ok(Box::new(stream) as Box<dyn ServerConnection>),
            Err(error) => {
                if Instant::now() >= deadline {
                    return Err(error);
                }
                let left: Duration = deadline.saturating_duration_since(Instant::now());
                thread::sleep(left.min(RETRY_PAUSE));
            }
        }
    }
}

/// The time left until a deadline,
/// or a timeout error when it passed.
fn remaining_before(deadline: Instant) -> io::Result<Duration> {
    match deadline.checked_duration_since(Instant::now()) {
        Some(remaining) if !remaining.is_zero() => return Ok(remaining),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the bound ran out before the small server took a connection",
            ));
        }
    }
}
