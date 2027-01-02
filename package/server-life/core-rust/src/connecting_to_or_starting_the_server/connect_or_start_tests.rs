//! What:
//!  Controls of the one call that connects to a running server or starts one,
//!  with real server processes of this test binary:
//!  a running server is reached without starting another,
//!  a missing server is started once even for twenty callers at once,
//!  another build gives way after its running work,
//!  a server that is just ending is not taken for a running one,
//!  and a program that ends at once or never answers is reported with its log within the bound.
//! Why:
//!  The call's promises are about real processes and real connections,
//!  not about values handed in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('connectOrStart', () => { ... });
//! ```

/// The call under test,
/// from the file beside this one.
/// Why:
///  Every control asks for its connection through this one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connectOrStart } from './connect_or_start.js';
/// ```
use super::connect_or_start;
/// The build and its two answers,
/// from the file before this one.
/// Why:
///  The control's server reads the client's first message and answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Build, BUILD_ANSWER_ANOTHER, BUILD_ANSWER_SAME, sendBuild } from './the_build_the_client_asks_for.js';
/// ```
use crate::connecting_to_or_starting_the_server::the_build_the_client_asks_for::{
    BUILD_ANSWER_ANOTHER,
    BUILD_ANSWER_SAME,
    Build,
    send_build,
};
/// What a start is handed,
/// from the start folder beside this one.
/// Why:
///  The controls hand the call the program,
/// its words,
/// its log and no manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BackgroundServer } from '../starting_a_background_server_apart_from_the_command_that_needs_it/server_start_as_a_process_of_its_own.js';
/// ```
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::BackgroundServer;
/// The fixture folder,
/// executable writer and owned child of the shared test harness.
/// Why:
///  Each control writes its server program and records in a folder of its own,
///  and any server it starts directly dies with the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildTest, commandOf, fixture, executable, spawnOwned, waitUntil } from '@monochromatic-dev/disposable-test-folders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::{
    child_test_process::{
        ChildTest,
        command_of,
    },
    disposable_test_folders::{
        fixture,
        spawn_owned_quiet,
    },
    fixture_executable::executable,
    the_bounds_a_controls_wait_gives_up_under::wait_until,
};
/// The bounded wait for a child that ends it at its ceiling.
/// Why:
///  A control waits for the old server to end after its work is released.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// The connection library's server side and message calls.
/// What:
///     `listen` binds the server of the control,
///     `address_of_this_login` builds the address both sides use,
///     and `read_message`/`write_message` carry the control's own words after the build.
/// Why:
///     The control's real server uses the same connection library as a program's server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addressOfThisLogin, connect, listen } from 'connection-between-a-client-and-its-server/connection';
/// import { readMessage, writeMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::{
    connection::{
        Address,
        Connection,
        address_of_this_login,
        connect,
        listen,
    },
    messages::{
        read_message,
        write_message,
    },
};
/// The standard library's files,
/// I/O,
/// processes,
/// synchronization and time.
/// What:
///     `OpenOptions` appends to the record files,
///     `Read` and `Write` let the control's server read and answer the build,
///     `Child`,
/// `Command` and `Stdio` start and wait for a direct server,
///     `Arc` and `Barrier` make twenty callers ask at the same moment,
///     and `Duration` and `Instant` bound every wait.
/// Why:
///     The controls use real processes and bounded waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
/// import { spawn } from 'node:child_process';
/// import { performance } from 'node:perf_hooks';
/// ```
use std::{
    ffi::OsStr,
    fs::OpenOptions,
    io::{
        self,
        Read,
        Write,
    },
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
        Stdio,
    },
    sync::{
        Arc,
        Barrier,
        mpsc,
    },
    time::{
        Duration,
        Instant,
    },
};

