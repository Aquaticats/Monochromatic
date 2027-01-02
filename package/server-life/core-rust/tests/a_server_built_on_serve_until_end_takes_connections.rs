//! What:
//!  Checks that a small server built on `serve_until_end` passes the shared
//!  `a_server_always_takes_connections` check in all six states,
//!  and that an idle server takes no processor time over a few idle seconds.
//! Why:
//!  `serve_until_end` must hold each state the decision record names,
//!  and the shared check is the one every server of ours uses to show it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // aServerBuiltOnServeUntilEndTakesConnections.test.ts
//! ```

// What:
//  `#![cfg(target_os = "linux")]` keeps this file out of every other system's tests.
// Why:
//  the shared check reads Linux process limits and `/proc`.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') return;
// ```
#![cfg(target_os = "linux")]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the shared check and the connection trait it hands to a server's callbacks.
use a_server_always_takes_connections::{
    ServerAnswer,
    ServerConnection,
    ServerUnderCheck,
    a_server_always_takes_connections,
};
/// Import the server-life call under check and the types its protocol uses.
use monochromatic_server_life::{
    Build,
    RunningServer,
    ServerSettings,
    WorkInFlight,
    WorkNotice,
    serve_until_end,
};
/// Import the build answer and the two codecs of the first exchange.
use monochromatic_server_life::the_build_a_client_and_a_server_compare::the_build_and_its_messages::{
    BuildAnswer,
    receive_answer,
    send_build,
};
/// Import the connection library's address,
/// listener,
/// client connect and connection type.
use connection_between_a_client_and_its_server::connection::{
    Connection,
    address_for,
    connect,
    listen,
};
/// Import the disposable fixture folder and the bounded wait helper.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::{
    WaitingFor,
    wait_until_for,
};
/// Import the process,
/// stream,
/// path and time tools the test and child use.
use std::any::Any;
use std::io::{
    self,
    Read,
    Write,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The program name every address of this test's small server is built from.
const SERVER_PROGRAM_NAME: &str = "sl-check-server";
/// How many clients the small server serves at once.
const SERVES_AT_ONCE: usize = 2;
/// The build the small server answers as its own.
const SERVER_BUILD_PROTOCOL: u32 = 7;
/// The identity bytes of the small server's own build.
const SERVER_BUILD_IDENTITY: &[u8] = b"check";
/// How long the small server stays idle during one check state.
const SHARED_CHECK_IDLE_MS: &str = "60000";
/// How long a client may take to send its first message during one check state.
const SHARED_CHECK_HANDSHAKE_MS: &str = "60000";
/// How long the idle processor-time test's server stays alive.
const IDLE_SERVER_LIFE_MS: &str = "5000";
/// The longest wait for a fixture marker or a child to end.
const WAIT_LIMIT: Duration = Duration::from_secs(10);
/// How long the idle server is measured with no client.
const IDLE_MEASURE_TIME: Duration = Duration::from_secs(3);
/// How long the wake-bound control lets the idle server settle before it counts wakes.
/// Why:
///     The server's threads are blocked by then,
///     so the count holds only the quiet wait.
const WAKE_SETTLE_TIME: Duration = Duration::from_millis(200);
/// How long the wake-bound control counts an idle server's voluntary context switches.
/// Why:
///     A server that sleeps on its state makes none over this window,
///     and one that sleeps on a fixed step wakes once each step.
const WAKE_MEASURE_TIME: Duration = Duration::from_millis(400);
/// The most voluntary context switches an idle server may make over `WAKE_MEASURE_TIME`.
/// Why:
///     A wait on a condition variable wakes none after it blocks,
///     while a fixed step of a few milliseconds wakes tens.
const WAKE_LIMIT: u64 = 5;
/// The idle time of the wake-bound server.
/// Why:
///     It outlasts the settle and measure windows,
///     and its end stays inside one second.
const WAKE_IDLE_MS: &str = "900";
/// How long a retry sleeps before asking a server that is not full again.
const RETRY_PAUSE: Duration = Duration::from_millis(10);

/// What:
///  Work in flight for the small server:
///  it always says no work is running.
/// Why:
///  the shared check's stuck-work state keeps a handler occupied instead.
struct NoWorkInFlight;

impl WorkInFlight for NoWorkInFlight {
    fn is_running(&self) -> bool {
        return false;
    }

    /// Says this work tells its server,
    /// because no work outside connections ever runs.
    fn tell_when_running_changes(
        &self,
        _notice: WorkNotice,
    ) -> bool {
        return true;
    }
}

/// What:
///  A connection to the real server wrapped for the shared check's `ServerConnection` trait.
/// Why:
///  the shared check bounds reads and writes through that trait.
struct CheckConnection {
    /// The real connection returned by the connection library's connect.
    connection: Connection,
}

impl Read for CheckConnection {
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        return Read::read(&mut self.connection, buffer);
    }
}

