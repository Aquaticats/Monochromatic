//! What:
//!  Controls where a client uses `connect_or_start` against a real server process built on `serve_until_end`.
//! Why:
//!  The two halves of server life promise together what neither control alone proves:
//!  twenty callers start one server,
//!  another build gets the next server after the running work,
//!  a client meeting a just-ending server is served by the next one,
//!  and a client whose work lasts holds up no other client.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('connectOrStart and serveUntilEnd together', () => { ... });
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// The call and types under test.
/// What:
///     `Build` is the identity both halves compare,
///     `ServerSettings` and `WorkInFlight` configure the serving call,
///     `WorkNotice` lets a work tell the server its running state changed,
///     `RunningServer` is the handle a handler receives,
///     and `connect_or_start` returns the client's connection or starts the server.
/// Why:
///     Every control drives the two halves through their public calls only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Build, connectOrStart, serveUntilEnd, ServerSettings, RunningServer, WorkInFlight } from 'monochromatic-server-life';
/// ```
use monochromatic_server_life::{
    Build,
    RunningServer,
    ServerEnd,
    ServerSettings,
    WorkInFlight,
    WorkNotice,
    ask_the_server_to_end,
    connect_or_start,
    serve_until_end,
};
/// The first exchange of the server's build answer.
/// What:
///     `receive_answer` and `send_build` encode the fixed build message and answer.
/// Why:
///     The cleanup connection stops whatever server stands at the control's address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { receiveAnswer, sendBuild } from 'monochromatic-server-life/serving/...';
/// ```
use monochromatic_server_life::the_build_a_client_and_a_server_compare::the_build_and_its_messages::{
    BuildAnswer,
    receive_answer,
    send_build,
};
/// What a start is handed.
/// What:
///     `BackgroundServer` names the program,
/// its words,
/// its log and no manager.
/// Why:
///     `connect_or_start` starts exactly this program when no server answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BackgroundServer } from 'monochromatic-server-life/starting/...';
/// ```
use monochromatic_server_life::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::BackgroundServer;
/// The connection library's address,
/// connection and connect call.
/// What:
///     `Address` names the server,
///     `Connection` is one conversation,
///     `address_of_this_login` builds the account address and `connect` opens a client.
/// Why:
///     The controls talk to the server's post-build messages and prove its door closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addressOfThisLogin, connect, type Address, type Connection } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::{
    Address,
    Connection,
    address_of_this_login,
    connect,
};
/// The connection library's bounded message reader and writer.
/// What:
///     `read_message` reads one bounded list of fields and `write_message` writes one.
/// Why:
///     `serve_until_end` hands the connection after the build exchange,
///     so the controls speak their own ping,
/// hold,
/// release and stop words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage, writeMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::messages::{
    read_message,
    write_message,
};
/// The child-process and fixture helpers of the shared test harness.
/// What:
///     `ChildTest` and `command_of` build the command that runs one ignored test of this binary,
///     `fixture` makes a private folder and `wait_until` waits for a condition with a bound.
/// Why:
///     Every server is a real process of this binary and every file wait has a ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildTest, commandOf, fixture, waitUntil } from '@monochromatic-dev/disposable-test-folders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::{
    child_test_process::{
        ChildTest,
        command_of,
    },
    disposable_test_folders::fixture,
    the_bounds_a_controls_wait_gives_up_under::{
        WaitingFor,
        wait_until,
        wait_until_for,
    },
};
/// The standard library's files,
/// I/O,
/// processes,
/// synchronization and time.
/// What:
///     `OpenOptions` appends records,
///     `Read` and `Write` are the byte traits,
///     `OsStr` is borrowed OS text,
///     `Path` and `PathBuf` are paths,
///     `Command` and `Stdio` describe a child,
///     `Arc`,
/// `Barrier` and `mpsc` coordinate callers,
///     and `Duration` and `Instant` bound every wait.
/// Why:
///     The controls start real processes,
/// record real events and bound every wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, existsSync, writeFileSync } from 'node:fs';
/// import { spawn } from 'node:child_process';
/// import { performance } from 'node:perf_hooks';
/// ```
use std::{
    ffi::OsStr,
    fs::OpenOptions,
    io::{
        self,
        Write,
    },
    path::{
        Path,
        PathBuf,
    },
    process::Stdio,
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

/// The exact libtest name of the server process test.
/// Why:
///     The parent starts the same test binary on this one ignored test only.
const SERVER_TEST_NAME: &str = "the_server_process_built_on_serve_until_end";
/// How many callers ask at the same moment in the one-server control.
/// Why:
///     The starter claim must let twenty racing callers start one server.
const TWENTY_CALLERS: usize = 20;
/// The build protocol number both halves use.
/// Why:
///     Protocol one is the fixed build exchange the shared codecs speak.
const BUILD_PROTOCOL: u32 = 1;
/// The identity of the old build in the another-build control.
/// Why:
///     Two identities must differ for one server to give way.
const OLD_BUILD_IDENTITY: &str = "A";
/// The identity of the new build in the another-build control.
/// Why:
///     The new server answers this identity to prove it is the new process.
const NEW_BUILD_IDENTITY: &str = "B";
/// The longest a control waits for a server that should answer.
/// Why:
///     Starting a detached process on a loaded machine takes time.
const LONG_ENOUGH_FOR_AN_ANSWER: Duration = Duration::from_secs(15);
/// The bound on the ping that must cross a server busy with another client.
/// Why:
///     A serialized handler would fail this bound instead of holding the run.
const PING_BOUND: Duration = Duration::from_secs(2);
/// The longest a control waits for a marker file or a child's end.
/// Why:
///     A wait that fails names its limit instead of hanging the run.
const WAIT_LIMIT: Duration = Duration::from_secs(10);
/// How often a wait looks at a file again.
/// Why:
///     A short look notices the server's progress without a busy loop.
const LOOK_EVERY: Duration = Duration::from_millis(10);
/// The idle time a control's server has when idle is not its subject.
/// Why:
///     A long idle time keeps the server alive until a control stops it.
const SERVER_IDLE: Duration = Duration::from_millis(60_000);
/// How long a client may take to send its first message.
/// Why:
///     Every client of these controls sends at once,
/// and the ceiling keeps a fault bounded.
const SERVER_HANDSHAKE_LIMIT: Duration = Duration::from_secs(30);
/// How many connections the server of most controls serves at once.
/// Why:
///     Twenty callers need the server to keep taking while earlier handlers work.
const MOST_CONNECTIONS: usize = 8;
/// How many connections the long-work server serves at once.
/// Why:
///     Two places let one handler hold work while the other answers a ping.
const LONG_WORK_MOST_CONNECTIONS: usize = 2;
/// How long a full server has to answer a client or close its door.
/// Why:
///     Stuck work must not keep a same-build client,
/// another build or an end request waiting.
const WITHIN_A_SECOND: Duration = Duration::from_secs(1);
/// How long a server process lives without a stop before it ends itself.
/// Why:
///     A failed control must not leave a detached server running for good.
const A_SERVER_ENDS_ITSELF_AFTER: Duration = Duration::from_secs(60);
/// How long the cleanup connection waits to connect and read the build answer.
/// Why:
///     Cleanup is best effort and must not hold a failing control.
const CLEANUP_BOUND: Duration = Duration::from_millis(500);
/// How long the cleanup waits for the door to close.
/// Why:
///     A closed door shows the stop reached the server.
const CLEANUP_WAIT: Duration = Duration::from_secs(2);
/// How long a raw connect waits when checking the door is closed.
/// Why:
///     A closed door refuses a connection at once;
/// a live one answers or waits.
const DOOR_CHECK_BOUND: Duration = Duration::from_millis(50);
/// How many server start records the another-build control expects.
/// Why:
///     The old server and the new server are two starts.
const TWO_SERVERS_STARTED: usize = 2;
/// The word that asks the server to answer a ping.
/// Why:
///     A ping proves which process serves a connection and that it answers now.
const PING: &[u8] = b"ping";
/// The word that asks the server's handler to hold work open.
/// Why:
///     Held work keeps the server from ending and blocks a serialized handler.
const HOLD: &[u8] = b"hold";
/// The word that asks the server to stop taking connections.
/// Why:
///     A stop closes the door while held work still runs.
const STOP: &[u8] = b"stop";
/// The word the server answers a stop with.
/// Why:
///     It proves the stop handler ran before the door closed.
const STOPPING: &[u8] = b"stopping";
/// The word recorded in a start-record file.
/// Why:
///     Counting its lines shows how many server processes were started.
const STARTED_LINE: &str = "started";
/// The word recorded when held work begins.
/// Why:
///     The control waits for this marker before testing another client.
const HOLD_STARTED_LINE: &str = "started";
/// The word recorded when held work ends.
/// Why:
///     The control waits for this marker after releasing the work.
const HOLD_ENDED_LINE: &str = "ended";

/// What:
///     Work in flight that never reports itself running.
/// Why:
///     These controls hold work inside a handler,
///     which the serving call counts as a taken connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NoWorkInFlight { isRunning() { return false; } }
/// ```
struct NoWorkInFlight;

impl WorkInFlight for NoWorkInFlight {
    /// Says no work outside taken connections runs.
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
///     A folder of this control's own.
/// Why:
///     Every control keeps its records and socket away from another control's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = (name: string) => fixture(`together-${name}`);
/// ```
fn folder(name: &str) -> PathBuf {
    return fixture(&format!("together-{name}"));
}

/// What:
///     The address name of one control,
///     unique to this process and control.
/// Why:
///     The account address is shared by every control of the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addressName = (control: string) => `server-life-together-${process.pid}-${control}`;
/// ```
fn address_name(control: &str) -> String {
    return format!("server-life-together-{}-{control}", std::process::id());
}

/// What:
///     The build a control asks for.
/// Why:
///     Its identity tells this build apart from another build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildOf = (identity: string): Build => ({ protocol: BUILD_PROTOCOL, identity: Buffer.from(identity) });
/// ```
fn build_of(identity: &str) -> Build {
    return Build {
        protocol: BUILD_PROTOCOL,
        identity: identity.as_bytes().to_vec(),
    };
}

/// What:
///     The words that tell the server process its address,
///     build,
///     settings and record files.
/// Why:
///     The server runs the same test binary as a process of its own and reads these words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serverWords = (config) => [`server-life-name=${config.name}`, ...];
/// ```
fn server_words(
    name: &str,
    build: &Build,
    starts: &Path,
    most_connections: usize,
    hold_started: &Path,
    hold_ended: &Path,
    release: &Path,
    ended: &Path,
) -> Vec<String> {
    return vec![
        format!("server-life-name={name}"),
        format!("server-life-protocol={}", build.protocol),
        format!(
            "server-life-identity={}",
            String::from_utf8_lossy(build.identity.as_slice())
        ),
        format!("server-life-starts={}", starts.display()),
        format!("server-life-idle-ms={}", SERVER_IDLE.as_millis()),
        format!("server-life-most-connections={most_connections}"),
        format!("server-life-hold-started={}", hold_started.display()),
        format!("server-life-hold-ended={}", hold_ended.display()),
        format!("server-life-release={}", release.display()),
        format!("server-life-ended={}", ended.display()),
    ];
}

/// What:
///     What a start is handed for a server process of a control with its log in `root`.
/// Why:
///     `connect_or_start` starts this program and waits for its build answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serverConfig = (root, name, build, ...) => ({ program: testBinary, arguments, log: root + '/server.log', manager: null });
/// ```
fn server_config(
    root: &Path,
    name: &str,
    build: &Build,
    starts: &Path,
    most_connections: usize,
    hold_started: &Path,
    hold_ended: &Path,
    release: &Path,
    ended: &Path,
) -> BackgroundServer {
    let words: Vec<String> = server_words(
        name,
        build,
        starts,
        most_connections,
        hold_started,
        hold_ended,
        release,
        ended,
    );
    let borrowed: Vec<&str> = words.iter().map(String::as_str).collect();
    let exact: String = SERVER_TEST_NAME.to_owned();
    let command = command_of(ChildTest {
        exact_test: exact.as_str(),
        ignored: true,
        arguments_before_the_test_name: borrowed.as_slice(),
        standard_input: Stdio::null(),
        standard_output: Stdio::null(),
        standard_error: Stdio::null(),
        ..ChildTest::default()
    });
    return BackgroundServer {
        program: PathBuf::from(command.get_program()),
        arguments: command.get_args().map(OsStr::to_os_string).collect(),
        log: root.join("server.log"),
        manager: None,
    };
}

/// What:
///     One value of a prefix word on the server process's command line.
/// Why:
///     The server process reads its own settings from these words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argumentValue = (prefix: string) => process.argv.find((word) => word.startsWith(prefix))?.slice(prefix.length);
/// ```
fn argument_value(prefix: &str) -> Option<String> {
    return std::env::args().find_map(|word| {
        return word.strip_prefix(prefix).map(str::to_owned);
    });
}

/// What:
///     Adds one line to the record file at `path`,
///     making it when absent.
/// Why:
///     The parent reads these records to see what the real server did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addLine = (path: string, line: string) => appendFileSync(path, `${line}\n`);
/// ```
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

/// What:
///     How many lines the record file at `path` holds,
///     or zero when none exists.
/// Why:
///     Counting start lines shows how many server processes were started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesIn = (path: string) => existsSync(path) ? readFileSync(path, 'utf8').trim().split('\n').length : 0;
/// ```
fn lines_in(path: &Path) -> usize {
    return std::fs::read_to_string(path).map_or(0, |text| return text.lines().count());
}

/// What:
///     Waits until `path` exists within `WAIT_LIMIT`.
/// Why:
///     The server process says when it started,
///     bound and began or ended work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitFor = (path: string) => waitUntil(() => existsSync(path));
/// ```
fn wait_for(path: &Path) {
    let appeared: bool = wait_until(&|| return path.exists());
    assert!(appeared, "the file {} did not appear", path.display());
}

/// What:
///     Reads a ping answer's process number and build identity.
/// Why:
///     The process number proves which server process served the connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ping = (connection) => { writeMessage(connection, [PING]); return readMessage(connection); };
/// ```
fn ping(
    connection: &mut Connection,
    within: Duration,
) -> io::Result<(i32, Vec<u8>)> {
    connection.set_read_limit(within)?;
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

/// What:
///     A cleanup that writes the release file when it drops.
/// Why:
///     A failed control must still let held work end so its server exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReleaseFileOnDrop { drop() { writeFileSync(this.release, 'release'); } }
/// ```
struct ReleaseFileOnDrop {
    /// The file whose appearance ends held work.
    release: PathBuf,
}

impl Drop for ReleaseFileOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::write(self.release.as_path(), b"release");
    }
}

/// What:
///     A cleanup that asks whatever server stands at its address to stop when it drops.
/// Why:
///     A detached server started by `connect_or_start` outlives a failed control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StopServerOnDrop { drop() { connect, sendBuild, sendStop, waitForClosedDoor } }
/// ```
struct StopServerOnDrop {
    /// The address name of the server.
    name: String,
    /// The build the connection asks for before saying stop.
    build: Build,
}

impl StopServerOnDrop {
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

impl Drop for StopServerOnDrop {
    fn drop(&mut self) {
        let Ok(address) = address_of_this_login(self.name.as_str()) else {
            return;
        };
        if let Ok(mut connection) = connect(&address, CLEANUP_BOUND) {
            let _ = connection.set_read_limit(CLEANUP_BOUND);
            if send_build(&mut connection, &self.build).is_ok()
                && receive_answer(&mut connection).ok().flatten().is_some()
            {
                let _ = write_message(&mut connection, &[STOP]);
            }
        }
        let deadline: Instant = Instant::now() + CLEANUP_WAIT;
        while Instant::now() < deadline {
            if connect(&address, DOOR_CHECK_BOUND).is_err() {
                break;
            }
            std::thread::sleep(LOOK_EVERY);
        }
    }
}

/// What:
///     The body of every server process of these controls.
/// Why:
///     The parent's clients meet a real process that serves its listener through `serve_until_end`
///     and speaks ping,
///     hold and stop after the shared build exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('theServerProcessBuiltOnServeUntilEnd', () => { /* ignored; started by the controls */ });
/// ```
#[test]
#[ignore = "started by the controls as a real server process"]
fn the_server_process_built_on_serve_until_end() -> io::Result<()> {
    let name: String = argument_value("server-life-name=").expect("the control names the address");
    let protocol: u32 = argument_value("server-life-protocol=")
        .expect("the control names the protocol")
        .parse()
        .expect("the protocol is a number");
    let identity: Vec<u8> = argument_value("server-life-identity=")
        .expect("the control names the build identity")
        .into_bytes();
    let build = Build {
        protocol,
        identity,
    };
    let starts: PathBuf = PathBuf::from(
        argument_value("server-life-starts=").expect("the control names the starts file"),
    );
    let idle_ms: u64 = argument_value("server-life-idle-ms=")
        .expect("the control names the idle time")
        .parse()
        .expect("the idle time is a number");
    let most_connections: usize = argument_value("server-life-most-connections=")
        .expect("the control names the connection count")
        .parse()
        .expect("the connection count is a number");
    let hold_started: PathBuf = PathBuf::from(
        argument_value("server-life-hold-started=")
            .expect("the control names the hold start record"),
    );
    let hold_ended: PathBuf = PathBuf::from(
        argument_value("server-life-hold-ended=").expect("the control names the hold end record"),
    );
    let release: PathBuf = PathBuf::from(
        argument_value("server-life-release=").expect("the control names the release file"),
    );
    let ended_file: PathBuf = PathBuf::from(
        argument_value("server-life-ended=").expect("the control names the end record"),
    );
    add_line(starts.as_path(), STARTED_LINE);
    let address: Address = address_of_this_login(name.as_str())?;
    let Some(listener) = connection_between_a_client_and_its_server::connection::listen(&address)?
    else {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "another server holds the control's address",
        ));
    };
    std::thread::spawn(|| {
        std::thread::sleep(A_SERVER_ENDS_ITSELF_AFTER);
        std::process::exit(1);
    });
    let settings = ServerSettings {
        idle: Duration::from_millis(idle_ms),
        handshake_limit: SERVER_HANDSHAKE_LIMIT,
        most_connections,
        build: build.clone(),
    };
    let pid_text: String = std::process::id().to_string();
    let handler_identity: Vec<u8> = build.identity.clone();
    let served = serve_until_end(
        listener,
        settings,
        &NoWorkInFlight,
        move |mut connection: Connection, server: &RunningServer| {
            loop {
                let Ok(Some(fields)) = read_message(&mut connection) else {
                    return;
                };
                match fields.as_slice() {
                    [word, ..] if word.as_slice() == PING => {
                        if write_message(
                            &mut connection,
                            &[b"pong", pid_text.as_bytes(), handler_identity.as_slice()],
                        )
                        .is_err()
                        {
                            return;
                        }
                    }
                    [word, ..] if word.as_slice() == HOLD => {
                        add_line(hold_started.as_path(), HOLD_STARTED_LINE);
                        while !release.exists() {
                            std::thread::sleep(LOOK_EVERY);
                        }
                        add_line(hold_ended.as_path(), HOLD_ENDED_LINE);
                        return;
                    }
                    [word, ..] if word.as_slice() == STOP => {
                        let _ = write_message(&mut connection, &[STOPPING]);
                        server.stop();
                        return;
                    }
                    _ => {}
                }
            }
        },
    )?;
    let word: &str = match served {
        ServerEnd::Idle => "idle",
        ServerEnd::GaveWay => "gave-way",
        ServerEnd::AskedToStop => "asked-to-stop",
    };
    add_line(ended_file.as_path(), word);
    return Ok(());
}

