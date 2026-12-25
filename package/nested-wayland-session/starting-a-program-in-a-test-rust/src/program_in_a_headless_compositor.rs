//! One started program inside a headless compositor:
//! how it is started,
//! asked,
//! waited for
//! and ended.

/// The record of a test's folders,
/// from the file beside this one.
/// What:
///     `crate::` starts a path at this crate's own top,
///     as a path from the project's root does.
/// Why:
///     A program is started into those folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TestFolder } from './folders_a_test_gets.ts';
/// ```
use crate::folders_a_test_gets::TestFolder;
/// What a failed test keeps,
/// from the file beside this one.
/// What:
///     `keep_the_logs` copies a session's two logs out of the test's folder,
///     which is removed when the test ends.
/// Why:
///     A failed test leaves them for a person,
///     and the picture goes beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keepTheLogs } from './evidence_of_a_failed_test.ts';
/// ```
use crate::evidence_of_a_failed_test::keep_the_logs;
/// The type of a value in the environment.
/// What:
///     `OsStr` is text as the operating system holds it,
///     which need not be valid Unicode.
///     Its siblings are `str` (always valid UTF-8) and `OsString` (the owned form of `OsStr`).
/// Why:
///     The values passed to the program are mostly paths,
///     and a path is not promised to be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string` in `process.env`.
/// ```
use std::ffi::OsStr;
/// Read a stream line by line.
/// What:
///     `BufRead` is the trait that gives a buffered stream `read_line`.
/// Why:
///     The compositor answers one line for each command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline';
/// ```
use std::io::BufRead;
/// Read a stream in blocks.
/// What:
///     `BufReader` wraps a stream and keeps a block of it in memory,
///     which is what reading up to a newline needs.
/// Why:
///     `read_line` exists on it and not on the bare socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline';
/// ```
use std::io::BufReader;
/// Call the methods of a stream that write.
/// What:
///     `Write` is the standard trait (a set of methods,
/// like a TS interface) that gives a stream `write_all`.
///     A method of a trait can be called only where the trait is imported.
/// Why:
///     Commands are written to the compositor's socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `stream.write(text)`.
/// ```
use std::io::Write;
/// Talk to the compositor.
/// What:
///     `UnixStream` is a connection over a socket that is a file on this machine.
///     Its sibling `TcpStream` is the same over the network.
/// Why:
///     The compositor takes its commands on such a socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     as `str` is to `String`.
/// Why:
///     The compositor's path is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `const folder: string`.
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns and may extend,
///     the sibling of the borrowed `Path`.
/// Why:
///     A started program keeps its folder and socket paths after the function that started it returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `let socket: string`.
/// ```
use std::path::PathBuf;
/// A started process.
/// What:
///     `Child` is the handle of a process this process started:
///     it can be asked whether it ended,
///     waited for and killed.
/// Why:
///     The test reads the compositor's exit status from it,
///     which is the program's exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;
/// Describe a process before starting it.
/// What:
///     `Command` collects a program's path,
///     arguments,
///     environment and where its output goes,
///     before the process exists.
/// Why:
///     The compositor is started with an environment built from nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;
/// How a process ended.
/// What:
///     `ExitStatus` is the answer of an ended process:
///     an exit code or the signal that killed it.
///     `.success()` on it is true for exit code 0.
/// Why:
///     The test requires the program to end well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `child.exitCode` and `child.signalCode`.
/// ```
use std::process::ExitStatus;
/// Say where a process's input and output go.
/// What:
///     `Stdio` is the choice between the parent's own stream,
///     nothing,
///     a pipe or a file.
/// Why:
///     The compositor reads nothing and writes into a log file the test can quote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StdioOptions } from 'node:child_process';
/// ```
use std::process::Stdio;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type,
///     where a bare number would leave seconds or milliseconds to guess.
/// Why:
///     Every wait in this file has a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `const limitMs: number = 60_000`.
/// ```
use std::time::Duration;
/// A moment on a clock that only goes forward.
/// What:
///     `Instant` is such a moment.
///     Its sibling `SystemTime` follows the wall clock,
///     which can jump.
/// Why:
///     A wait's limit must not move when the wall clock is corrected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;

/// What:
///     `const COMPOSITOR: &str` is a fixed text built into the program:
///     where the compositor's release build lands,
///     relative to this crate's folder.
///     `&str` is borrowed text,
///     the sibling of the owned `String`.
/// Why:
///     The `test.wayland` tasks build this file before their tests run,
///     so a test uses the compositor of this checkout.
///     Text that never changes needs no owned copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMPOSITOR = '../cli/target/release/monochromatic-nested-wayland-session';
/// ```
const COMPOSITOR: &str = "../cli/target/release/monochromatic-nested-wayland-session";

