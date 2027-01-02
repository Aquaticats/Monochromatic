//! What:
//!  Controls of serving a listener until the server ends,
//!  each with a real server process and a real client.
//! Why:
//!  The three endings,
//!  the work in flight,
//!  a slow first message and the moment a client meets the end are all about threads and sockets across processes,
//!  so each is shown where they really run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // serveUntilEnd.tests.ts: one test per ending and boundary.
//! ```

/// The call and the types under test,
/// already imported by the file this sidecar belongs to.
use super::*;
/// The two codecs of the first message and its answer.
/// What:
///     `send_build` and `receive_answer` encode and decode the fixed first exchange.
/// Why:
///     The sidecar is the client side of the exchange and the server file only decodes and answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { receiveAnswer, sendBuild } from '../the_build_a_client_and_a_server_compare/the_build_and_its_messages.js';
/// ```
use crate::the_build_a_client_and_a_server_compare::the_build_and_its_messages::{
    Build,
    BuildAnswer,
    receive_answer,
    send_build,
};
/// One end of a connection,
/// making one and the address of a server.
/// What:
///     `address_for` makes the address from a name and a folder,
///     `connect` opens a client's end and `Connection` is it.
/// Why:
///     Every control is a real client of the real server process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addressFor, connect, type Connection } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::{
    Connection,
    address_for,
    connect,
};
/// The connection library's listener bind and its bounded message writer.
/// What:
///     `listen` binds a listener for a process and `write_message` writes one message into memory.
/// Why:
///     The server process binds the address and one control cuts a first message in half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listen } from 'connection-between-a-client-and-its-server/connection';
/// import { writeMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::connection::listen;
use connection_between_a_client_and_its_server::messages::write_message;
/// One child of the test binary,
/// a fixture folder and the bound wait of a control.
/// What:
///     `ChildTest` describes a run of this binary on one test and `started` starts it owned by the test thread,
///     `fixture` makes an empty folder of the control's own and `wait_until_for` waits within a window.
/// Why:
///     The server is a real process of this binary and each control has a folder and a bounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildTest, started } from './child_test_process.js';
/// import { fixture } from './disposable_test_folders.js';
/// import { waitUntilFor } from './the_bounds_a_controls_wait_gives_up_under.js';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    started,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::{
    WaitingFor,
    wait_until_for,
};
/// One child waited for with a ceiling.
/// What:
///     `wait_within` waits for a child no longer than a span and ends it past it.
/// Why:
///     No control waits forever for a server process that should end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from './child_waited_for_within_a_ceiling.js';
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// The operating system's text types.
/// What:
///     `OsStr` is borrowed operating-system text and `OsString` its owned sibling.
/// Why:
///     The child's environment is handed as these pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};
/// The standard library's file and process tools.
/// What:
///     `OpenOptions` opens a file for appending,
///     `File` is an open file,
///     `Stdio` chooses a child's streams and `Child` is a running child.
/// Why:
///     A control records its handled connections in a file and starts its server with its own log files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// import { spawn } from 'node:child_process';
/// ```
use std::fs::{
    File,
    OpenOptions,
};
use std::process::{
    Child,
    Stdio,
};
/// A borrow of a path and an owned path.
/// What:
///     `Path` is someone else's path and `PathBuf` its owned sibling.
/// Why:
///     Each control's fixture folder is passed to helpers and the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// The atomic flag and counter the telling work uses from two threads.
/// What:
///     `AtomicBool` is a true or false a thread can change while another reads it,
///     `AtomicUsize` is a count threads add to without a lock,
///     and `Ordering` says what other threads see together with each change.
/// Why:
///     The server's watcher reads the running flag while the control flips it,
///     and counts its looks so the control knows the watcher has begun to wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Atomics on a SharedArrayBuffer.
/// ```
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
/// A value one thread at a time may change.
/// What:
///     `Mutex` guards a value and hands a guard to one holder at a time.
/// Why:
///     The server thread stores the notice while the control reads it to call `tell`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: JavaScript runs one thread at a time.
/// ```
use std::sync::Mutex;
/// A span of time and one moment.
/// What:
///     `Duration` is a length of time and `Instant` a moment on the monotonic clock.
/// Why:
///     The controls set small limits and give every wait a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
use std::time::{
    Duration,
    Instant,
};

