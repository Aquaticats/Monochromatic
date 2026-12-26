//! Times how soon a built program shows its first window:
//! from its start until the compositor lists a window.
//!
//! One headless compositor hosts nothing but a sleeping script,
//! and the timed programs connect to it one after another as further clients.
//! So the compositor's own start,
//! which takes longer than many programs',
//! is in none of the times.
//! The compositor lists a window once its program has drawn a picture into it.

/// Import the folders of one test.
/// What:
///     `crate::` is the root of this crate,
///     and `TestFolder` is the pair of folders a test writes in.
/// Why:
///     The compositor's sockets and the programs' home are in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TestFolder } from './folders_a_test_gets.ts';
/// ```
use crate::folders_a_test_gets::TestFolder;

/// Import the running compositor.
/// What:
///     `Session` is a compositor that runs with a program in it,
/// asked over its control socket.
/// Why:
///     Timing needs the compositor's list of windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from './program_in_a_headless_compositor.ts';
/// ```
use crate::program_in_a_headless_compositor::Session;

/// Import the function that starts a compositor.
/// What:
///     `start` runs a program inside a new headless compositor and answers its `Session`.
/// Why:
///     The sleeping script is started this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { start } from './program_in_a_headless_compositor.ts';
/// ```
use crate::program_in_a_headless_compositor::start;

/// Import the type of a program's argument.
/// What:
///     `OsString` is owned text as the operating system takes it,
/// which need not be valid Unicode
///     (sibling:
/// `String`,
/// which must be).
/// Why:
///     Paths are arguments,
/// and a path need not be valid Unicode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string in TS.
/// ```
use std::ffi::OsString;

/// Import the file-mode extension.
/// What:
///     `PermissionsExt` adds Unix mode bits,
/// such as `0o755`,
/// to Rust's file permissions.
/// Why:
///     The sleeping script has to be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the borrowed path type.
/// What:
///     `Path` is a path lent to read (sibling:
/// `PathBuf`,
/// which owns its text).
/// Why:
///     A command is made from a path its caller keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string in TS.
/// ```
use std::path::Path;

/// Import the owned path type.
/// What:
///     `PathBuf` owns its text (sibling:
/// `Path`).
/// Why:
///     This module keeps paths after the calls that made them have ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string in TS.
/// ```
use std::path::PathBuf;

/// Import a started process.
/// What:
///     `Child` is a running program this test started and may wait for or end.
/// Why:
///     Each timed program is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;

/// Import the description of a process to start.
/// What:
///     `Command` collects a program,
/// its arguments and variables before it starts.
/// Why:
///     Each timed program is started from one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// Import what a started program's streams are connected to.
/// What:
///     `Stdio` says where a child's input and output go.
/// Why:
///     A timed program reads nothing and writes into a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(..., { stdio: ['ignore', fd, fd] })
/// ```
use std::process::Stdio;

/// Import the span of time.
/// What:
///     `Duration` is an amount of time.
/// Why:
///     A time to a window is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// Import the moment of a clock that never goes back.
/// What:
///     `Instant` is such a moment (sibling:
/// `SystemTime`,
/// which a clock change moves).
/// Why:
///     Two of them make a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = performance.now();
/// ```
use std::time::Instant;

/// The script the compositor hosts while programs are timed.
/// What:
///     `include_str!` puts the file's text into the program while it is built;
/// `&str` is borrowed text.
/// Why:
///     The script is shell,
/// so it has a file of its own that a shell checker can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import TELL_THE_SESSION from './tell_the_session.sh' with { type: 'text' };
/// ```
const TELL_THE_SESSION: &str = include_str!("tell_the_session.sh");

/// What:
///     How long the compositor's list is left alone between two looks while a program is timed.
/// Why:
///     A time is only as fine as the looks are close;
///     a look costs a small request on a socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOK_EVERY_WHILE_TIMING_MS = 1;
/// ```
const LOOK_EVERY_WHILE_TIMING: Duration = Duration::from_millis(1);

