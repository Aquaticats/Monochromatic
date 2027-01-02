//! The picker in a hidden KWin:
//! fixture browsers and profiles in the session's home,
//! the programs this test run built,
//! a window that holds the keyboard,
//! and the server that the client starts.

use crate::fixtures;
/// The argument that makes the server program the picker on its own.
/// What:
///     A fixed text of the shared crate.
/// Why:
///     The window that holds the keyboard is that picker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PICKER_ON_ITS_OWN_ARGUMENT } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::PICKER_ON_ITS_OWN_ARGUMENT;
/// The fixture browsers of the nested session's tests.
/// What:
///     The module `fixtures`,
///     which `main.rs` takes from the folder of those tests.
///     `crate::` starts a path at this test program's own top.
/// Why:
///     Both test programs register the same two browsers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixtures from '../picker_in_a_nested_wayland_session/fixtures.ts';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::SERVER_PROGRAM_NAME;
/// A request.
/// What:
///     `Request` of the shared crate.
/// Why:
///     A request of another build makes a server leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Request;
/// The connection between the client and the server.
/// What:
///     A module of the crate the client and the server share,
///     named `connection` here.
/// Why:
///     The test asks which process listens,
///     and asks a server to leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as connection from '@monochromatic-dev/browser-selector-shared/connection';
/// ```
use connection_between_a_client_and_its_server::connection;
/// Send one message.
/// What:
///     `write_message` of the message format.
/// Why:
///     The request that asks a server to leave is sent with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from '@monochromatic-dev/browser-selector-shared/messages';
/// ```
use connection_between_a_client_and_its_server::messages::write_message;
/// The hidden KWin.
/// What:
///     `HiddenKwin` of the crate that starts a program in a hidden KWin for a test.
/// Why:
///     Everything of this test runs in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HiddenKwin } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::kwin_for_a_test::HiddenKwin;
/// How long one step may take.
/// What:
///     `STEP_LIMIT` of the same crate.
/// Why:
///     No wait here is without a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STEP_LIMIT } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::kwin_for_a_test::STEP_LIMIT;
/// The messages of a program's log.
/// What:
///     `message_of` reads one line of `WAYLAND_DEBUG`.
/// Why:
///     The holding window's log says when it has the keyboard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { messageOf } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::messages_of_wayland_debug::message_of;
/// The record of a new window.
/// What:
///     `NewWindow` of the same module.
/// Why:
///     It is handed to the checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NewWindow } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::window_seen_in_messages::NewWindow;
/// One new window followed through the messages.
/// What:
///     `new_window_in` and its record `NewWindow`.
/// Why:
///     The test waits for a window to be shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { newWindowIn, type NewWindow } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::window_seen_in_messages::new_window_in;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is text that need not be valid Unicode.
/// Why:
///     A request's fields hold it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// Read the rest of an open file.
/// What:
///     `Read` is the trait that gives a file its `read_to_end`;
///     a trait is a list of functions a type promises,
///     and its functions can be called where it is imported.
/// Why:
///     A log's new bytes are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSync } from 'node:fs';
/// ```
use std::io::Read;
/// Move to a place in an open file.
/// What:
///     `Seek` is the trait that gives a file its `seek`.
/// Why:
///     What was read before is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSync } from 'node:fs'; // its `position` argument
/// ```
use std::io::Seek;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     Logs and folders are only read.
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
///     The session keeps the paths it made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;
/// A started process.
/// What:
///     `Child` is a handle of a program this test started.
/// Why:
///     The holding window and the traced server are ended with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;
/// Describe a program to run.
/// What:
///     `Command` describes one before it starts.
/// Why:
///     Each program of the session is described with one.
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
///     Waits between two looks are one.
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
///     A wait counts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;

/// The client's program,
/// as Cargo built it for this test.
/// `env!("CARGO_BIN_EXE_...")` is its path,
/// written into the test while it is built;
/// the `!` marks a macro,
/// code that writes code.
pub const CLIENT_PROGRAM: &str = env!("CARGO_BIN_EXE_monochromatic-browser-selector");

/// The server's program,
/// as Cargo built it for this test.
pub const SERVER_PROGRAM: &str = env!("CARGO_BIN_EXE_monochromatic-browser-selector-server");

/// The helper program that holds the server's files in memory,
/// as Cargo built it for this test.
/// The server starts it after a window was closed.
pub const FILE_PAGES_HELPER_PROGRAM: &str =
    env!("CARGO_BIN_EXE_monochromatic-browser-selector-file-pages-holder");