impl Write for CheckConnection {
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> io::Result<usize> {
        return Write::write(&mut self.connection, buffer);
    }

    fn flush(&mut self) -> io::Result<()> {
        return Write::flush(&mut self.connection);
    }
}

impl ServerConnection for CheckConnection {
    fn set_read_timeout(
        &mut self,
        timeout: Duration,
    ) -> io::Result<()> {
        return self.connection.set_read_limit(timeout);
    }

    fn set_write_timeout(
        &mut self,
        _timeout: Duration,
    ) -> io::Result<()> {
        return Ok(());
    }
}

/// What:
///  A stand-in for a connection whose server answered "full" before any request.
/// Why:
///  the shared check opens every client through a connect that must return a connection,
///  and the connection library reports "full" as a connect error instead.
struct FullRefusalConnection {
    /// The refusal bytes the server wrote before closing.
    message: &'static [u8],
    /// How many bytes of the message were read already.
    position: usize,
}

impl FullRefusalConnection {
    fn new(message: &'static [u8]) -> Self {
        return Self {
            message,
            position: 0,
        };
    }
}

impl Read for FullRefusalConnection {
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        if self.position >= self.message.len() {
            return Ok(0);
        }
        let left = &self.message[self.position..];
        let take = left.len().min(buffer.len());
        buffer[..take].copy_from_slice(&left[..take]);
        self.position += take;
        return Ok(take);
    }
}

impl Write for FullRefusalConnection {
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> io::Result<usize> {
        return Ok(buffer.len());
    }

    fn flush(&mut self) -> io::Result<()> {
        return Ok(());
    }
}

impl ServerConnection for FullRefusalConnection {
    fn set_read_timeout(
        &mut self,
        _timeout: Duration,
    ) -> io::Result<()> {
        return Ok(());
    }

    fn set_write_timeout(
        &mut self,
        _timeout: Duration,
    ) -> io::Result<()> {
        return Ok(());
    }
}

/// What:
///  The server-life build the small server answers as its own.
/// Why:
///  both the child process and its clients compare against this one value.
fn own_build() -> Build {
    return Build {
        protocol: SERVER_BUILD_PROTOCOL,
        identity: SERVER_BUILD_IDENTITY.to_vec(),
    };
}

/// What:
///  The exact test name of the small server process.
/// Why:
///  the parent starts this same test binary on this one ignored test only.
const SMALL_SERVER_TEST: &str = "small_server_using_serve_until_end";

/// What:
///  Starts this test binary as the small server with a fixture folder and settings.
/// Why:
///  the shared check and the idle processor-time test both start a fresh real process.
fn server_command(
    folder: &Path,
    idle_ms: &str,
) -> Command {
    let executable: PathBuf = std::env::current_exe().expect("the test binary's path");
    let mut command = Command::new(executable);
    command.args([
        "--exact",
        SMALL_SERVER_TEST,
        "--ignored",
        "--test-threads=1",
    ]);
    command.env("SL_CHECK_FOLDER", folder);
    command.env("SL_CHECK_IDLE_MS", idle_ms);
    command.env("SL_CHECK_HANDSHAKE_MS", SHARED_CHECK_HANDSHAKE_MS);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    return command;
}