/// What:
///     Twenty clients that ask at the same moment with no server there end with one server,
///     built on `serve_until_end`,
///     and every one is connected.
/// Why:
///     The starter claim and the serving call must make one server for twenty racing commands.
#[test]
fn twenty_clients_start_one_server_built_on_serve_until_end() -> io::Result<()> {
    let root: PathBuf = folder("twenty");
    let name: String = address_name("twenty");
    let build: Build = build_of(OLD_BUILD_IDENTITY);
    let address: Address = address_of_this_login(name.as_str())?;
    let starts: PathBuf = root.join("starts.txt");
    let hold_started: PathBuf = root.join("hold-started.txt");
    let hold_ended: PathBuf = root.join("hold-ended.txt");
    let release: PathBuf = root.join("release");
    let ended: PathBuf = root.join("ended.txt");
    let stop = StopServerOnDrop::new(name.as_str(), &build);
    let config = server_config(
        &root,
        name.as_str(),
        &build,
        &starts,
        MOST_CONNECTIONS,
        &hold_started,
        &hold_ended,
        &release,
        &ended,
    );
    let barrier: Arc<Barrier> = Arc::new(Barrier::new(TWENTY_CALLERS));
    let (sender, receiver) = mpsc::channel();
    let mut handles = Vec::with_capacity(TWENTY_CALLERS);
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
            .and_then(|mut connection| return ping(&mut connection, PING_BOUND));
            let _ = caller_sender.send(result);
        }));
    }
    drop(sender);
    let deadline: Instant = Instant::now() + LONG_ENOUGH_FOR_AN_ANSWER + WAIT_LIMIT;
    let mut answers = Vec::with_capacity(TWENTY_CALLERS);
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
    return Ok(());
}

