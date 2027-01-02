//! The real server,
//! running inside the headless nested compositor,
//! and the client's side of its conversations,
//! played by the test.

use crate::fixtures;
/// The fixtures' record.
/// What:
///     `Fixtures` names the fixture programs.
/// Why:
///     The tests compare with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Fixtures } from './fixtures.ts';
/// ```
use crate::fixtures::Fixtures;
/// The identity of this build.
/// What:
///     `BUILD_ID` of the package's library.
/// Why:
///     A request of this build carries it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BUILD_ID } from '@monochromatic-dev/browser-selector/identity-of-this-build';
/// ```
use browser_selector::identity_of_this_build::BUILD_ID;
/// The argument that makes the server program the picker on its own.
/// What:
///     A fixed text of the crate the client and the server share.
/// Why:
///     Two ways of starting run the picker without a server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PICKER_ON_ITS_OWN_ARGUMENT } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::PICKER_ON_ITS_OWN_ARGUMENT;
/// The fixtures of a test's home,
/// from the file beside this one.
/// What:
///     `crate::` starts a path at this test program's own top.
/// Why:
///     Every server starts in a disposable home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixtures from './fixtures.ts';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::SERVER_PROGRAM_NAME;
/// The server's answers.
/// What:
///     `Answer` of the shared module of names and fields.
/// Why:
///     The tests assert on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Answer;
/// Whether a client waits for a program.
/// What:
///     `HowToStart` of the shared module.
/// Why:
///     The test starts the program as told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HowToStart } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::HowToStart;
/// The client's reports.
/// What:
///     `Report` of the shared module.
/// Why:
///     The test sends them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Report } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Report;
/// A request.
/// What:
///     `Request` of the shared module.
/// Why:
///     The test builds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Request;
/// The connection between the client and the server.
/// What:
///     `browser_selector::` is this package's library,
///     the code the server itself uses.
/// Why:
///     The test connects as a client does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as connection from '@monochromatic-dev/browser-selector/connection';
/// ```
use connection_between_a_client_and_its_server::connection;
/// One end of a conversation.
/// What:
///     `Connection` of the library.
/// Why:
///     Each request has one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection } from '@monochromatic-dev/browser-selector/connection';
/// ```
use connection_between_a_client_and_its_server::connection::Connection;
/// Read one message.
/// What:
///     `read_message` of the message format.
/// Why:
///     Answers arrive as messages.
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
///     Requests and reports are written with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from '@monochromatic-dev/browser-selector/messages';
/// ```
use connection_between_a_client_and_its_server::messages::write_message;
/// The words that make `strace` record a program's file calls.
/// What:
///     `strace_options` of the hidden KWin session's crate returns the arguments of `strace` that follow
///     forks and children,
/// record the calls about files and write them to one record file.
/// Why:
///     The test reads which thread of the server opened the font files from that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { straceOptions } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::files_and_programs_opened::strace_options;
/// The crate that starts a program in the nested compositor for a test.
/// What:
///     `use ... as headless;` brings the whole crate in under a shorter name.
/// Why:
///     It gives the program a home,
///     a runtime folder and a session bus of its own,
///     and ends both with the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as headless from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;
/// Text of the operating system,
/// borrowed.
/// What:
///     `OsStr` is text which need not be valid Unicode.
/// Why:
///     Environment values are passed as it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsStr;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is the owned form.
/// Why:
///     A "start" answer holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     Folders are only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns.
/// Why:
///     The runtime folder is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;
/// A started process.
/// What:
///     `Command` describes a process before it starts.
/// Why:
///     The test starts what the client would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     No wait of a test is without a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;
/// A moment on a clock that only goes forward.
/// What:
///     `Instant` is such a moment.
/// Why:
///     A wait for a program counts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;

/// What:
///     The server program this test run built.
///     `env!("CARGO_BIN_EXE_...")` is its path,
///     written into the test while it is built;
///     the `!` marks a macro,
///     code that writes code.
/// Why:
///     The tests run the program of the code they test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_PROGRAM = import.meta.env.CARGO_BIN_EXE;
/// ```
pub const SERVER_PROGRAM: &str = env!("CARGO_BIN_EXE_monochromatic-browser-selector-server");

/// How long one answer or one started program may take.
/// A whole test takes a few seconds on a loaded workstation,
/// so a minute fails a test that is stuck and no other.
const ANSWER_LIMIT: Duration = Duration::from_secs(60);

/// What:
///     A process that stands still until this value is dropped.
/// Why:
///     A test that fails while the process stands still must let it go on,
///     or its cleanup would wait for a process that cannot end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StoppedProcess implements Disposable { [Symbol.dispose]() { process.kill(this.number, 'SIGCONT'); } }
/// ```
struct StoppedProcess {
    /// The number of the process.
    number: libc::pid_t,
}