/// The program name every control's address is built from.
/// Why:
///     One fixture folder gives this test's server one address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_PROGRAM_NAME = 'sl-end-tests';
/// ```
const SERVER_PROGRAM_NAME: &str = "sl-end-tests";

/// The exact libtest name of the server process test.
/// Why:
///     The parent starts the same test binary on this one test only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_TEST = 'serving_the_listener_until_the_server_ends::...::the_server_process';
/// ```
const SERVER_TEST: &str = "serving_the_listener_until_the_server_ends::the_server_that_answers_clients_until_it_ends::the_server_that_answers_clients_until_it_ends_tests::the_server_process";

/// How long a control waits for a marker file or a child to end.
/// Why:
///     A wait that fails names its limit instead of hanging the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_LIMIT = { window: 10_000, lookEvery: 10 };
/// ```
const WAIT_LIMIT: Duration = Duration::from_secs(10);

/// What:
///     Work in flight while a file stands in the fixture folder.
/// Why:
///     The parent process creates and removes the file to keep the server busy or let it end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkWhileAFileStands { isRunning() { return existsSync(this.running); } }
/// ```
struct WorkWhileAFileStands {
    /// The path whose existence means work is running.
    running: PathBuf,
}

impl WorkInFlight for WorkWhileAFileStands {
    /// Says work runs while the file stands.
    fn is_running(&self) -> bool {
        return self.running.exists();
    }
}

/// The idle time of the server whose work tells it when the work stops.
/// Why:
///     A short idle time makes a watcher that sleeps past its deadline fail the control quickly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TELL_IDLE = 200; // milliseconds
/// ```
const TELL_IDLE: Duration = Duration::from_millis(200);
/// How long the control waits past the idle time before expecting the server still running.
/// Why:
///     Twice the idle time leaves room for a slow watcher start and still crosses its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TELL_WAIT_WITHOUT_NOTICE = 400; // milliseconds
/// ```
const TELL_WAIT_WITHOUT_NOTICE: Duration = Duration::from_millis(400);
/// How long the control waits between asking whether the watcher looked at the work.
/// Why:
///     The watcher starts on another thread and must have looked once before the work stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TELL_LOOK_PAUSE = 5; // milliseconds
/// ```
const TELL_LOOK_PAUSE: Duration = Duration::from_millis(5);

/// What:
///     Work that reports itself running while its flag stands,
///     keeps the notice its server handed over,
///     and tells the server when the work stops.
/// Why:
///     A work that can tell lets the server sleep until a change,
///     so only its own notice can wake a watcher that sleeps without a timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkThatTells { running = true; looks = 0; notice; isRunning() {...} tellWhenRunningChanges(notice) {...} endTheWork() {...} }
/// ```
struct WorkThatTells {
    /// Whether work still runs.
    running: AtomicBool,
    /// How many times the watcher asked whether work runs.
    looks: AtomicUsize,
    /// The notice the server handed over,
    /// kept so the work can wake the watcher.
    notice: Mutex<Option<WorkNotice>>,
}

impl WorkThatTells {
    /// What:
    ///     Stops the work and tells the server through the notice it keeps.
    /// Why:
    ///     The watcher must wake at once instead of sleeping to its idle deadline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// work.endTheWork();
    /// ```
    fn end_the_work(&self) {
        self.running.store(false, Ordering::SeqCst);
        let held = self.notice.lock().expect("the work notice lock");
        // What: `let Some(notice) = ... else` takes the notice out or leaves when the server handed none.
        // Why:  a work that was never handed a notice has nothing to wake.
        let Some(notice) = held.as_ref() else {
            return;
        };
        notice.tell();
    }
}

impl WorkInFlight for WorkThatTells {
    /// Says work runs while the flag stands and counts the look.
    fn is_running(&self) -> bool {
        self.looks.fetch_add(1, Ordering::SeqCst);
        return self.running.load(Ordering::SeqCst);
    }