/// What:
///     A server of another build gives way after its running work,
///     and the client that uses `connect_or_start` is served by the new server.
/// Why:
///     An upgrade must not cut running work or leave the client on a server that is ending.
#[test]
fn another_build_gets_the_new_server_after_the_running_work() -> io::Result<()> {
    let root: PathBuf = folder("give-way");
    let name: String = address_name("give-way");
    let old_build: Build = build_of(OLD_BUILD_IDENTITY);
    let new_build: Build = build_of(NEW_BUILD_IDENTITY);
    let address: Address = address_of_this_login(name.as_str())?;
    let starts: PathBuf = root.join("starts.txt");
    let hold_started: PathBuf = root.join("hold-started.txt");
    let hold_ended: PathBuf = root.join("hold-ended.txt");
    let release: PathBuf = root.join("release");
    let ended: PathBuf = root.join("ended.txt");
    let old_config = server_config(
        &root,
        name.as_str(),
        &old_build,
        &starts,
        MOST_CONNECTIONS,
        &hold_started,
        &hold_ended,
        &release,
        &ended,
    );
    let new_config = server_config(
        &root,
        name.as_str(),
        &new_build,
        &starts,
        MOST_CONNECTIONS,
        &hold_started,
        &hold_ended,
        &release,
        &ended,
    );
    let stop_new = StopServerOnDrop::new(name.as_str(), &new_build);
    let _release_on_drop = ReleaseFileOnDrop {
        release: release.clone(),
    };
    let mut work = connect_or_start(&address, &old_config, &old_build, LONG_ENOUGH_FOR_AN_ANSWER)
        .expect("the old server is started and connected");
    let (old_pid, old_identity) = ping(&mut work, PING_BOUND).expect("the old server answers");
    assert_eq!(old_identity, old_build.identity);
    assert_eq!(lines_in(starts.as_path()), 1, "one old server was started");
    write_message(&mut work, &[HOLD])?;
    wait_for(hold_started.as_path());
    drop(work);
    let mut connection =
        connect_or_start(&address, &new_config, &new_build, LONG_ENOUGH_FOR_AN_ANSWER)
            .expect("the new server serves the client");
    let (new_pid, new_identity) =
        ping(&mut connection, PING_BOUND).expect("the new server answers");
    assert_ne!(new_pid, old_pid, "the old server is not the service");
    assert_eq!(new_identity, new_build.identity);
    assert_eq!(lines_in(starts.as_path()), TWO_SERVERS_STARTED);
    assert!(!ended.exists(), "the old server still runs its work");
    assert!(!hold_ended.exists(), "the old work has not ended");
    std::fs::write(release.as_path(), b"release")?;
    wait_for(hold_ended.as_path());
    wait_for(ended.as_path());
    assert_eq!(lines_in(ended.as_path()), 1, "the old server ended once");
    drop(connection);
    drop(stop_new);
    return Ok(());
}