/// What:
///     How long one step may take unless a test sets another limit:
///     a window appearing,
///     a picture changing,
///     the program ending.
///     `from_secs(60)` builds the `Duration` from a count of seconds.
/// Why:
///     A whole passing test took under ten seconds on a workstation at a load of about 60 on 30 threads (2026-12-24),
///     the file manager's five seconds of waiting included,
///     so this leaves a slow runner room,
///     and a program that never gets there still fails the test within minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEP_LIMIT_MS = 60_000;
/// ```
const STEP_LIMIT: Duration = Duration::from_secs(60);

/// How long a failed test's compositor may take to close its program and leave before it is killed;
/// the compositor itself gives the program two seconds.
const QUIT_LIMIT: Duration = Duration::from_secs(10);

/// How long a wait sleeps between two looks.
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// What:
///     A record of one started compositor and the program inside it.
/// Why:
///     The later steps of a test need the same process,
///     socket and log files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Session = { compositor: ChildProcess; socket: string; folder: string };
/// ```
pub struct Session {
    /// The compositor process,
    /// which ends when the program ends and takes its exit status.
    compositor: Child,
    /// Where the compositor takes commands.
    socket: PathBuf,
    /// The test's folder,
    /// which holds the two log files.
    folder: PathBuf,
    /// How long one step of this session may take.
    /// `pub` lets a test shorten it,
    /// as the crate's own tests do for a window that never comes.
    pub step_limit: Duration,
}

/// What:
///     `fn compositor_of_this_checkout() -> PathBuf` answers where this checkout builds the compositor.
///     `->` names the type of the answer and `pub` offers the function to the tests.
/// Why:
///     A test uses the compositor that belongs to the code it tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compositorOfThisCheckout(): string
/// ```
pub fn compositor_of_this_checkout() -> PathBuf {
    // What:     `env!("CARGO_MANIFEST_DIR")` is this crate's folder, written into the program while it is built;
    //           the `!` marks a macro, code that writes code. `Path::new` views the text as a path and
    //           `.join` appends another, as `path.join` does. `::` walks a path of names, as `.` walks an object.
    // Why:      `COMPOSITOR` is relative to this crate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(import.meta.dirname, COMPOSITOR);
    // ```
    return Path::new(env!("CARGO_MANIFEST_DIR")).join(COMPOSITOR);
}

/// What:
///     Starts `program` inside a new headless compositor of this checkout,
///     with `environment` added to the few variables every program gets.
///     `&[(&str, &OsStr)]` lends a list of name and value pairs.
/// Why:
///     A test says only what it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(folder: TestFolder, program: string, environment: Array<[string, string]>): Session
/// ```
pub fn start(
    folder: &TestFolder,
    program: &str,
    environment: &[(&str, &OsStr)],
) -> Session {
    // What:     `&compositor_of_this_checkout()` lends the path the call answers to the function below.
    // Why:      Starting is written once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return startWithCompositor(compositorOfThisCheckout(), folder, program, environment);
    // ```
    return start_with_compositor(&compositor_of_this_checkout(), folder, program, environment);
}