/// The longest a control waits for a server that is going to answer.
const LONG_ENOUGH_FOR_AN_ANSWER: Duration = Duration::from_secs(10);
/// The wait for a program that is never going to answer.
const A_SHORT_WAIT: Duration = Duration::from_millis(500);
/// How many callers ask at the same moment in the one-server control.
const TWENTY_CALLERS: usize = 20;
/// How long the server of a control waits for a stop before ending itself.
const A_SERVER_ENDS_ITSELF_AFTER: Duration = Duration::from_secs(120);
/// How long the server of a control waits before it binds its address.
const A_SERVER_START_DELAY: Duration = Duration::from_millis(150);
/// How many handler places the server of a control offers.
const MOST_HANDLERS: usize = 64;
/// The word that asks the server of a control to answer a ping.
const PING: &[u8] = b"ping";
/// The word that holds the server's work open in a handler.
const HOLD: &[u8] = b"hold";
/// The word that releases held work.
const RELEASE: &[u8] = b"release";
/// The word that asks the server of a control to stop.
const STOP: &[u8] = b"stop";
/// The one-field answer to a stopped stop request.
const STOPPING: &[u8] = b"stopping";

/// A folder of this control's own.
fn folder(name: &str) -> PathBuf {
    return fixture(&format!("connect-or-start-{name}"));
}

/// The address name of one control,
/// unique to this process and control.
fn address_name(control: &str) -> String {
    return format!("server-life-control-{}-{control}", std::process::id());
}

/// The build a control asks for.
fn build_of(identity: &str) -> Build {
    return Build {
        protocol: 1,
        identity: identity.as_bytes().to_vec(),
    };
}

/// The name of the server test this binary runs as a program.
fn the_server_test_name() -> String {
    let whole: &str = module_path!();
    let module: &str = whole
        .split_once("::")
        .map_or("", |(_crate_name, rest)| return rest);
    return format!("{module}::the_server_of_the_control");
}

/// The words that tell the server program its address,
/// build and record files.
fn server_words(
    name: &str,
    build: &Build,
    starts: Option<&Path>,
    hold_started: Option<&Path>,
    hold_ended: Option<&Path>,
) -> Vec<String> {
    let mut words: Vec<String> = vec![
        format!("server-life-name={name}"),
        format!("server-life-protocol={}", build.protocol),
        format!(
            "server-life-identity={}",
            String::from_utf8_lossy(build.identity.as_slice())
        ),
    ];
    if let Some(path) = starts {
        words.push(format!("server-life-starts={}", path.display()));
    }
    if let Some(path) = hold_started {
        words.push(format!("server-life-hold-started={}", path.display()));
    }
    if let Some(path) = hold_ended {
        words.push(format!("server-life-hold-ended={}", path.display()));
    }
    return words;
}

/// The command that starts the server program of a control as a child of its own.
fn server_command(
    root: &Path,
    name: &str,
    build: &Build,
    starts: Option<&Path>,
    hold_started: Option<&Path>,
    hold_ended: Option<&Path>,
) -> Command {
    let words: Vec<String> = server_words(name, build, starts, hold_started, hold_ended);
    let borrowed: Vec<&str> = words.iter().map(String::as_str).collect();
    let exact: String = the_server_test_name();
    let mut command: Command = command_of(ChildTest {
        exact_test: exact.as_str(),
        ignored: true,
        arguments_before_the_test_name: borrowed.as_slice(),
        ..ChildTest::default()
    });
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command.current_dir(root);
    return command;
}

/// What a start is handed for a server program of a control,
/// with its log in `root`.
fn server_config(
    root: &Path,
    name: &str,
    build: &Build,
    starts: Option<&Path>,
    hold_started: Option<&Path>,
    hold_ended: Option<&Path>,
) -> BackgroundServer {
    let command: Command = server_command(root, name, build, starts, hold_started, hold_ended);
    return BackgroundServer {
        program: PathBuf::from(command.get_program()),
        arguments: command.get_args().map(OsStr::to_os_string).collect(),
        log: root.join("server.log"),
        manager: None,
    };
}