/// What:
///     A client that meets a server just ending is served by the next server,
///     and the old server finishes its running work before it ends.
/// Why:
///     A lingering process whose door is closed must not stop the next command from getting a server.
#[test]
fn a_client_meeting_a_just_ending_server_is_served_by_the_next_one() -> io::Result<()> {
    let root: PathBuf = folder("ending");
    let name: String = address_name("ending");
    let build: Build = build_of(OLD_BUILD_IDENTITY);
    let address: Address = address_of_this_login(name.as_str())?;
    let starts: PathBuf = root.join("starts.txt");
    let hold_started: PathBuf = root.join("hold-started.txt");
    let hold_ended: PathBuf = root.join("hold-ended.txt");
    let release: PathBuf = root.join("release");
    let ended: PathBuf = root.join("ended.txt");
    let config = server_config(
        &root,
        name.as_str(),
        &build,
        &starts,
        MOST_CONNECTIONS,
        &hold_started,
        &hold_ended,
        &release,
        &ended,
    );
    let stop_new = StopServerOnDrop::new(name.as_str(), &build);
    let _release_on_drop = ReleaseFileOnDrop {
        release: release.clone(),
    };
    let mut work = connect_or_start(&address, &config, &build, LONG_ENOUGH_FOR_AN_ANSWER)
        .expect("the old server is started and connected");
    let (old_pid, old_identity) = ping(&mut work, PING_BOUND).expect("the old server answers");
    assert_eq!(old_identity, build.identity);
    write_message(&mut work, &[HOLD])?;
    wait_for(hold_started.as_path());
    drop(work);
    let mut stopper = connect_or_start(&address, &config, &build, LONG_ENOUGH_FOR_AN_ANSWER)
        .expect("the stop client is connected");
    write_message(&mut stopper, &[STOP])?;
    let closed = wait_until(&|| {
        return connect(&address, DOOR_CHECK_BOUND).is_err();
    });
    assert!(closed, "the old server's door closes after the stop");
    assert!(
        !hold_ended.exists(),
        "the old work still runs after the door closes"
    );
    assert!(!ended.exists(), "the old server still waits for its work");
    drop(stopper);
    let mut connection = connect_or_start(&address, &config, &build, LONG_ENOUGH_FOR_AN_ANSWER)
        .expect("the next server serves the client");
    let (new_pid, new_identity) =
        ping(&mut connection, PING_BOUND).expect("the next server answers");
    assert_ne!(new_pid, old_pid, "the next server is a new process");
    assert_eq!(new_identity, build.identity);
    assert_eq!(lines_in(starts.as_path()), TWO_SERVERS_STARTED);
    assert!(!ended.exists(), "the old server still runs its work");
    std::fs::write(release.as_path(), b"release")?;
    wait_for(hold_ended.as_path());
    wait_for(ended.as_path());
    drop(connection);
    drop(stop_new);
    return Ok(());
}