    /// Keeps the notice and says this work will call it when the flag changes.
    fn tell_when_running_changes(
        &self,
        notice: WorkNotice,
    ) -> bool {
        *self.notice.lock().expect("the work notice lock") = Some(notice);
        return true;
    }
}

/// What:
///     One environment value of the server process,
///     or a panic naming the variable the control forgot.
/// Why:
///     Every control sets every variable its server needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const envText = (name: string) => process.env[name] ?? throw new Error(name);
/// ```
fn an_environment_value(name: &str) -> String {
    return std::env::var(name).expect("the control sets every variable of the server process");
}

/// What:
///     Waits until `path` exists within `WAIT_LIMIT`.
/// Why:
///     The server process says when it is bound and the handler says when it ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitUntilFor({ window: WAIT_LIMIT, done: () => existsSync(path) });
/// ```
fn wait_for_a_file(path: &Path) {
    let done = || return path.exists();
    let held = wait_until_for(WaitingFor {
        window: WAIT_LIMIT,
        done: &done,
    });
    assert!(held, "the file {} did not appear", path.display());
}

/// What:
///     Appends one line to `handled` in `folder`.
/// Why:
///     The parent counts how many connections the handler took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(join(folder, 'handled'), 'handled\n');
/// ```
fn record_a_handled_connection(folder: &Path) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder.join("handled"))
        .expect("the handled record opens");
    let _written = std::io::Write::write_all(&mut file, b"handled\n");
}

/// What:
///     How many connections the handler took in `folder`.
/// Why:
///     Giving way means the server takes nobody new,
///     so the count must stay as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handledCount = (folder: string) => existsSync(join(folder, 'handled')) ? readLines(...).length : 0;
/// ```
fn handled_count(folder: &Path) -> usize {
    return match std::fs::read_to_string(folder.join("handled")) {
        Ok(text) => text.lines().count(),
        Err(_) => 0,
    };
}

/// What:
///     The environment of one server process.
/// Why:
///     The child reads its idle time,
///     limits,
///     build and handler behaviour from these variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environmentForAServer = ({ folder, idleMs, handshakeMs, protocol, identity, stopOnHandle }) => [...];
/// ```
fn environment_for_a_server(
    folder: &Path,
    idle_ms: u64,
    handshake_ms: u64,
    protocol: u32,
    identity: &str,
    stop_on_handle: bool,
    wait_before_stop: bool,
) -> Vec<(&'static str, OsString)> {
    return vec![
        ("SL_END_FOLDER", folder.as_os_str().to_owned()),
        ("SL_END_IDLE_MS", OsString::from(idle_ms.to_string())),
        (
            "SL_END_HANDSHAKE_MS",
            OsString::from(handshake_ms.to_string()),
        ),
        ("SL_END_MOST_CONNECTIONS", OsString::from("8")),
        ("SL_END_PROTOCOL", OsString::from(protocol.to_string())),
        ("SL_END_IDENTITY", OsString::from(identity)),
        (
            "SL_END_STOP_ON_HANDLE",
            OsString::from(if stop_on_handle { "1" } else { "0" }),
        ),
        (
            "SL_END_WAIT_BEFORE_STOP",
            OsString::from(if wait_before_stop { "1" } else { "0" }),
        ),
    ];
}

/// What:
///     Starts the server process of `folder` with the given settings.
/// Why:
///     Every control runs the same server test body and only its environment differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = started({ exactTest: SERVER_TEST, environment, ignored: true, ... });
/// ```
fn start_the_server(
    folder: &Path,
    idle_ms: u64,
    handshake_ms: u64,
    protocol: u32,
    identity: &str,
    stop_on_handle: bool,
    wait_before_stop: bool,
) -> std::io::Result<Child> {
    let owned = environment_for_a_server(
        folder,
        idle_ms,
        handshake_ms,
        protocol,
        identity,
        stop_on_handle,
        wait_before_stop,
    );
    let mut pairs: Vec<(&str, &OsStr)> = Vec::new();
    for (name, value) in owned.iter() {
        pairs.push((name, value.as_os_str()));
    }
    let said = File::create(folder.join("child-said"))?;
    let request = ChildTest {
        exact_test: SERVER_TEST,
        environment: pairs.as_slice(),
        ignored: true,
        standard_output: Stdio::null(),
        standard_error: Stdio::from(said),
        ..ChildTest::default()
    };
    return Ok(started(request));
}