/// What:
///  The body of the small server process built on `serve_until_end`.
/// Why:
///  the shared check drives this real process through all six states.
#[test]
#[ignore = "started by the shared check and the idle processor-time test"]
fn small_server_using_serve_until_end() -> io::Result<()> {
    let folder = PathBuf::from(
        std::env::var_os("SL_CHECK_FOLDER").expect("the small server's fixture folder"),
    );
    let idle_ms: u64 = std::env::var("SL_CHECK_IDLE_MS")
        .expect("the small server's idle time")
        .parse()
        .expect("the small server's idle time is a number");
    let handshake_ms: u64 = std::env::var("SL_CHECK_HANDSHAKE_MS")
        .expect("the small server's handshake limit")
        .parse()
        .expect("the small server's handshake limit is a number");
    let address = address_for(SERVER_PROGRAM_NAME, folder.as_path())?;
    let Some(listener) = listen(&address)? else {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "another small server holds the fixture address",
        ));
    };
    std::fs::write(folder.join("bound"), b"")?;
    let settings = ServerSettings {
        idle: Duration::from_millis(idle_ms),
        handshake_limit: Duration::from_millis(handshake_ms),
        most_connections: SERVES_AT_ONCE,
        build: own_build(),
    };
    let _ended = serve_until_end(
        listener,
        settings,
        &NoWorkInFlight,
        move |mut connection: Connection, _server: &RunningServer| {
            let _ = connection.set_read_limit(Duration::from_secs(60));
            let mut line: Vec<u8> = Vec::new();
            let mut byte: [u8; 1] = [0; 1];
            loop {
                match Read::read(&mut connection, &mut byte) {
                    Ok(0) => return,
                    Ok(_) => {
                        line.push(byte[0]);
                        if byte[0] == b'\n' {
                            break;
                        }
                        if line.len() > 64 {
                            return;
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => return,
                }
            }
            if line.as_slice() == b"stick\n" {
                loop {
                    std::thread::sleep(Duration::from_secs(60));
                }
            }
            let _ = Write::write_all(&mut connection, b"hi\n");
        },
    )?;
    return Ok(());
}

/// What:
///  Connects one real client to the small server's address through the connection library.
/// Why:
///  every setup step sends the fixed build message before it speaks its own request.
fn connect_to_server(
    address: &connection_between_a_client_and_its_server::connection::Address,
    remaining: Duration,
) -> io::Result<Connection> {
    return connect(address, remaining);
}

/// What:
///  Connects to a server that may still be starting or may have a full place list.
/// Why:
///  a fresh child binds after its process starts,
///  and a setup step must wait for it within the bound.
fn connect_until_ready(
    address: &connection_between_a_client_and_its_server::connection::Address,
    deadline: Instant,
) -> io::Result<Connection> {
    loop {
        let remaining: Duration = match deadline.checked_duration_since(Instant::now()) {
            Some(remaining) if !remaining.is_zero() => remaining,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "the bound ran out before the server took a connection",
                ));
            }
        };
        match connect_to_server(address, remaining) {
            Ok(connection) => return Ok(connection),
            Err(error)
                if error.kind() == io::ErrorKind::WouldBlock
                    || error.kind() == io::ErrorKind::ConnectionRefused
                    || error.kind() == io::ErrorKind::NotFound =>
            {
                let left: Duration = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    return Err(error);
                }
                std::thread::sleep(left.min(RETRY_PAUSE));
            }
            Err(error) => return Err(error),
        }
    }
}

