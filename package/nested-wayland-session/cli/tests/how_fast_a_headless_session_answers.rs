//! What:
//!     Times a headless compositor from its start until its control socket gives its first answer,
//!     against the same program's `--version`,
//!     in turns of processor time.
//! Why:
//!     A test session waits for the compositor to answer before it can do anything,
//!     and a compositor that costs much more processor time than its own start makes every session slower.
//!     Every session here is headless with the software renderer and its own runtime folder,
//!     so no window opens in anyone's session.
//!
//!     `#![cfg(target_os = "linux")]` builds this file only for Linux.
//!     The processor time of a running process is read from `/proc`, which Linux has.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (process.platform !== 'linux') process.exit(0);
//! ```
#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

/// Import the comparison of two programs that take turns.
/// What:
///     `compare_two_programs` runs a subject and a control that the shared crate
///     `package/speed-comparison-in-turns/core-rust` turns against each other,
/// and judges the ratio.
/// Why:
///     A busy computer slows both sides,
/// so the ratio says what the program costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};

/// Import what the subject is held to.
/// What:
///     `Bounds` holds the figure compared,
/// the most times allowed and how far the control may differ from itself,
///     `Figure` picks the fastest or the middle turn.
/// Why:
///     The limits of this test are its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bounds, Figure } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};

/// Import the file system calls.
/// What:
///     `fs` is the part of the standard library that makes and removes the session's folders,
///     creates its log file and reads `/proc`.
/// Why:
///     Each session has its own runtime folder,
/// home folder and log file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createReadStream, mkdirSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the reading and writing methods of streams.
/// What:
///     `Read` gives `read_line` through a buffered reader,
/// `Write` gives `write_all` and `flush`.
/// Why:
///     The compositor's protocol is one command line and one reply line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: stream.write and readline.
/// ```
use std::io::{
    BufRead,
    BufReader,
    Write,
};

/// Import the Unix socket stream.
/// What:
///     `UnixStream` is a connection over a socket file on this machine;
///     its sibling `TcpStream` is the same over the network.
/// Why:
///     The compositor takes commands on a Unix socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// Import the borrowed path type.
/// What:
///     `Path` is a path someone else owns;
/// its sibling `PathBuf` owns its text.
/// Why:
///     The helpers only read the paths they are given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a plain string.
/// ```
use std::path::Path;

/// Import the owned path type.
/// What:
///     `PathBuf` owns its text,
/// where `Path` only views one.
/// Why:
///     A session keeps its runtime and home folders until it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a plain string.
/// ```
use std::path::PathBuf;

/// Import the way to start another program and how its streams are chosen.
/// What:
///     `Child` is a started program,
/// `Command` describes one before it exists,
///     and `Stdio` says what each stream is.
/// Why:
///     The compositor runs while the test waits for its first answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Import the counter that threads can change safely and the ordering it takes.
/// What:
///     `AtomicU32` is a 32-bit whole number that threads can change at once,
///     its sibling being `std::sync::Mutex<u32>` which locks around a plain number;
///     `Ordering` says what else must be seen together with the change.
/// Why:
///     Each session gets a folder number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `let made = 0; made++` on one thread.
/// ```
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};

/// Import how long a wait may take and a moment on a clock that only goes forward.
/// What:
///     `Duration` is a span of time with its unit in the type;
/// its sibling `Instant` is a moment on a clock.
/// Why:
///     A session that never answers must fail the test instead of hanging it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()` and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     The next session folder number of this process.
/// Why:
///     Two sessions never share a socket path or a home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let foldersMade = 0;
/// ```
static FOLDERS_MADE: AtomicU32 = AtomicU32::new(0);

/// What:
///     How long a session may take to answer or to end before the test gives up.
/// Why:
///     It bounds a hang only;
///     every wait ends on its condition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_BOUND_MS = 60_000;
/// ```
const WAIT_BOUND: Duration = Duration::from_secs(60);

/// What:
///     How long a session's compositor may take to leave after `quit` before it is killed.
/// Why:
///     The compositor gives its program its own grace period;
///     a stuck one must not stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUIT_LIMIT_MS = 10_000;
/// ```
const QUIT_LIMIT: Duration = Duration::from_secs(10);

