//! A desktop for the real client:
//! the compositor,
//! fixture browsers and a runtime folder of one test,
//! the client started the way a desktop starts it,
//! and the server the client starts in the background.
//!
//! No test has a service manager or any bus of this machine:
//! the only buses the client's environment names are the compositor's private ones.

use crate::running_server;
/// The compositor a test's programs draw on.
/// What:
///     `crate::` starts a path at this test program's own top;
/// `RunningServer` is the compositor with its folders.
/// Why:
///     The client's windows appear in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunningServer } from './running_server.ts';
/// ```
use crate::running_server::RunningServer;
/// Wait for a condition that no window shows.
/// What:
///     `wait_without_a_session` asks a closure until it answers true,
/// within a bound.
/// Why:
///     Processes start and end without a window changing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithoutASession } from './running_server.ts';
/// ```
use crate::running_server::wait_without_a_session;
/// Start a compositor that hosts no server.
/// What:
///     The module `running_server`.
/// Why:
///     The client starts its own server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runningServer from './running_server.ts';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::SERVER_PROGRAM_NAME;
/// A request.
/// What:
///     `Request` of the shared crate.
/// Why:
///     The request that asks a server to leave is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Request;
/// The socket between a client and a server.
/// What:
///     The shared crate's connection module.
/// Why:
///     The tests ask which process listens,
/// and ask a server to leave.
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
///     A test sends a request of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from '@monochromatic-dev/browser-selector-shared/messages';
/// ```
use connection_between_a_client_and_its_server::messages::write_message;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is a value of the environment.
/// Why:
///     The accessibility bus's address is one.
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
///     Programs are named by one.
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
///     A client's error output is a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;
/// A started program.
/// What:
///     `Child` is a handle of a program this test started.
/// Why:
///     The test waits for the client and can kill it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;
/// Run a program.
/// What:
///     `Command` describes one.
/// Why:
///     The client is described with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// The client's program,
/// as Cargo built it for these tests.
pub const CLIENT_PROGRAM: &str = env!("CARGO_BIN_EXE_monochromatic-browser-selector");

/// A started client;
/// dropping it ends the process,
/// so a failed test leaves none running.
pub struct Client {
    /// The client's process.
    pub child: Child,
    /// The file its standard error goes to.
    pub errors: PathBuf,
}