/// What:
///     Waits for the server child to end within `deadline` and answers the word it wrote to `end`.
/// Why:
///     Every ending is named by the child's own word,
///     and a child that fails or outlives its bound fails the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = await waitWithin(child, deadline);
/// if (!status.ok) throw new Error(readFileSync(join(folder, 'child-said')));
/// return readFileSync(join(folder, 'end'), 'utf8').trim();
/// ```
fn wait_for_the_end_within(
    child: Child,
    folder: &Path,
    deadline: Duration,
) -> std::io::Result<String> {
    let status = wait_within(child, deadline)?;
    let said = std::fs::read_to_string(folder.join("child-said")).unwrap_or_default();
    assert!(
        status.success(),
        "the server process failed with {status:?}: {said}"
    );
    return std::fs::read_to_string(folder.join("end")).map(|text| return text.trim().to_owned());
}

/// What:
///     Waits for the server child to end within `WAIT_LIMIT`.
/// Why:
///     Most controls only need the child's word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForTheEndWithin(child, folder, WAIT_LIMIT);
/// ```
fn wait_for_the_end(
    child: Child,
    folder: &Path,
) -> std::io::Result<String> {
    return wait_for_the_end_within(child, folder, WAIT_LIMIT);
}

/// What:
///     Fails the control when the server child has ended already.
/// Why:
///     Work in flight must keep the server from ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(child.exitCode === null, 'the server ended while work was in flight');
/// ```
fn assert_the_server_still_runs(child: &mut Child) {
    assert!(
        child.try_wait().expect("the child's status").is_none(),
        "the server ended while work was in flight"
    );
}

/// What:
///     The descriptor numbers the server child of `pid` holds open now.
/// Why:
///     The one-free-place control sets the limit so exactly one of these numbers is free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openDescriptorNumbersOf = (pid: number): Set<bigint> => new Set(readdirSync(`/proc/${pid}/fd`).map(Number));
/// ```
fn open_descriptor_numbers_of(pid: u32) -> std::io::Result<std::collections::BTreeSet<u64>> {
    let mut open: std::collections::BTreeSet<u64> = std::collections::BTreeSet::new();
    for entry in std::fs::read_dir(format!("/proc/{pid}/fd"))? {
        let name = entry?.file_name();
        if let Some(number) = name
            .to_str()
            .and_then(|text| return text.parse::<u64>().ok())
        {
            open.insert(number);
        }
    }
    return Ok(open);
}

/// What:
///     The soft and hard open-file limits the server child of `pid` has now.
/// Why:
///     The control lowers the soft limit and later puts this value back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openFileLimitOf = (pid: number) => prlimit(pid, RLIMIT_NOFILE).old;
/// ```
fn saved_open_file_limit_of(pid: u32) -> std::io::Result<libc::rlimit> {
    let mut saved = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    let target = i32::try_from(pid).expect("a process number fits in i32");
    // SAFETY: `prlimit` reads a null new-limit pointer and writes only this local rlimit record.
    if unsafe {
        libc::prlimit(
            target,
            libc::RLIMIT_NOFILE,
            std::ptr::null(),
            &raw mut saved,
        )
    } != 0
    {
        return Err(std::io::Error::last_os_error());
    }
    return Ok(saved);
}

/// What:
///     Sets the server child of `pid` to `limit`'s open-file limits.
/// Why:
///     The control sets one free descriptor number and restores the saved limit afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setOpenFileLimitOf = (pid: number, limit: Rlimit) => prlimit(pid, RLIMIT_NOFILE, { current: limit.current, maximum: limit.maximum });
/// ```
fn set_open_file_limit_of(
    pid: u32,
    limit: libc::rlimit,
) -> std::io::Result<()> {
    let target = i32::try_from(pid).expect("a process number fits in i32");
    // SAFETY: `prlimit` reads this local limit record and is given no old-value pointer.
    if unsafe {
        libc::prlimit(
            target,
            libc::RLIMIT_NOFILE,
            &raw const limit,
            std::ptr::null_mut(),
        )
    } != 0
    {
        return Err(std::io::Error::last_os_error());
    }
    return Ok(());
}