/// What:
///     The pause between two looks at the socket or at the compositor's end.
/// Why:
///     The socket appears a moment after the compositor starts,
///     and polling it adds no work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOK_AGAIN_MS = 1;
/// ```
const LOOK_AGAIN: Duration = Duration::from_millis(1);

/// What:
///     Rounds of each side thrown away first,
///     while the compositor's files get into the file cache.
/// Why:
///     A cold first start must not count in the times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 1;
/// ```
const WARM_UP_ROUNDS: usize = 1;

/// What:
///     Counted rounds of each side before the first verdict.
/// Why:
///     Five starts settle the fastest one;
///     `usize` counts them,
///     its siblings being `u32` and `u64`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS = 5;
/// ```
const COUNTED_ROUNDS: usize = 5;

/// What:
///     Counted rounds of each side before a failing verdict.
/// Why:
///     One busy moment of the computer costs more turns and not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS_AT_MOST = 15;
/// ```
const COUNTED_ROUNDS_AT_MOST: usize = 15;

/// What:
///     How far the two arms of the control may differ before the run says nothing.
/// Why:
///     A turn near the fastest is compared,
///     which a busy moment barely moves.
///     Measured 2026-12-25 (rented Google Cloud machine,
///     4 processors,
///     with nothing else to do):
///     the two arms differed by 0.5 to 8.5 percent over five runs.
///     A quarter is about three times the most of those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SPREAD_OF_THE_CONTROL = 1.25;
/// ```
const MOST_SPREAD_OF_THE_CONTROL: f64 = 1.25;

/// What:
///     Most processor time a headless start until the first answer may take,
///     as a multiple of what `--version` takes.
/// Why:
///     One and a half times the highest ratio measured on unchanged code,
///     rounded up to a hundredth.
///     Measured 2026-12-25 (rented Google Cloud machine,
///     4 processors,
///     with nothing else to do):
///     ratios 78.855 to 86.636 over five runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_THE_VERSION = 129.96;
/// ```
const MOST_TIMES_THE_VERSION: f64 = 129.96;

/// What:
///     One started headless compositor with its private folders.
/// Why:
///     The test asks the control socket while it runs and ends it when the turn is over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Session = { child: ChildProcess; runtime: string; home: string; socket: string };
/// ```
struct Session {
    /// The compositor process.
    child: Child,
    /// The private runtime folder holding the control socket.
    runtime: PathBuf,
    /// The private home folder the compositor and its program run in.
    home: PathBuf,
    /// The control socket's path.
    socket: PathBuf,
}