/// What:
///     `start` with the compositor named:
///     `&Path` is a path lent to read,
///     the sibling of the owned `PathBuf`.
/// Why:
///     This is the one place that says what a started program can see of this machine,
///     and a test of a compositor that is not built names one that is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWithCompositor(compositor: string, folder: TestFolder, program: string,
///   environment: Array<[string, string]>): Session
/// ```
pub fn start_with_compositor(
    compositor: &Path,
    folder: &TestFolder,
    program: &str,
    environment: &[(&str, &OsStr)],
) -> Session {
    // What:     `assert!(condition, message)` stops the test with the message when the condition is false.
    //           `{}` in the message is filled with the next argument, `compositor.display()`,
    //           the path in printable form.
    // Why:      A test without its compositor has to fail and name it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(statSync(compositor).isFile(), `the nested compositor is not built: ${compositor}`);
    // ```
    assert!(
        compositor.is_file(),
        "the nested compositor is not built: {}; run this test through the test.wayland Pants target",
        compositor.display()
    );
    // The control socket's path.
    let socket: PathBuf = folder.runtime.join("control");
    // What:     `File::create` opens a new file to write. `std::fs::File` is its full name. It answers a
    //           `Result`, Rust's "success or error" value, and `.expect(text)` takes the success value or
    //           stops the test with that text.
    // Why:      What the compositor says goes there, apart from what the program says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = openSync(join(folder.path, 'compositor.log'), 'w');
    // ```
    let log: std::fs::File = std::fs::File::create(folder.path.join("compositor.log"))
        .expect("make the compositor's log");
    // What:     `let mut command` declares a local that may change; Rust's locals do not by default.
    //           `compositor` is already a path lent to this function, so it is passed on as it is.
    // Why:      The calls below fill it in one at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argumentsAndOptions = new CommandBuilder(compositor);
    // ```
    let mut command: Command = Command::new(compositor);
    // What:     `.args([...])` appends arguments and `.arg(x)` one. After `--` comes the program the
    //           compositor hosts: a shell that sends both outputs into the file `$1`
    //           and then becomes the program `$0` (`exec`), so the exit status is the program's own.
    //           `--color-scheme light` gives the program a session bus that only this compositor serves,
    //           with the settings portal every desktop has, answering "light".
    // Why:      The program's lines are read apart from the compositor's. Without the portal the terminal's window
    //           decorations log an error at each start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = ['--headless', '--gpu', 'software', '--color-scheme', 'light', '--socket', socket,
    //   '--', '/bin/sh', '-c', 'exec "$0" >"$1" 2>&1', program, programLog];
    // ```
    command
        .args([
            "--headless",
            "--gpu",
            "software",
            "--color-scheme",
            "light",
            "--socket",
        ])
        .arg(&socket)
        .args(["--", "/bin/sh", "-c", "exec \"$0\" >\"$1\" 2>&1", program])
        .arg(folder.path.join("program.log"));
    // What:     `.env_clear()` drops every variable the test itself has; `.env(name, value)` sets one.
    //           `.envs(list)` sets all of `environment`; `.iter().copied()` walks the list and copies each
    //           borrowed pair into a pair.
    // Why:      Nothing of the desktop reaches the program: no display, no session bus, no runtime folder
    //           holding a socket of either. `NO_COLOR` keeps the log lines plain text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = { PATH: process.env.PATH, HOME: folder.home(), XDG_RUNTIME_DIR: folder.runtime,
    //   LANG: 'C.UTF-8', NO_COLOR: '1', ...Object.fromEntries(environment) };
    // ```
    command
        .env_clear()
        .env("PATH", std::env::var_os("PATH").expect("PATH is set"))
        .env("HOME", folder.home())
        .env("XDG_RUNTIME_DIR", &folder.runtime)
        .env("LANG", "C.UTF-8")
        .env("NO_COLOR", "1")
        .envs(environment.iter().copied());
    // What:     `.current_dir` is the folder the process starts in. `Stdio::null()` is no input.
    //           `log.try_clone()` is a second handle on the same file, because standard output and
    //           standard error each take one of their own.
    // Why:      A desktop starts a program in its `HOME`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { cwd: folder.home(), stdio: ['ignore', log, log] };
    // ```
    command
        .current_dir(folder.home())
        .stdin(Stdio::null())
        .stdout(
            log.try_clone()
                .expect("a second handle on the compositor's log"),
        )
        .stderr(log);
    // What:     `.spawn()` starts the process and answers its handle without waiting for it.
    // Why:      The test looks on while it runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(compositor, argv, options);
    // ```
    let child: Child = command.spawn().expect("start the nested compositor");
    // What:     `folder.path.clone()` copies the path into one the record owns.
    // Why:      The steps that follow need all three.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { compositor: child, socket, folder: folder.path, stepLimit: STEP_LIMIT_MS };
    // ```
    return Session {
        compositor: child,
        socket,
        folder: folder.path.clone(),
        step_limit: STEP_LIMIT,
    };
}

/// What:
///     `impl Session { ... }` adds the steps of a test to the record,
///     as the body of a TS `class` does.
///     `&self` is `this` lent to read,
///     and `&mut self` is `this` lent to change.
/// Why:
///     Each step is a call on the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Session { /* methods */ }
/// ```
impl Session {
    /// What:
    ///     Sends one command line to the compositor and answers its one reply line,
    ///     or nothing (`None`) while the compositor is not listening.
    /// Why:
    ///     The first looks come before the socket exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tryRequest(command: string): string | undefined
    /// ```
    fn try_request(
        &self,
        command: &str,
    ) -> Option<String> {
        // What:     `.ok()?` turns a `Result` into an `Option` and returns `None` at once on an error.
        // Why:      A refused connection means "not listening".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let stream; try { stream = createConnection(this.socket); } catch { return undefined; }
        // ```
        let mut stream: UnixStream = UnixStream::connect(&self.socket).ok()?;
        // What:     `Some(value)` is "there is a value", one of the two cases of an `Option`, Rust's "a value or
        //           nothing".
        // Why:      It sets a read limit; a silent compositor then ends the read with an error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stream.setTimeout(this.stepLimitMs);
        // ```
        stream.set_read_timeout(Some(self.step_limit)).ok()?;
        // What:     `format!` builds text from a template, with `{command}` the variable of that name.
        //           `write_all` sends every byte and `.as_bytes()` views the text as bytes.
        // Why:      The protocol is one command on one line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stream.write(`${command}\n`);
        // ```
        stream.write_all(format!("{command}\n").as_bytes()).ok()?;
        // What:     `String::new()` is an empty owned text the read fills; `&mut reply` lends it to be written.
        // Why:      One reply is one line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reply = await readLine(stream);
        // ```
        let mut reply: String = String::new();
        BufReader::new(stream).read_line(&mut reply).ok()?;
        // `.trim_end()` drops the newline and `.to_owned()` copies the rest into text the caller keeps.
        return Some(reply.trim_end().to_owned());
    }