impl StoppedProcess {
    /// Stops the process and returns once each of its threads stands still.
    fn stop(number: libc::pid_t) -> StoppedProcess {
        // SAFETY: `kill` only sends a signal to the server this test started.
        let sent = unsafe { libc::kill(number, libc::SIGSTOP) };
        assert_eq!(sent, 0, "stop the server {number}");
        let stopped = StoppedProcess {
            number,
        };
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !stopped.every_thread_stands_still() {
            assert!(
                std::time::Instant::now() < deadline,
                "the server {number} did not stop"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        return stopped;
    }

    /// Whether the kernel shows each thread of the process as stopped.
    fn every_thread_stands_still(&self) -> bool {
        return std::fs::read_dir(format!("/proc/{}/task", self.number))
            .expect("list the server's threads")
            .all(|entry| {
                let status = entry
                    .expect("read one thread's entry")
                    .path()
                    .join("status");
                // A thread that ended meanwhile has no file left and runs no more.
                return std::fs::read_to_string(status)
                    .map_or(true, |text| return text.contains("\nState:\tT"));
            });
    }
}

impl Drop for StoppedProcess {
    fn drop(&mut self) {
        // SAFETY: `kill` only sends a signal to the server this test started.
        let _sent = unsafe { libc::kill(self.number, libc::SIGCONT) };
    }
}

/// What:
///     One server in its compositor,
///     with the folders of its test.
///     The fields are dropped in the order they are written,
///     so the compositor ends before its folders are removed.
/// Why:
///     A test leaves nothing behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunningServer = { session: Session; folder: TestFolder; fixtures: Fixtures; runtime: string };
/// ```
pub struct RunningServer {
    /// The compositor and the server inside it.
    pub session: headless::Session,
    /// The test's folders.
    pub folder: headless::TestFolder,
    /// The fixture browsers in its home.
    pub fixtures: Fixtures,
    /// The server's runtime folder.
    pub runtime: PathBuf,
}

/// What:
///     Starts a server with `--idle-seconds` in a new headless compositor whose accessibility tree can be read.
/// Why:
///     Each test has its own server,
///     runtime folder and home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(name: string, idleSeconds: number): RunningServer;
/// ```
pub fn start(
    name: &str,
    idle_seconds: u64,
) -> RunningServer {
    let idle = idle_seconds.to_string();
    return start_hosting(
        name,
        "exec \"$PICKER_SERVER\" --idle-seconds \"$IDLE_SECONDS\"",
        &idle,
        "",
        |_| {},
    );
}

/// What:
///     As `start`,
///     with `prepare` making files in the test's home before the server starts.
/// Why:
///     A fixture changed before the start is in the first list the server reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWithPreparedHome(name: string, idleSeconds: number, prepare: (home: string) => void): RunningServer;
/// ```
pub fn start_with_prepared_home(
    name: &str,
    idle_seconds: u64,
    prepare: impl FnOnce(&Path),
) -> RunningServer {
    let idle = idle_seconds.to_string();
    return start_hosting(
        name,
        "exec \"$PICKER_SERVER\" --idle-seconds \"$IDLE_SECONDS\"",
        &idle,
        "",
        prepare,
    );
}

/// What:
///     Starts a server under `strace`,
///     which records every call about a file in a file of the test's folder.
/// Why:
///     A test reads from that record which thread of the server opened the font configuration and font files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWithRecordedCalls(name: string, idleSeconds: number): RunningServer;
/// ```
pub fn start_with_recorded_calls(
    name: &str,
    idle_seconds: u64,
) -> RunningServer {
    // What:     `idle` is the idle time as text for the shell; `record` is where `strace` writes its record.
    // Why:      The script passes the record's path in `$ARGUMENT`, which `start_hosting` puts in the program's
    //           environment, and the server's idle time in `$IDLE_SECONDS`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const idle = String(idleSeconds);
    // const record = join(env.CARGO_TARGET_TMPDIR, `${name}-${process.pid}`, 'server-calls.strace');
    // ```
    let idle = idle_seconds.to_string();
    let record = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("{name}-{}", std::process::id()))
        .join("server-calls.strace");
    // What:     `strace_options(Path::new("\"$ARGUMENT\""))` builds the tracer's arguments with the quoted
    //           shell variable as the record's path, and `.to_str()` views each one as text for the script.
    //           `--daemonize` is left out so that `strace` stays the compositor's hosted program and the
    //           server remains its child.
    // Why:      The record's path reaches the shell as a variable of its own, so no space or mark of the path
    //           changes the shell's words; a daemonized tracer leaves the compositor and ends the session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = straceOptions('"$ARGUMENT"').filter((word) => word !== '--daemonize').map((word) => word.toString());
    // ```
    let mut words: Vec<String> = Vec::new();
    for word in strace_options(Path::new("\"$ARGUMENT\"")) {
        if word == "--daemonize" {
            continue;
        }
        words.push(word.to_str().expect("a UTF-8 strace option").to_owned());
    }
    // What:     `format!` builds the line the shell runs: `exec strace` with the recorded options becomes the
    //           server program, which keeps the script's process number and the server's own.
    // Why:      `start_hosting` writes the line into the script that the compositor hosts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastLine = `exec strace ${words.join(' ')} "$PICKER_SERVER" --idle-seconds "$IDLE_SECONDS"`;
    // ```
    let last_line = format!(
        "exec strace {} \"$PICKER_SERVER\" --idle-seconds \"$IDLE_SECONDS\"",
        words.join(" ")
    );
    // `&last_line` lends the text; `record.to_str().expect(...)` views the path as text for the environment.
    return start_hosting(
        name,
        &last_line,
        &idle,
        record.to_str().expect("a UTF-8 record path"),
        |_| {},
    );
}

/// What:
///     Starts a server under `strace`,
///     which waits `delay` before each `statx` of the named page,
///     so a test can open that page and see what a look at a slow disk holds up.
///     The page is named in the server's home,
///     and `delay` is given in microseconds to `strace`.
/// Why:
///     A mount that stops answering holds a `statx` for good;
///     a test cannot make such a mount in every run,
///     but it can make one call wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startDelayingTheLookAtAFile(name: string, idleSeconds: number, fileName: string, delay: Duration): RunningServer;
/// ```
pub fn start_delaying_the_look_at_a_file(
    name: &str,
    idle_seconds: u64,
    file_name: &str,
    delay: Duration,
) -> RunningServer {
    // What:     `PathBuf::from(env!("CARGO_TARGET_TMPDIR"))` is the folder Cargo gives tests; the name and process
    //           number are the ones `TestFolder::new` will use, and `home` is the program's home folder under it.
    // Why:      `strace` receives the page's full path before the folder is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const page = join(env.CARGO_TARGET_TMPDIR, `${name}-${process.pid}`, 'home', fileName);
    // ```
    let page = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("{name}-{}", std::process::id()))
        .join("home")
        .join(file_name);
    // What:     `.as_micros()` is the delay as whole microseconds, the unit `strace` uses without a suffix.
    // Why:      `strace` is given a number it reads as microseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delayMicroseconds = delay * 1000;
    // ```
    let delay_microseconds = delay.as_micros();
    let idle = idle_seconds.to_string();
    // What:     `format!` builds the shell line: `strace` follows forks, traces only calls on the page's path
    //           in `$ARGUMENT`, delays `statx` there, and then becomes the server.
    // Why:      Only a call on that page waits, so a web link stays fast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastLine = `exec strace --follow-forks --trace-path="$ARGUMENT"
    //   --inject=statx:delay_enter=${delayMicroseconds} "$PICKER_SERVER" --idle-seconds "$IDLE_SECONDS"`;
    // ```
    let last_line = format!(
        "exec strace --follow-forks --trace-path=\"$ARGUMENT\" \
         --inject=statx:delay_enter={delay_microseconds} \"$PICKER_SERVER\" --idle-seconds \"$IDLE_SECONDS\""
    );
    return start_hosting(
        name,
        &last_line,
        &idle,
        page.to_str().expect("a UTF-8 page path"),
        |_| {},
    );
}