/// What:
///     A session ends its compositor and removes its folders when it goes out of scope.
/// Why:
///     No process or folder of a test may outlive the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Session { [Symbol.dispose]() { this.close(); } }
/// ```
impl Drop for Session {
    fn drop(&mut self) {
        // What:     `self.try_request("quit")` asks the compositor to close its program and leave;
        //           the answer is discarded and a refused connection is ignored.
        // Why:      A clean end stops the compositor's own child processes too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { this.tryRequest('quit'); } catch {}
        // ```
        let _ = try_request(self, "quit");
        // The moment the wait began.
        let began: Instant = Instant::now();
        // What:     `loop { ... break; }` repeats until the compositor has ended or the limit passed;
        //           `try_wait` asks whether it ended without waiting.
        // Why:      A compositor that leaves on its own must not be killed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (this.child.exitCode === null && performance.now() - began < QUIT_LIMIT) { await sleep(1); }
        // ```
        let mut ended = false;
        while !ended && began.elapsed() < QUIT_LIMIT {
            if self
                .child
                .try_wait()
                .expect("ask whether the compositor ended")
                .is_some()
            {
                ended = true;
            } else {
                std::thread::sleep(LOOK_AGAIN);
            }
        }
        // What:     `if !ended` kills and waits for a compositor that ignored `quit`.
        // Why:      It would otherwise stay and hold its socket open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!ended) { this.child.kill('SIGKILL'); this.child.wait(); }
        // ```
        if !ended {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        // What:     `fs::remove_dir_all` deletes the runtime and home folders and all they hold.
        // Why:      The fixture leaves no folder behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rmSync(this.runtime, { recursive: true }); rmSync(this.home, { recursive: true });
        // ```
        let _ = fs::remove_dir_all(&self.runtime);
        let _ = fs::remove_dir_all(&self.home);
    }
}

/// What:
///     Sends one command line to the session's control socket and answers its one reply line,
///     or nothing while the compositor is not listening yet.
/// Why:
///     The first successful answer is the moment the session is usable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryRequest(session: Session, command: string): string | undefined
/// ```
fn try_request(
    session: &Session,
    command: &str,
) -> Option<String> {
    // What:     `.ok()?` turns the connection's `Result` into an option and returns `None` at once on a refusal.
    // Why:      A refused connection means "not listening yet".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stream; try { stream = createConnection(session.socket); } catch { return undefined; }
    // ```
    let mut stream: UnixStream = UnixStream::connect(&session.socket).ok()?;
    // What:     `Some(WAIT_BOUND)` is the read timeout the stream is given.
    // Why:      A silent compositor then ends the read with an error instead of hanging the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stream.setTimeout(WAIT_BOUND_MS);
    // ```
    stream.set_read_timeout(Some(WAIT_BOUND)).ok()?;
    // What:     `format!("{command}\n")` builds the one line; `.as_bytes()` views it as bytes and `write_all` sends them.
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
    // const reply = readLine(stream);
    // ```
    let mut reply: String = String::new();
    BufReader::new(stream).read_line(&mut reply).ok()?;
    // What:     `.trim_end()` drops the line ending and `.to_owned()` copies the rest into owned text.
    // Why:      Callers compare the reply without its line ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return reply.trimEnd();
    // ```
    return Some(reply.trim_end().to_owned());
}

/// What:
///     Makes the two private folders of one session:
///     a short runtime folder under `XDG_RUNTIME_DIR` holding the control socket,
///     and a home folder under the target scratch folder.
/// Why:
///     A Unix socket's path is short and `XDG_RUNTIME_DIR` is the folder the compositor expects it in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sessionFolders(): [runtime: string, home: string]
/// ```
fn session_folders() -> (PathBuf, PathBuf) {
    // What:     `FOLDERS_MADE.fetch_add(1, Ordering::Relaxed)` adds one and answers the old value.
    // Why:      Every session gets its own number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = foldersMade++;
    // ```
    let number = FOLDERS_MADE.fetch_add(1, Ordering::Relaxed);
    // What:     `std::env::var_os("XDG_RUNTIME_DIR")` reads the runtime folder; `.expect(...)` stops the test when it is not set.
    // Why:      The socket path must be short, and the build folder is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = process.env.XDG_RUNTIME_DIR;
    // ```
    let runtime_base = std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set");
    // The runtime folder of this session.
    let runtime =
        PathBuf::from(runtime_base).join(format!("nws-speed-{}-{}", std::process::id(), number));
    // What:     `Path::new(env!("CARGO_TARGET_TMPDIR"))` is the scratch folder Cargo keeps for tests.
    // Why:      The home folder stays off `/tmp` and off this account's real home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = join(buildScratch, `nws-speed-home-${process.pid}-${number}`);
    // ```
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "nws-speed-home-{}-{}",
        std::process::id(),
        number
    ));
    // What:     `fs::create_dir_all` makes each folder and the ones above it.
    // Why:      The compositor creates its socket and the program's files inside them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(runtime, { recursive: true }); mkdirSync(home, { recursive: true });
    // ```
    fs::create_dir_all(&runtime).expect("make the session runtime folder");
    fs::create_dir_all(&home).expect("make the session home folder");
    // The two folders.
    return (runtime, home);
}