/// What:
///     Connects a real client to the server of `folder`.
/// Why:
///     Every control is a real client that sends the fixed first message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const connection = connect(addressFor(SERVER_PROGRAM_NAME, folder), WAIT_LIMIT);
/// connection.setReadLimit(WAIT_LIMIT);
/// return connection;
/// ```
fn connect_to(folder: &Path) -> std::io::Result<Connection> {
    let address = address_for(SERVER_PROGRAM_NAME, folder)?;
    let connection = connect(&address, WAIT_LIMIT)?;
    connection.set_read_limit(WAIT_LIMIT)?;
    return Ok(connection);
}

/// What:
///     Sends one build as the first message and reads the server's answer.
/// Why:
///     Both sides of the fixed first exchange are exercised by the same client code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sendBuild(connection, { protocol, identity: Buffer.from(identity) });
/// return receiveAnswer(connection);
/// ```
fn ask_the_server(
    connection: &mut Connection,
    protocol: u32,
    identity: &str,
) -> std::io::Result<Option<BuildAnswer>> {
    let build = Build {
        protocol,
        identity: identity.as_bytes().to_vec(),
    };
    send_build(connection, &build)?;
    return receive_answer(connection);
}

/// What:
///     Whether a failed read means no server answered at all,
///     as opposed to a read that waited out its limit.
/// Why:
///     A client that meets the end must learn no server is there,
///     and a hang must fail the control instead of counting as that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noServerAnswered = (error) => ['UnexpectedEof', 'ConnectionReset', 'ConnectionAborted', 'BrokenPipe'].includes(error.code);
/// ```
fn no_server_answered(error: &std::io::Error) -> bool {
    return matches!(
        error.kind(),
        std::io::ErrorKind::UnexpectedEof
            | std::io::ErrorKind::ConnectionReset
            | std::io::ErrorKind::ConnectionAborted
            | std::io::ErrorKind::ConnectionRefused
            | std::io::ErrorKind::BrokenPipe
    );
}

/// What:
///     The body of every server process of these controls.
/// Why:
///     The parent's clients meet a real process that binds a listener and serves it until one of the three ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('theServerProcess', () => { /* ignored; started by the controls */ });
/// ```
#[test]
#[ignore = "started by the controls as a real server process"]
fn the_server_process() -> std::io::Result<()> {
    let folder = PathBuf::from(an_environment_value("SL_END_FOLDER"));
    let idle_ms: u64 = an_environment_value("SL_END_IDLE_MS")
        .parse()
        .expect("the idle time is a number");
    let handshake_ms: u64 = an_environment_value("SL_END_HANDSHAKE_MS")
        .parse()
        .expect("the handshake limit is a number");
    let most_connections: usize = an_environment_value("SL_END_MOST_CONNECTIONS")
        .parse()
        .expect("the connection count is a number");
    let protocol: u32 = an_environment_value("SL_END_PROTOCOL")
        .parse()
        .expect("the protocol is a number");
    let identity = an_environment_value("SL_END_IDENTITY");
    let stop_on_handle = an_environment_value("SL_END_STOP_ON_HANDLE") == "1";
    let wait_before_stop = an_environment_value("SL_END_WAIT_BEFORE_STOP") == "1";
    let address = address_for(SERVER_PROGRAM_NAME, folder.as_path())?;
    let Some(listener) = listen(&address)? else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "another server holds the test's address",
        ));
    };
    std::fs::write(folder.join("bound"), b"")?;
    wait_for_a_file(&folder.join("go"));
    let work = WorkWhileAFileStands {
        running: folder.join("work"),
    };
    let settings = ServerSettings {
        idle: Duration::from_millis(idle_ms),
        handshake_limit: Duration::from_millis(handshake_ms),
        most_connections,
        build: Build {
            protocol,
            identity: identity.into_bytes(),
        },
    };
    let handle_folder = folder.clone();
    let ended = serve_until_end(listener, settings, &work, move |_connection, server| {
        record_a_handled_connection(&handle_folder);
        if stop_on_handle {
            if wait_before_stop {
                wait_for_a_file(&handle_folder.join("release-stop"));
            }
            server.stop();
            let _wrote = std::fs::write(handle_folder.join("stop-requested"), b"");
        }
    })?;
    let word: &str = match ended {
        ServerEnd::Idle => "idle",
        ServerEnd::GaveWay => "gave-way",
        ServerEnd::AskedToStop => "asked-to-stop",
    };
    std::fs::write(folder.join("end"), word.as_bytes())?;
    return Ok(());
}