/// Adds one line to the record file at `path`,
/// making it when absent.
fn add_line(
    path: &Path,
    line: &str,
) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("the record file opens");
    writeln!(file, "{line}").expect("the record line writes");
}

/// How many lines the record file at `path` holds,
/// or zero when none exists.
fn lines_in(path: &Path) -> usize {
    return std::fs::read_to_string(path).map_or(0, |text| return text.lines().count());
}

/// The failure a call that should not make a connection answered.
fn the_error_of(result: io::Result<Connection>) -> io::Error {
    return match result {
        Ok(_connection) => panic!("the call made a connection it should not have"),
        Err(error) => error,
    };
}

/// What one value of a prefix word on the server program's command line holds.
fn argument_value(prefix: &str) -> Option<String> {
    return std::env::args().find_map(|word| {
        return word.strip_prefix(prefix).map(str::to_owned);
    });
}

/// Reads a build the client sent as the first message,
/// or nothing when the connection ended first.
fn read_build(reader: &mut impl Read) -> io::Result<Option<Build>> {
    let Some(fields) = read_message(reader)? else {
        return Ok(None);
    };
    match fields.as_slice() {
        [number, identity] if number.len() == 4 => {
            let bytes: [u8; 4] = match number.as_slice().try_into() {
                Ok(bytes) => bytes,
                Err(_wrong_length) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "the build message was not understood",
                    ));
                }
            };
            return Ok(Some(Build {
                protocol: u32::from_le_bytes(bytes),
                identity: identity.clone(),
            }));
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the build message was not understood",
            ));
        }
    }
}

/// Sends the server's one-field answer to a client's build.
fn send_build_answer(
    writer: &mut impl Write,
    another: bool,
) -> io::Result<()> {
    if another {
        return write_message(writer, &[BUILD_ANSWER_ANOTHER]);
    }
    return write_message(writer, &[BUILD_ANSWER_SAME]);
}

/// Sends a ping and reads the server's pid and build identity,
/// bounded.
fn ping(connection: &mut Connection) -> io::Result<(i32, Vec<u8>)> {
    connection.set_read_limit(LONG_ENOUGH_FOR_AN_ANSWER)?;
    write_message(connection, &[PING])?;
    let Some(fields) = read_message(connection)? else {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "the server ended before its ping answer",
        ));
    };
    match fields.as_slice() {
        [word, pid, identity] if word.as_slice() == b"pong" => {
            let text: &str = match std::str::from_utf8(pid.as_slice()) {
                Ok(text) => text,
                Err(_not_text) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "the ping answer's process number was not text",
                    ));
                }
            };
            let number: i32 = match text.parse() {
                Ok(number) => number,
                Err(_not_number) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "the ping answer's process number was not a number",
                    ));
                }
            };
            return Ok((number, identity.clone()));
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the server's ping answer was not understood",
            ));
        }
    }
}

/// The lock of a started server,
/// stopped when this value drops so a failed control leaves none.
struct StopOnDrop {
    /// The address name of the server.
    name: String,
    /// The build the connection asks for before saying stop.
    build: Build,
}

impl StopOnDrop {
    /// Makes the stop for the server at `name` with `build`.
    fn new(
        name: &str,
        build: &Build,
    ) -> Self {
        return Self {
            name: name.to_owned(),
            build: build.clone(),
        };
    }
}