/// What:
///     Answers the processor time every thread of a running process has used so far,
///     read from `/proc/<pid>/task/*/schedstat`,
///     whose first field is nanoseconds.
/// Why:
///     A compositor has several threads,
///     and the first answer arrives while it still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorTimeOfRunningProcess(pid: number): number
/// ```
fn processor_time_of_running_process(pid: u32) -> Duration {
    // The total nanoseconds collected so far.
    let mut nanoseconds: u64 = 0;
    // What:     `fs::read_dir` walks the thread folders of the process, each a `Result`.
    // Why:      `/proc/<pid>/task` holds one folder per thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readdirSync(`/proc/${pid}/task`)) { ... }
    // ```
    let threads =
        fs::read_dir(format!("/proc/{pid}/task")).expect("list the threads of the compositor");
    for thread in threads {
        // What:     `thread.expect(...)` takes the entry out of its `Result`, and `.path()` is its path.
        // Why:      A thread that ended while the folder was read is skipped below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = entry.path;
        // ```
        let folder = thread.expect("read a thread entry").path();
        // What:     `if let Ok(text) = fs::read_to_string(...)` reads the thread's statistics and skips one that vanished.
        // Why:      A thread may end while the process's stats are read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let text; try { text = readFileSync(join(folder, 'schedstat'), 'utf8'); } catch { continue; }
        // ```
        if let Ok(text) = fs::read_to_string(folder.join("schedstat")) {
            // What:     `text.split_whitespace().next()` takes the first word, `parse::<u64>()` turns it into a number,
            //           and `if let Some(value) = ...` adds it only when both worked.
            // Why:      The first field is the thread's processor nanoseconds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const first = text.trim().split(/\\s+/)[0]; if (first) nanoseconds += Number(first);
            // ```
            if let Some(value) = text.split_whitespace().next().and_then(|word: &str| {
                return word.parse::<u64>().ok();
            }) {
                nanoseconds += value;
            }
        }
    }
    // What:     `assert!` ends the test when no thread reported any processor time.
    // Why:      A time of zero would make the ratio infinite and the run says nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(nanoseconds > 0);
    // ```
    assert!(
        nanoseconds > 0,
        "the compositor ran no measurable processor time"
    );
    // What:     `Duration::from_nanos(nanoseconds)` builds the span; the tail expression returns it.
    // Why:      It is the subject's turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return nanoseconds;
    // ```
    return Duration::from_nanos(nanoseconds);
}

/// What:
///     Starts one headless session,
///     waits for its first control-socket answer,
///     answers the processor time the compositor used until then,
///     and ends the session.
/// Why:
///     A test waits for exactly this answer before it starts its program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorTimeUntilFirstAnswer(): number
/// ```
fn processor_time_until_first_answer() -> Duration {
    // What:     `session_folders()` makes the runtime and home folders.
    // Why:      The session has a socket path and a home of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [runtime, home] = sessionFolders();
    // ```
    let (runtime, home) = session_folders();
    // The control socket's path.
    let socket = runtime.join("control");
    // What:     `fs::File::create` opens the session log for writing.
    // Why:      The compositor's lines go there apart from the test's output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = openSync(join(home, 'session.log'), 'w');
    // ```
    let log = fs::File::create(home.join("session.log")).expect("make the session log");
    // What:     A fresh `Command` built by `start_compositor_with_socket` below carries the path as an OS string.
    // Why:      Paths need not be UTF-8 text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = startCompositorWithSocket(runtime, home, socket, log);
    // ```
    let child = start_compositor_with_socket(&runtime, &home, &socket, &log);
    // What:     `Session { ... }` fills the record, which quits and removes the folders when dropped.
    // Why:      Every error path then ends the compositor and removes its folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const session = { child, runtime, home, socket };
    // ```
    let session = Session {
        child,
        runtime,
        home,
        socket,
    };
    // The moment the wait began.
    let began: Instant = Instant::now();
    // What:     `loop { ... }` asks for the first answer until one comes or the bound passes.
    // Why:      The socket appears a moment after the compositor starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let reply; while ((reply = tryRequest(session, 'windows')) === undefined) { if (too long) throw; sleep(1ms); }
    // ```
    loop {
        if let Some(reply) = try_request(&session, "windows") {
            // What:     `assert!` checks that the first answer says `ok`.
            // Why:      Any other line means the session is not answering correctly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assert(reply.startsWith('ok'));
            // ```
            assert!(reply.starts_with("ok"), "the first answer was {reply:?}");
            // What:     `processor_time_of_running_process(session.child.id())` reads the compositor's threads' processor time.
            // Why:      That is the turn's cost.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return processorTimeOfRunningProcess(session.child.id);
            // ```
            // The time is read before `session` drops and quits the compositor.
            let elapsed = processor_time_of_running_process(session.child.id());
            return elapsed;
        }
        // What:     `assert!` stops the test when the compositor took longer than the bound to answer.
        // Why:      A compositor that never answers must fail, not hang.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (performance.now() - began > WAIT_BOUND_MS) throw new Error('no answer');
        // ```
        assert!(
            began.elapsed() < WAIT_BOUND,
            "the compositor gave no first answer within {WAIT_BOUND:?}"
        );
        // The look again after a short pause.
        std::thread::sleep(LOOK_AGAIN);
    }
}