/// What:
///     A client whose work lasts holds up no other client.
/// Why:
///     Each client of `serve_until_end` runs on its own connection thread,
///     so one handler waiting for its work does not keep another client from being answered.
#[test]
fn a_client_whose_work_lasts_holds_up_no_other_client() -> io::Result<()> {
    let root: PathBuf = folder("long-work");
    let name: String = address_name("long-work");
    let build: Build = build_of(OLD_BUILD_IDENTITY);
    let address: Address = address_of_this_login(name.as_str())?;
    let starts: PathBuf = root.join("starts.txt");
    let hold_started: PathBuf = root.join("hold-started.txt");
    let hold_ended: PathBuf = root.join("hold-ended.txt");
    let release: PathBuf = root.join("release");
    let ended: PathBuf = root.join("ended.txt");
    let config = server_config(
        &root,
        name.as_str(),
        &build,
        &starts,
        LONG_WORK_MOST_CONNECTIONS,
        &hold_started,
        &hold_ended,
        &release,
        &ended,
    );
    let stop = StopServerOnDrop::new(name.as_str(), &build);
    let _release_on_drop = ReleaseFileOnDrop {
        release: release.clone(),
    };
    let mut work = connect_or_start(&address, &config, &build, LONG_ENOUGH_FOR_AN_ANSWER)
        .expect("the server is started and connected");
    write_message(&mut work, &[HOLD])?;
    wait_for(hold_started.as_path());
    drop(work);
    let mut other = connect_or_start(&address, &config, &build, LONG_ENOUGH_FOR_AN_ANSWER)
        .expect("the second client reaches the running server");
    let (_pid, identity) =
        ping(&mut other, PING_BOUND).expect("the second client is answered at once");
    assert_eq!(identity, build.identity);
    assert_eq!(
        lines_in(starts.as_path()),
        1,
        "no second server was started"
    );
    assert!(!hold_ended.exists(), "the first client's work still holds");
    std::fs::write(release.as_path(), b"release")?;
    wait_for(hold_ended.as_path());
    drop(other);
    drop(stop);
    return Ok(());
}