/// Stops the server by a real connection and waits a bounded moment for its door to close.
impl Drop for StopOnDrop {
    fn drop(&mut self) {
        let Ok(address) = address_of_this_login(self.name.as_str()) else {
            return;
        };
        if let Ok(mut connection) = connect(&address, Duration::from_millis(500)) {
            let _ = connection.set_read_limit(Duration::from_millis(500));
            if send_build(&mut connection, &self.build).is_ok()
                && read_message(&mut connection).ok().flatten().is_some()
            {
                let _ = write_message(&mut connection, &[STOP]);
            }
        }
        let deadline: Instant = Instant::now() + Duration::from_secs(1);
        while Instant::now() < deadline {
            if connect(&address, Duration::from_millis(50)).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// The stop file of a program that waits for one,
/// written when this value drops.
struct StopFileOnDrop {
    /// The file whose appearance ends the waiting program.
    stop: PathBuf,
    /// The file the program writes as it ends.
    ended: PathBuf,
}

/// Writes the stop file and waits a bounded moment for the program's end record.
impl Drop for StopFileOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::write(self.stop.as_path(), b"stop");
        let deadline: Instant = Instant::now() + Duration::from_secs(2);
        while !self.ended.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// What:
///  The server program of the controls:
///  it listens at the address in its words,
///  answers the build it was given as the same build,
///  answers a ping with its process number and identity,
///  holds work open until released,
///  stops when told to,
///  and gives way on a connection of another build.
///  `#[ignore]` keeps it out of a plain run of this module.
/// Why:
///  A real server process of this test's own shows what the call reaches and what it replaces.
#[test]
#[ignore = "the server program of the controls, which starts it"]
fn the_server_of_the_control() {
    let name: String = argument_value("server-life-name=").expect("the control names the address");
    let protocol: u32 = argument_value("server-life-protocol=")
        .expect("the control names the protocol")
        .parse()
        .expect("the protocol is a number");
    let identity: Vec<u8> = argument_value("server-life-identity=")
        .expect("the control names the build identity")
        .into_bytes();
    let build: Build = Build {
        protocol,
        identity,
    };
    let address = address_of_this_login(name.as_str()).expect("an address");
    std::thread::sleep(A_SERVER_START_DELAY);
    let Some(listener) = listen(&address).expect("the listener binds") else {
        return;
    };
    let stop = listener.stop_handle();
    let stop_for_handlers = stop.clone();
    let starts: Option<PathBuf> = argument_value("server-life-starts=").map(PathBuf::from);
    if let Some(path) = starts {
        add_line(path.as_path(), "started");
    }
    let hold_started: Option<PathBuf> =
        argument_value("server-life-hold-started=").map(PathBuf::from);
    let hold_ended: Option<PathBuf> = argument_value("server-life-hold-ended=").map(PathBuf::from);
    let pid_text: String = std::process::id().to_string();
    std::thread::spawn(|| {
        std::thread::sleep(A_SERVER_ENDS_ITSELF_AFTER);
        std::process::exit(1);
    });
    let served = listener.serve(MOST_HANDLERS, move |mut connection| {
        let Ok(Some(asked)) = read_build(&mut connection) else {
            return;
        };
        if asked != build {
            let _ = send_build_answer(&mut connection, true);
            stop_for_handlers.stop_and_wait();
            return;
        }
        if send_build_answer(&mut connection, false).is_err() {
            return;
        }
        loop {
            let Ok(Some(fields)) = read_message(&mut connection) else {
                return;
            };
            match fields.as_slice() {
                [word, ..] if word.as_slice() == PING => {
                    if write_message(
                        &mut connection,
                        &[b"pong", pid_text.as_bytes(), build.identity.as_slice()],
                    )
                    .is_err()
                    {
                        return;
                    }
                }
                [word, ..] if word.as_slice() == HOLD => {
                    if let Some(path) = hold_started.as_ref() {
                        add_line(path.as_path(), "started");
                    }
                    loop {
                        let Ok(Some(held)) = read_message(&mut connection) else {
                            return;
                        };
                        match held.as_slice() {
                            [released, ..] if released.as_slice() == RELEASE => {
                                if let Some(path) = hold_ended.as_ref() {
                                    add_line(path.as_path(), "ended");
                                }
                                return;
                            }
                            _ => {}
                        }
                    }
                }
                [word, ..] if word.as_slice() == STOP => {
                    let _ = write_message(&mut connection, &[STOPPING]);
                    stop_for_handlers.stop_and_wait();
                    return;
                }
                _ => {}
            }
        }
    });
    let _ = served;
}

/// Wait for a server to accept a connection at `address`.
fn wait_until_it_accepts(address: &Address) -> bool {
    return wait_until(&|| {
        return connect(address, Duration::from_millis(100)).is_ok();
    });
}

/// What:
///  A running server is reached without starting anything,
///  and the connection reaches that very process.
/// Why:
///  The first client of a server that is already there must not launch a second one.
#[test]
fn a_running_server_is_reached_without_starting_another() {
    let root: PathBuf = folder("running");
    let name: String = address_name("running");
    let build: Build = build_of("A");
    let address = address_of_this_login(name.as_str()).expect("an address");
    let starts: PathBuf = root.join("starts.txt");
    let mut command: Command =
        server_command(root.as_path(), name.as_str(), &build, None, None, None);
    let old: Child = spawn_owned_quiet(&mut command).expect("the old server starts");
    assert!(wait_until_it_accepts(&address), "the old server listens");
    let stop = StopOnDrop::new(name.as_str(), &build);
    let config: BackgroundServer = server_config(
        root.as_path(),
        name.as_str(),
        &build,
        Some(starts.as_path()),
        None,
        None,
    );
    let mut connection: Connection =
        connect_or_start(&address, &config, &build, LONG_ENOUGH_FOR_AN_ANSWER)
            .expect("the running server is reached");
    let (pid, identity) = ping(&mut connection).expect("the running server answers");
    let old_number: i32 = i32::try_from(old.id()).expect("a process number");
    assert_eq!(pid, old_number, "the connection reaches the old server");
    assert_eq!(identity, build.identity);
    assert_eq!(lines_in(starts.as_path()), 0, "nothing was started");
    drop(connection);
    drop(stop);
    let _reaped = wait_within(old, LONG_ENOUGH_FOR_AN_ANSWER).expect("the old server ends");
}

/// What:
///  With no server one is started,
///  and the call returns a connection that works.
/// Why:
///  The command that needs a server starts exactly one and comes back connected.
#[test]
fn with_no_server_one_is_started_and_the_call_comes_back_connected() {
    let root: PathBuf = folder("start");
    let name: String = address_name("start");
    let build: Build = build_of("A");
    let address = address_of_this_login(name.as_str()).expect("an address");
    let starts: PathBuf = root.join("starts.txt");
    let stop = StopOnDrop::new(name.as_str(), &build);
    let config: BackgroundServer = server_config(
        root.as_path(),
        name.as_str(),
        &build,
        Some(starts.as_path()),
        None,
        None,
    );
    let mut connection: Connection =
        connect_or_start(&address, &config, &build, LONG_ENOUGH_FOR_AN_ANSWER)
            .expect("the server is started and connected");
    let (_pid, identity) = ping(&mut connection).expect("the started server answers");
    assert_eq!(identity, build.identity);
    assert_eq!(lines_in(starts.as_path()), 1, "one server was started");
    drop(connection);
    drop(stop);
}

/// What:
///  Twenty clients that ask at the same moment with no server there end with exactly one server,
///  and every one of them is connected.
/// Why:
///  One starter claim makes one server for twenty racing commands.
#[test]
fn twenty_clients_that_ask_at_once_start_one_server_and_all_are_connected() {
    let root: PathBuf = folder("twenty");
    let name: String = address_name("twenty");
    let build: Build = build_of("A");
    let address = address_of_this_login(name.as_str()).expect("an address");
    let starts: PathBuf = root.join("starts.txt");
    let stop = StopOnDrop::new(name.as_str(), &build);
    let config: BackgroundServer = server_config(
        root.as_path(),
        name.as_str(),
        &build,
        Some(starts.as_path()),
        None,
        None,
    );
    let barrier: Arc<Barrier> = Arc::new(Barrier::new(TWENTY_CALLERS));
    let (sender, receiver) = mpsc::channel();
    let mut handles = Vec::new();
    for _ in 0..TWENTY_CALLERS {
        let caller_address = address.clone();
        let caller_config = config.clone();
        let caller_build = build.clone();
        let caller_barrier = Arc::clone(&barrier);
        let caller_sender = sender.clone();
        handles.push(std::thread::spawn(move || {
            caller_barrier.wait();
            let result = connect_or_start(
                &caller_address,
                &caller_config,
                &caller_build,
                LONG_ENOUGH_FOR_AN_ANSWER,
            )
            .and_then(|mut connection| return ping(&mut connection));
            let _ = caller_sender.send(result);
        }));
    }
    drop(sender);
    let deadline: Instant = Instant::now() + LONG_ENOUGH_FOR_AN_ANSWER + Duration::from_secs(5);
    let mut answers = Vec::new();
    for _ in 0..TWENTY_CALLERS {
        let left: Duration = deadline.saturating_duration_since(Instant::now());
        answers.push(
            receiver
                .recv_timeout(left)
                .expect("every caller answers within the bound"),
        );
    }
    for handle in handles {
        handle.join().expect("a caller thread ends");
    }
    let mut server_pid: Option<i32> = None;
    for answer in answers {
        let (pid, identity) = answer.expect("every caller is connected");
        assert_eq!(identity, build.identity);
        if let Some(first) = server_pid {
            assert_eq!(pid, first, "every caller reached one server");
        } else {
            server_pid = Some(pid);
        }
    }
    assert_eq!(lines_in(starts.as_path()), 1, "one server was started");
    drop(stop);
}

/// What:
///  A server of another build gives way after its running work,
///  and the client is served by the new one.
/// Why:
///  An upgrade must not cut running work or leave the client on a server that is ending.
#[test]
fn a_server_of_another_build_gives_way_after_its_work_and_the_client_is_served_by_the_new_one() {
    let root: PathBuf = folder("give-way");
    let name: String = address_name("give-way");
    let old_build: Build = build_of("A");
    let new_build: Build = build_of("B");
    let address = address_of_this_login(name.as_str()).expect("an address");
    let starts: PathBuf = root.join("starts.txt");
    let hold_started: PathBuf = root.join("work-started.txt");
    let hold_ended: PathBuf = root.join("work-ended.txt");
    let mut command: Command = server_command(
        root.as_path(),
        name.as_str(),
        &old_build,
        None,
        Some(hold_started.as_path()),
        Some(hold_ended.as_path()),
    );
    let mut old: Child = spawn_owned_quiet(&mut command).expect("the old server starts");
    assert!(wait_until_it_accepts(&address), "the old server listens");
    let mut work =
        connect(&address, LONG_ENOUGH_FOR_AN_ANSWER).expect("work connects to the old server");
    work.set_read_limit(LONG_ENOUGH_FOR_AN_ANSWER)
        .expect("a read bound");
    send_build(&mut work, &old_build).expect("the old server hears the old build");
    assert!(
        read_message(&mut work)
            .expect("the old build answer")
            .is_some()
    );
    write_message(&mut work, &[HOLD]).expect("the work is asked to hold");
    assert!(
        wait_until(&|| return hold_started.exists()),
        "the old server holds work"
    );
    let stop = StopOnDrop::new(name.as_str(), &new_build);
    let config: BackgroundServer = server_config(
        root.as_path(),
        name.as_str(),
        &new_build,
        Some(starts.as_path()),
        None,
        None,
    );
    let mut connection: Connection =
        connect_or_start(&address, &config, &new_build, LONG_ENOUGH_FOR_AN_ANSWER)
            .expect("the new server serves the client");
    let (new_pid, new_identity) = ping(&mut connection).expect("the new server answers");
    let old_number: i32 = i32::try_from(old.id()).expect("a process number");
    assert_ne!(new_pid, old_number, "the old server is not the service");
    assert_eq!(new_identity, new_build.identity);
    assert_eq!(lines_in(starts.as_path()), 1, "one new server was started");
    assert!(
        matches!(old.try_wait(), Ok(None)),
        "the old server still runs its work"
    );
    assert!(!hold_ended.exists(), "the old work has not ended");
    write_message(&mut work, &[RELEASE]).expect("the old work is released");
    assert!(
        wait_until(&|| return hold_ended.exists()),
        "the old work ends"
    );
    drop(work);
    let _reaped = wait_within(old, LONG_ENOUGH_FOR_AN_ANSWER).expect("the old server ends");
    drop(connection);
    drop(stop);
}

/// What:
///  A server that is just ending,
///  with work still running,
///  is not taken for a running one,
///  and the client is served by the next server.
/// Why:
///  A lingering process whose door is closed must not stop the next command from getting a server.
#[test]
fn a_server_that_is_just_ending_is_not_taken_for_a_running_one_and_the_next_serves() {
    let root: PathBuf = folder("ending");
    let name: String = address_name("ending");
    let build: Build = build_of("A");
    let address = address_of_this_login(name.as_str()).expect("an address");
    let starts: PathBuf = root.join("starts.txt");
    let hold_started: PathBuf = root.join("work-started.txt");
    let hold_ended: PathBuf = root.join("work-ended.txt");
    let mut command: Command = server_command(
        root.as_path(),
        name.as_str(),
        &build,
        None,
        Some(hold_started.as_path()),
        Some(hold_ended.as_path()),
    );
    let mut old: Child = spawn_owned_quiet(&mut command).expect("the old server starts");
    assert!(wait_until_it_accepts(&address), "the old server listens");
    let mut work =
        connect(&address, LONG_ENOUGH_FOR_AN_ANSWER).expect("work connects to the old server");
    work.set_read_limit(LONG_ENOUGH_FOR_AN_ANSWER)
        .expect("a read bound");
    send_build(&mut work, &build).expect("the old server hears the build");
    assert!(read_message(&mut work).expect("the build answer").is_some());
    write_message(&mut work, &[HOLD]).expect("the work is asked to hold");
    assert!(
        wait_until(&|| return hold_started.exists()),
        "the old server holds work"
    );
    let mut stopper =
        connect(&address, LONG_ENOUGH_FOR_AN_ANSWER).expect("the stop connects to the old server");
    stopper
        .set_read_limit(LONG_ENOUGH_FOR_AN_ANSWER)
        .expect("a read bound");
    send_build(&mut stopper, &build).expect("the old server hears the build");
    assert!(
        read_message(&mut stopper)
            .expect("the build answer")
            .is_some()
    );
    write_message(&mut stopper, &[STOP]).expect("the old server is asked to end");
    assert!(
        wait_until(&|| {
            return connect(&address, Duration::from_millis(50)).is_err();
        }),
        "the old server's door closes"
    );
    assert!(
        matches!(old.try_wait(), Ok(None)),
        "the old server still runs its work"
    );
    let stop = StopOnDrop::new(name.as_str(), &build);
    let config: BackgroundServer = server_config(
        root.as_path(),
        name.as_str(),
        &build,
        Some(starts.as_path()),
        None,
        None,
    );
    let mut connection: Connection =
        connect_or_start(&address, &config, &build, LONG_ENOUGH_FOR_AN_ANSWER)
            .expect("the next server serves the client");
    let (new_pid, new_identity) = ping(&mut connection).expect("the next server answers");
    let old_number: i32 = i32::try_from(old.id()).expect("a process number");
    assert_ne!(new_pid, old_number, "the next server is a new process");
    assert_eq!(new_identity, build.identity);
    assert_eq!(lines_in(starts.as_path()), 1, "one next server was started");
    write_message(&mut work, &[RELEASE]).expect("the old work is released");
    assert!(
        wait_until(&|| return hold_ended.exists()),
        "the old work ends"
    );
    drop(work);
    drop(stopper);
    let _reaped = wait_within(old, LONG_ENOUGH_FOR_AN_ANSWER).expect("the old server ends");
    drop(connection);
    drop(stop);
}

/// What:
///  A started program that ends at once is reported with what happened and its log,
///  before the bound.
/// Why:
///  A command that cannot start its server needs the reason and where the output lies.
#[test]
fn a_started_program_that_ends_at_once_is_reported_with_its_log() {
    let root: PathBuf = folder("ends-at-once");
    let name: String = address_name("ends-at-once");
    let build: Build = build_of("A");
    let address = address_of_this_login(name.as_str()).expect("an address");
    let program: PathBuf = root.join("program");
    let log: PathBuf = root.join("server.log");
    executable(
        program.as_path(),
        b"#!/bin/sh\nprintf 'ended at once\\n' >&2\nexit 0\n",
    );
    let config: BackgroundServer = BackgroundServer {
        program,
        arguments: Vec::new(),
        log: log.clone(),
        manager: None,
    };
    let began: Instant = Instant::now();
    let error = the_error_of(connect_or_start(
        &address,
        &config,
        &build,
        LONG_ENOUGH_FOR_AN_ANSWER,
    ));
    let took: Duration = began.elapsed();
    let message: String = error.to_string();
    assert!(message.contains("ended before it answered"), "{message}");
    assert!(
        message.contains(log.to_string_lossy().as_ref()),
        "the message names the log: {message}"
    );
    let output: String = std::fs::read_to_string(log.as_path()).unwrap_or_default();
    assert!(output.contains("ended at once"), "the log holds: {output}");
    assert!(
        took < LONG_ENOUGH_FOR_AN_ANSWER,
        "the caller heard before its bound: {took:?}"
    );
}

/// What:
///  A started program that never answers is reported within the caller's bound with its log.
/// Why:
///  A command waits no longer than its bound and learns where the silent program's output is.
#[test]
fn a_started_program_that_never_answers_is_reported_with_its_log_within_the_bound() {
    let root: PathBuf = folder("never-answers");
    let name: String = address_name("never-answers");
    let build: Build = build_of("A");
    let address = address_of_this_login(name.as_str()).expect("an address");
    let program: PathBuf = root.join("program");
    let log: PathBuf = root.join("server.log");
    let stop_file: PathBuf = root.join("stop");
    let ended_file: PathBuf = root.join("ended");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf 'waiting, saying nothing\\n'\nwhile [ ! -e '{}' ]; do /bin/sleep 0.05; done\nprintf 'stopped\\n' > '{}'\n",
            stop_file.display(),
            ended_file.display()
        )
        .as_bytes(),
    );
    let stop = StopFileOnDrop {
        stop: stop_file.clone(),
        ended: ended_file.clone(),
    };
    let config: BackgroundServer = BackgroundServer {
        program,
        arguments: Vec::new(),
        log: log.clone(),
        manager: None,
    };
    let began: Instant = Instant::now();
    let error = the_error_of(connect_or_start(&address, &config, &build, A_SHORT_WAIT));
    let took: Duration = began.elapsed();
    let message: String = error.to_string();
    assert!(message.contains("did not answer within"), "{message}");
    assert!(
        message.contains(log.to_string_lossy().as_ref()),
        "the message names the log: {message}"
    );
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    let output: String = std::fs::read_to_string(log.as_path()).unwrap_or_default();
    assert!(
        output.contains("waiting, saying nothing"),
        "the log holds: {output}"
    );
    assert!(
        took < A_SHORT_WAIT + Duration::from_secs(1),
        "the caller heard within its bound: {took:?}"
    );
    std::fs::write(stop_file.as_path(), b"stop").expect("the stop file writes");
    assert!(
        wait_until(&|| return ended_file.exists()),
        "the silent program ends"
    );
    drop(stop);
}