/// What:
///     Starts the compositor headless with a control socket,
///     the software renderer and a sleeping program.
/// Why:
///     The control socket's path is an OS string,
///     which need not be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startCompositorWithSocket(runtime: string, home: string, socket: string, log: File): Child
/// ```
fn start_compositor_with_socket(
    runtime: &Path,
    home: &Path,
    socket: &Path,
    log: &fs::File,
) -> Child {
    // What:     `Command::new(...)` names the built compositor.
    // Why:      The test starts the compositor of this checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(builtCompositor);
    // ```
    let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
    // What:     `.args([...])` adds the options, `.arg(socket)` adds the socket path,
    //           and `.args(["--", "/bin/sleep", "30"])` adds the program the compositor hosts.
    // Why:      The session stays alive until the test quits it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(['--headless', '--gpu', 'software', '--color-scheme', 'light', '--socket', socket, '--', '/bin/sleep', '30']);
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
        .arg(socket)
        .args(["--", "/bin/sleep", "30"]);
    // The environment and the streams, as every session start of the test has them.
    command
        .env_clear()
        .env("PATH", std::env::var_os("PATH").expect("PATH is set"))
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", runtime)
        .env("LANG", "C.UTF-8")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stdout(log.try_clone().expect("a second handle on the log"))
        .stderr(log.try_clone().expect("a third handle on the log"));
    // What:     `.spawn()` starts the process and answers its handle without waiting.
    // Why:      The caller looks on while it runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command.spawn();
    // ```
    return command.spawn().expect("start the nested compositor");
}

/// What:
///     Starts one program with both streams thrown away,
///     waits for it to end
///     and answers the processor time it used.
/// Why:
///     The `--version` control is a single process;
///     `wait4` reports its processor time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorTimeOfEndedProgram(command: Command): number
/// ```
fn processor_time_of_ended_program(command: &mut Command) -> Duration {
    // What:     `.stdout(Stdio::null())` and `.stderr(Stdio::null())` throw both streams away,
    //           and `.spawn()` starts the program and answers a handle to it.
    // Why:      The version text is not judged here; the status says whether it worked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = command.stdio('ignore').spawn();
    // ```
    let mut child = command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the compositor");
    // What:     `i32::try_from(child.id())` narrows the process number to the signed 32-bit number `wait4` takes;
    //           `i32` is signed, its siblings being the unsigned `u32` and the wider `i64`.
    // Why:      `wait4` takes the number as a C integer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = child.pid;
    // ```
    let pid: i32 = i32::try_from(child.id()).expect("the process number fits a C integer");
    // What:     `status` receives the exit status and `usage` the resource usage;
    //           `unsafe { std::mem::zeroed() }` fills the C record with zero bytes before the call.
    // Why:      `wait4` writes both through pointers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = new Int32Array(1); const usage = {};
    // ```
    let mut status: libc::c_int = 0;
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    // What:     `libc::wait4(pid, &mut status, 0, &mut usage)` waits for the process to end,
    //           reaps it and fills in its resource usage; `unsafe` marks the call writing through both pointers.
    // Why:      One call both waits and reports the processor time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = wait4(pid, status, 0, usage);
    // ```
    let waited = unsafe { libc::wait4(pid, &mut status, 0, &mut usage) };
    // `assert_eq!` stops the test unless `wait4` answered the very process number it waited on.
    assert_eq!(
        waited,
        pid,
        "wait4 failed: {}",
        std::io::Error::last_os_error()
    );
    // What:     `libc::WIFEXITED(status)` asks whether the program ended normally and
    //           `libc::WEXITSTATUS(status)` reads its exit code, which must be zero.
    // Why:      A program that failed at once would look fast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!exitedWithZero(status)) throw new Error(`ended with ${status}`);
    // ```
    let succeeded = libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0;
    // `assert!` ends the test when the program did not succeed.
    assert!(succeeded, "the compositor ended with status {status}");
    // What:     `child.wait()` tells the standard library the program was reaped; `wait4` already reaped it.
    // Why:      A spawned child dropped unwaited is the `zombie_processes` lint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.wait();
    // ```
    let _ = child.wait();
    // What:     `ru_utime` and `ru_stime` are the user and kernel processor time as seconds and microseconds;
    //           the casts read them as the unsigned 64-bit `u64` of `Duration`, its narrower sibling being `u32`.
    // Why:      The comparison takes a `Duration`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = usage.ru_utime.tv_sec + usage.ru_stime.tv_sec;
    // ```
    let seconds: u64 = usage.ru_utime.tv_sec as u64 + usage.ru_stime.tv_sec as u64;
    // The microseconds of both halves, added.
    let microseconds = usage.ru_utime.tv_usec + usage.ru_stime.tv_usec;
    // What:     `u32::try_from(microseconds * 1_000)` turns the sum into nanoseconds,
    //           `u32` being the unsigned 32-bit whole number `Duration` takes for nanoseconds.
    // Why:      `Duration` counts small parts in nanoseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nanoseconds = microseconds * 1000;
    // ```
    let nanoseconds: u32 =
        u32::try_from(microseconds * 1_000).expect("microseconds fit in a u32 of nanoseconds");
    // What:     `Duration::new(seconds, nanoseconds)` builds the span; the tail expression returns it.
    // Why:      It is the turn's time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seconds * 1e9 + nanoseconds;
    // ```
    return Duration::new(seconds, nanoseconds);
}