/// Starts a server of `name` with every place held by a stuck handler.
fn start_a_server_with_every_place_held(
    root: &Path,
    name: &str,
    build: &Build,
) -> io::Result<(PathBuf, PathBuf, PathBuf, Vec<Connection>)> {
    let address: Address = address_of_this_login(name)?;
    let starts: PathBuf = root.join("starts.txt");
    let hold_started: PathBuf = root.join("hold-started.txt");
    let hold_ended: PathBuf = root.join("hold-ended.txt");
    let release: PathBuf = root.join("release");
    let ended: PathBuf = root.join("ended.txt");
    let config = server_config(
        root,
        name,
        build,
        &starts,
        LONG_WORK_MOST_CONNECTIONS,
        &hold_started,
        &hold_ended,
        &release,
        &ended,
    );
    let mut held: Vec<Connection> = Vec::new();
    for _ in 0..LONG_WORK_MOST_CONNECTIONS {
        let mut connection = connect_or_start(&address, &config, build, LONG_ENOUGH_FOR_AN_ANSWER)?;
        write_message(&mut connection, &[HOLD])?;
        held.push(connection);
    }
    let started =
        wait_until(&|| return lines_in(hold_started.as_path()) == LONG_WORK_MOST_CONNECTIONS);
    assert!(started, "both handlers began their held work");
    return Ok((release, hold_ended, ended, held));
}