/// What:
///  Runs the shared check against a fresh small server built on `serve_until_end`.
/// Why:
///  one check holds all six states,
///  so a right server shows it passes every one.
#[test]
fn a_small_server_on_serve_until_end_passes_the_shared_check_in_all_six_states() {
    let folder = fixture("sl-check-server-shared");
    let address =
        address_for(SERVER_PROGRAM_NAME, folder.as_path()).expect("the fixture address is built");
    let start_folder = folder.clone();
    let start = move || -> Command {
        return server_command(&start_folder, SHARED_CHECK_IDLE_MS);
    };
    let connect_address = address.clone();
    let connect = move |time_left: Duration| -> io::Result<Box<dyn ServerConnection>> {
        match connect_to_server(&connect_address, time_left) {
            Ok(connection) => {
                return Ok(Box::new(CheckConnection {
                    connection,
                }) as Box<dyn ServerConnection>);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                return Ok(
                    Box::new(FullRefusalConnection::new(b"full\n")) as Box<dyn ServerConnection>
                );
            }
            Err(error) => return Err(error),
        }
    };
    let own = own_build();
    let mut first_words: Vec<u8> = Vec::new();
    send_build(&mut first_words, &own).expect("the build message encodes");
    let said_something = |connection: &mut dyn ServerConnection| -> ServerAnswer {
        let mut word: [u8; 64] = [0; 64];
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
    let work_address = address.clone();
    let work_build = own.clone();
    let make_work_stick = move |time_left: Duration| -> io::Result<Box<dyn Any>> {
        let deadline: Instant = Instant::now() + time_left;
        let mut held: Vec<Connection> = Vec::new();
        for _ in 0..SERVES_AT_ONCE {
            let mut connection: Connection = connect_until_ready(&work_address, deadline)?;
            send_build(&mut connection, &work_build)?;
            let answer = receive_answer(&mut connection)?;
            if answer != Some(BuildAnswer::Same) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "the server did not take the working client",
                ));
            }
            connection.set_read_limit(Duration::from_secs(60))?;
            Write::write_all(&mut connection, b"stick\n")?;
            held.push(connection);
        }
        return Ok(Box::new(held) as Box<dyn Any>);
    };
    let end_address = address.clone();
    let other_build = Build {
        protocol: SERVER_BUILD_PROTOCOL.wrapping_add(1),
        identity: b"other".to_vec(),
    };
    let ask_to_end = move |time_left: Duration| -> io::Result<()> {
        let deadline: Instant = Instant::now() + time_left;
        let mut connection: Connection = connect_until_ready(&end_address, deadline)?;
        send_build(&mut connection, &other_build)?;
        let answer = receive_answer(&mut connection)?;
        if answer != Some(BuildAnswer::GiveWay) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the server did not give way to the other build",
            ));
        }
        return Ok(());
    };
    let server = ServerUnderCheck {
        start: &start,
        connect: &connect,
        first_words: &first_words,
        said_something: &said_something,
        make_work_stick: &make_work_stick,
        ask_to_end: &ask_to_end,
        serves_at_once: SERVES_AT_ONCE,
        bound: None,
        left_out_states: &[],
    };
    return a_server_always_takes_connections(server)
        .expect("the server built on serve_until_end takes a new client in every state");
}

/// What:
///  Reads the user and system processor ticks a live process has spent.
/// Why:
///  an idle server must spend no processor time over a few idle seconds.
fn processor_ticks(pid: u32) -> u64 {
    let text: String = std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .expect("the running process's stat file is readable");
    let after_name: &str = text
        .rsplit_once(')')
        .expect("the process stat line closes the process name")
        .1;
    let fields: Vec<&str> = after_name.split_whitespace().collect();
    let user: u64 = fields[11].parse().expect("user ticks are a number");
    let system: u64 = fields[12].parse().expect("system ticks are a number");
    return user + system;
}

/// What:
///  Sums the voluntary context switches every thread of a live process has made.
/// Why:
///  a thread that sleeps until woken blocks once per wait,
///  so the sum counts how often the server's threads woke.
fn voluntary_context_switches(pid: u32) -> u64 {
    let tasks = std::fs::read_dir(format!("/proc/{pid}/task"))
        .expect("the process's task folder is readable");
    let mut total: u64 = 0;
    for task in tasks {
        let entry = task.expect("a task entry is readable");
        let path = entry.path().join("status");
        // What: `let Ok(text) = ... else { continue; }` skips a thread that ended while it was listed.
        // Why:  a thread of the server may end between listing and reading its status.
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("voluntary_ctxt_switches:") {
                let count: u64 = rest
                    .trim()
                    .parse()
                    .expect("the context-switch count is a number");
                total += count;
            }
        }
    }
    return total;
}

