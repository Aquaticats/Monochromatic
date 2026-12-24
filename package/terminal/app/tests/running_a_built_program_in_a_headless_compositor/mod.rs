//! Starts a built window program inside the repository's nested Wayland compositor,
//! as a desktop would start it,
//! and waits for what it does.
//!
//! The terminal's test and the file manager's test both use this file;
//! the file manager's test names it with `#[path]`.
//!
//! The compositor (`package/nested-wayland-session/cli`) runs with `--headless --gpu software`:
//! it needs no display and no graphics card,
//! and no window appears on any desktop.
//! The program gets a `HOME` and an `XDG_RUNTIME_DIR` of its own,
//! a session bus with a settings portal that only this compositor serves (`--color-scheme light`),
//! and none of the variables of the desktop that runs the test
//! (no `DISPLAY`,
//! no `WAYLAND_DISPLAY`,
//! no `DBUS_SESSION_BUS_ADDRESS`).
//!
//! The program and the compositor are ended and the test's folders are removed when the test ends,
//! whether it passes or fails.
//!
//! The repository's library of throwaway test folders is not used here:
//! the terminal's container build mounts only the terminal's package,
//! so a dependency outside it would stop that build.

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
/// Make a folder only this user can open.
/// What:
///     `DirBuilderExt` is the Unix addition to the standard folder builder that adds `.mode(bits)`.
/// Why:
///     The compositor's control socket accepts any command from whoever can reach it,
///     so its folder is made with no access for others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises'; // mkdir(path, { mode: 0o700 })
/// ```
use std::os::unix::fs::DirBuilderExt;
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
///     The functions here read the test's folder and keep nothing of it.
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
///     `const COMPOSITOR: &str` is a fixed text built into the test:
///     where the compositor's release build lands,
///     relative to a package two folders under `package/`.
///     `&str` is borrowed text,
///     the sibling of the owned `String`.
/// Why:
///     The `test.wayland` task builds this file before the test runs,
///     so the test uses the compositor of this checkout.
///     Text that never changes needs no owned copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMPOSITOR = '../../nested-wayland-session/cli/target/release/monochromatic-nested-wayland-session';
/// ```
const COMPOSITOR: &str =
    "../../nested-wayland-session/cli/target/release/monochromatic-nested-wayland-session";

/// What:
///     How long one step may take:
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
///     A record of the two folders of one test.
///     `pub` lets the test files that include this module name it and its fields.
/// Why:
///     Both are removed when the record goes out of scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestFolder = { path: string; runtime: string; [Symbol.dispose](): void };
/// ```
pub struct TestFolder {
    /// The test's own folder,
    /// under the folder Cargo gives a test for its files.
    pub path: PathBuf,
    /// The program's `XDG_RUNTIME_DIR`,
    /// short enough for a Unix socket's path.
    runtime: PathBuf,
}

/// What:
///     `impl TestFolder { ... }` adds functions to the record,
///     as the body of a TS `class` does.
///     `Self` is the record's own type.
/// Why:
///     Making the folders and naming the home in them belong to the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TestFolder { /* methods */ }
/// ```
impl TestFolder {
    /// What:
    ///     Makes the two folders of the test called `name`,
    ///     with a `home` in the first.
    /// Why:
    ///     The test writes its fixtures there before it starts the program.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static create(name: string): TestFolder
    /// ```
    pub fn new(name: &str) -> Self {
        // What:     `env!("CARGO_TARGET_TMPDIR")` is a folder under Cargo's build folder for a test's files,
        //           written into the test while it is built. `PathBuf::from` turns that text into an owned path,
        //           `.join` appends a name and `format!` builds text from a template; the `!` marks a macro,
        //           code that writes code. `::` walks a path of modules, as `.` walks an object.
        // Why:      The name and the process number keep two runs apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(buildFolderForTests, `${name}-${process.pid}`);
        // ```
        let path: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("{name}-{}", std::process::id()));
        // What:     `let _ = ...` discards the answer, a `Result` ("success or error"). `&path` lends the path.
        // Why:      A killed run may have left a folder of the same name; no folder is the usual case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rmSync(path, { recursive: true, force: true });
        // ```
        let _ = std::fs::remove_dir_all(&path);
        // What:     `.expect(text)` takes the success value of a `Result` or stops the test with that text.
        // Why:      The program's `HOME` has to exist before it starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(join(path, 'home'), { recursive: true }); // throws on failure
        // ```
        std::fs::create_dir_all(path.join("home")).expect("make the program's home folder");
        // What:     `return Self { path, runtime: ... }` builds the record; `path` alone is short for `path: path`.
        // Why:      The caller holds it as long as the folders are needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { path, runtime: shortPrivateFolder() };
        // ```
        return Self {
            path,
            runtime: short_private_folder(),
        };
    }

    /// What:
    ///     The `HOME` the program gets.
    ///     `&self` is `this`,
    ///     lent to read.
    /// Why:
    ///     The test and this module have to agree on it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// home(): string
    /// ```
    pub fn home(&self) -> PathBuf {
        return self.path.join("home");
    }
}