/// What:
///     Starts a compositor hosting the picker that runs on its own,
///     with one argument,
///     as a desktop starts it.
/// Why:
///     It shares its window and its opening with the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startThePickerOnItsOwn(name: string, argument: string): RunningServer;
/// ```
pub fn start_the_picker_on_its_own(
    name: &str,
    argument: &str,
) -> RunningServer {
    return start_hosting(
        name,
        "exec \"$PICKER_SERVER\" \"$ON_ITS_OWN\" \"$ARGUMENT\"",
        "0",
        argument,
        |_| {},
    );
}

/// What:
///     As `start_the_picker_on_its_own`,
///     with a page of the argument's name written into the home before the picker starts.
/// Why:
///     The picker reads the file when it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startThePickerOnItsOwnWithAPage(name: string, fileName: string): RunningServer;
/// ```
pub fn start_the_picker_on_its_own_with_a_page(
    name: &str,
    file_name: &str,
) -> RunningServer {
    // The script writes the page in its own current folder, the home, and then becomes the picker.
    return start_hosting(
        name,
        "printf '<title>Fixture</title>' > \"$ARGUMENT\" && exec \"$PICKER_SERVER\" \"$ON_ITS_OWN\" \"$ARGUMENT\"",
        "0",
        file_name,
        |_| {},
    );
}