/// What:
///     A program to time:
///     its path,
///     its arguments and the variables it gets beside the session's.
///     `pub` offers the type and each field to the tests.
///     `Vec<OsString>` is a list of arguments,
///     `Vec<(String, OsString)>` a list of name and value pairs.
/// Why:
///     The program under test and the smallest window it is compared with are started the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TimedProgram = { path: string; arguments: string[]; environment: Array<[string, string]> };
/// ```
pub struct TimedProgram {
    /// The program's file,
    /// or its name to be found on `PATH`.
    pub path: PathBuf,
    /// Its arguments.
    pub arguments: Vec<OsString>,
    /// Variables it gets beside the ones every program in the session gets.
    pub environment: Vec<(String, OsString)>,
}

/// What:
///     A headless compositor that hosts only the sleeping script,
///     into which programs are started one at a time.
///     Its fields are not `pub`,
///     so only this module reads them.
///     `Vec<(&'static str, OsString)>` pairs a name written into this program (`'static` says it lives as long as
///     the program does) with an owned value.
/// Why:
///     Every timed program meets the same compositor and the same session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CompositorForTimedStarts { #session: Session; #variables: Array<[string, string]>; }
/// ```
pub struct CompositorForTimedStarts {
    /// The compositor with the sleeping script.
    session: Session,
    /// The variables every program in the session gets.
    variables: Vec<(&'static str, OsString)>,
    /// The home folder of the programs,
    /// which is also the folder they start in.
    home: PathBuf,
    /// The file every timed program writes into.
    log: PathBuf,
}

/// What:
///     Answers the processor time every thread of a running program has used so far,
///     read from `/proc/<pid>/task/*/schedstat`,
///     whose first field is nanoseconds.
///     `u32` is the unsigned 32-bit whole number a process number has;
///     `Duration` is a span of time.
/// Why:
///     A program has several threads,
///     and its first picture arrives while it still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorTimeOfRunningProgram(pid: number): number
/// ```
fn processor_time_of_running_program(pid: u32) -> Duration {
    // The total nanoseconds collected so far.
    let mut nanoseconds: u64 = 0;
    // What:     `std::fs::read_dir` walks the thread folders of the program, each a `Result`.
    // Why:      `/proc/<pid>/task` holds one folder per thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readdirSync(`/proc/${pid}/task`)) { ... }
    // ```
    let threads = std::fs::read_dir(format!("/proc/{pid}/task"))
        .expect("list the threads of the timed program");
    for thread in threads {
        // What:     `thread.expect(...)` takes the entry out of its `Result`, and `.path()` is its path.
        // Why:      A thread that ended while the folder was read is skipped below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = entry.path;
        // ```
        let folder = thread.expect("read a thread entry").path();
        // What:     `if let Ok(text) = std::fs::read_to_string(...)` reads the thread's statistics and skips one that vanished.
        // Why:      A thread may end while the program's statistics are read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let text; try { text = readFileSync(join(folder, 'schedstat'), 'utf8'); } catch { continue; }
        // ```
        if let Ok(text) = std::fs::read_to_string(folder.join("schedstat")) {
            // What:     `text.split_whitespace().next()` takes the first word, `parse::<u64>()` turns it into a number,
            //           and `if let Some(value) = ...` adds it only when both worked.
            // Why:      The first field is the thread's processor nanoseconds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const first = text.trim().split(/\\s+/)[0]; if (first) nanoseconds += Number(first);
            // ```
            if let Some(value) = text
                .split_whitespace()
                .next()
                .and_then(|word: &str| {
                    return word.parse::<u64>().ok();
                })
            {
                nanoseconds += value;
            }
        }
    }
    // What:     `assert!` stops the test when no thread reported any processor time.
    // Why:      A time of zero would make the ratio infinite and the run says nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(nanoseconds > 0);
    // ```
    assert!(
        nanoseconds > 0,
        "the timed program ran no measurable processor time"
    );
    // What:     `Duration::from_nanos(nanoseconds)` builds the span and returns it.
    // Why:      It is the turn's processor time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return nanoseconds;
    // ```
    return Duration::from_nanos(nanoseconds);
}

/// What:
///     `impl` adds functions to the type,
///     as methods of a class.
/// Why:
///     Opening,
///     commands and timing belong to the compositor they use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The methods of class CompositorForTimedStarts.
/// ```
impl CompositorForTimedStarts {
    /// What:
    ///     Starts a compositor in `folder` and waits until the hosted script has said what its session is.
    ///     `-> Self` answers a value of this type.
    /// Why:
    ///     Programs connect to the display and the session bus the compositor made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static async open(folder: TestFolder): Promise<CompositorForTimedStarts>
    /// ```
    pub fn open(folder: &TestFolder) -> Self {
        // What:     `.join` appends a name to a path; `folder.path` is a `PathBuf`.
        // Why:      The script is written into the test's own folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const script = join(folder.path, 'tell-the-session.sh');
        // ```
        let script: PathBuf = folder.path.join("tell-the-session.sh");
        // What:     `std::fs::write` creates the file with the text. It answers a `Result`, "success or error",
        //           and `.expect` stops the test with its words on an error.
        // Why:      The compositor runs the script from a file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(script, TELL_THE_SESSION);
        // ```
        std::fs::write(&script, TELL_THE_SESSION).expect("write the script the compositor hosts");
        // What:     `from_mode(0o755)` makes permissions from Unix mode bits; `0o` marks an octal number.
        // Why:      The compositor's shell runs the script by `exec`, which needs it executable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // chmodSync(script, 0o755);
        // ```
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))
            .expect("make the hosted script executable");
        // What:     `.to_str()` views the path as text, answering nothing when it is not valid Unicode.
        //           `&[]` lends an empty list: no variables beside the usual ones.
        // Why:      `start` takes the program's path as text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const session = start(folder, script, []);
        // ```
        let session: Session = start(
            folder,
            script
                .to_str()
                .expect("the test's folder has a readable path"),
            &[],
        );
        // Where the script writes the display and the bus.
        let told: PathBuf = folder.home().join("session-variables");
        // What:     `while !told.is_file()` repeats until the file is there; `!` is "not". `session.logs()` is what
        //           the program and the compositor wrote.
        // Why:      The script has run once its file is there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (!existsSync(told)) { assert(elapsed < limit, logs); await wait(1); }
        // ```
        let began: Instant = Instant::now();
        while !told.is_file() {
            assert!(
                began.elapsed() < session.step_limit,
                "no word of the compositor's session within {:?}\n{}",
                session.step_limit,
                session.logs()
            );
            std::thread::sleep(LOOK_EVERY_WHILE_TIMING);
        }
        // What:     `read_to_string` reads the whole file as text.
        // Why:      It holds the two values, one a line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = readFileSync(told, 'utf8').split('\n');
        // ```
        let text: String = std::fs::read_to_string(&told).expect("read the session's variables");
        // What:     `.lines()` walks the text's lines; `.next()` takes the next one, or nothing at the end.
        // Why:      The first line is the display, the second the bus.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [display, bus] = lines;
        // ```
        let mut lines: std::str::Lines<'_> = text.lines();
        // The compositor's Wayland display.
        let display: &str = lines.next().expect("the session names a display");
        // The address of the compositor's session bus.
        let bus: &str = lines.next().expect("the session names a bus");
        // What:     `vec![...]` makes a list; `.into()` converts text or a path into the `OsString` the pair holds.
        //           `std::env::var_os` reads a variable of the test itself.
        // Why:      A timed program gets what the compositor's hosted program gets, and nothing of the desktop's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const variables = [['PATH', process.env.PATH], ['HOME', home], ['XDG_RUNTIME_DIR', runtime], /* ... */];
        // ```
        let variables: Vec<(&'static str, OsString)> = vec![
            ("PATH", std::env::var_os("PATH").expect("PATH is set")),
            ("HOME", folder.home().into()),
            ("XDG_RUNTIME_DIR", folder.runtime.clone().into()),
            ("WAYLAND_DISPLAY", display.into()),
            ("DBUS_SESSION_BUS_ADDRESS", bus.into()),
            ("LANG", "C.UTF-8".into()),
            ("NO_COLOR", "1".into()),
        ];
        // What:     `Self { ... }` makes the value; a field written alone takes the local of the same name.
        //           No `;` after it: it is what the function answers.
        // Why:      Hand the open compositor to the test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new CompositorForTimedStarts(session, variables, home, log);
        // ```
        return Self {
            session,
            variables,
            home: folder.home(),
            log: folder.path.join("timed-programs.log"),
        };
    }

    /// What:
    ///     A command that starts `program` as a further client of this compositor,
    ///     with the session's variables and no others.
    ///     `&self` lends this value to read.
    /// Why:
    ///     A test that counts a program's disk work starts it the same way it is timed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command(program: string): SpawnOptions
    /// ```
    pub fn command(
        &self,
        program: &Path,
    ) -> Command {
        // The command being built; `mut` lets the calls below fill it in.
        let mut command: Command = Command::new(program);
        // What:     `.env_clear()` drops the test's variables. `for (name, value) in &self.variables` walks the
        //           borrowed pairs, unpacking each.
        // Why:      The program sees the session and nothing else.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const env = Object.fromEntries(this.#variables);
        // ```
        command.env_clear();
        for (name, value) in &self.variables {
            command.env(name, value);
        }
        command.current_dir(&self.home).stdin(Stdio::null());
        // Hand the command to the caller, to add arguments and start.
        return command;
    }

    /// What:
    ///     Starts `program`,
    ///     answers how long the compositor took to list a window of it,
    ///     and ends it.
    ///     `&mut self` lends this value to change.
    /// Why:
    ///     One timed turn of one program.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async timeToFirstWindow(program: TimedProgram): Promise<number>
    /// ```
    pub fn time_to_first_window(
        &mut self,
        program: &TimedProgram,
    ) -> Duration {
        // A window of an earlier turn would count as this one's.
        self.wait_until_no_window();
        // What:     `File::options()` describes how to open a file: create it, and write at its end.
        // Why:      Every turn's output is kept for a failure's message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const log = openSync(this.#log, 'a');
        // ```
        let log: std::fs::File = std::fs::File::options()
            .create(true)
            .append(true)
            .open(&self.log)
            .expect("open the timed programs' log");
        // The command of this turn.
        let mut command: Command = self.command(&program.path);
        command.args(&program.arguments);
        for (name, value) in &program.environment {
            command.env(name, value);
        }
        // What:     `.try_clone()` makes a second handle on the same file.
        // Why:      Standard output and standard error both go there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // stdio: ['ignore', log, log]
        // ```
        command
            .stdout(log.try_clone().expect("a second handle on the log"))
            .stderr(log);
        // The moment the program is started.
        let began: Instant = Instant::now();
        // What:     `.spawn()` starts the program and answers its `Child`.
        // Why:      Its window is waited for, and it is ended afterwards.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn(program.path, program.arguments, options);
        // ```
        let mut child: Child = command.spawn().expect("start the timed program");
        self.wait_for_a_window(&mut child);
        // The time of this turn.
        let took: Duration = began.elapsed();
        // What:     `.kill()` ends the program at once, and `.wait()` collects it.
        // Why:      The next turn starts with no program of this one left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // child.kill('SIGKILL'); await once(child, 'exit');
        // ```
        child.kill().expect("end the timed program");
        child.wait().expect("collect the timed program");
        self.wait_until_no_window();
        // Hand back the time.
        return took;
    }

    /// What:
    ///     The file every timed program's standard output and standard error are appended to.
    ///     `&Path` lends its path to read.
    /// Why:
    ///     A test that waits for a program's own record of what it drew reads it from this file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// programLog(): string
    /// ```
    pub fn program_log(&self) -> &Path {
        return &self.log;
    }

    /// What:
    ///     Starts `program`,
    ///     waits until the compositor lists its window,
    ///     answers the processor time every thread of the program used until then,
    ///     and ends it.
    /// Why:
    ///     Processor time holds no time spent waiting for a processor,
    ///     so it compares a program with its control on a shared computer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// timeToFirstWindowInProcessorTime(program: TimedProgram): number
    /// ```
    pub fn time_to_first_window_in_processor_time(
        &mut self,
        program: &TimedProgram,
    ) -> Duration {
        // The program is started and ended the same way as every other timed turn.
        let (mut child, _log) = self.start_timed_program(program);
        // What:     `self.wait_for_a_window(&mut child)` waits until the compositor lists a window.
        // Why:      An empty window is on the picture at that moment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await waitForAWindow(child);
        // ```
        self.wait_for_a_window(&mut child);
        // The processor time of the program until its window was listed.
        let took: Duration = processor_time_of_running_program(child.id());
        // End the program and wait until no window of it remains for the next turn.
        self.end_timed_program(child);
        // Hand back the processor time.
        return took;
    }

    /// What:
    ///     Starts `program`,
    ///     waits until `ready` answers true about its child,
    ///     answers the processor time every thread of the program used until then,
    ///     and ends it.
    ///     `impl FnMut(&mut Child) -> bool` is any check called every millisecond.
    /// Why:
    ///     A program is ready at its own condition,
    ///     such as a line in its log that names the text it drew.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// timeToReadyInProcessorTime(program: TimedProgram, ready: (child: Child) => boolean): number
    /// ```
    pub fn time_to_ready_in_processor_time(
        &mut self,
        program: &TimedProgram,
        mut ready: impl FnMut(&mut Child) -> bool,
    ) -> Duration {
        // The moment the program is started.
        let began: Instant = Instant::now();
        // The started program and the handle on the log it writes into.
        let (mut child, _log) = self.start_timed_program(program);
        // What:     `loop { ... break; }` repeats until `ready` accepts the program.
        // Why:      The program draws when it is ready; there is no event a test could wait on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (!ready(child)) { /* check the limits, then sleep */ }
        // ```
        loop {
            if ready(&mut child) {
                break;
            }
            // What:     `.try_wait()` asks whether the program ended, without waiting.
            // Why:      A program that ended will never be ready.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ended = child.exitCode;
            // ```
            let ended: Option<std::process::ExitStatus> =
                child.try_wait().expect("ask whether the program ended");
            assert!(
                ended.is_none(),
                "the program ended ({ended:?}) before it was ready\n{}",
                self.logs()
            );
            assert!(
                began.elapsed() < self.session.step_limit,
                "the program was not ready within {:?}\n{}",
                self.session.step_limit,
                self.logs()
            );
            std::thread::sleep(LOOK_EVERY_WHILE_TIMING);
        }
        // The processor time of the program until it was ready.
        let took: Duration = processor_time_of_running_program(child.id());
        // End the program and wait until no window of it remains for the next turn.
        self.end_timed_program(child);
        // Hand back the processor time.
        return took;
    }

    /// What:
    ///     Starts one timed program of a turn and answers its handle and the log handle it writes through.
    /// Why:
    ///     Every processor-time turn opens the log and starts the program the same way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startTimedProgram(program: TimedProgram): [Child, File]
    /// ```
    fn start_timed_program(
        &mut self,
        program: &TimedProgram,
    ) -> (Child, std::fs::File) {
        // A window of an earlier turn would count as this one's.
        self.wait_until_no_window();
        // What:     `File::options()` describes how to open a file: create it, and write at its end.
        // Why:      Every turn's output is kept for a failure's message and for a test's readiness check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const log = openSync(this.#log, 'a');
        // ```
        let log: std::fs::File = std::fs::File::options()
            .create(true)
            .append(true)
            .open(&self.log)
            .expect("open the timed programs' log");
        // The command of this turn.
        let mut command: Command = self.command(&program.path);
        command.args(&program.arguments);
        for (name, value) in &program.environment {
            command.env(name, value);
        }
        // What:     `.try_clone()` makes a second handle on the same file.
        // Why:      Standard output and standard error both go there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // stdio: ['ignore', log, log]
        // ```
        command
            .stdout(log.try_clone().expect("a second handle on the log"))
            .stderr(log.try_clone().expect("a second handle on the log"));
        // What:     `.spawn()` starts the program and answers its `Child`.
        // Why:      Its readiness is waited for, and it is ended afterwards.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn(program.path, program.arguments, options);
        // ```
        let child: Child = command.spawn().expect("start the timed program");
        return (child, log);
    }

    /// What:
    ///     Ends one timed program and waits until the compositor lists no window of it.
    /// Why:
    ///     The next turn starts with no program and no window of this one left.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// endTimedProgram(child: Child): void
    /// ```
    fn end_timed_program(
        &self,
        mut child: Child,
    ) {
        // What:     `.kill()` ends the program at once, and `.wait()` collects it.
        // Why:      The next turn starts with no program of this one left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // child.kill('SIGKILL'); await once(child, 'exit');
        // ```
        child.kill().expect("end the timed program");
        child.wait().expect("collect the timed program");
        self.wait_until_no_window();
    }

    /// Wait until the compositor lists a window of the program just started,
    /// looking every millisecond.
    pub fn wait_for_a_window(
        &self,
        child: &mut Child,
    ) {
        // When the waiting began.
        let began: Instant = Instant::now();
        // What:     `while !(...)` repeats until the condition holds; `!` is "not".
        // Why:      The compositor has no way to say a window appeared without being asked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (!listsAWindow(await ask('windows'))) { ... }
        // ```
        while !lists_a_window(&self.session.windows()) {
            // What:     `.try_wait()` asks whether the program ended, without waiting.
            // Why:      A program that ended will show no window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ended = child.exitCode;
            // ```
            let ended: Option<std::process::ExitStatus> =
                child.try_wait().expect("ask whether the program ended");
            // What:     `assert!` stops the test with the message when the condition is false.
            //           `{ended:?}` prints the value's inner form; `{}` takes the next argument.
            // Why:      The message carries what the program and the compositor wrote.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assert(ended === null, `the program ended (${ended}) before it showed a window\n${this.logs()}`);
            // ```
            assert!(
                ended.is_none(),
                "the program ended ({ended:?}) before it showed a window\n{}",
                self.logs()
            );
            assert!(
                began.elapsed() < self.session.step_limit,
                "no window within {:?}\n{}",
                self.session.step_limit,
                self.logs()
            );
            std::thread::sleep(LOOK_EVERY_WHILE_TIMING);
        }
    }

    /// Ask the window the compositor lists first to close,
    /// as its close button does.
    pub fn close_the_window(&self) {
        // What:     `assert_eq!` stops the test when the two are not equal.
        // Why:      A refused close would leave the program running until the test's limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.equal(await ask('close 0'), 'ok');
        // ```
        assert_eq!(
            self.session.ask("close 0"),
            "ok",
            "the compositor asked the window to close\n{}",
            self.logs()
        );
    }

    /// Wait until the compositor lists no window,
    /// within the session's limit for one step.
    fn wait_until_no_window(&self) {
        // When the waiting began.
        let began: Instant = Instant::now();
        while self.session.windows() != "ok 0" {
            assert!(
                began.elapsed() < self.session.step_limit,
                "a window was still listed after {:?}\n{}",
                self.session.step_limit,
                self.logs()
            );
            std::thread::sleep(LOOK_EVERY_WHILE_TIMING);
        }
    }

    /// What the timed programs and the compositor wrote,
    /// for a failure's message.
    fn logs(&self) -> String {
        // What:     `.unwrap_or_default()` takes the text, or empty text when the file cannot be read.
        // Why:      A missing log must not hide the failure being reported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const programs = existsSync(this.#log) ? readFileSync(this.#log, 'utf8') : '';
        // ```
        let programs: String = std::fs::read_to_string(&self.log).unwrap_or_default();
        // What:     `format!` builds text from a pattern, filling each `{}` with the next argument.
        // Why:      Both logs in one message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `--- the timed programs wrote:\n${programs}\n${this.#session.logs()}`;
        // ```
        return format!(
            "--- the timed programs wrote:\n{programs}\n{}",
            self.session.logs()
        );
    }
}

/// What:
///     Whether the compositor's answer to `windows` lists a window:
///     it answers `ok 0` for none and `ok <number> <windows>` for some.
///     No answer at all is empty text,
///     which lists none.
/// Why:
///     An unanswered request must not count as a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listsAWindow(reply: string): boolean
/// ```
fn lists_a_window(reply: &str) -> bool {
    return reply.starts_with("ok ") && reply != "ok 0";
}