/// What:
///     `impl Drop for TestFolder` says what happens when the record goes out of scope,
///     also when a failed assertion unwinds the test.
///     `&mut self` is `this`,
///     lent to change.
/// Why:
///     A test leaves no folder behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void
/// ```
impl Drop for TestFolder {
    /// Removes both folders;
    /// a folder that cannot be removed stays,
    /// and the next run of this test with this process number removes it.
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.runtime);
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// What:
///     Makes a folder with a short path that only this user can open,
///     under the desktop's `XDG_RUNTIME_DIR` when there is one and under `~/temp/agent` otherwise.
/// Why:
///     The compositor's sockets live there.
///     A Unix socket's path holds 107 bytes at most,
///     which a folder under the build folder exceeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortPrivateFolder(): string
/// ```
fn short_private_folder() -> PathBuf {
    // What:     `match value { Some(x) => ..., None => ... }` branches on an `Option`,
    //           Rust's "a value or nothing". `std::env::var_os` answers `Some` when the variable is set.
    // Why:      A runner without a login session has no `XDG_RUNTIME_DIR`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = process.env.XDG_RUNTIME_DIR ?? join(process.env.HOME!, 'temp/agent');
    // ```
    let parent: PathBuf = match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(runtime) => PathBuf::from(runtime),
        None => PathBuf::from(std::env::var_os("HOME").expect("HOME is set")).join("temp/agent"),
    };
    // What:     `SystemTime::now().duration_since(UNIX_EPOCH)` is the time since 1970, an error only if the clock
    //           is set before then. `.subsec_nanos()` is its part below one second, as a `u32`, an unsigned
    //           whole number of 32 bits (not `u64`: it stays below a thousand million).
    // Why:      Two tests running at once must not share a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nanoseconds = Number(process.hrtime.bigint() % 1_000_000_000n);
    // ```
    let nanoseconds: u32 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is past 1970")
        .subsec_nanos();
    // `{nanoseconds}` in the template is the variable of that name.
    let folder: PathBuf = parent.join(format!("nws-{}-{nanoseconds}", std::process::id()));
    // What:     `DirBuilder::new()` is a folder-making request that is set up and then run.
    //           `.recursive(true)` also makes missing parents and `.mode(0o700)` gives the owner all
    //           access and others none; `0o` starts an octal number.
    // Why:      See the import of `DirBuilderExt`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(folder, { recursive: true, mode: 0o700 });
    // ```
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("make the folder of the compositor's sockets");
    return folder;
}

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
}