/// What:
///     Starts a compositor that hosts a program which only waits,
///     for a test that starts the server itself.
/// Why:
///     That server is not ended by the compositor's own end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWithoutAServer(name: string): RunningServer;
/// ```
pub fn start_without_a_server(name: &str) -> RunningServer {
    // `sleep` outlives every test; the compositor ends it when it leaves.
    return start_hosting(name, "exec sleep 600", "0", "", |_| {});
}

/// What:
///     Starts a compositor whose hosted script ends in `last_line`.
///     `&str` is text lent to read.
/// Why:
///     Both ways of starting differ in that line only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startHosting(name: string, lastLine: string, idleSeconds: string, argument: string): RunningServer;
/// ```
fn start_hosting(
    name: &str,
    last_line: &str,
    idle: &str,
    argument: &str,
    prepare: impl FnOnce(&Path),
) -> RunningServer {
    // What:     `TestFolder::new` makes the test's folders under the folder Cargo gives a test for its files.
    // Why:      The home and the runtime folder are the test's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = new TestFolder(import.meta.env.CARGO_TARGET_TMPDIR, name);
    // ```
    let folder = headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), name);
    // `&folder.home()` lends the home's path.
    let fixtures = fixtures::make(&folder.home());
    prepare(&folder.home());
    // What:     A script that starts the compositor with `--accessibility` added.
    // Why:      The window's texts are read from the accessibility tree, and the crate that starts the compositor
    //           takes a compositor of the test's choosing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeProgram(wrapper, `#!/bin/sh\nexec '${compositor}' --accessibility "$@"\n`);
    // ```
    let compositor = folder.path.join("compositor-with-accessibility");
    fixtures::write_program(
        &compositor,
        &format!(
            "#!/bin/sh\nexec '{}' --accessibility \"$@\"\n",
            headless::compositor_of_this_checkout().display()
        ),
    );
    // What:     The program the compositor hosts: a script that records its runtime folder, hides this machine's
    //           desktop entries and becomes the server (`exec`), so the server's exit status is the session's.
    // Why:      The test needs the runtime folder to find the socket, and no browser of this machine may show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeProgram(program, '#!/bin/sh ...');
    // ```
    let program = folder.path.join("picker-server-with-its-environment");
    fixtures::write_program(
        &program,
        &format!(
            "#!/bin/sh\n\
             printf '%s' \"$AT_SPI_BUS_ADDRESS\" > \"$RUNTIME_RECORD.accessibility\"\n\
             printf '%s' \"$DBUS_SESSION_BUS_ADDRESS\" > \"$RUNTIME_RECORD.session\"\n\
             printf '%s' \"$XDG_RUNTIME_DIR\" > \"$RUNTIME_RECORD.writing\" && mv \"$RUNTIME_RECORD.writing\" \"$RUNTIME_RECORD\"\n\
             export XDG_DATA_DIRS=\"$NO_SYSTEM_DATA\"\n\
             printf '%s' \"$$\" > \"$RUNTIME_RECORD.process\"\n\
             {last_line}\n"
        ),
    );
    let runtime_record = folder.path.join("runtime-folder");
    let no_system_data = folder.path.join("no-system-data");
    // What:     `start_with_compositor` starts the compositor and the program with these variables added.
    //           `.to_str().expect(...)` views the path as UTF-8 text.
    // Why:      The script reads them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const session = startWithCompositor(compositor, folder, program, environment);
    // ```
    let mut session = headless::start_with_compositor(
        &compositor,
        &folder,
        program.to_str().expect("a UTF-8 path"),
        &[
            ("PICKER_SERVER", OsStr::new(SERVER_PROGRAM)),
            ("IDLE_SECONDS", OsStr::new(idle)),
            ("RUNTIME_RECORD", runtime_record.as_os_str()),
            ("NO_SYSTEM_DATA", no_system_data.as_os_str()),
            ("ON_ITS_OWN", OsStr::new(PICKER_ON_ITS_OWN_ARGUMENT)),
            ("ARGUMENT", OsStr::new(argument)),
        ],
    );
    // `|_| ...` is an arrow function that ignores its parameter.
    session.wait_until("the server's runtime folder", |_| {
        return runtime_record.is_file();
    });
    let runtime =
        PathBuf::from(std::fs::read_to_string(&runtime_record).expect("read the runtime folder"));
    return RunningServer {
        session,
        folder,
        fixtures,
        runtime,
    };
}

/// What:
///     Reads one answer,
///     or nothing (`None`) when the server has closed the connection.
/// Why:
///     Every test reads answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answer(connection: Connection): Answer | undefined;
/// ```
pub fn answer(connection: &mut Connection) -> Option<Answer> {
    // What:     `.expect(...)` takes the value out of a `Result` or fails the test; `?` then leaves with "nothing"
    //           when there was no message.
    // Why:      A read that takes longer than the limit is a failed test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = readMessage(connection); if (fields === undefined) return undefined;
    // ```
    let fields = read_message(connection).expect("read an answer in time")?;
    return Some(Answer::from_fields(fields).expect("an answer of this format"));
}