    /// What:
    ///     Sends one command and answers the compositor's reply line,
    ///     or empty text while the compositor is not listening.
    ///     `pub` lets the test files call it.
    /// Why:
    ///     A test takes pictures and closes windows through it and compares the reply with `ok`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ask(command: string): string
    /// ```
    pub fn ask(
        &self,
        command: &str,
    ) -> String {
        // What:     `.unwrap_or_default()` takes the text out of `Some`, or gives empty text where there is none.
        // Why:      Empty text never equals a reply, so a comparison with it fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.tryRequest(command) ?? '';
        // ```
        return self.try_request(command).unwrap_or_default();
    }

    /// What:
    ///     The compositor's record of the windows the program has drawn into,
    ///     such as `ok 1 index=0 app-id=... title=... focused=true`,
    ///     or empty text while it is not listening.
    /// Why:
    ///     A test waits for the program's own window before it looks at it or closes it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// windows(): string
    /// ```
    pub fn windows(&self) -> String {
        return self.ask("windows");
    }

    /// What:
    ///     Looks again and again until `seen` answers true.
    ///     `impl FnMut(&Session) -> bool` is any function or closure that takes the session and answers yes or no.
    /// Why:
    ///     A program draws when it is ready;
    ///     there is no event a test could wait on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitUntil(what: string, seen: (session: Session) => boolean): void
    /// ```
    pub fn wait_until(
        &mut self,
        what: &str,
        mut seen: impl FnMut(&Session) -> bool,
    ) {
        // The moment the wait began.
        let began: Instant = Instant::now();
        // What:     `while !seen(self)` repeats the body while the answer is false; `!` before a value is "not".
        // Why:      Nothing else tells the test that the program got there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (!seen(this)) { /* check the limits, then sleep */ }
        // ```
        while !seen(self) {
            // What:     `let ended: Option<ExitStatus>` holds how the compositor ended, or `None` while it runs.
            //           `{ended:?}` prints a value in its debugging form.
            // Why:      A program that crashed will never show what is waited for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assert(this.compositor.exitCode === null, `the program ended before ${what}`);
            // ```
            let ended: Option<ExitStatus> = self.ended();
            assert!(
                ended.is_none(),
                "the program ended ({ended:?}) before any {what}\n{}",
                self.logs()
            );
            // `.elapsed()` is the time since `began`.
            assert!(
                began.elapsed() < self.step_limit,
                "no {what} within {:?}\n{}",
                self.step_limit,
                self.logs()
            );
            // `std::thread::sleep` stops this test's thread for a moment.
            std::thread::sleep(LOOK_EVERY);
        }
    }

    /// What:
    ///     Waits for the program to end on its own,
    ///     requires exit status 0 and answers what the program wrote.
    ///     `mut self` without `&` takes the record itself:
    ///     after this call the test cannot use it again.
    /// Why:
    ///     The end of the program is the end of the session.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForEnd(): string
    /// ```
    pub fn wait_for_end(mut self) -> String {
        // The moment the wait began.
        let began: Instant = Instant::now();
        // What:     `loop { ... }` repeats until `break value`, and the whole loop then has that value.
        //           `if let Some(status) = ...` runs its block only when there is a status, under that name.
        // Why:      A program still running after the limit ignored the request to end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let status; while ((status = this.compositor.exitCode) === null) { /* check the limit, sleep */ }
        // ```
        let status: ExitStatus = loop {
            if let Some(status) = self.ended() {
                break status;
            }
            assert!(
                began.elapsed() < self.step_limit,
                "the program did not end within {:?}\n{}",
                self.step_limit,
                self.logs()
            );
            std::thread::sleep(LOOK_EVERY);
        };
        // `.success()` is true for exit status 0.
        assert!(
            status.success(),
            "the program ended with {status}\n{}",
            self.logs()
        );
        // `read_to_string` reads a whole text file.
        return std::fs::read_to_string(self.folder.join("program.log"))
            .expect("read the program's log");
    }