/// What:
///     Nobody comes and no work runs,
///     so the server ends idle after its idle time.
/// Why:
///     This is the idle end,
///     shown by a real process.
#[test]
fn a_server_with_nobody_coming_ends_when_the_idle_time_passes() -> std::io::Result<()> {
    let folder = fixture("sl-end-idle");
    let idle_ms: u64 = 150;
    let child = start_the_server(&folder, idle_ms, 5_000, 7, "build-one", false, false)?;
    wait_for_a_file(&folder.join("bound"));
    let began = Instant::now();
    std::fs::write(folder.join("go"), b"")?;
    let ended = wait_for_the_end(child, &folder)?;
    assert_eq!(ended, "idle");
    assert!(
        began.elapsed() >= Duration::from_millis(idle_ms),
        "the server ended idle before the idle time had passed"
    );
    return Ok(());
}

/// What:
///     A run whose client has gone still keeps the server from ending,
///     and once it ends the server ends idle.
/// Why:
///     Work in flight is the caller's,
///     not a connection's.
#[test]
fn a_run_whose_client_left_keeps_the_server_from_being_idle() -> std::io::Result<()> {
    let folder = fixture("sl-end-work-after-client");
    let mut child = start_the_server(&folder, 150, 5_000, 7, "build-one", false, false)?;
    wait_for_a_file(&folder.join("bound"));
    std::fs::write(folder.join("work"), b"")?;
    std::fs::write(folder.join("go"), b"")?;
    let mut client = connect_to(&folder)?;
    assert_eq!(
        ask_the_server(&mut client, 7, "build-one")?,
        Some(BuildAnswer::Same)
    );
    wait_for_a_file(&folder.join("handled"));
    drop(client);
    std::thread::sleep(Duration::from_millis(450));
    assert_the_server_still_runs(&mut child);
    std::fs::remove_file(folder.join("work"))?;
    assert_eq!(wait_for_the_end(child, &folder)?, "idle");
    return Ok(());
}

/// What:
///     A client is served when the server has exactly one free descriptor number left.
/// Why:
///     A handler must use the connection's one open file,
///     so a second handle for the same connection fails its client with no room left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a client is served with one free descriptor left', () => { });
/// ```
#[test]
fn a_client_is_served_with_only_one_free_descriptor_left() -> std::io::Result<()> {
    let folder = fixture("sl-end-one-place");
    let child = start_the_server(&folder, 150, 5_000, 7, "build-one", false, false)?;
    wait_for_a_file(&folder.join("bound"));
    std::fs::write(folder.join("go"), b"")?;
    let pid = child.id();
    let saved = saved_open_file_limit_of(pid)?;
    let open = open_descriptor_numbers_of(pid)?;
    let mut free: u64 = 0;
    while open.contains(&free) {
        free += 1;
    }
    let one_free_place = libc::rlimit {
        rlim_cur: free + 1,
        rlim_max: saved.rlim_max,
    };
    set_open_file_limit_of(pid, one_free_place)?;
    let mut client = connect_to(&folder)?;
    let answer = ask_the_server(&mut client, 7, "build-one");
    set_open_file_limit_of(pid, saved)?;
    assert_eq!(
        answer?,
        Some(BuildAnswer::Same),
        "the server serves the client with one free descriptor left"
    );
    assert_eq!(wait_for_the_end(child, &folder)?, "idle");
    return Ok(());
}