/// What:
///     KWin's settings file.
///     Focus stealing prevention level 4 is KWin's "Extreme":
///     a new window gets the keyboard only with a permission KWin granted
///     (`Workspace::mayActivate` in `src/activation.cpp` of KWin 6.8.4).
/// Why:
///     Under the default level every new window gets the keyboard,
///     and no test could tell whether the picker used the permission it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KWIN_CONFIGURATION = '[Windows]\nFocusStealingPreventionLevel=4\n';
/// ```
const KWIN_CONFIGURATION: &str = "[Windows]\nFocusStealingPreventionLevel=4\n";

/// How many of the last characters of a window's messages a failure shows.
pub const MESSAGES_SHOWN: usize = 6_000;

/// The address the window that holds the keyboard is opened for.
const HOLDING_LINK: &str = "https://holds-the-keyboard.example.test/";

/// What:
///     The hidden KWin of one test with the picker's fixtures in it.
///     `Option<Child>` is "a process or none".
///     The holding window is declared before the KWin,
///     so it is dropped,
///     and ended,
///     first.
/// Why:
///     Dropping the record ends everything this test started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PickerSession = { holder?: ChildProcess; kwin: HiddenKwin; noSystemData: string };
/// ```
pub struct PickerSession {
    /// The test's name,
    /// which names the folder a failed test's logs are kept in.
    name: String,
    /// The window that holds the keyboard.
    holder: Option<Child>,
    /// The hidden KWin with its folders and bus.
    pub kwin: HiddenKwin,
    /// An empty folder that stands for the system's shared data,
    /// so no browser of this machine is found.
    no_system_data: PathBuf,
}

/// Starting a session and using it.
impl PickerSession {
    /// What:
    ///     A hidden KWin with the fixture browsers:
    ///     "Alpha Browser",
    ///     "Helium" with one profile,
    ///     and a "Firefox" with profiles in both of Firefox's lists.
    ///     The picker then shows more rows than fit,
    ///     as on a desktop with several browsers.
    /// Why:
    ///     Reading those lists is part of showing a window.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(name: string): PickerSession
    /// ```
    pub fn start(name: &str) -> Self {
        // What:     `env!("CARGO_TARGET_TMPDIR")` is the folder Cargo gives a test for its files.
        // Why:      The session's folders are made under it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kwin = HiddenKwin.start(import.meta.env.CARGO_TARGET_TMPDIR, name, KWIN_CONFIGURATION);
        // ```
        let kwin = HiddenKwin::start(env!("CARGO_TARGET_TMPDIR"), name, KWIN_CONFIGURATION);
        let home = kwin.home();
        // `&home` lends the path; the two functions write into the home.
        fixtures::make(&home);
        add_firefox(&home);
        let no_system_data = kwin.test_folder().join("no-system-data");
        // What:     `create_dir_all` makes a folder and the folders above it.
        //           `.expect("...")` ends the test with these words when that fails.
        // Why:      GLib watches the folder above a missing one instead.
        //           That folder holds this test's own files,
        //           and each of them would make GLib look at the disk while a link is traced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(join(noSystemData, 'applications'), { recursive: true });
        // ```
        std::fs::create_dir_all(no_system_data.join("applications"))
            .expect("make the empty applications folder");
        // `Self { ... }` builds the record; `None` is "no holding window yet".
        // `name.to_owned()` copies the lent text into text the record owns.
        return Self {
            name: name.to_owned(),
            holder: None,
            kwin,
            no_system_data,
        };
    }

    /// What:
    ///     A description of `program` with the environment of this session's desktop:
    ///     the session's own,
    ///     no system data folder,
    ///     and `WAYLAND_DEBUG=1`,
    ///     which makes a program that draws write every message it exchanges with KWin.
    ///     The client draws nothing;
    ///     the server it starts inherits the variable.
    /// Why:
    ///     The messages say when a window was shown.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command(program: string): Command
    /// ```
    pub fn command(
        &self,
        program: &str,
    ) -> Command {
        let mut command = self.kwin.command(program);
        command
            .env("XDG_DATA_DIRS", &self.no_system_data)
            .env("WAYLAND_DEBUG", "1");
        return command;
    }

