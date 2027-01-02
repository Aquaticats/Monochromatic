//! The shared check of the six states,
//! run against the real picker server program in its own compositor.

/// A compositor that hosts only a program which waits.
/// What:
///     `RunningServer` holds the headless compositor,
///     its folders and its session.
/// Why:
///     Every state starts its own server beside this one compositor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunningServer } from './running_server.ts';
/// ```
use crate::running_server::RunningServer;
/// The server program's path.
/// What:
///     `SERVER_PROGRAM` is the binary Cargo built from the code under test.
/// Why:
///     The check starts the real program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const SERVER_PROGRAM = import.meta.env.CARGO_BIN_EXE;
/// ```
use crate::running_server::SERVER_PROGRAM;
/// The check of the six states a server must always take connections in.
/// What:
///     `a_server_always_takes_connections` and its records of what it is told.
/// Why:
///     Every server's test runs the same six states through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aServerAlwaysTakesConnections } from '@monochromatic-dev/a-server-always-takes-connections';
/// ```
use a_server_always_takes_connections::{
    ServerAnswer,
    ServerConnection,
    ServerUnderCheck,
    a_server_always_takes_connections,
};
/// The server program's file name.
/// What:
///     A fixed text of the shared crate.
/// Why:
///     The socket's address is made from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM_NAME } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::SERVER_PROGRAM_NAME;
/// The server's answers.
/// What:
///     `Answer` of the shared module of names and fields.
/// Why:
///     The ending request is answered with the other-build refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Answer } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Answer;
/// A request.
/// What:
///     `Request` of the shared module.
/// Why:
///     A new client's first words are one,
///     and the ending request is one of another build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Request } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Request;
/// Read one message.
/// What:
///     `read_message` of the message format.
/// Why:
///     The ending request's answer arrives as a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage } from '@monochromatic-dev/browser-selector/messages';
/// ```
use connection_between_a_client_and_its_server::messages::read_message;
/// Write one message.
/// What:
///     `write_message` of the message format.
/// Why:
///     Requests are written with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from '@monochromatic-dev/browser-selector/messages';
/// ```
use connection_between_a_client_and_its_server::messages::write_message;
/// Hash the program name and runtime folder.
/// What:
///     `Digest` gives `Sha256` its `digest` method.
/// Why:
///     The abstract address the server binds is a hash of both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::Digest;
/// A borrowed value of any type.
/// What:
///     `Any` is the trait of a value whose type the check does not know.
/// Why:
///     The check holds the connections that keep work stuck until the state ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // unknown
/// ```
use std::any::Any;
/// Input and output failures.
/// What:
///     `io` is the module whose `Result` carries a read or write failure.
/// Why:
///     Connecting and writing can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// Reading and writing bytes.
/// What:
///     `Read` and `Write` are the standard traits for both directions.
/// Why:
///     A connection's word is one byte,
///     and a request is a run of bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable, Writable } from 'node:stream';
/// ```
use std::io::Write;
/// Build an abstract socket address on Linux.
/// What:
///     `SocketAddrExt` adds `from_abstract_name`.
/// Why:
///     The picker server's Linux address is an abstract name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In Node an abstract name is a path that starts with a zero byte: `\0name`.
/// ```
use std::os::linux::net::SocketAddrExt;
/// Holds bytes of paths that need not be UTF-8.
/// What:
///     `OsStrExt` gives a path's bytes.
/// Why:
///     The address folds the runtime folder in as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buffer } from 'node:buffer';
/// ```
use std::os::unix::ffi::OsStrExt;
/// One end of a connection.
/// What:
///     `UnixStream` connects to the server and reads its answer.
/// Why:
///     A client of the server's own protocol is played over one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection } from 'node:net';
/// ```
use std::os::unix::net::{
    SocketAddr,
    UnixStream,
};
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The runtime folder is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A started process description.
/// What:
///     `Command` describes the real server program before the check starts it.
/// Why:
///     The check starts a fresh program for each state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'node:child_process';
/// ```
use std::process::Command;
/// Say where output goes.
/// What:
///     `Stdio` chooses the program's input and output.
/// Why:
///     The server reads no input and writes its lines to the test's standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StdioOptions } from 'node:child_process';
/// ```
use std::process::Stdio;
/// A shared value.
/// What:
///     `Arc` and `Mutex` share the one connection that later asks the server to end.
/// Why:
///     The check's two steps are separate closures that must reach the same connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a shared object both callbacks hold.
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     The ending request bounds its read and write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     How many conversations the server runs at once with the open-file limit this test gives it.
///     Its siblings are the limit and the server's own share of descriptors.
/// Why:
///     The server counts `(limit - 64) / 2` conversations:
///     `src/picker_server_conversations.rs:230-249`,
///     where 64 is the server's own share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONVERSATIONS_AT_ONCE = (NOFILE_LIMIT - 64) / 2;
/// ```
const CONVERSATIONS_AT_ONCE: usize = 4;
/// What:
///     The soft open-file limit the test gives the server:
///     its own 64 descriptors and two for each of the four conversations.
/// Why:
///     The real server sizes its capacity from this limit,
///     and a small count keeps the six states quick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOFILE_LIMIT = 64 + 2 * CONVERSATIONS_AT_ONCE;
/// ```
const NOFILE_LIMIT: usize = 64 + 2 * CONVERSATIONS_AT_ONCE;
/// What:
///     The abstract socket name the server binds for the runtime folder.
/// Why:
///     The check connects to it as a client that reads the server's own word.
///     The formula is `package/connection-between-a-client-and-its-server/core-rust/src/connection_address_on_unix.rs:112-149`
///     and `:60`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function abstractName(runtime: string): string {
///   const hash = createHash('sha256').update(`${PROGRAM}\0${runtime}`).digest('hex');
///   return `monochromatic-${hash}`;
/// }
/// ```
fn abstract_name(runtime: &Path) -> String {
    let mut hasher = sha2::Sha256::new();
    hasher.update(SERVER_PROGRAM_NAME.as_bytes());
    hasher.update([0]);
    hasher.update(runtime.as_os_str().as_bytes());
    let digest = hasher.finalize();
    let mut name = String::from("monochromatic-");
    for byte in digest {
        name.push_str(&format!("{byte:02x}"));
    }
    return name;
}