/// What:
///     A server whose places are all held by stuck work still hears a client asking it to end,
///     closes its door,
///     finishes its work and ends asking-to-stop.
/// Why:
///     Asking the server to end must not wait for a free place.
#[test]
fn a_server_with_every_place_taken_hears_a_client_asking_it_to_end() -> io::Result<()> {
    let root: PathBuf = folder("full-ask-end");
    let name: String = address_name("full-ask-end");
    let build: Build = build_of(OLD_BUILD_IDENTITY);
    let address: Address = address_of_this_login(name.as_str())?;
    let (release, hold_ended, ended, _held) =
        start_a_server_with_every_place_held(&root, name.as_str(), &build)?;
    let began: Instant = Instant::now();
    ask_the_server_to_end(&address, &build, WITHIN_A_SECOND)?;
    let door_is_closed = || return connect(&address, DOOR_CHECK_BOUND).is_err();
    let closed = wait_until_for(WaitingFor {
        window: WITHIN_A_SECOND,
        done: &door_is_closed,
    });
    assert!(closed, "the server's door closes after the end request");
    assert!(
        began.elapsed() < WITHIN_A_SECOND,
        "the server heard and obeyed the end after {:?}",
        began.elapsed()
    );
    assert!(!hold_ended.exists(), "the held work still runs");
    assert!(!ended.exists(), "the server still waits for its work");
    std::fs::write(release.as_path(), b"release")?;
    wait_for(hold_ended.as_path());
    wait_for(ended.as_path());
    assert_eq!(
        std::fs::read_to_string(ended.as_path())?.trim(),
        "asked-to-stop"
    );
    return Ok(());
}