/// What:
///     The two sides that take turns:
///     a headless session's first answer and the compositor's `--version`.
/// Why:
///     The control is the same program starting without compositor work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AFirstAnswerAndVersion = Record<string, never>;
/// ```
struct AFirstAnswerAndVersion;

/// What:
///     `impl TimeASide for AFirstAnswerAndVersion` gives the comparison the method it asks for.
/// Why:
///     Both turns start the same built compositor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AFirstAnswerAndVersion { time(side: 'subject' | 'control'): number }
/// ```
impl TimeASide for AFirstAnswerAndVersion {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What:     `side == Side::Subject` asks whether this turn is the program under test.
        // Why:      The subject starts a headless session and the control only answers its version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (side === 'subject') { ... }
        // ```
        if side == Side::Subject {
            // What:     `processor_time_until_first_answer()` starts a session, waits for its first answer and ends it.
            // Why:      That is the subject's turn.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return processorTimeUntilFirstAnswer();
            // ```
            return processor_time_until_first_answer();
        }
        // What:     `Command::new(...)` names the built compositor with `--version` as its only argument.
        // Why:      It pays the program's own start without compositor work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = new Command(builtCompositor, ['--version']);
        // ```
        let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
        command.arg("--version");
        // The control's processor time.
        return processor_time_of_ended_program(&mut command);
    }
}

/// What:
///     `#[test]` registers this function as a test;
///     it fails when a headless session's first answer takes
///     more processor time than the bound allows beside the compositor's `--version`.
/// Why:
///     A slower start is a slower wait for every test session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a headless session answers within the bound beside its own version', () => {});
/// ```
#[test]
fn a_headless_session_answers_within_the_bound_beside_its_own_version() {
    // What:     `AFirstAnswerAndVersion` makes the record the comparison asks for turns.
    // Why:      Its two sides need no fixture of their own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = {};
    // ```
    let mut programs = AFirstAnswerAndVersion;
    // What:     `compare_two_programs` takes the turns and answers a judgement;
    //           `.expect_within` prints its numbers and stops the test unless within the bound.
    // Why:      Every run leaves the ratio it was judged on in the log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compareTwoPrograms(programs, rounds, bounds).expectWithin('a headless session against its version');
    // ```
    compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_THE_VERSION,
            most_control_spread: MOST_SPREAD_OF_THE_CONTROL,
        },
    )
    .expect_within("speed: a headless session's first answer against its version, processor time");
}