/// What:
///     Starts `program` inside a new headless compositor,
///     with `environment` added to the few variables every program gets.
///     `&[(&str, &OsStr)]` lends a list of name and value pairs,
///     and `->` names the type of the answer.
/// Why:
///     This is the one place that says what a started program can see of this machine.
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
    // What:     `env!("CARGO_MANIFEST_DIR")` is the folder of the package being tested,
    //           written into the test while it is built. `Path::new` views the text as a path.
    // Why:      `COMPOSITOR` is relative to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compositor = join(import.meta.dirname, COMPOSITOR);
    // ```
    let compositor: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(COMPOSITOR);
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
    // What:     `File::create` opens a new file to write. `std::fs::File` is its full name.
    // Why:      What the compositor says goes there, apart from what the program says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = openSync(join(folder.path, 'compositor.log'), 'w');
    // ```
    let log: std::fs::File = std::fs::File::create(folder.path.join("compositor.log"))
        .expect("make the compositor's log");
    // What:     `let mut command` declares a local that may change; Rust's locals do not by default.
    //           `&compositor` lends the path.
    // Why:      The calls below fill it in one at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argumentsAndOptions = new CommandBuilder(compositor);
    // ```
    let mut command: Command = Command::new(&compositor);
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
    // return { compositor: child, socket, folder: folder.path };
    // ```
    return Session {
        compositor: child,
        socket,
        folder: folder.path.clone(),
    };
}

/// What:
///     The steps of a test on a started program.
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
        // `Some(limit)` sets a read limit; a silent compositor then ends the read with an error.
        stream.set_read_timeout(Some(STEP_LIMIT)).ok()?;
        // What:     `write_all` sends every byte and `.as_bytes()` views the text as bytes.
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
    ///     Sends one command to a compositor that is listening,
    ///     and stops the test when there is no reply.
    ///     `#[allow(dead_code)]` says it is fine for one of the two including tests not to call it.
    /// Why:
    ///     The file manager's test only asks for windows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// request(command: string): string
    /// ```
    #[allow(
        dead_code,
        reason = "the terminal's test takes pictures and closes its window; the file manager's does neither"
    )]
    pub fn request(
        &self,
        command: &str,
    ) -> String {
        // What:     `.unwrap_or_else(|| ...)` takes the value out of `Some`, or runs the closure
        //           (`||` opens a function with no arguments) when there is none. `panic!` stops the test.
        // Why:      The message carries what both processes wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.tryRequest(command) ?? fail(`no reply to ${command}\n${this.logs()}`);
        // ```
        return self.try_request(command).unwrap_or_else(|| {
            panic!(
                "the compositor did not reply to {command:?}\n{}",
                self.logs()
            )
        });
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
        // `.unwrap_or_default()` gives empty text where there is no reply.
        return self.try_request("windows").unwrap_or_default();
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
                began.elapsed() < STEP_LIMIT,
                "no {what} within {STEP_LIMIT:?}\n{}",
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
                began.elapsed() < STEP_LIMIT,
                "the program did not end within {STEP_LIMIT:?}\n{}",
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
    fn logs(&self) -> String {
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
        // The usual case: it already ended.
        if self.ended().is_some() {
            return;
        }
        // `quit` closes the program, forces it after the compositor's own grace period and leaves.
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

/// What:
///     The lines of a program's log that report a failure:
///     an error from the program's own logging,
///     a crash,
///     an error `main` returned,
///     or a GLib error or critical message.
///     `Vec<&str>` is a growable list of borrowed lines,
///     and `<'a>` says the lines live as long as the log they are cut from.
/// Why:
///     A program can exit 0 after a start that went wrong;
///     the test expects no such line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesReportingAFailure(log: string): string[]
/// ```
pub fn lines_reporting_a_failure<'a>(log: &'a str) -> Vec<&'a str> {
    // What:     `.lines()` walks the text line by line, `.filter` keeps the lines the closure
    //           (`|line|` names its argument) answers true for, and `.collect()` gathers them into the list.
    //           `.iter().any(...)` asks whether one of the marks fits.
    // Why:      An empty list is a start without complaint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return log.split('\n').filter((line) =>
    //   [' ERROR ', 'panicked at', '-ERROR **', '-CRITICAL **'].some((mark) => line.includes(mark))
    //   || line.startsWith('Error:'));
    // ```
    return log
        .lines()
        .filter(|line| {
            return [" ERROR ", "panicked at", "-ERROR **", "-CRITICAL **"]
                .iter()
                .any(|mark| return line.contains(mark))
                || line.starts_with("Error:");
        })
        .collect();
}