/// What:
///     `impl Drop` runs when the value goes out of use.
/// Why:
///     A test that failed midway must not leave a client waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { this.child.kill(); }
/// ```
impl Drop for Client {
    /// Ends the client when it still runs;
    /// both calls fail only when it has ended already.
    /// A failing test also shows what the client wrote.
    fn drop(&mut self) {
        // `std::thread::panicking()` is true while a failed assertion unwinds this test.
        if std::thread::panicking() {
            eprintln!("--- {} holds:\n{}", self.errors.display(), self.said());
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Waiting for a client and reading what it said.
impl Client {
    /// What the client wrote on standard error so far.
    pub fn said(&self) -> String {
        return std::fs::read_to_string(&self.errors).expect("read the client's error output");
    }

    /// Waits for the client to end and checks that it ended with success.
    pub fn succeeded(&mut self) {
        // What:     A closure asks `try_wait`, which answers the status once the program ended; `&mut` lends the
        //           handle to be asked.
        // Why:      A client that hangs fails the test instead of the whole run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = await endedInTime(this.child);
        // ```
        let child = &mut self.child;
        let began = std::time::Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().expect("ask about the client") {
                break status;
            }
            assert!(
                began.elapsed() < std::time::Duration::from_secs(60),
                "the client did not end"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        assert!(
            status.success(),
            "the client ended with {status}: {}",
            self.said()
        );
    }
}

/// A compositor and everything a client of one test needs.
pub struct Desk {
    /// The compositor,
    /// the test's folders and the fixture browsers.
    pub hosting: RunningServer,
    /// The compositor's Wayland display,
    /// by name.
    pub display: String,
    /// The compositor's private accessibility bus,
    /// which a server needs so its window's text can be read.
    accessibility_bus: OsString,
    /// The compositor's private session bus.
    session_bus: OsString,
    /// How many clients were started,
    /// to name each one's error file.
    started: usize,
}

/// Making a desk and using it.
impl Desk {
    /// A compositor with the fixture browsers and no server.
    pub fn new(name: &str) -> Self {
        let mut hosting = running_server::start_without_a_server(name);
        let display = hosting.display();
        let accessibility_bus = hosting.accessibility_bus();
        let session_bus = hosting.session_bus();
        return Self {
            hosting,
            display,
            accessibility_bus,
            session_bus,
            started: 0,
        };
    }

    /// What:
    ///     Makes the compositor's own Wayland socket reachable under the usual name `wayland-0`
    ///     in the runtime folder,
    ///     as a desktop whose display is that socket does.
    /// Why:
    ///     The client and the server find a desktop that was started without `WAYLAND_DISPLAY` through that name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// putTheUsualWaylandSocketInPlace(): void // symlinkSync(this.display, join(this.hosting.runtime, 'wayland-0'))
    /// ```
    pub fn put_the_usual_wayland_socket_in_place(&self) {
        // `std::os::unix::fs::symlink(target, link)` links the new name to the compositor's socket beside it.
        std::os::unix::fs::symlink(&self.display, self.hosting.runtime.join("wayland-0"))
            .expect("make wayland-0 reach the compositor's socket");
    }

    /// What:
    ///     A description of `program` with the environment a desktop of this test would give it:
    ///     its own home,
    ///     runtime folder and cache folder,
    ///     the compositor's display,
    ///     and nothing of the owner's.
    ///     `env_clear` starts from an empty environment.
    /// Why:
    ///     No test may reach the owner's profiles,
    ///     bus or service manager.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const command = (program: string) => ({ program, env: { HOME: home, ... } });
    /// ```
    pub fn command(
        &self,
        program: &Path,
    ) -> Command {
        let home = self.hosting.folder.home();
        let mut command = Command::new(program);
        command
            .env_clear()
            .env("PATH", std::env::var_os("PATH").expect("PATH is set"))
            .env("LANG", "C.UTF-8")
            .env("NO_COLOR", "1")
            .env("HOME", &home)
            .env("XDG_CACHE_HOME", home.join(".cache"))
            .env(
                "XDG_DATA_DIRS",
                self.hosting.folder.path.join("no-system-data"),
            )
            .env("XDG_RUNTIME_DIR", &self.hosting.runtime)
            .env("WAYLAND_DISPLAY", &self.display)
            .env("DBUS_SESSION_BUS_ADDRESS", &self.session_bus)
            .env("AT_SPI_BUS_ADDRESS", &self.accessibility_bus)
            .env("GNOME_ACCESSIBILITY", "1")
            .env("ACCESSIBILITY_ENABLED", "1")
            .current_dir(&home);
        return command;
    }

    /// Starts `command` with its standard error in a file of its own.
    pub fn start(
        &mut self,
        mut command: Command,
    ) -> Client {
        self.started += 1;
        let errors = self
            .hosting
            .folder
            .path
            .join(format!("client-{}.errors", self.started));
        let file = std::fs::File::create(&errors).expect("make the client's error file");
        let output = std::fs::File::create(errors.with_extension("output"))
            .expect("make the client's output file");
        let child = command
            .stdout(std::process::Stdio::from(output))
            .stderr(std::process::Stdio::from(file))
            .spawn()
            .expect("start the client");
        return Client {
            child,
            errors,
        };
    }

    /// Starts the client for one link,
    /// as a desktop does.
    pub fn client(
        &mut self,
        link: &str,
    ) -> Client {
        let mut command = self.command(Path::new(CLIENT_PROGRAM));
        command.arg(link);
        return self.start(command);
    }

    /// The server's log,
    /// where the client puts it.
    pub fn log_path(&self) -> PathBuf {
        return self
            .hosting
            .runtime
            .join("monochromatic-browser-selector/picker-server.log");
    }

    /// What the server and anything it wrote into its log said so far.
    pub fn server_log(&self) -> String {
        return std::fs::read_to_string(self.log_path()).unwrap_or_default();
    }

    /// What:
    ///     The number of the process that listens on this test's address,
    ///     once one does.
    /// Why:
    ///     One server and its successor are told apart by it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function listeningServer(): number;
    /// ```
    pub fn listening_server(&self) -> i32 {
        let address = connection::address_for(SERVER_PROGRAM_NAME, &self.hosting.runtime)
            .expect("an address");
        // `std::cell::Cell` is a slot the closure can write although it is lent for reading only.
        let found = std::cell::Cell::new(None);
        wait_without_a_session("a listening server", || {
            let Ok(connected) = connection::connect(&address, std::time::Duration::from_secs(10))
            else {
                return false;
            };
            found.set(connected.process_of_the_other_end().ok());
            return found.get().is_some();
        });
        return found.get().expect("the wait ended with a process");
    }

    /// What:
    ///     Every process of this test that runs the server program `program` with its output in this test's log.
    ///     `/proc/<number>/exe` names a process's program and `/proc/<number>/fd/1` its standard output.
    /// Why:
    ///     A second server must not stay,
    ///     and none may be left behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function serverProcesses(program: string): number[];
    /// ```
    pub fn server_processes(
        &self,
        program: &Path,
    ) -> Vec<i32> {
        let Ok(program_file) = std::fs::canonicalize(program) else {
            return Vec::new();
        };
        let Ok(log) = std::fs::canonicalize(self.log_path()) else {
            return Vec::new();
        };
        // What:     `read_dir("/proc")` lists the running processes among other things; `.filter_map(...)` keeps what
        //           the closure answers a value for: the entries that are numbers and match both links.
        // Why:      Nothing but links of processes is read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return readdirSync('/proc').map(Number).filter(matches);
        // ```
        return std::fs::read_dir("/proc")
            .expect("list the processes")
            .filter_map(|entry| {
                let process: i32 = entry.ok()?.file_name().to_str()?.parse().ok()?;
                let runs = std::fs::read_link(format!("/proc/{process}/exe")).ok()?;
                let writes_to = std::fs::read_link(format!("/proc/{process}/fd/1")).ok()?;
                return (runs == program_file && writes_to == log).then_some(process);
            })
            .collect();
    }

    /// What:
    ///     Asks the listening server to leave,
    ///     as a client of another build does:
    ///     it stops listening at once and ends when its windows are closed.
    /// Why:
    ///     A test ends the servers it had the client start without sending them a signal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function askTheServerToLeave(): void;
    /// ```
    pub fn ask_the_server_to_leave(&self) {
        let address = connection::address_for(SERVER_PROGRAM_NAME, &self.hosting.runtime)
            .expect("an address");
        let Ok(mut connected) = connection::connect(&address, std::time::Duration::from_secs(10))
        else {
            return;
        };
        let request = Request {
            build_id: b"a build no server is".to_vec(),
            desktop_session: OsString::new(),
            focus_permission: OsString::new(),
            current_folder: OsString::new(),
            arguments: Vec::new(),
        };
        let _ = write_message(&mut connected, &request.to_fields());
    }

    /// Makes the server leave and waits until no server of this test runs.
    pub fn end_the_servers(&self) {
        self.ask_the_server_to_leave();
        let program = Path::new(running_server::SERVER_PROGRAM);
        wait_without_a_session("end of the servers", || {
            return self.server_processes(program).is_empty();
        });
    }
}

/// What:
///     Ends what a test that failed midway left:
///     the server leaves once the clients are dropped,
///     which happens first,
///     and a server whose compositor ends goes too.
/// Why:
///     A server waits three hours without a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { this.askTheServerToLeave(); }
/// ```
impl Drop for Desk {
    /// Asks the server to leave;
    /// a test that ended well has ended it already.
    /// A failing test also shows the server's log,
    /// which goes with the test's folders.
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("--- the server's log:\n{}", self.server_log());
        }
        self.ask_the_server_to_leave();
    }
}