/// Sends the client's report.
pub fn report(
    connection: &mut Connection,
    report: &Report,
) {
    write_message(connection, &report.to_fields()).expect("send a report");
}

/// The steps a test takes on a running server.
impl RunningServer {
    /// What:
    ///     Connects to the server,
    ///     waiting until it listens.
    /// Why:
    ///     The server binds its socket a moment after it starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// connect(): Connection
    /// ```
    pub fn connect(&mut self) -> Connection {
        // What:     The address of this server, from the shared function of the runtime folder.
        // Why:      The test finds the server the way a client does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const address = addressForRuntimeFolder(this.runtime);
        // ```
        let address =
            connection::address_for(SERVER_PROGRAM_NAME, &self.runtime).expect("an address");
        // What:     `let mut found = None;` holds the connection once the closure made it; `match` on the
        //           `Result` of each try.
        // Why:      The wait repeats the try.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let found; waitUntil(() => (found = tryConnect(address)) !== undefined);
        // ```
        let mut found = None;
        self.session
            .wait_until("a connection to the server", |_| match connection::connect(
                &address,
                std::time::Duration::from_secs(10),
            ) {
                Ok(connected) => {
                    found = Some(connected);
                    return true;
                }
                Err(_) => return false,
            });
        let connected = found.expect("the wait ended with a connection");
        connected
            .set_read_limit(ANSWER_LIMIT)
            .expect("limit each read");
        return connected;
    }

    /// What:
    ///     How many open files and how many threads the hosted program has,
    ///     as the kernel lists them.
    ///     The script that started it recorded its process number,
    ///     which `exec` keeps.
    /// Why:
    ///     A server runs for hours;
    ///     what each request leaves behind adds up.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openFilesAndThreads(): [number, number]
    /// ```
    /// What:
    ///     The address of the compositor's private accessibility bus,
    ///     as the hosted script recorded it.
    /// Why:
    ///     A server the test's client starts puts its window's texts there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// accessibilityBus(): string
    /// ```
    pub fn accessibility_bus(&self) -> OsString {
        let record = format!(
            "{}/runtime-folder.accessibility",
            self.folder.path.display()
        );
        return std::fs::read_to_string(record)
            .expect("read the accessibility bus's address")
            .into();
    }

    /// What:
    ///     The address of the compositor's private session bus,
    ///     as the hosted script recorded it.
    /// Why:
    ///     A window's accessibility and its color scheme are reached through a session bus.
    ///     This one belongs to the test's compositor alone,
    ///     and its socket stands in a folder inside the runtime folder,
    ///     so no program takes it for the bus of a session with a service manager.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sessionBus(): string
    /// ```
    pub fn session_bus(&self) -> OsString {
        let record = format!("{}/runtime-folder.session", self.folder.path.display());
        return std::fs::read_to_string(record)
            .expect("read the session bus's address")
            .into();
    }

    /// What:
    ///     What the hosted server wrote to its standard output and error so far.
    ///     `String` is owned UTF-8 text;
    ///     `read_to_string(...).unwrap_or_default()` reads the file or answers empty.
    /// Why:
    ///     The server logs each reading of the browser list and why it cannot follow it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// serverLog(): string
    /// ```
    pub fn server_log(&self) -> String {
        let path = self.folder.path.join("program.log");
        return std::fs::read_to_string(path).unwrap_or_default();
    }

    /// What:
    ///     The number of the process that listens on the session's socket,
    ///     or nothing when none does.
    /// Why:
    ///     The recorded calls name the server's main thread by this number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// listeningServer(): number | undefined
    /// ```
    pub fn listening_server(&self) -> Option<u32> {
        // `address_for_runtime_folder` names the socket; `connect` answers a connection or an error.
        let address =
            connection::address_for(SERVER_PROGRAM_NAME, &self.runtime).expect("an address");
        let connected = connection::connect(&address, std::time::Duration::from_secs(10)).ok()?;
        // `process_of_the_other_end` reads the server's process number from the connected socket.
        let process = connected.process_of_the_other_end().ok()?;
        // `u32::try_from` turns the signed process number into an unsigned one.
        return u32::try_from(process).ok();
    }

    /// What:
    ///     Where `start_with_recorded_calls` made `strace` write the server's file calls.
    /// Why:
    ///     The font-thread test reads the record from this path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// callRecord(): string
    /// ```
    pub fn call_record(&self) -> PathBuf {
        return self.folder.path.join("server-calls.strace");
    }