    /// What:
    ///     Copies the session's logs into a folder under the build folder,
    ///     which outlives the session's own folders.
    ///     `&self` lends the record to read.
    /// Why:
    ///     A failed test's folders are removed with it,
    ///     and the logs say what happened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keepTheLogs(): void
    /// ```
    fn keep_the_logs(&self) {
        // What:     `PathBuf::from(...).join(...)` builds a path and `create_dir_all` makes the folder.
        //           `let _ =` drops the answers: keeping evidence must not end a failing test a second time.
        // Why:      One folder for each test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kept = join(TMP, `evidence-of-${name}`); mkdirSync(kept, { recursive: true });
        // ```
        let kept =
            PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("evidence-of-{}", self.name));
        let _ = std::fs::create_dir_all(&kept);
        let folder = self.kwin.test_folder();
        // What:     `[...]` is a list of the logs' paths; `for log in ...` walks it. `log.file_name()` is the
        //           last part of a path, and `std::fs::copy` copies a file.
        // Why:      Each log tells one side of what happened.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const log of logs) tryCopy(log, join(kept, basename(log)));
        // ```
        for log in [
            folder.join("kwin.log"),
            folder.join("holding-window.log"),
            folder.join("client.errors"),
            folder.join("traced-server.log"),
            self.server_log(),
        ] {
            if let Some(name) = log.file_name() {
                let _ = std::fs::copy(&log, kept.join(name));
            }
        }
        // `eprintln!` writes a line to the error output; `.display()` is a path in printable form.
        eprintln!("the session's logs are kept in {}", kept.display());
    }

    /// Where the client puts the log of a server it starts.
    pub fn server_log(&self) -> PathBuf {
        return self
            .kwin
            .runtime()
            .join("monochromatic-browser-selector/picker-server.log");
    }

    /// What:
    ///     Opens a window that takes the keyboard and keeps it:
    ///     the picker on its own,
    ///     a process apart from the server.
    ///     Waits until KWin gave it the keyboard.
    /// Why:
    ///     A new window of the server then has the keyboard only when KWin let it take it,
    ///     and what the server does for that window is not mixed with work for this one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// holdTheKeyboard(): void
    /// ```
    pub fn hold_the_keyboard(&mut self) {
        // What:     `.join` appends a name; `File::create` makes the file and `.expect(text)` stops the test with
        //           the text on a failure. `.args([...])` adds arguments and `.stderr(file)` writes the errors
        //           there; `.spawn()` starts the program.
        // Why:      The holding window's messages say when it is focused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const holder = spawn(SERVER_PROGRAM, [ON_ITS_OWN, HOLDING_LINK], { stdio: ['ignore', 'ignore', log] });
        // ```
        let log = self.kwin.test_folder().join("holding-window.log");
        let file = std::fs::File::create(&log).expect("make the holding window's log");
        let child = self
            .command(SERVER_PROGRAM)
            .args([PICKER_ON_ITS_OWN_ARGUMENT, HOLDING_LINK])
            .stderr(file)
            .spawn()
            .expect("start the holding window");
        // `Some(child)` is "there is one now".
        self.holder = Some(child);
        // What:     `loop` repeats until `break`; `.is_some_and(f)` is "there is a window and `f` says yes of it".
        //           `assert!` fails with the message when the limit passed, which shows the end of the log.
        // Why:      A window that never gets the keyboard is told by its own messages, not only by KWin's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (!windowInLog(log)?.hasKeyboard) { assert(!late, `...${readFile(log).slice(-4000)}`); }
        // ```
        let began = Instant::now();
        loop {
            let window = window_in_log(&log, 0);
            if window.as_ref().is_some_and(|seen| {
                return seen.has_had_the_keyboard && seen.first_frame_shown.is_some();
            }) {
                break;
            }
            assert!(
                began.elapsed() < STEP_LIMIT,
                "the holding window was not shown with the keyboard within {STEP_LIMIT:?} (KWin 6 draws with OpenGL \
                 only, and draws nothing on a machine with no /dev/dri and no /dev/udmabuf): {window:?}; its messages \
                 end:\n{}\nKWin wrote:\n{}",
                last_of(&written_since(&log, 0), MESSAGES_SHOWN),
                self.kwin.log()
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// What:
    ///     The number of the process that listens on the session's socket,
    ///     or nothing when none does.
    /// Why:
    ///     Its threads are timed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// listeningServer(): number | undefined
    /// ```
    pub fn listening_server(&self) -> Option<u32> {
        // What:     `address_for_runtime_folder(...).expect` names the socket of this session; `connect` answers
        //           a connection or an error, which `.ok()?` turns into "nothing". `u32::try_from` turns the
        //           signed process number into an unsigned one.
        // Why:      The test finds the server the way a client does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const connected = tryConnect(address); return connected?.processOfTheOtherEnd();
        // ```
        let address =
            connection::address_for(SERVER_PROGRAM_NAME, self.kwin.runtime()).expect("an address");
        let connected = connection::connect(&address, std::time::Duration::from_secs(10)).ok()?;
        let process = connected.process_of_the_other_end().ok()?;
        return u32::try_from(process).ok();
    }

    /// What:
    ///     Asks the listening server to leave,
    ///     as a client of another build does,
    ///     and waits until none listens.
    ///     Does nothing when none does.
    /// Why:
    ///     The next server can listen only then.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// endTheServer(): void
    /// ```
    pub fn end_the_server(&self) {
        let address =
            connection::address_for(SERVER_PROGRAM_NAME, self.kwin.runtime()).expect("an address");
        // What:     `let Ok(mut connected) = ... else { return; };` takes the connection or leaves.
        // Why:      No server, nothing to end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const connected = tryConnect(address); if (!connected) return;
        // ```
        let Ok(mut connected) = connection::connect(&address, std::time::Duration::from_secs(10))
        else {
            return;
        };
        // What:     A `Request { ... }` record; `b"..."` is a list of bytes written as text, `.to_vec()` makes it
        //           owned, `OsString::new()` is an empty text and `Vec::new()` an empty list.
        // Why:      A server answers a build it is not by leaving.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeMessage(connected, { buildId: 'a build no server is', ... });
        // ```
        let request = Request {
            build_id: b"a build no server is".to_vec(),
            desktop_session: OsString::new(),
            focus_permission: OsString::new(),
            current_folder: OsString::new(),
            arguments: Vec::new(),
        };
        // A server that is already leaving may have closed the connection; the wait below judges.
        let _ = write_message(&mut connected, &request.to_fields());
        wait_for("the server to leave", &self.kwin, || {
            return connection::connect(&address, std::time::Duration::from_secs(10)).is_err();
        });
    }
}

/// What:
///     Ends the holding window,
///     and the server when one listens,
///     before the KWin goes.
/// Why:
///     A server waits three hours without a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void
/// ```
impl Drop for PickerSession {
    /// Ends what still runs;
    /// after a failed test this is all that ends it.
    fn drop(&mut self) {
        // `if let Some(mut holder) = self.holder.take()` takes the process out when there is one.
        if let Some(mut holder) = self.holder.take() {
            let _ = holder.kill();
            let _ = holder.wait();
        }
        // `std::thread::panicking()` is true while a failed assertion unwinds the test.  A second failure then
        // would end the whole test program, so the server is only asked to leave when the test did not fail.
        if std::thread::panicking() {
            self.keep_the_logs();
        } else {
            self.end_the_server();
        }
    }
}

/// What:
///     The last `count` characters of a text.
///     `&str` is text lent to read,
///     the sibling of the owned `String`.
/// Why:
///     A failure shows the end of a long log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lastOf = (text: string, count: number) => text.slice(-count);
/// ```
pub fn last_of(
    text: &str,
    count: usize,
) -> String {
    // `.chars().count()` is the number of characters; `.skip(n)` leaves out the first `n` and
    // `.saturating_sub` subtracts and stops at zero.
    let length = text.chars().count();
    return text.chars().skip(length.saturating_sub(count)).collect();
}

/// What:
///     The window the messages in `log` after the byte `from` create,
///     or nothing while there is none or no log.
///     `u64` is an unsigned 64 bit number,
///     the sibling of `usize`,
///     and the type of a place in a file.
/// Why:
///     A test reads a log that grows,
///     and looks only at what came after its own start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowInLog(log: string, from: number): NewWindow | undefined;
/// ```
pub fn window_in_log(
    log: &Path,
    from: u64,
) -> Option<NewWindow> {
    // What:     `written_since` is the log's text from that byte; `.lines().filter_map(message_of).collect()`
    //           reads each line that is a message into a list.
    // Why:      The window is followed through the messages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return newWindowIn(writtenSince(log, from).split('\n').flatMap((line) => messageOf(line) ?? []));
    // ```
    let messages: Vec<_> = written_since(log, from)
        .lines()
        .filter_map(message_of)
        .collect();
    return new_window_in(&messages);
}

/// What:
///     What a file holds from the byte `from` on,
///     or nothing while there is no file.
/// Why:
///     A log is read while a program writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writtenSince(file: string, from: number): string;
/// ```
pub fn written_since(
    file: &Path,
    from: u64,
) -> String {
    // What:     `let Ok(mut opened) = ... else` takes the open file or answers an empty text.
    // Why:      Only the new bytes are read, not the whole log each time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = tryOpen(file); if (!handle) return '';
    // ```
    let Ok(mut opened) = std::fs::File::open(file) else {
        return String::new();
    };
    // `SeekFrom::Start(from)` is the place counted from the file's beginning.
    if opened.seek(std::io::SeekFrom::Start(from)).is_err() {
        return String::new();
    }
    // `Vec::new()` collects the bytes; `String::from_utf8_lossy` reads them as text.
    let mut bytes = Vec::new();
    if opened.read_to_end(&mut bytes).is_err() {
        return String::new();
    }
    return String::from_utf8_lossy(&bytes).into_owned();
}

/// How many bytes a file has now,
/// or zero while there is none.
pub fn length_of(file: &Path) -> u64 {
    // `.map_or(0, f)` answers 0 when the file cannot be looked at and `f` of its facts otherwise.
    return std::fs::metadata(file).map_or(0, |facts| return facts.len());
}

/// What:
///     Waits until `ready` says yes,
///     and stops the test with KWin's log when it does not within the step limit.
///     `impl FnMut() -> bool` is any function or closure that answers yes or no.
/// Why:
///     A window is shown,
///     and a program ends,
///     a moment after it was asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitFor(what: string, kwin: HiddenKwin, ready: () => boolean): void;
/// ```
pub fn wait_for(
    what: &str,
    kwin: &HiddenKwin,
    mut ready: impl FnMut() -> bool,
) {
    let began = Instant::now();
    while !ready() {
        assert!(
            began.elapsed() < STEP_LIMIT,
            "waited {STEP_LIMIT:?} for {what}; KWin wrote:\n{}",
            kwin.log()
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// What:
///     Registers a "Firefox" whose program does nothing,
///     with one profile in `profiles.ini` and a group of two in an SQLite database,
///     and a `compatibility.ini` in each profile naming that program's folder.
/// Why:
///     Firefox keeps profiles in both places,
///     and the server reads both for every window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addFirefox(home: string): void;
/// ```
fn add_firefox(home: &Path) {
    // What:     `std::fs::canonicalize` answers the path with links resolved and `.parent()` its folder.
    //           `.expect` stops the test where the program or its folder is missing.
    // Why:      A profile names the folder of the Firefox that used it, and the picker compares the two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const installation = dirname(realpathSync('/usr/bin/true'));
    // ```
    let program =
        std::fs::canonicalize("/usr/bin/true").expect("find the fixture Firefox's program");
    let installation = program
        .parent()
        .expect("a program stands in a folder")
        .to_owned();
    fixtures::register(home, "firefox.desktop", "Firefox", "/usr/bin/true %u");
    let root = home.join(".mozilla/firefox");
    // What:     `for name in [...]` walks the three names.
    // Why:      Each profile is a folder with a `compatibility.ini`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of ['personal', 'anchor', 'work']) { ... }
    // ```
    for name in ["personal", "anchor", "work"] {
        let folder = root.join(name);
        std::fs::create_dir_all(&folder).expect("make a Firefox profile folder");
        std::fs::write(
            folder.join("compatibility.ini"),
            // `.display()` is a path in printable form.
            format!(
                "[Compatibility]\nLastPlatformDir={}\n",
                installation.display()
            ),
        )
        .expect("write a profile's compatibility record");
    }
    std::fs::write(
        root.join("profiles.ini"),
        "[Profile0]\nName=Personal\nIsRelative=1\nPath=personal\n\
         [Profile1]\nName=Anchor\nIsRelative=1\nPath=anchor\nStoreID=fixture\n",
    )
    .expect("write Firefox's profile list");
    std::fs::create_dir_all(root.join("Profile Groups")).expect("make the profile groups folder");
    // What:     `rusqlite` is the SQLite library the picker itself reads with; `Connection::open` makes the
    //           database and `execute_batch` runs several statements.
    // Why:      Firefox's newer profile manager keeps names in such a database.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Database(path).exec('CREATE TABLE ...');
    // ```
    let database = rusqlite::Connection::open(root.join("Profile Groups/fixture.sqlite"))
        .expect("make the profile database");
    database
        .execute_batch(
            "PRAGMA journal_mode=WAL; CREATE TABLE Profiles (name TEXT, path TEXT);\
             INSERT INTO Profiles VALUES ('Work', 'work'), ('Anchor', 'anchor');",
        )
        .expect("fill the profile database");
}