/// What:
///  Waits for a child to end within `WAIT_LIMIT`.
/// Why:
///  every control ends or kills its own child instead of leaving it behind.
fn wait_for_child(child: &mut Child) -> std::process::ExitStatus {
    let deadline: Instant = Instant::now() + WAIT_LIMIT;
    loop {
        match child.try_wait().expect("the child's status is readable") {
            Some(status) => return status,
            None => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("the child did not end within {WAIT_LIMIT:?}");
                }
                std::thread::sleep(RETRY_PAUSE);
            }
        }
    }
}

/// What:
///  An idle server built on `serve_until_end` takes no processor time over a few idle seconds.
/// Why:
///  an idle server must sleep,
///  not spin while it waits for its idle time to pass.
#[test]
fn an_idle_server_takes_no_processor_time_over_a_few_idle_seconds() {
    let folder = fixture("sl-check-server-idle-cpu");
    let mut child = server_command(&folder, IDLE_SERVER_LIFE_MS)
        .spawn()
        .expect("the idle server process starts");
    let bound = folder.join("bound");
    let bound_exists = || return bound.exists();
    let appeared = wait_until_for(WaitingFor {
        window: WAIT_LIMIT,
        done: &bound_exists,
    });
    assert!(
        appeared,
        "the idle server wrote no bound marker before the wait ran out"
    );
    std::thread::sleep(Duration::from_millis(200));
    let before: u64 = processor_ticks(child.id());
    std::thread::sleep(IDLE_MEASURE_TIME);
    assert!(
        child
            .try_wait()
            .expect("the child's status is readable")
            .is_none(),
        "the idle server ended before its idle time passed"
    );
    let after: u64 = processor_ticks(child.id());
    assert_eq!(
        after, before,
        "the idle server spent {after} processor ticks instead of {before} over {IDLE_MEASURE_TIME:?}"
    );
    let status = wait_for_child(&mut child);
    assert!(status.success(), "the idle server ended with {status:?}");
}

/// What:
///  An idle server with nobody coming and no work wakes no thread while it waits.
/// Why:
///  a server that looks at its clock on a fixed step wakes the processor many times a second for nothing,
///  so the threads' own wake count over a quiet window must stay small.
#[test]
fn an_idle_server_with_nothing_to_do_wakes_no_thread_while_it_waits() {
    let folder = fixture("sl-check-server-wakes");
    let mut child = server_command(&folder, WAKE_IDLE_MS)
        .spawn()
        .expect("the idle server process starts");
    let bound = folder.join("bound");
    let bound_exists = || return bound.exists();
    let appeared = wait_until_for(WaitingFor {
        window: WAIT_LIMIT,
        done: &bound_exists,
    });
    assert!(
        appeared,
        "the idle server wrote no bound marker before the wait ran out"
    );
    std::thread::sleep(WAKE_SETTLE_TIME);
    let before: u64 = voluntary_context_switches(child.id());
    std::thread::sleep(WAKE_MEASURE_TIME);
    assert!(
        child
            .try_wait()
            .expect("the child's status is readable")
            .is_none(),
        "the idle server ended before its idle time passed"
    );
    let after: u64 = voluntary_context_switches(child.id());
    let woke: u64 = after.saturating_sub(before);
    assert!(
        woke <= WAKE_LIMIT,
        "the idle server's threads woke {woke} times over {WAKE_MEASURE_TIME:?}, more than the {WAKE_LIMIT} allowed"
    );
    let status = wait_for_child(&mut child);
    assert!(status.success(), "the idle server ended with {status:?}");
}