    /// What:
    ///     Runs `change` while the server stands still,
    ///     and lets the server go on afterwards.
    /// Why:
    ///     The server takes changes with half a second between them as separate bursts,
    ///     and a slow disk can put that long between two writes of one burst.
    ///     A server that stood still finds all of them waiting at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changeWhileStopped(change: () => void): void // process.kill(server, 'SIGSTOP'); change(); process.kill(server, 'SIGCONT')
    /// ```
    pub fn change_while_stopped(
        &self,
        change: impl FnOnce(),
    ) {
        let record = format!("{}/runtime-folder.process", self.folder.path.display());
        let number: libc::pid_t = std::fs::read_to_string(record)
            .expect("read the process number")
            .trim()
            .parse()
            .expect("the process number is a number");
        let stopped = StoppedProcess::stop(number);
        change();
        drop(stopped);
    }

    pub fn open_files_and_threads(&self) -> (usize, usize) {
        let record = format!("{}/runtime-folder.process", self.folder.path.display());
        let process = std::fs::read_to_string(record).expect("read the process number");
        // What:     `read_dir(...).count()` counts the entries of a folder; `/proc/<number>/fd` has one for each
        //           open file and `/proc/<number>/task` one for each thread.
        // Why:      These are the two things a request could leave open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [readdirSync(`/proc/${process}/fd`).length, readdirSync(`/proc/${process}/task`).length];
        // ```
        let count = |folder: &str| {
            return std::fs::read_dir(format!("/proc/{process}/{folder}"))
                .expect("list the program's open files and threads")
                .count();
        };
        return (count("fd"), count("task"));
    }

    /// What:
    ///     How many inotify watches the hosted server holds,
    ///     counted from the `inotify wd:` lines of its descriptors' `/proc/<process>/fdinfo` files.
    /// Why:
    ///     The server follows folders with inotify,
    ///     and a folder appearing in the home folder must add none of them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// inotifyWatches(): number // read /proc/<process>/fdinfo/*
    /// ```
    pub fn inotify_watches(&self) -> usize {
        let record = format!("{}/runtime-folder.process", self.folder.path.display());
        let process = std::fs::read_to_string(record).expect("read the process number");
        // `0usize` is the whole number the count starts at, one that cannot be negative.
        let mut total: usize = 0;
        // `read_dir` lists one fdinfo file for each open file descriptor the server holds.
        let entries = std::fs::read_dir(format!("/proc/{process}/fdinfo"))
            .expect("list the server's open descriptors' info");
        for entry in entries {
            let directory_entry = entry.expect("read one descriptor's directory entry");
            // `read_to_string` reads one descriptor's info; a descriptor closed meanwhile is skipped.
            let Ok(text) = std::fs::read_to_string(directory_entry.path()) else {
                continue;
            };
            // `.lines()` walks each line and `.starts_with` keeps the lines that name one inotify watch.
            total += text
                .lines()
                .filter(|line| return line.starts_with("inotify wd:"))
                .count();
        }
        return total;
    }

    /// What:
    ///     The name of the compositor's Wayland socket,
    ///     such as `wayland-1`.
    /// Why:
    ///     A request names its full path,
    ///     and a second program connects to it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// display(): string
    /// ```
    pub fn display(&mut self) -> String {
        // What:     `session.ask("display")` answers `ok wayland-N`; `.strip_prefix("ok ")` cuts the start off.
        // Why:      The compositor is asked once it listens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.session.ask('display').replace(/^ok /, '');
        // ```
        self.session
            .wait_until("the compositor's display", |session| {
                return session.ask("display").starts_with("ok ");
            });
        let answered = self.session.ask("display");
        // `.to_owned()` copies the borrowed part into text the caller keeps.
        return answered
            .strip_prefix("ok ")
            .expect("a display name")
            .to_owned();
    }

    /// What:
    ///     A request of this build from this server's desktop session.
    ///     `&[&str]` lends a list of texts.
    /// Why:
    ///     A test changes only what it is about.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// request(currentFolder: string, args: string[]): Request
    /// ```
    pub fn request(
        &mut self,
        current_folder: &Path,
        arguments: &[&str],
    ) -> Request {
        // The desktop session is the display's socket and the server's home.
        let display = self.display();
        // What:     `.into()` converts to the field's type and `.iter().map(OsString::from).collect()` turns each
        //           argument into operating system text.
        // Why:      These are the fields a client fills.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { buildId: BUILD_ID, desktopSession: join(this.runtime, display), /* ... */ };
        // ```
        return Request {
            build_id: BUILD_ID.into(),
            desktop_session: fixtures::desktop_session(
                &self.runtime.join(&display),
                &self.folder.home(),
            ),
            focus_permission: OsString::new(),
            current_folder: current_folder.into(),
            arguments: arguments.iter().map(OsString::from).collect(),
        };
    }

    /// Connects and sends one request.
    pub fn send(
        &mut self,
        request: &Request,
    ) -> Connection {
        let mut connected = self.connect();
        write_message(&mut connected, &request.to_fields()).expect("send a request");
        return connected;
    }