/// What:
///     One connection to the server at the abstract name.
/// Why:
///     The check reads the first bytes the server sends before it reads a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectRaw(name: string): UnixStream {
///   return createConnection(`\0${name}`);
/// }
/// ```
fn connect_raw(name: &str) -> io::Result<UnixStream> {
    let address = SocketAddr::from_abstract_name(name.as_bytes())?;
    return UnixStream::connect_addr(&address);
}

/// What:
///     One connection to the server at the abstract name,
///     trying again until `deadline` while the server has not bound its socket.
/// Why:
///     A state's setup begins right after the server starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectBefore(name: string, deadline: number): UnixStream {
///   while (Date.now() < deadline) {
///     try { return connectRaw(name); } catch { sleep(10); }
///   }
///   throw new Error('no connection');
/// }
/// ```
fn connect_before(
    name: &str,
    deadline: Instant,
) -> io::Result<UnixStream> {
    loop {
        match connect_raw(name) {
            Ok(stream) => return Ok(stream),
            Err(error) => {
                let now = Instant::now();
                if now >= deadline {
                    return Err(error);
                }
                std::thread::sleep((deadline - now).min(Duration::from_millis(10)));
            }
        }
    }
}

/// What:
///     Runs the shared six-state check against the real server program.
///     `#[test]` marks a test.
/// Why:
///     Every state starts a fresh server,
///     and each must answer a new client with a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the server answers a new client in every state', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn the_picker_server_answers_a_new_client_in_every_state() {
    let mut hosting = RunningServerAndCompositor::start("server-states");
    let display = hosting.running.display();
    let home = hosting.running.folder.home();
    let runtime = hosting.running.runtime.clone();
    let session = hosting.running.session_bus();
    let name = abstract_name(&runtime);
    let first_request = hosting
        .running
        .request(&home, &["https://example.test/state"]);
    let mut first_words: Vec<u8> = Vec::new();
    write_message(&mut first_words, &first_request.to_fields()).expect("encode a request");
    let ending_request = Request {
        build_id: b"another build".to_vec(),
        desktop_session: first_request.desktop_session.clone(),
        focus_permission: first_request.focus_permission.clone(),
        current_folder: first_request.current_folder.clone(),
        arguments: first_request.arguments.clone(),
    };
    let start_runtime = runtime.clone();
    let start_home = home.clone();
    let start_display = display.clone();
    let start_session = session.clone();
    let start = move || -> Command {
        let mut command = Command::new("/bin/sh");
        command
            .args([
                "-c",
                &format!("ulimit -n {NOFILE_LIMIT}; exec \"$0\" --idle-seconds 0"),
                SERVER_PROGRAM,
            ])
            .env_clear()
            .env("PATH", std::env::var_os("PATH").expect("PATH is set"))
            .env("HOME", &start_home)
            .env("XDG_RUNTIME_DIR", &start_runtime)
            .env("WAYLAND_DISPLAY", &start_display)
            .env("DBUS_SESSION_BUS_ADDRESS", &start_session)
            .env("XDG_DATA_DIRS", start_home.join("no-system-data"))
            .env("LANG", "C.UTF-8")
            .env("NO_COLOR", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit());
        return command;
    };
    let connect_name = name.clone();
    let connect = move |_time_left: Duration| -> io::Result<Box<dyn ServerConnection>> {
        let stream = connect_raw(&connect_name)?;
        return Ok(Box::new(stream) as Box<dyn ServerConnection>);
    };
    let said_something = |connection: &mut dyn ServerConnection| -> ServerAnswer {
        let mut word: [u8; 1] = [0; 1];
        return match connection.read(&mut word) {
            Ok(0) => ServerAnswer::ClosedWithoutWord,
            Ok(_) => ServerAnswer::SaidSomething,
            Err(error)
                if error.kind() == io::ErrorKind::ConnectionReset
                    || error.kind() == io::ErrorKind::BrokenPipe =>
            {
                ServerAnswer::ClosedWithoutWord
            }
            Err(_) => ServerAnswer::SaidNothing,
        };
    };
    let waiting_for_end: Arc<Mutex<Option<UnixStream>>> = Arc::new(Mutex::new(None));
    let stick_name = name.clone();
    let stick_words = first_words.clone();
    let stick_waiting = Arc::clone(&waiting_for_end);
    let make_work_stick = move |time_left: Duration| -> io::Result<Box<dyn Any>> {
        let deadline = Instant::now() + time_left;
        let mut held: Vec<UnixStream> = Vec::new();
        for index in 0..CONVERSATIONS_AT_ONCE {
            let mut stream = connect_before(&stick_name, deadline)?;
            if index + 1 == CONVERSATIONS_AT_ONCE {
                // One client stays silent and speaks its ending request once work is stuck.
                let later = stream.try_clone()?;
                *stick_waiting.lock().expect("hold the silent client") = Some(later);
            } else {
                stream.write_all(&stick_words)?;
            }
            held.push(stream);
        }
        return Ok(Box::new(held) as Box<dyn Any>);
    };
    let end_waiting = Arc::clone(&waiting_for_end);
    let ask_to_end = move |time_left: Duration| -> io::Result<()> {
        let mut stream = end_waiting
            .lock()
            .expect("hold the silent client")
            .take()
            .ok_or_else(|| {
                return io::Error::new(
                    io::ErrorKind::NotFound,
                    "no silent client waited to ask the server to end",
                );
            })?;
        stream.set_read_timeout(Some(time_left))?;
        stream.set_write_timeout(Some(time_left))?;
        let _greeting = read_message(&mut stream)?;
        write_message(&mut stream, &ending_request.to_fields())?;
        let answer_fields = read_message(&mut stream)?.ok_or_else(|| {
            return io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the server said nothing to the ending request",
            );
        })?;
        let answer = Answer::from_fields(answer_fields)?;
        if answer != Answer::OtherVersion {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the server did not answer the other-build request",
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
        serves_at_once: CONVERSATIONS_AT_ONCE,
        bound: None,
    };
    let outcome = a_server_always_takes_connections(server);
    outcome.expect("the picker server always takes connections");
    hosting.end();
}

/// A running compositor and its folders.
/// What:
///     `RunningServerAndCompositor` keeps the compositor alive through all six states.
/// Why:
///     Each fresh server needs the same Wayland display and session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Hosting { running: RunningServer; }
/// ```
struct RunningServerAndCompositor {
    /// The compositor that hosts no server,
    /// with the test's folders.
    running: RunningServer,
}

impl RunningServerAndCompositor {
    /// Starts the compositor that waits while the check starts its servers.
    fn start(name: &str) -> RunningServerAndCompositor {
        let running = crate::running_server::start_without_a_server(name);
        std::fs::create_dir_all(running.folder.path.join("no-system-data"))
            .expect("make the empty data folder");
        return RunningServerAndCompositor {
            running,
        };
    }

    /// Lets the compositor and its folders end.
    fn end(self) {
        let _ = self.running.session.wait_for_end();
    }
}