    /// What:
    ///     How the compositor ended,
    ///     or nothing while it runs.
    ///     `try_wait` asks without waiting.
    /// Why:
    ///     Every wait has to notice an end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ended(): number | undefined
    /// ```
    fn ended(&mut self) -> Option<ExitStatus> {
        return self
            .compositor
            .try_wait()
            .expect("ask whether the compositor ended");
    }

    /// What:
    ///     The text of the program's log and of the compositor's log,
    ///     each under its name,
    ///     for a failure message.
    /// Why:
    ///     The folder is removed when the test ends,
    ///     so the message has to carry them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// logs(): string
    /// ```
    pub fn logs(&self) -> String {
        // A log not yet made reads as empty text.
        let program: String =
            std::fs::read_to_string(self.folder.join("program.log")).unwrap_or_default();
        let compositor: String =
            std::fs::read_to_string(self.folder.join("compositor.log")).unwrap_or_default();
        return format!(
            "--- the program wrote:\n{program}\n--- the compositor wrote:\n{compositor}"
        );
    }
}

/// What:
///     A second `impl Session` block,
///     which adds one more step to the record.
///     `&mut self` is `this`,
///     lent to change.
/// Why:
///     Only the session can ask its compositor for a picture,
///     and only while the compositor runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// private keepEvidence(): void
/// ```
impl Session {
    /// Keeps what a person needs to see why a test failed:
    /// both logs,
    /// and a picture of the window when the compositor still runs to make one.
    fn keep_evidence(&mut self) {
        // What:     `let Some(x) = ... else { return; };` takes the value out of "a value or nothing" and
        //           leaves the function when there is nothing. `&self.folder` lends the test's folder.
        // Why:      Without a folder there is nowhere to put a picture either.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const evidence = keepTheLogs(this.folder); if (evidence === undefined) return;
        // ```
        let Some(evidence) = keep_the_logs(&self.folder) else {
            return;
        };
        // `.is_some()` asks whether the compositor has ended; one that has can make no picture.
        if self.ended().is_some() {
            return;
        }
        // `.join` names the picture inside the evidence folder.
        let picture: PathBuf = evidence.join("window.png");
        // What:     `format!` builds text from a template; `{}` takes the next argument, `.display()` is the
        //           printable form of a path and `&` lends the text.
        // Why:      `screenshot <path>` is the compositor's command for a picture of its screen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = this.ask(`screenshot ${picture}`);
        // ```
        let answer: String = self.ask(&format!("screenshot {}", picture.display()));
        // What:     `eprintln!` prints a line on standard error; `{answer}` puts the variable of that name in.
        // Why:      The output of a failed test says where its picture is, or why there is none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`the picture of the window: ${picture} (${answer})`);
        // ```
        eprintln!(
            "the picture of the window: {} ({answer})",
            picture.display()
        );
    }
}

/// What:
///     A test that failed leaves a running compositor behind;
///     this ends it when the record goes out of scope.
/// Why:
///     No process of a test may outlive it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void
/// ```
impl Drop for Session {
    /// Asks the compositor to close the program and leave,
    /// and kills it when it does not.
    fn drop(&mut self) {
        // What:     `std::thread::panicking()` answers whether this value is dropped because a failed
        //           assertion is unwinding the test.
        // Why:      What a person needs to see why is taken first, while the compositor still runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (testIsFailing) this.keepEvidence();
        // ```
        if std::thread::panicking() {
            self.keep_evidence();
        }
        // The usual case: it already ended.
        if self.ended().is_some() {
            return;
        }
        // What:     `let _ = ...` discards the answer of a call.
        // Why:      `quit` closes the program, forces it after the compositor's own grace period and leaves;
        //           whether the request arrived shows in whether the compositor ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.tryRequest('quit');
        // ```
        let _ = self.try_request("quit");
        let began: Instant = Instant::now();
        // `&&` is "and", as in TS.
        while self.ended().is_none() && began.elapsed() < QUIT_LIMIT {
            std::thread::sleep(LOOK_EVERY);
        }
        if self.ended().is_none() {
            // What:     `.kill()` ends the process at once and `.wait()` collects it.
            // Why:      A compositor that no longer answers would otherwise stay.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.compositor.kill('SIGKILL'); await once(this.compositor, 'exit');
            // ```
            let _ = self.compositor.kill();
            let _ = self.compositor.wait();
        }
    }
}