    /// Connects and asks for a window for one web link,
    /// from the test's home folder.
    pub fn send_link(
        &mut self,
        link: &str,
    ) -> Connection {
        let home = self.folder.home();
        let request = self.request(&home, &[link]);
        return self.send(&request);
    }

    /// What:
    ///     Waits until the compositor lists exactly `count` windows.
    /// Why:
    ///     A window is made and removed when the server gets to it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForWindows(count: number): void
    /// ```
    pub fn wait_for_windows(
        &mut self,
        count: usize,
    ) {
        // What:     The answer reads `ok N ...`; `.split_whitespace().nth(1)` takes the second word.
        // Why:      That word is the count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // waitUntil(() => session.windows().split(/\s+/)[1] === String(count));
        // ```
        let wanted = count.to_string();
        self.session
            .wait_until(&format!("{count} windows"), |session| {
                return session.windows().split_whitespace().nth(1) == Some(wanted.as_str());
            });
    }

    /// What:
    ///     The texts of every window,
    ///     as a screen reader would read them.
    /// Why:
    ///     What a window shows is read here and not from its picture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// texts(): string
    /// ```
    pub fn texts(&self) -> String {
        return decoded_tree(&self.session);
    }

    /// What:
    ///     Waits until some window shows `text`,
    ///     and says what the windows do show when none does in time.
    /// Why:
    ///     A failed wait has to say why.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForText(text: string): void
    /// ```
    pub fn wait_for_text(
        &self,
        text: &str,
    ) {
        self.wait_for_text_within(text, ANSWER_LIMIT);
    }