/// What:
///     Somebody asks the running server to stop,
///     it finishes the work it has and ends saying so.
/// Why:
///     The stop request reaches the serving call through the running server's handle.
#[test]
fn a_server_asked_to_stop_finishes_its_work_and_ends() -> std::io::Result<()> {
    let folder = fixture("sl-end-stop");
    let mut child = start_the_server(&folder, 150, 5_000, 7, "build-one", true, false)?;
    wait_for_a_file(&folder.join("bound"));
    std::fs::write(folder.join("work"), b"")?;
    std::fs::write(folder.join("go"), b"")?;
    let mut client = connect_to(&folder)?;
    assert_eq!(
        ask_the_server(&mut client, 7, "build-one")?,
        Some(BuildAnswer::Same)
    );
    wait_for_a_file(&folder.join("stop-requested"));
    assert_the_server_still_runs(&mut child);
    std::fs::remove_file(folder.join("work"))?;
    assert_eq!(wait_for_the_end(child, &folder)?, "asked-to-stop");
    return Ok(());
}

/// What:
///     A client of another build is told the server gives way at once,
///     the server takes nobody new,
///     finishes its work and ends saying so.
/// Why:
///     Another build's client must know promptly that a new server belongs on the address.
#[test]
fn a_client_of_another_build_is_told_at_once_and_the_server_ends_after_its_work()
-> std::io::Result<()> {
    let folder = fixture("sl-end-give-way");
    let mut child = start_the_server(&folder, 150, 5_000, 7, "build-one", false, false)?;
    wait_for_a_file(&folder.join("bound"));
    std::fs::write(folder.join("work"), b"")?;
    std::fs::write(folder.join("go"), b"")?;
    let mut first = connect_to(&folder)?;
    assert_eq!(
        ask_the_server(&mut first, 7, "build-one")?,
        Some(BuildAnswer::Same)
    );
    wait_for_a_file(&folder.join("handled"));
    let mut other = connect_to(&folder)?;
    assert_eq!(
        ask_the_server(&mut other, 8, "build-two")?,
        Some(BuildAnswer::GiveWay)
    );
    assert_the_server_still_runs(&mut child);
    assert_eq!(handled_count(&folder), 1);
    let late_answer = match connect_to(&folder) {
        Ok(mut late) => ask_the_server(&mut late, 7, "build-one"),
        Err(error) if no_server_answered(&error) => Ok(None),
        Err(error) => return Err(error),
    };
    assert!(
        !matches!(late_answer, Ok(Some(BuildAnswer::Same))),
        "the server took a new client after giving way"
    );
    assert_eq!(handled_count(&folder), 1);
    std::fs::remove_file(folder.join("work"))?;
    assert_eq!(wait_for_the_end(child, &folder)?, "gave-way");
    return Ok(());
}

/// What:
///     A client that sends nothing and one that sends half a first message hold up neither another client nor the end.
/// Why:
///     Reading first messages happens on bounded threads apart from accepting and from the idle clock.
#[test]
fn a_client_that_sends_nothing_or_half_a_message_holds_up_neither_another_nor_the_end()
-> std::io::Result<()> {
    let folder = fixture("sl-end-quiet-clients");
    let child = start_the_server(&folder, 200, 30_000, 7, "build-one", false, false)?;
    wait_for_a_file(&folder.join("bound"));
    std::fs::write(folder.join("go"), b"")?;
    let _silent = connect_to(&folder)?;
    let mut half = connect_to(&folder)?;
    let mut message: Vec<u8> = Vec::new();
    write_message(&mut message, &[b"build", b"7", b"build-one"])?;
    std::io::Write::write_all(&mut half, &message[..2])?;
    let mut normal = connect_to(&folder)?;
    assert_eq!(
        ask_the_server(&mut normal, 7, "build-one")?,
        Some(BuildAnswer::Same)
    );
    wait_for_a_file(&folder.join("handled"));
    let ended = wait_for_the_end_within(child, &folder, Duration::from_secs(8))?;
    assert_eq!(ended, "idle");
    return Ok(());
}