/// What:
///     A client of another build is answered `give-way` even when every place is taken,
///     and the server gives way after its work.
/// Why:
///     Another build must still make an old server give way.
#[test]
fn a_client_of_another_build_is_answered_give_way_when_every_place_is_taken() -> io::Result<()> {
    let root: PathBuf = folder("full-give-way");
    let name: String = address_name("full-give-way");
    let build: Build = build_of(OLD_BUILD_IDENTITY);
    let address: Address = address_of_this_login(name.as_str())?;
    let (release, hold_ended, ended, _held) =
        start_a_server_with_every_place_held(&root, name.as_str(), &build)?;
    let began: Instant = Instant::now();
    let mut other = connect(&address, WITHIN_A_SECOND)?;
    other.set_read_limit(WITHIN_A_SECOND)?;
    send_build(&mut other, &build_of(NEW_BUILD_IDENTITY))?;
    assert_eq!(receive_answer(&mut other)?, Some(BuildAnswer::GiveWay));
    assert!(
        began.elapsed() < WITHIN_A_SECOND,
        "the other build heard give-way after {:?}",
        began.elapsed()
    );
    std::fs::write(release.as_path(), b"release")?;
    wait_for(hold_ended.as_path());
    wait_for(ended.as_path());
    assert_eq!(std::fs::read_to_string(ended.as_path())?.trim(), "gave-way");
    return Ok(());
}

/// What:
///     An ordinary client of a server whose every place is taken is answered `full`
///     after the build exchange.
/// Why:
///     The build exchange comes before a place is counted.
#[test]
fn an_ordinary_client_is_answered_full_when_every_place_is_taken() -> io::Result<()> {
    let root: PathBuf = folder("full-ordinary");
    let name: String = address_name("full-ordinary");
    let build: Build = build_of(OLD_BUILD_IDENTITY);
    let address: Address = address_of_this_login(name.as_str())?;
    let (release, hold_ended, ended, _held) =
        start_a_server_with_every_place_held(&root, name.as_str(), &build)?;
    let began: Instant = Instant::now();
    let mut ordinary = connect(&address, WITHIN_A_SECOND)?;
    ordinary.set_read_limit(WITHIN_A_SECOND)?;
    send_build(&mut ordinary, &build)?;
    assert_eq!(receive_answer(&mut ordinary)?, Some(BuildAnswer::Full));
    assert!(
        began.elapsed() < WITHIN_A_SECOND,
        "the same build heard full after {:?}",
        began.elapsed()
    );
    std::fs::write(release.as_path(), b"release")?;
    wait_for(hold_ended.as_path());
    drop(ordinary);
    let stop = StopServerOnDrop::new(name.as_str(), &build);
    drop(stop);
    let _ = ended;
    return Ok(());
}