    /// What:
    ///     As `wait_for_text`,
    ///     but a window that does not show `text` before `limit` fails the test.
    /// Why:
    ///     A test that watches a slow call needs to require an answer within a few seconds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForTextWithin(text: string, limit: Duration): void
    /// ```
    pub fn wait_for_text_within(
        &self,
        text: &str,
        limit: Duration,
    ) {
        let began = Instant::now();
        // What:     `while !...contains(text)` repeats while the text is not there; `!` before a value is "not".
        //           `std::thread::sleep` waits between two looks.
        // Why:      A window shows its texts a moment after it is made.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (!this.texts().includes(text)) { /* check the limit, sleep */ }
        // ```
        while !self.texts().contains(text) {
            assert!(
                began.elapsed() < limit,
                "no window shows {text:?} within {limit:?}; they show:\n{}\n{}",
                self.texts(),
                self.session.logs()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// What:
    ///     Presses one key on the window with the keyboard.
    /// Why:
    ///     Rows are chosen with the arrows and Enter,
    ///     and Escape cancels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// key(name: string): void
    /// ```
    pub fn key(
        &self,
        name: &str,
    ) {
        // `assert!(condition, message)` fails the test with the message when the key was refused.
        let answered = self.session.ask(&format!("key {name}"));
        assert!(answered.starts_with("ok"), "key {name}: {answered}");
    }

    /// What:
    ///     Starts the program a "start" answer names,
    ///     as a client does,
    ///     and waits for it to end.
    /// Why:
    ///     The test then sees what the browser was given.
    ///     Both kinds of program end at once here:
    ///     the fixture browsers only record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startAsAClientWould(how: HowToStart, program: string, args: string[]): void
    /// ```
    pub fn start_as_a_client_would(
        &self,
        how: HowToStart,
        program: &OsString,
        arguments: &[OsString],
    ) {
        // What:     `Command::new(program)` with `.env_clear()` and then only the named variables; `.spawn()`
        //           starts it.
        // Why:      The client's environment is the test's home, with no display and no session bus.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn(program, args, { env: { HOME, PATH, XDG_RUNTIME_DIR, XDG_DATA_DIRS } });
        // ```
        let child = Command::new(program)
            .args(arguments)
            .env_clear()
            .env("HOME", self.folder.home())
            .env("PATH", std::env::var_os("PATH").expect("PATH is set"))
            .env("XDG_RUNTIME_DIR", &self.runtime)
            .env("XDG_DATA_DIRS", self.folder.path.join("no-system-data"))
            .spawn()
            .expect("start the program of the answer");
        // `how` only says whether a client waits; a test waits either way and requires a good end.
        let status = ended_in_time(child);
        assert!(status.success(), "{how:?} {program:?} ended with {status}");
    }

    /// What:
    ///     The address "Alpha Browser" was opened with,
    ///     once it has recorded it.
    /// Why:
    ///     This is what reaches a browser through the desktop's own start,
    ///     which does not wait for the browser.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openedByPlainBrowser(): string
    /// ```
    pub fn opened_by_the_plain_browser(&mut self) -> String {
        let record = self.fixtures.plain_record.clone();
        // What:     `read_link` answers a symbolic link's target; `.is_ok()` is true once the link is there.
        // Why:      The target is the address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // waitUntil(() => existsLink(record)); return readlinkSync(record);
        // ```
        self.session
            .wait_until("the browser's record of its address", |_| {
                return std::fs::read_link(&record).is_ok();
            });
        return std::fs::read_link(&record)
            .expect("read the record")
            .into_os_string()
            .into_string()
            .expect("a UTF-8 address");
    }

    /// What:
    ///     The arguments a fixture browser was started with,
    ///     once it has recorded them.
    /// Why:
    ///     This is what reaches a browser.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startedWith(browser: string): string[]
    /// ```
    pub fn started_with(
        &mut self,
        browser: &Path,
    ) -> Vec<String> {
        // The record stands beside the program, under its name with `.arguments` added.
        let record = PathBuf::from(format!("{}.arguments", browser.display()));
        self.session
            .wait_until("the browser's record of its arguments", |_| {
                return record.is_file();
            });
        let written = std::fs::read_to_string(&record).expect("read the record");
        // What:     Each argument ends with a zero byte: `.split_terminator('\0')` cuts there, and
        //           `.map(str::to_owned).collect()` makes an owned list.
        // Why:      An argument may hold spaces and line ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return written.split('\0').slice(0, -1);
        // ```
        return written.split_terminator('\0').map(str::to_owned).collect();
    }

    /// What:
    ///     Waits for the program to end on its own with success and keeps the folders,
    ///     which a test reads afterwards.
    ///     The pair holds the folders and the fixtures.
    /// Why:
    ///     The picker that runs on its own ends right after a choice,
    ///     before its browser has recorded anything.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForEndKeepingFolders(): [TestFolder, Fixtures]
    /// ```
    pub fn wait_for_end_keeping_folders(self) -> (headless::TestFolder, Fixtures) {
        let Self {
            session,
            folder,
            fixtures,
            ..
        } = self;
        session.wait_for_end();
        return (folder, fixtures);
    }

    /// What:
    ///     Waits for the server to end on its own with success.
    ///     `self` takes the record,
    ///     which cannot be used afterwards.
    /// Why:
    ///     The end of the server is the end of its compositor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForEnd(): string
    /// ```
    pub fn wait_for_end(self) -> String {
        // What:     `let Self { session, folder, .. } = self;` takes the parts out.
        // Why:      The folders are kept until the program has ended and its log was read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { session, folder } = this;
        // ```
        let Self {
            session,
            folder,
            ..
        } = self;
        let log = session.wait_for_end();
        drop(folder);
        return log;
    }
}

/// What:
///     The accessibility tree of the windows with its percent escapes read back into characters.
/// Why:
///     Names are written percent-encoded on the compositor's control socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decodedTree = (session: Session) => decodeURIComponent(session.ask('a11y'));
/// ```
fn decoded_tree(session: &headless::Session) -> String {
    let answered = session.ask("a11y");
    // What:     `unescape_string` is GLib's percent decoder; `.map_or_else(a, b)` runs `a` when it found nothing to
    //           give and `b` on the text otherwise.
    // Why:      A text that cannot be decoded is compared as it came.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return decodeURIComponent(answered); } catch { return answered; }
    // ```
    return gio::glib::Uri::unescape_string(&answered, None::<&str>).map_or_else(
        || return answered.clone(),
        |decoded| return decoded.to_string(),
    );
}

/// What:
///     Waits until `ready` is true,
///     without asking anything of a compositor.
///     `impl Fn() -> bool` is any function or closure that answers yes or no.
/// Why:
///     Some records appear after the program that asked for them has ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForFile(what: string, ready: () => boolean): void;
/// ```
pub fn wait_without_a_session(
    what: &str,
    ready: impl Fn() -> bool,
) {
    let began = Instant::now();
    while !ready() {
        assert!(
            began.elapsed() < ANSWER_LIMIT,
            "no {what} within {ANSWER_LIMIT:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What:
///     Waits for a child process,
///     killing it after the limit.
/// Why:
///     A program that never ends must fail the test and not hang it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endedInTime(child: ChildProcess): number;
/// ```
pub fn ended_in_time(mut child: std::process::Child) -> std::process::ExitStatus {
    let began = Instant::now();
    // What:     `loop` with `break value`: `try_wait` answers the status of an ended process or nothing.
    // Why:      `wait` alone would wait without a limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (child.exitCode === null) { if (late) child.kill(); await sleep(20); }
    // ```
    loop {
        if let Some(status) = child.try_wait().expect("ask about a started program") {
            return status;
        }
        if began.elapsed() > ANSWER_LIMIT {
            // `let _` discards the answers; the failure below is what counts.
            let _ = child.kill();
            let _ = child.wait();
            panic!("a started program did not end within {ANSWER_LIMIT:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