/// What:
///     A run whose work stops and calls its notice wakes the watcher and ends the server idle.
/// Why:
///     A work that tells lets the server sleep until a change,
///     so the notice must be what wakes the watcher.
#[test]
fn a_work_that_stops_and_tells_wakes_the_watcher() -> std::io::Result<()> {
    let folder = fixture("sl-end-tell");
    let address = address_for(SERVER_PROGRAM_NAME, folder.as_path())?;
    // What: `let Some(listener) = ... else` takes the bound listener out or fails when another server holds the address.
    // Why:  the control binds the address itself since no client connects in this run.
    let Some(listener) = listen(&address)? else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "another server holds the test's address",
        ));
    };
    let work = WorkThatTells {
        running: AtomicBool::new(true),
        looks: AtomicUsize::new(0),
        notice: Mutex::new(None),
    };
    let settings = ServerSettings {
        idle: TELL_IDLE,
        handshake_limit: Duration::from_secs(5),
        most_connections: 1,
        build: Build {
            protocol: 7,
            identity: b"build-one".to_vec(),
        },
    };
    let stop = listener.stop_handle();
    let outcome = std::thread::scope(|scope| -> std::io::Result<ServerEnd> {
        let work_reference: &WorkThatTells = &work;
        let running = scope.spawn(move || {
            return serve_until_end(
                listener,
                settings,
                work_reference,
                |_connection, _server| {},
            );
        });
        let deadline: Instant = Instant::now() + WAIT_LIMIT;
        let mut looked: bool = false;
        while Instant::now() < deadline {
            if work.looks.load(Ordering::SeqCst) > 0 {
                looked = true;
                break;
            }
            std::thread::sleep(TELL_LOOK_PAUSE);
        }
        if !looked {
            stop.stop_and_wait();
            let _ended = running.join();
            panic!("the watcher did not look at the work");
        }
        // What: `work.running.store(false, ...)` stops the work without telling the watcher.
        // Why:  a watcher that sleeps until a change must not notice the end without a notice.
        work.running.store(false, Ordering::SeqCst);
        std::thread::sleep(TELL_WAIT_WITHOUT_NOTICE);
        assert!(
            !running.is_finished(),
            "the watcher noticed the work stopped without the notice"
        );
        work.end_the_work();
        let wake_deadline: Instant = Instant::now() + WAIT_LIMIT;
        while !running.is_finished() {
            if Instant::now() >= wake_deadline {
                stop.stop_and_wait();
                let _ended = running.join();
                panic!("the watcher did not wake when the work told it");
            }
            std::thread::sleep(TELL_LOOK_PAUSE);
        }
        return running.join().expect("the server thread");
    });
    assert_eq!(outcome?, ServerEnd::Idle);
    return Ok(());
}

/// What:
///     A client whose first message spans the moment the server decides to end
///     is either taken or learns no server answered.
/// Why:
///     A request sent at that boundary must never be lost without the client knowing.
#[test]
fn a_client_that_meets_the_end_is_taken_or_learns_no_server_answered() -> std::io::Result<()> {
    let folder = fixture("sl-end-meet");
    let child = start_the_server(&folder, 150, 5_000, 7, "build-one", true, true)?;
    wait_for_a_file(&folder.join("bound"));
    std::fs::write(folder.join("work"), b"")?;
    std::fs::write(folder.join("go"), b"")?;
    let mut first = connect_to(&folder)?;
    assert_eq!(
        ask_the_server(&mut first, 7, "build-one")?,
        Some(BuildAnswer::Same)
    );
    wait_for_a_file(&folder.join("handled"));
    let mut arriving = connect_to(&folder)?;
    let mut message: Vec<u8> = Vec::new();
    write_message(&mut message, &[b"build", b"7", b"build-one"])?;
    std::io::Write::write_all(&mut arriving, &message[..2])?;
    std::fs::write(folder.join("release-stop"), b"")?;
    wait_for_a_file(&folder.join("stop-requested"));
    let _sent = std::io::Write::write_all(&mut arriving, &message[2..]);
    let taken = match receive_answer(&mut arriving) {
        Ok(Some(BuildAnswer::Same)) => true,
        Ok(Some(BuildAnswer::GiveWay)) | Ok(Some(BuildAnswer::Full)) | Ok(None) => false,
        Err(error) if no_server_answered(&error) => false,
        Err(error) => return Err(error),
    };
    std::fs::remove_file(folder.join("work"))?;
    assert_eq!(wait_for_the_end(child, &folder)?, "asked-to-stop");
    assert_eq!(handled_count(&folder), if taken { 2 } else { 1 });
    return Ok(());
}
