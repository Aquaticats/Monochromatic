//! Tests of the listening server:
//! the accepting thread never waits for a handler,
//! a client beyond the handler limit hears "full",
//! a client is served or refused when descriptors or threads run out,
//! and a stopping server closes its door before it waits for its handlers.

/// A listening server under test.
/// What:
///     `listen` binds the socket and returns the listener this file serves.
/// Why:
///     Every test starts a real server on an address of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listen } from './connection_listener_on_unix.ts';
/// ```
use super::listen;
/// Build an address from a program name and folder.
/// What:
///     `address_for` hashes a program's name and the account's folder into an address.
/// Why:
///     Tests that only need a listener take an address no other test uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addressFor } from './connection_address_on_unix.ts';
/// ```
use crate::connection_address_on_unix::address_for;
/// An address and the platform address inside it.
/// What:
///     `Address` is what a server listens on and a client connects to;
///     `address_at_path` makes an address for a socket file,
///     which lets a test connect without the library's answer.
/// Why:
///     The open-file test queues a raw connection before lowering its own limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Address, addressAtPath } from './connection_address_on_unix.ts';
/// ```
#[cfg(target_os = "linux")]
use crate::connection_address_on_unix::{
    Address,
    address_at_path,
};
/// The client's side of the connection.
/// What:
///     `connect` takes a connection only after the server's answer.
/// Why:
///     The tests read the answers the server can give,
///     and a full server turns the next client away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect } from './connection_on_unix.ts';
/// ```
use crate::connection_on_unix::connect;
/// Read one message.
/// What:
///     `read_message` reads a field list written by `write_message`.
/// Why:
///     The open-file test reads the raw server's turn-away message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage } from './messages.ts';
/// ```
use crate::messages::read_message;
/// The standard library's error record.
/// What:
///     `Error` carries the operating system's failure kind;
///     `ErrorKind` names that kind.
/// Why:
///     The tests tell "full" from "ending" by the error kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io::ErrorKind;
/// The reading methods of the standard library.
/// What:
///     `Read` gives `read_to_end`.
/// Why:
///     A test reads a handler's answer whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from 'node:stream';
/// ```
use std::io::Read;
/// The writing methods of a connection.
/// What:
///     `Write` gives `write_all` and `flush`.
/// Why:
///     A client sends a request and a handler answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from 'node:stream';
/// ```
use std::io::Write;
/// The number behind an open descriptor.
/// What:
///     `AsRawFd` lends the kernel's number for a file.
///     Its sibling is `AsFd`,
/// which lends the descriptor as a handle.
/// Why:
///     The open-file test checks whether an opened descriptor filled a number below the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number from `fs.openSync`.
/// ```
#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The socket file's path is only used to connect and to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this test owns.
/// Why:
///     The short folder for a socket file is made by the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
#[cfg(target_os = "linux")]
use std::path::PathBuf;
/// A value shared between threads.
/// What:
///     `Arc` is a counted reference freed when its last clone goes.
///     Its siblings are `Rc` (one thread only) and `Box` (one owner).
/// Why:
///     Handlers and the test share the barriers and counters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: every object is a shared reference.
/// ```
use std::sync::Arc;
/// A whole number that threads change safely.
/// What:
///     `AtomicUsize` is a count the size of an address that several threads may change at once.
///     Its siblings are `AtomicBool`,
/// `Mutex` and `Cell`.
/// Why:
///     A handler counts its calls without a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: plain `let` values shared by threads do not exist.
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// A list of two ends for sending values between threads.
/// What:
///     `mpsc` is the standard multi-producer single-consumer channel.
/// Why:
///     The tests carry a thread's outcome back to the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `MessageChannel`.
/// ```
use std::sync::mpsc;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
///     Its sibling is a bare number whose unit is the reader's guess.
/// Why:
///     Every wait in this file has a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;
/// A moment on the clock.
/// What:
///     `Instant` is a moment the clock can subtract another from.
/// Why:
///     The retry after a panicking handler ends at a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;

/// A program name every test builds its address from.
/// What:
///     `PROGRAM` is the name a test uses for its server.
/// Why:
///     The address is made from a program's name and the account's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM = 'a-test-program';
/// ```
const PROGRAM: &str = "a-test-program";

/// How long one client's connect or read may take.
/// What:
///     `PATIENCE` is ten seconds.
/// Why:
///     No test may wait forever for a server that never answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATIENCE = 10_000;
/// ```
const PATIENCE: Duration = Duration::from_secs(10);

/// How long one test waits for another thread to reach its next step.
/// What:
///     `WAIT` is two seconds.
/// Why:
///     A failing state must fail the test soon instead of hanging the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT = 2_000;
/// ```
const WAIT: Duration = Duration::from_secs(2);

/// How long a test watches the open-file count of a full server with nobody waiting.
/// What:
///     `HOLD_WATCH` is 300 milliseconds.
/// Why:
///     A reserve given up for an empty accept frees its number within a few milliseconds,
///     and a held reserve keeps the count full for this whole watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOLD_WATCH = 300;
/// ```
#[cfg(target_os = "linux")]
const HOLD_WATCH: Duration = Duration::from_millis(300);

/// An address no other test or program uses.
/// What:
///     `format!` builds text from a template.
/// Why:
///     The folder is only a name and never made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unusedFolder = (name: string) => `/nonexistent/${name}-${process.pid}`;
/// ```
fn unused_folder(name: &str) -> String {
    // The process number keeps two test processes apart.
    return format!(
        "/nonexistent/connection-listener-test-{}-{name}",
        std::process::id()
    );
}

/// An address whose platform shape is a socket file at `path`.
/// What:
///     `Address(Bind::Path(...))` wraps the path address.
/// Why:
///     The test server's socket file lets the parent count its descriptors from `/proc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathAddress = (path: string) => ({ bind: { kind: 'path', path } });
/// ```
#[cfg(target_os = "linux")]
fn path_address(path: &Path) -> Address {
    return address_at_path(path);
}

/// A short folder for a socket file this test makes.
/// What:
///     `PathBuf` is the folder under the test harness's temporary folder.
/// Why:
///     A Unix socket path fits in 107 bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortDirectory = (name: string) => mkdirSync(join(tmpdir(), `${name}-${process.pid}`));
/// ```
#[cfg(target_os = "linux")]
fn short_directory(name: &str) -> std::io::Result<PathBuf> {
    // `TMPDIR` is the private temporary folder the test harness set before main.
    let temporary_folder = std::env::var_os("TMPDIR")
        .map(PathBuf::from)
        .expect("TMPDIR is set by the test harness");
    // `.join(...)` names the folder inside it.
    let directory = temporary_folder.join(format!("cl-{}-{name}", std::process::id()));
    // `.create_dir_all` makes the folder and any parents above it.
    std::fs::create_dir_all(&directory)?;
    // `Ok(...)` wraps the folder as a success.
    return Ok(directory);
}

/// What:
///     Runs `body` in a child process of this test binary,
///     and fails when that child fails.
///     `module_path!` names the module this file is compiled under,
///     which is part of libtest's test name.
/// Why:
///     Lowering a process's descriptor or thread limit reaches every thread of the process,
///     so the test doing that runs alone in a child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runInChild(testName: string, body: () => void): void {
///   if (process.env.CHILD) { body(); return; }
///   const child = spawnSync(process.execPath, ['--exact', `${modulePath}::${testName}`, '--nocapture'], { env: { ...process.env, CHILD: '1' } });
///   if (child.status !== 0) throw new Error(child.stderr.toString());
/// }
/// ```
fn test_path_of(test_name: &str) -> String {
    // `module_path!` starts with the crate's name, which libtest leaves out of a test's name.
    let module_name: &str = module_path!()
        .split_once("::")
        .map_or(module_path!(), |(_crate_name, rest)| return rest);
    // `format!` builds libtest's exact test name from this module and the function's name.
    return format!("{module_name}::{test_name}");
}

/// What:
///     Runs `body` in a child process of this test binary,
///     and fails when that child fails.
/// Why:
///     Lowering a process's descriptor or thread limit reaches every thread of the process,
///     so the test doing that runs alone in a child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runInChild(testName: string, body: () => void): void {
///   if (process.env.CHILD) { body(); return; }
///   const child = spawnSync(process.execPath, ['--exact', `${modulePath}::${testName}`, '--nocapture'], { env: { ...process.env, CHILD: '1' } });
///   if (child.status !== 0) throw new Error(child.stderr.toString());
/// }
/// ```
fn run_in_child(
    test_name: &str,
    body: impl FnOnce() -> std::io::Result<()>,
) -> std::io::Result<()> {
    // `CHILD_VARIABLE` is a fixed name this file sets for its own child.
    const CHILD_VARIABLE: &str = "CONNECTION_LISTENER_TEST_CHILD";
    // `.var_os` answers whether the child marker is set.
    if std::env::var_os(CHILD_VARIABLE).is_some() {
        // The child is the process with the lowered limit, so the body runs here.
        return body();
    }
    // The exact libtest name of the test runs in the child.
    let test_path: String = test_path_of(test_name);
    // `.current_exe()` is this test binary's path.
    let program = std::env::current_exe().expect("this test binary's path");
    // `Command::new` starts the same test binary; `.arg` adds its arguments.
    let output = std::process::Command::new(program)
        .arg("--exact")
        .arg(test_path.as_str())
        .arg("--nocapture")
        .env(CHILD_VARIABLE, "1")
        .output()
        .expect("start this test in a child process");
    // `.from_utf8_lossy` shows the child's bytes as text.
    let stdout = String::from_utf8_lossy(output.stdout.as_slice());
    let stderr = String::from_utf8_lossy(output.stderr.as_slice());
    // `.success()` is true when the child's status is zero.
    if !output.status.success() {
        panic!("the child running {test_name} failed:\n{stdout}\n{stderr}");
    }
    // A libtest filter that names no test runs zero tests and still succeeds; demand that one passed.
    if !stdout.contains("1 passed") {
        panic!("the child ran no test named {test_name}:\n{stdout}\n{stderr}");
    }
    // `Ok(())` is the parent's success after the child passed one test.
    return Ok(());
}

/// A switch threads wait on until one opens it.
/// What:
///     `Gate` holds a true-or-false under a lock with a condition variable beside it.
///     Its siblings are `Barrier` (a fixed count meets once) and channels.
/// Why:
///     A test knows a handler started and later lets every waiting handler pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Gate { constructor(private open = false) {} openIt() { this.open = true; notifyAll(); } wait() { while (!this.open) await changed; } }
/// ```
struct Gate {
    /// The boolean that turns true once the gate opens.
    open: std::sync::Mutex<bool>,
    /// Wakes every waiting thread when the boolean turns true.
    changed: std::sync::Condvar,
}

/// What:
///     Open gates and wait at them.
/// Why:
///     Both a handler and the test use the same two operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gate = Gate.new();
/// ```
impl Gate {
    /// What:
    ///     Makes a closed gate in shared hands.
    /// Why:
    ///     A handler thread and the test both hold the same gate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const newGate = () => new Gate();
    /// ```
    fn new() -> Arc<Self> {
        return Arc::new(Gate {
            open: std::sync::Mutex::new(false),
            changed: std::sync::Condvar::new(),
        });
    }

    /// What:
    ///     Turns the gate open and wakes every waiting thread.
    /// Why:
    ///     A handler may wait here until the test has seen what it needed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.open = true; notifyAll();
    /// ```
    fn open(&self) {
        *self.open.lock().expect("hold the gate") = true;
        self.changed.notify_all();
    }

    /// What:
    ///     Blocks until the gate is open.
    /// Why:
    ///     The test waits until a handler has started or a handler waits until the test releases it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// while (!open) await changed;
    /// ```
    fn wait(&self) {
        let mut open = self.open.lock().expect("hold the gate");
        while !*open {
            open = self.changed.wait(open).expect("wait for the gate to open");
        }
    }
}

/// A process limit this test lowered,
/// put back when dropped.
/// What:
///     `SavedLimit` holds the resource and the limit the process had before.
/// Why:
///     A failing assertion must not leave the child without descriptors or threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SavedLimit { constructor(readonly resource: number, readonly saved: Rlimit) {} [Symbol.dispose]() { setrlimit(this.resource, this.saved); } }
/// ```
struct SavedLimit {
    /// Which limit was lowered.
    resource: rustix::process::Resource,
    /// The limit the process had before.
    saved: rustix::process::Rlimit,
}

/// What:
///     Puts the saved limit back.
/// Why:
///     A dropped guard restores the process's limit even when a test fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setRlimit(this.resource, this.saved);
/// ```
impl Drop for SavedLimit {
    /// What:
    ///     `setrlimit` asks the kernel for the saved limit.
    /// Why:
    ///     Later opens and thread starts in the child need their normal room.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setRlimit(this.resource, this.saved);
    /// ```
    fn drop(&mut self) {
        // `.expect` fails loudly when the kernel refuses to restore the limit.
        rustix::process::setrlimit(self.resource, self.saved).expect("put the process limit back");
    }
}

/// What:
///     Lowers the soft `resource` limit to `current`,
///     keeping the hard limit.
/// Why:
///     A test needs a real kernel refusal with a limit of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lowerLimit = (resource: number, current: bigint): SavedLimit => { const saved = getrlimit(resource); setrlimit(resource, { current, maximum: saved.maximum }); return new SavedLimit(resource, saved); };
/// ```
fn lower_limit(
    resource: rustix::process::Resource,
    current: u64,
) -> SavedLimit {
    // `getrlimit` answers the two numbers the kernel holds now.
    let saved = rustix::process::getrlimit(resource);
    // `setrlimit` replaces only the soft limit; the hard one stays as saved.
    rustix::process::setrlimit(
        resource,
        rustix::process::Rlimit {
            current: Some(current),
            maximum: saved.maximum,
        },
    )
    .expect("lower this process's limit");
    return SavedLimit {
        resource,
        saved,
    };
}

/// What:
///     How many descriptors this process holds now.
/// Why:
///     Filling holes below that count makes the open descriptors dense,
///     so a limit equal to the count leaves no free descriptor number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openFileCount = () => readdirSync('/proc/self/fd').length - 1;
/// ```
#[cfg(target_os = "linux")]
fn open_file_count() -> usize {
    // Linux lists open descriptors under `/proc/self/fd`; macOS under `/dev/fd`.
    let folder: &str = if cfg!(target_os = "linux") {
        "/proc/self/fd"
    } else {
        "/dev/fd"
    };
    // `.read_dir` opens the folder; the folder's own descriptor is one entry in it.
    let entries = std::fs::read_dir(folder).expect("list this process's open descriptors");
    // `.count()` takes the iterator and closes the folder's descriptor.
    let listed = entries.count();
    // The folder's own descriptor was one of the entries, so one is taken off.
    return listed.saturating_sub(1);
}

/// What:
///     Opens `/dev/null` until no descriptor number below the open count is free,
///     and answers the opened files.
/// Why:
///     Setting the open-file limit to the open count fails the next accept only when the descriptor table has no
///     hole below that count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fillDescriptorHoles = () => { const kept: File[] = []; for (;;) { const count = openFileCount(); const file = open('/dev/null'); if (fdOf(file) < count) { kept.push(file); continue; } close(file); return kept; } };
/// ```
#[cfg(target_os = "linux")]
fn fill_descriptor_holes() -> std::io::Result<Vec<std::fs::File>> {
    // `Vec::new()` holds the opened descriptors while the limit is lowered.
    let mut kept: Vec<std::fs::File> = Vec::new();
    loop {
        let count: usize = open_file_count();
        // `File::open("/dev/null")` takes the lowest free descriptor number.
        let probe = std::fs::File::open("/dev/null")?;
        // `.as_raw_fd()` is the number the kernel gave the file.
        let number: usize = probe.as_raw_fd() as usize;
        if number < count {
            kept.push(probe);
            continue;
        }
        drop(probe);
        return Ok(kept);
    }
}

/// The environment variable carrying the test server's socket path.
/// What:
///     `TEST_SERVER_SOCKET_VARIABLE` names the variable the parent sets for its child server process.
/// Why:
///     The child learns from it which socket file to bind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_SERVER_SOCKET_VARIABLE = 'CONNECTION_LISTENER_TEST_SERVER_SOCKET';
/// ```
#[cfg(target_os = "linux")]
const TEST_SERVER_SOCKET_VARIABLE: &str = "CONNECTION_LISTENER_TEST_SERVER_SOCKET";

/// The environment variable carrying the test server's ready file.
/// What:
///     `TEST_SERVER_READY_VARIABLE` names the file the child writes once it is listening.
/// Why:
///     The parent waits for that file before counting the child's descriptors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_SERVER_READY_VARIABLE = 'CONNECTION_LISTENER_TEST_SERVER_READY';
/// ```
#[cfg(target_os = "linux")]
const TEST_SERVER_READY_VARIABLE: &str = "CONNECTION_LISTENER_TEST_SERVER_READY";

/// The environment variable that tells the test server to drop its reserve.
/// What:
///     `TEST_SERVER_WITHOUT_RESERVE_VARIABLE` makes the child give its reserved descriptor up before serving.
/// Why:
///     That state shows what the server does after the reserve was lost once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_SERVER_WITHOUT_RESERVE_VARIABLE = 'CONNECTION_LISTENER_TEST_SERVER_WITHOUT_RESERVE';
/// ```
#[cfg(target_os = "linux")]
const TEST_SERVER_WITHOUT_RESERVE_VARIABLE: &str =
    "CONNECTION_LISTENER_TEST_SERVER_WITHOUT_RESERVE";

/// A server process of the test's own.
/// What:
///     `TestServer` holds the child process,
///     its address and its folder.
/// Why:
///     The test counts and lowers the descriptors of another process without touching its own table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestServer = { child: ChildProcess; address: Address; directory: string };
/// ```
#[cfg(target_os = "linux")]
struct TestServer {
    /// The child process that serves.
    child: std::process::Child,
    /// The address the child serves.
    address: Address,
    /// The folder holding the socket and ready files.
    directory: PathBuf,
}

/// What:
///     Ends the test server and removes its folder when the test ends,
///     also on failure.
/// Why:
///     A failing assertion must leave no server process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.kill(); child.wait(); rmSync(directory, { recursive: true, force: true });
/// ```
#[cfg(target_os = "linux")]
impl Drop for TestServer {
    /// What:
    ///     Kills the child this test started,
    ///     waits for it and removes the folder.
    /// Why:
    ///     The test's own child must not outlive the test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// child.kill(); child.wait(); rmSync(directory, { recursive: true, force: true });
    /// ```
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

/// What:
///     Starts a test server child process and waits until it is listening.
/// Why:
///     The open-file tests count and lower the descriptors of the server itself,
///     not of this test process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startTestServer = (name: string, withoutReserve: boolean) => { /* spawn child and wait for ready */ };
/// ```
#[cfg(target_os = "linux")]
fn start_test_server(
    name: &str,
    without_reserve: bool,
) -> std::io::Result<TestServer> {
    let directory = short_directory(name)?;
    let socket = directory.join("s");
    let address = path_address(&socket);
    let ready = directory.join("ready");
    let program = std::env::current_exe().expect("this test binary's path");
    let test_path: String = test_path_of("the_test_server");
    let mut command = std::process::Command::new(program);
    command
        .arg("--ignored")
        .arg("--exact")
        .arg(test_path.as_str())
        .arg("--nocapture")
        .env(TEST_SERVER_SOCKET_VARIABLE, socket.as_os_str())
        .env(TEST_SERVER_READY_VARIABLE, ready.as_os_str());
    if without_reserve {
        command.env(TEST_SERVER_WITHOUT_RESERVE_VARIABLE, "1");
    }
    let mut child = command.spawn()?;
    let deadline = Instant::now() + PATIENCE;
    loop {
        if ready.exists() {
            break;
        }
        if let Some(status) = child.try_wait()? {
            let _ = std::fs::remove_dir_all(&directory);
            return Err(std::io::Error::other(format!(
                "the test server ended before it was ready: {status}"
            )));
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_dir_all(&directory);
            return Err(std::io::Error::new(
                ErrorKind::TimedOut,
                "the test server was not ready within its bound",
            ));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    return Ok(TestServer {
        child,
        address,
        directory,
    });
}

/// What:
///     The server child of the open-file tests.
/// Why:
///     It serves with no handler limit,
///     so only the reserved descriptor can answer "full".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// serve(() => { connection.write('answer'); connection.end(); });
/// ```
#[cfg(target_os = "linux")]
#[test]
#[ignore = "runs only as the server process of the open-file tests"]
fn the_test_server() -> std::io::Result<()> {
    let socket = std::env::var(TEST_SERVER_SOCKET_VARIABLE).expect("the test server's socket path");
    let address = path_address(Path::new(&socket));
    let listener = listen(&address)?.expect("a free address");
    if std::env::var_os(TEST_SERVER_WITHOUT_RESERVE_VARIABLE).is_some() {
        assert!(listener.reserve.give_up(), "the reserve was given away");
    }
    let ready = PathBuf::from(
        std::env::var(TEST_SERVER_READY_VARIABLE).expect("the test server's ready file"),
    );
    let folder = ready
        .parent()
        .expect("the ready file's folder")
        .to_path_buf();
    let stop = listener.stop_handle();
    let stop_marker = folder.join("stop");
    std::thread::spawn(move || {
        while !stop_marker.exists() {
            std::thread::sleep(Duration::from_millis(10));
        }
        stop.stop_and_wait();
    });
    let free_marker = folder.join("free");
    let freeable = std::fs::File::open("/dev/null")?;
    std::thread::spawn(move || {
        while !free_marker.exists() {
            std::thread::sleep(Duration::from_millis(10));
        }
        drop(freeable);
    });
    let _fillers = fill_descriptor_holes()?;
    let writing = ready.with_extension("writing");
    std::fs::write(&writing, b"ready")?;
    std::fs::rename(&writing, &ready)?;
    let go_marker = folder.join("go");
    while !go_marker.exists() {
        std::thread::sleep(Duration::from_millis(10));
    }
    return listener.serve(usize::MAX, |mut connection| {
        let _ = connection.write_all(b"answer");
        connection.finish();
    });
}

/// What:
///     How many descriptors another process holds now.
/// Why:
///     Lowering the server's limit to that count leaves it with no free descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openFileCountOfProcess = (pid: number) => readdirSync(`/proc/${pid}/fd`).length;
/// ```
#[cfg(target_os = "linux")]
fn open_file_count_of_process(pid: u32) -> std::io::Result<usize> {
    let entries = std::fs::read_dir(format!("/proc/{pid}/fd"))?;
    return Ok(entries.count());
}

/// What:
///     The numbers of the descriptors another process holds now,
///     sorted as text.
/// Why:
///     A failing open-file control shows which descriptor numbers were free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openFileNamesOfProcess = (pid: number) => readdirSync(`/proc/${pid}/fd`).sort();
/// ```
#[cfg(target_os = "linux")]
fn open_file_names_of_process(pid: u32) -> std::io::Result<Vec<String>> {
    let mut names: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(format!("/proc/{pid}/fd"))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        let target = std::fs::read_link(format!("/proc/{pid}/fd/{name}"))
            .map(|path| return path.display().to_string())
            .unwrap_or_default();
        names.push(format!("{name}->{target}"));
    }
    names.sort();
    return Ok(names);
}

/// What:
///     The open-file limit another process holds now.
/// Why:
///     A test puts the old limit back after lowering it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openFileLimitOfProcess = (pid: number) => prlimit(pid, RLIMIT_NOFILE).old;
/// ```
#[cfg(target_os = "linux")]
fn open_file_limit_of_process(pid: u32) -> std::io::Result<libc::rlimit> {
    let mut found = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    let process = i32::try_from(pid).expect("a process number fits in i32");
    // SAFETY: `prlimit` reads a null new-limit pointer and writes only this local rlimit record.
    if unsafe {
        libc::prlimit(
            process,
            libc::RLIMIT_NOFILE,
            std::ptr::null(),
            &raw mut found,
        )
    } != 0
    {
        return Err(std::io::Error::last_os_error());
    }
    return Ok(found);
}

/// What:
///     How many of the server's descriptors have a number below its soft open-file limit,
///     and what that limit is.
/// Why:
///     A full table keeps every descriptor number below the limit held,
///     so a count below the limit proves whether the reserve is still held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFilesBelowTheLimit(pid: number): [number, bigint] {
///   const limit = openFileLimit(pid);
///   const below = readdirSync(`/proc/${pid}/fd`).filter((name) => BigInt(name) < limit).length;
///   return [below, limit];
/// }
/// ```
#[cfg(target_os = "linux")]
fn open_files_below_the_limit(pid: u32) -> std::io::Result<(usize, libc::rlim_t)> {
    let limit: libc::rlim_t = open_file_limit_of_process(pid)?.rlim_cur;
    let mut below: usize = 0;
    for entry in std::fs::read_dir(format!("/proc/{pid}/fd"))? {
        let name = entry?.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        let Ok(number) = text.parse::<libc::rlim_t>() else {
            continue;
        };
        if number < limit {
            below += 1;
        }
    }
    return Ok((below, limit));
}

/// What:
///     Sets the soft open-file limit of another process.
/// Why:
///     Keeping its hard limit lets the test lower the server's soft limit and raise it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setOpenFileLimitOfProcess = (pid: number, current: number, maximum: number) => prlimit(pid, RLIMIT_NOFILE, { current, maximum });
/// ```
#[cfg(target_os = "linux")]
fn set_open_file_limit_of_process(
    pid: u32,
    current: u64,
    maximum: u64,
) -> std::io::Result<()> {
    let limit = libc::rlimit {
        rlim_cur: current,
        rlim_max: maximum,
    };
    let process = i32::try_from(pid).expect("a process number fits in i32");
    // SAFETY: `prlimit` reads this local new-limit record and is given no old-value pointer.
    if unsafe {
        libc::prlimit(
            process,
            libc::RLIMIT_NOFILE,
            &raw const limit,
            std::ptr::null_mut(),
        )
    } != 0
    {
        return Err(std::io::Error::last_os_error());
    }
    return Ok(());
}

/// What:
///     Lowers a test server's open-file limit to its number of open descriptors.
/// Why:
///     The server then has no free descriptor and its next accept fails with EMFILE.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lowerServerLimitToOpenCount = (server: TestServer) => { const saved = limitOf(server.child.pid); setLimit(server.child.pid, count(server.child.pid), saved.max); return saved; };
/// ```
#[cfg(target_os = "linux")]
fn lower_open_file_limit_to_open_count(
    server: &TestServer
) -> std::io::Result<(libc::rlimit, usize, Vec<String>, u64)> {
    let saved = open_file_limit_of_process(server.child.id())?;
    let count = open_file_count_of_process(server.child.id())?;
    let before = open_file_names_of_process(server.child.id())?;
    let current = u64::try_from(count).expect("a descriptor count fits in u64");
    set_open_file_limit_of_process(server.child.id(), current, saved.rlim_max)?;
    let after = open_file_limit_of_process(server.child.id())?;
    return Ok((saved, count, before, after.rlim_cur));
}

/// What:
///     Puts a test server's saved open-file limit back.
/// Why:
///     The server then has free descriptors and serves its next client again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const restoreOpenFileLimit = (server: TestServer, saved: Rlimit) => setLimit(server.child.pid, saved.current, saved.max);
/// ```
#[cfg(target_os = "linux")]
fn restore_open_file_limit(
    server: &TestServer,
    saved: libc::rlimit,
) -> std::io::Result<()> {
    return set_open_file_limit_of_process(server.child.id(), saved.rlim_cur, saved.rlim_max);
}

/// What:
///     Asks the test server to stop and waits up to `bound` for its process to end.
/// Why:
///     The stop is taken by the server's own stopping thread,
///     and an ended process is the proof that the stop returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopTheServer = (server, boundMs) => { writeFileSync(stopMarker, 'stop'); return waitForExit(server, boundMs); };
/// ```
#[cfg(target_os = "linux")]
fn stop_the_test_server_and_wait_for_it(
    server: &mut TestServer,
    bound: Duration,
) -> std::io::Result<()> {
    std::fs::write(server.directory.join("stop"), b"stop")?;
    let deadline = Instant::now() + bound;
    loop {
        if let Some(status) = server.child.try_wait()? {
            if status.success() {
                return Ok(());
            }
            return Err(std::io::Error::other(format!(
                "the test server ended with a failure after the stop was asked: {status}"
            )));
        }
        if Instant::now() >= deadline {
            return Err(std::io::Error::new(
                ErrorKind::TimedOut,
                "the test server did not end within its bound after the stop was asked",
            ));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
///     A server with all its handler places taken tells the next client "full" without waiting for a handler.
/// Why:
///     All the server's work being stuck must not hold up the accepting thread or a new client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a stuck handler holds up no next client', () => { });
/// ```
#[test]
fn a_client_beyond_the_handler_limit_hears_full_while_a_handler_is_stuck() -> std::io::Result<()> {
    let address = address_for(PROGRAM, Path::new(&unused_folder("stuck")))?;
    let listener = listen(&address)?.expect("a free address");
    let stop = listener.stop_handle();
    // `Gate::new()` makes a closed gate the handler and this test share; the handler opens `started` and waits at
    // `release` until the test opens it.
    let started = Gate::new();
    let release = Gate::new();
    // `Arc::clone` shares the same gate with the handler thread.
    let handler_started = Arc::clone(&started);
    let handler_release = Arc::clone(&release);
    // `thread::spawn` runs the server on its own thread; `move` gives it the listener and gates.
    let served = std::thread::spawn(move || {
        return listener.serve(1, move |_connection| {
            handler_started.open();
            handler_release.wait();
        });
    });
    // The first client takes the one handler place; `connect` returns after the server's served answer.
    let _first = connect(&address, PATIENCE)?;
    // The test waits for the handler to start, which then waits at the release gate.
    started.wait();
    // The next client must hear "full" instead of waiting for the stuck handler.
    let second = connect(&address, PATIENCE);
    // Let the stuck handler finish, close the door, and wait for the accept loop.
    release.open();
    stop.stop_and_wait();
    served.join().expect("the serving thread ran")?;
    // `.err()` takes out any failure and `.expect` demands that the second client was turned away.
    let full = second
        .err()
        .expect("a full server turns the next client away");
    // `ErrorKind::WouldBlock` is the kind `connect` gives a full server.
    assert_eq!(
        full.kind(),
        ErrorKind::WouldBlock,
        "the next client hears full: {full}"
    );
    return Ok(());
}

/// What:
///     A client that says nothing holds its handler place,
///     and the next client hears "full".
/// Why:
///     A client that sends no request must not stop the accepting thread or take everybody's place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a silent client holds one place', () => { });
/// ```
#[test]
fn a_silent_client_holds_its_place_and_the_next_client_hears_full() -> std::io::Result<()> {
    let address = address_for(PROGRAM, Path::new(&unused_folder("silent")))?;
    let listener = listen(&address)?.expect("a free address");
    let stop = listener.stop_handle();
    let started = Gate::new();
    let handler_started = Arc::clone(&started);
    let served = std::thread::spawn(move || {
        return listener.serve(1, move |mut connection| {
            handler_started.open();
            // `read_message` blocks while the silent client sends nothing.
            let _ = read_message(&mut connection);
        });
    });
    let first = connect(&address, PATIENCE)?;
    started.wait();
    let second = connect(&address, PATIENCE);
    // A second connection the old server took is closed so its read also ends.
    if let Ok(connection) = &second {
        connection.finish();
    }
    // Dropping the first client ends its read, which frees the handler place.
    drop(first);
    stop.stop_and_wait();
    served.join().expect("the serving thread ran")?;
    let full = second.err().expect("a silent client's place is not free");
    assert_eq!(
        full.kind(),
        ErrorKind::WouldBlock,
        "the next client hears full: {full}"
    );
    return Ok(());
}

/// What:
///     A client that stops in the middle of a message holds its handler place,
///     and the next client hears "full".
/// Why:
///     A half message must not stop the accepting thread or take everybody's place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a half message holds one place', () => { });
/// ```
#[test]
fn a_client_that_stops_mid_message_holds_its_place_and_the_next_client_hears_full()
-> std::io::Result<()> {
    let address = address_for(PROGRAM, Path::new(&unused_folder("half")))?;
    let listener = listen(&address)?.expect("a free address");
    let stop = listener.stop_handle();
    let started = Gate::new();
    let handler_started = Arc::clone(&started);
    let served = std::thread::spawn(move || {
        return listener.serve(1, move |mut connection| {
            handler_started.open();
            // `read_message` blocks while the message stays half sent.
            let _ = read_message(&mut connection);
        });
    });
    let mut first = connect(&address, PATIENCE)?;
    started.wait();
    // One field promises 10 bytes and only 2 arrive.
    first.write_all(&1u32.to_le_bytes())?;
    first.write_all(&10u32.to_le_bytes())?;
    first.write_all(b"ab")?;
    first.flush()?;
    let second = connect(&address, PATIENCE);
    // A second connection the old server took is closed so its read also ends.
    if let Ok(connection) = &second {
        connection.finish();
    }
    drop(first);
    stop.stop_and_wait();
    served.join().expect("the serving thread ran")?;
    let full = second.err().expect("a half message's place is not free");
    assert_eq!(
        full.kind(),
        ErrorKind::WouldBlock,
        "the next client hears full: {full}"
    );
    return Ok(());
}

/// What:
///     A handler that panics frees its place and the server serves the next client.
/// Why:
///     A handler's panic must not end the accepting thread or leave the place taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a panicking handler does not end the server', () => { });
/// ```
#[test]
fn a_handler_that_panics_does_not_end_the_server() -> std::io::Result<()> {
    let address = address_for(PROGRAM, Path::new(&unused_folder("panic")))?;
    let listener = listen(&address)?.expect("a free address");
    let stop = listener.stop_handle();
    // `AtomicUsize::new(0)` counts how many handlers have run, shared across threads.
    let calls = Arc::new(AtomicUsize::new(0));
    let handler_calls = Arc::clone(&calls);
    let served = std::thread::spawn(move || {
        return listener.serve(1, move |mut connection| {
            // `.fetch_add(1, SeqCst)` adds one and answers the previous count.
            let call = handler_calls.fetch_add(1, Ordering::SeqCst);
            if call == 0 {
                panic!("the first handler fails");
            }
            let _ = connection.write_all(b"answer");
            connection.finish();
        });
    });
    let first = connect(&address, PATIENCE)?;
    drop(first);
    // Retry while the panicking handler still holds the one place.
    let deadline = Instant::now() + WAIT;
    let mut second = loop {
        match connect(&address, PATIENCE) {
            Ok(connection) => break connection,
            Err(error) if error.kind() == ErrorKind::WouldBlock && Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
                continue;
            }
            Err(error) => return Err(error),
        }
    };
    second.set_read_limit(WAIT)?;
    let mut answer = Vec::new();
    let read = second.read_to_end(&mut answer);
    // Stop from another thread: a server whose handler panicked on the old code never sets its closed mark.
    let stop_for_thread = stop.clone();
    let stopping = std::thread::spawn(move || stop_for_thread.stop_and_wait());
    let joined = served.join().expect("the serving thread ran");
    read?;
    joined?;
    stopping.join().expect("the stopping thread ran");
    assert_eq!(answer, b"answer");
    return Ok(());
}

/// What:
///     A client that connects before the server starts serving gets its answer only after the server starts.
/// Why:
///     A client must not think it is served while the server has not taken its connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a connection before serving waits for the server', () => { });
/// ```
#[test]
fn a_client_that_connects_before_serving_waits_for_the_server() -> std::io::Result<()> {
    let address = address_for(PROGRAM, Path::new(&unused_folder("started")))?;
    let listener = listen(&address)?.expect("a free address");
    let stop = listener.stop_handle();
    // `mpsc::channel()` connects two threads with one list of values.
    let (sender, receiver) = mpsc::channel();
    // `Gate::new()` tells this test the connecting thread has reached the connect call.
    let ready = Gate::new();
    let connector_ready = Arc::clone(&ready);
    let connector_address = address.clone();
    let connecting = std::thread::spawn(move || {
        connector_ready.open();
        let outcome = connect(&connector_address, PATIENCE).map(|_connection| ());
        let _ = sender.send(outcome);
    });
    ready.wait();
    // No server serves yet, so the client must not answer within the wait.
    let early = receiver.recv_timeout(WAIT);
    // The handler waits until this test releases it, so the server is not ready for work yet.
    let release = Gate::new();
    let handler_release = Arc::clone(&release);
    let served = std::thread::spawn(move || {
        return listener.serve(1, move |_connection| {
            handler_release.wait();
        });
    });
    match early {
        Err(mpsc::RecvTimeoutError::Timeout) => {}
        Ok(outcome) => {
            // Release the handler the old server ran, then fail the test.
            release.open();
            stop.stop_and_wait();
            connecting.join().expect("the connecting thread ran");
            served.join().expect("the serving thread ran")?;
            panic!("connect answered before the server started serving: {outcome:?}");
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            panic!("the connecting thread ended without an answer")
        }
    }
    // Once the server serves, the waiting client learns it is served.
    let outcome = receiver
        .recv_timeout(WAIT)
        .expect("the client is answered after the server starts");
    assert!(outcome.is_ok(), "the waiting client is served: {outcome:?}");
    release.open();
    stop.stop_and_wait();
    connecting.join().expect("the connecting thread ran");
    served.join().expect("the serving thread ran")?;
    return Ok(());
}

/// What:
///     With no open file left,
///     the server turns the next client away and keeps serving after room returns.
/// Why:
///     `EMFILE` must not end the accepting loop,
///     and the next client must still hear "full".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no open file left turns away the next client', () => { });
/// ```
#[cfg(target_os = "linux")]
#[test]
fn no_open_file_left_turns_away_the_next_client_and_keeps_serving() -> std::io::Result<()> {
    let server = start_test_server("emfile", false)?;
    let (saved, count, before, after) = lower_open_file_limit_to_open_count(&server)?;
    std::fs::write(server.directory.join("go"), b"go")?;
    let turned_away = connect(&server.address, PATIENCE);
    std::fs::write(server.directory.join("free"), b"free")?;
    // The server frees its descriptor a moment later, so a client may still hear "full" until then.
    let deadline = Instant::now() + WAIT;
    let mut next = loop {
        match connect(&server.address, PATIENCE) {
            Err(error) if error.kind() == ErrorKind::WouldBlock && Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            connected => break connected?,
        }
    };
    restore_open_file_limit(&server, saved)?;
    next.set_read_limit(WAIT)?;
    let mut answer = Vec::new();
    next.read_to_end(&mut answer)?;
    assert_eq!(answer, b"answer");
    let full = match turned_away {
        Ok(_connection) => {
            let names = open_file_names_of_process(server.child.id())?;
            return Err(std::io::Error::other(format!(
                "the first client was served with limit {count} (read back {after}) and descriptors before {before:?}, now {names:?}"
            )));
        }
        Err(error) => error,
    };
    assert_eq!(
        full.kind(),
        ErrorKind::WouldBlock,
        "the next client hears full: {full}"
    );
    return Ok(());
}

/// What:
///     A full table with nobody waiting keeps every open-file place held.
/// Why:
///     Linux answers `accept` with `EMFILE` before it looks whether a client waits,
///     so a reserve given up then leaves one place free and the table never counts as full.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a full table with nobody waiting keeps the reserve', () => { });
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_full_table_with_nobody_waiting_keeps_the_reserve() -> std::io::Result<()> {
    let server = start_test_server("emfile-hold", false)?;
    let (saved, _count, _before, _after) = lower_open_file_limit_to_open_count(&server)?;
    std::fs::write(server.directory.join("go"), b"go")?;
    let started = Instant::now();
    let mut samples: Vec<(u128, usize, libc::rlim_t)> = Vec::new();
    loop {
        let (below, limit) = open_files_below_the_limit(server.child.id())?;
        samples.push((started.elapsed().as_millis(), below, limit));
        if started.elapsed() >= HOLD_WATCH {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let (below, limit) = open_files_below_the_limit(server.child.id())?;
    restore_open_file_limit(&server, saved)?;
    assert_eq!(
        below, limit as usize,
        "the full table keeps every place held with nobody waiting; samples: {samples:?}; final: {below} of {limit}"
    );
    return Ok(());
}

/// What:
///     A full table with nobody waiting answers the next client "full" and still holds every place.
/// Why:
///     The server must keep its reserve while it waits and take the next client in words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a full table with nobody waiting takes the next client in words', () => { });
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_full_table_with_nobody_waiting_takes_the_next_client_in_words() -> std::io::Result<()> {
    let server = start_test_server("emfile-next", false)?;
    let (saved, count, before, after) = lower_open_file_limit_to_open_count(&server)?;
    std::fs::write(server.directory.join("go"), b"go")?;
    std::thread::sleep(HOLD_WATCH);
    let turned_away = connect(&server.address, PATIENCE);
    let (below, limit) = open_files_below_the_limit(server.child.id())?;
    restore_open_file_limit(&server, saved)?;
    if let Ok(_connection) = turned_away {
        return Err(std::io::Error::other(format!(
            "a full table with nobody waiting served the next client; limit {count} (read back {after}), before {before:?}, now {below} of {limit}"
        )));
    }
    let full = turned_away.err().expect("the next client failed");
    assert_eq!(
        full.kind(),
        ErrorKind::WouldBlock,
        "the next client hears full: {full}"
    );
    assert_eq!(
        below, limit as usize,
        "the full table still holds every place after turning the next client away; final: {below} of {limit}"
    );
    return Ok(());
}

/// What:
///     A server with a full table and nobody waiting ends at once when asked to stop.
/// Why:
///     The stop must not need an open file that the full table cannot give it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a stopping server with a full table ends at once', () => { });
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_stopping_server_with_a_full_table_and_nobody_waiting_ends_at_once() -> std::io::Result<()> {
    let mut server = start_test_server("emfile-stop", false)?;
    let (saved, _count, _before, _after) = lower_open_file_limit_to_open_count(&server)?;
    std::fs::write(server.directory.join("go"), b"go")?;
    std::thread::sleep(HOLD_WATCH);
    if let Err(error) = stop_the_test_server_and_wait_for_it(&mut server, WAIT) {
        restore_open_file_limit(&server, saved)?;
        return Err(error);
    }
    return Ok(());
}

/// What:
///     A server already waiting in `accept` before the files ran out ends at once when asked to stop.
/// Why:
///     The stop must not need a new open file when the table has been full since before the stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a stopping server already waiting in accept ends at once', () => { });
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_stopping_server_already_waiting_in_accept_before_the_files_ran_out_ends_at_once()
-> std::io::Result<()> {
    let mut server = start_test_server("emfile-blocked", false)?;
    std::fs::write(server.directory.join("go"), b"go")?;
    std::thread::sleep(HOLD_WATCH);
    let (saved, _count, _before, _after) = lower_open_file_limit_to_open_count(&server)?;
    if let Err(error) = stop_the_test_server_and_wait_for_it(&mut server, WAIT) {
        restore_open_file_limit(&server, saved)?;
        return Err(error);
    }
    return Ok(());
}

/// What:
///     Two clients that come while no descriptor is left both hear "full".
/// Why:
///     The reserve must hold for each client one after the other,
///     not only for the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two clients with no open file left both hear full', () => { });
/// ```
#[cfg(target_os = "linux")]
#[test]
fn two_clients_while_no_open_file_is_left_both_hear_full() -> std::io::Result<()> {
    let server = start_test_server("emfile-two", false)?;
    let (saved, _count, _before, _after) = lower_open_file_limit_to_open_count(&server)?;
    std::fs::write(server.directory.join("go"), b"go")?;
    let first_address = server.address.clone();
    let second_address = server.address.clone();
    let first_thread = std::thread::spawn(move || return connect(&first_address, PATIENCE));
    let second_thread = std::thread::spawn(move || return connect(&second_address, PATIENCE));
    let first_connected = first_thread
        .join()
        .expect("the first connecting thread ran");
    let second_connected = second_thread
        .join()
        .expect("the second connecting thread ran");
    restore_open_file_limit(&server, saved)?;
    let first = match first_connected {
        Ok(_connection) => {
            let names = open_file_names_of_process(server.child.id())?;
            return Err(std::io::Error::other(format!(
                "the first client was served with no descriptor left; descriptors before {_before:?}, now {names:?}"
            )));
        }
        Err(error) => error,
    };
    let second = match second_connected {
        Ok(_connection) => {
            return Err(std::io::Error::other(
                "the second client was served with no descriptor left",
            ));
        }
        Err(error) => error,
    };
    assert_eq!(
        first.kind(),
        ErrorKind::WouldBlock,
        "the first client hears full: {first}"
    );
    assert_eq!(
        second.kind(),
        ErrorKind::WouldBlock,
        "the second client hears full: {second}"
    );
    return Ok(());
}

/// What:
///     A server whose reserve was given away waits for room,
///     refuses the waiting client in words,
///     keeps its number as the next reserve and serves the client after it.
/// Why:
///     Losing the reserve must not end the accepting loop;
///     the client that waited while all files were taken hears "full" in words,
///     and once room returns the next client is served.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a server without its reserve refuses the waiting client and serves again', () => { });
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_server_without_its_reserve_refuses_the_waiting_client_and_serves_again() -> std::io::Result<()>
{
    let mut server = start_test_server("emfile-no-reserve", true)?;
    let (saved, _count, _before, _after) = lower_open_file_limit_to_open_count(&server)?;
    std::fs::write(server.directory.join("go"), b"go")?;
    let address = server.address.clone();
    let connecting = std::thread::spawn(move || return connect(&address, PATIENCE));
    // The server meets the queued client with no descriptor left and no reserve; it must wait, not end.
    std::thread::sleep(WAIT);
    let ended = server.child.try_wait()?;
    let restored = restore_open_file_limit(&server, saved);
    let outcome = connecting.join().expect("the connecting thread ran");
    if let Some(status) = ended {
        let client = match outcome {
            Ok(_connection) => String::from("a connection"),
            Err(error) => format!("{error}"),
        };
        return Err(std::io::Error::other(format!(
            "the server ended when no descriptor was left and no reserve was held: {status}; the client got {client}"
        )));
    }
    restored?;
    let refused = outcome
        .err()
        .expect("the waiting client is refused in words");
    assert_eq!(
        refused.kind(),
        ErrorKind::WouldBlock,
        "the waiting client hears full: {refused}"
    );
    let mut next = connect(&server.address, PATIENCE)?;
    next.set_read_limit(WAIT)?;
    let mut answer = Vec::new();
    next.read_to_end(&mut answer)?;
    assert_eq!(answer, b"answer");
    return Ok(());
}

/// What:
///     A client that connects while every open file is taken is refused in words within a bound,
///     also after the reserve was lost once,
///     and the next client while all files stay taken is refused at once.
/// Why:
///     A lost reserve must not leave the next client waiting in silence;
///     the waiting client's own number,
///     taken as soon as one accept succeeds,
///     becomes the next reserve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a client is refused in words within a bound after the reserve was lost once', () => { });
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_client_is_refused_in_words_within_a_bound_after_the_reserve_was_lost_once()
-> std::io::Result<()> {
    let server = start_test_server("emfile-lost", true)?;
    let (saved, _count, _before, _after) = lower_open_file_limit_to_open_count(&server)?;
    std::fs::write(server.directory.join("go"), b"go")?;
    let address = server.address.clone();
    let connecting = std::thread::spawn(move || return connect(&address, WAIT));
    // The client waits while every open file is taken and the reserve is lost.
    std::thread::sleep(Duration::from_millis(150));
    if connecting.is_finished() {
        let outcome = connecting.join().expect("the connecting thread ran");
        let heard = match outcome {
            Ok(_connection) => String::from("a connection"),
            Err(error) => format!("{error}"),
        };
        restore_open_file_limit(&server, saved)?;
        return Err(std::io::Error::other(format!(
            "the client heard an answer while every open file was taken and the reserve was lost: {heard}"
        )));
    }
    // Freeing one descriptor gives the accept room to take the waiting client.
    std::fs::write(server.directory.join("free"), b"free")?;
    let outcome = connecting.join().expect("the connecting thread ran");
    if let Err(error) = &outcome
        && error.kind() == ErrorKind::TimedOut
    {
        restore_open_file_limit(&server, saved)?;
        return Err(std::io::Error::other(format!(
            "the client heard nothing within its bound after the reserve was lost: {error}"
        )));
    }
    let refused = match outcome {
        Ok(_connection) => {
            restore_open_file_limit(&server, saved)?;
            return Err(std::io::Error::other(
                "the waiting client was served while every open file was taken and the reserve was lost",
            ));
        }
        Err(error) => error,
    };
    assert_eq!(
        refused.kind(),
        ErrorKind::WouldBlock,
        "the waiting client hears full in words: {refused}"
    );
    // The connection's own number became the reserve, so the next client hears full at once.
    let second = connect(&server.address, WAIT);
    restore_open_file_limit(&server, saved)?;
    let second_refused = match second {
        Ok(_connection) => {
            return Err(std::io::Error::other(
                "the next client was served after the waiting client's number became the reserve",
            ));
        }
        Err(error) => error,
    };
    assert_eq!(
        second_refused.kind(),
        ErrorKind::WouldBlock,
        "the next client hears full in words: {second_refused}"
    );
    return Ok(());
}

/// What:
///     With no thread left,
///     the server turns the next client away as full and keeps serving after threads return.
/// Why:
///     A refused thread start must not end the accepting loop,
///     and the next client must hear "full".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no thread left turns away the next client', () => { });
/// ```
#[test]
fn no_thread_left_turns_away_the_next_client_and_keeps_serving() -> std::io::Result<()> {
    return run_in_child(
        "no_thread_left_turns_away_the_next_client_and_keeps_serving",
        || {
            let address = address_for(PROGRAM, Path::new(&unused_folder("no-thread")))?;
            let listener = listen(&address)?.expect("a free address");
            let stop = listener.stop_handle();
            let served = std::thread::spawn(move || {
                return listener.serve(4, |mut connection| {
                    let _ = connection.write_all(b"answer");
                    connection.finish();
                });
            });
            // Lower the process limit to one thread, so the next thread start is refused.
            let limit = lower_limit(rustix::process::Resource::Nproc, 1);
            // A privileged account may exceed the limit; that run has no refusal to show.
            if let Ok(probe) = std::thread::Builder::new().spawn(|| {}) {
                probe.join().expect("the probe thread ended");
                drop(limit);
                stop.stop_and_wait();
                served.join().expect("the serving thread ran")?;
                eprintln!(
                    "skipped: this user may exceed RLIMIT_NPROC, so no thread start was refused"
                );
                return Ok(());
            }
            let first = connect(&address, PATIENCE);
            drop(limit);
            let second = connect(&address, PATIENCE);
            let mut next_connection = match second {
                Ok(connection) => connection,
                Err(error) => {
                    stop.stop_and_wait();
                    let outcome = served.join().expect("the serving thread ran");
                    outcome?;
                    return Err(error);
                }
            };
            next_connection.set_read_limit(WAIT)?;
            let mut answer = Vec::new();
            next_connection.read_to_end(&mut answer)?;
            stop.stop_and_wait();
            let outcome = served.join().expect("the serving thread ran");
            outcome?;
            assert_eq!(answer, b"answer");
            let full = first
                .err()
                .expect("a server with no thread left turns the next client away");
            assert_eq!(
                full.kind(),
                ErrorKind::WouldBlock,
                "the next client hears full: {full}"
            );
            return Ok(());
        },
    );
}

/// What:
///     A server that is ending closes its door while its handler is stuck and waits for that handler afterwards.
/// Why:
///     A late client must be refused at once rather than sitting in a queue nobody reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a stopping server closes its door before it waits', () => { });
/// ```
#[test]
fn a_stopping_server_closes_its_door_before_it_waits_for_its_work() -> std::io::Result<()> {
    let address = address_for(PROGRAM, Path::new(&unused_folder("ending")))?;
    let listener = listen(&address)?.expect("a free address");
    let stop = listener.stop_handle();
    let started = Gate::new();
    let release = Gate::new();
    let handler_started = Arc::clone(&started);
    let handler_release = Arc::clone(&release);
    let served = std::thread::spawn(move || {
        return listener.serve(1, move |_connection| {
            handler_started.open();
            handler_release.wait();
        });
    });
    let _first = connect(&address, PATIENCE)?;
    started.wait();
    let (stop_sender, stop_receiver) = mpsc::channel();
    let stop_for_thread = stop.clone();
    let stopping = std::thread::spawn(move || {
        stop_for_thread.stop_and_wait();
        let _ = stop_sender.send(());
    });
    let closed = stop_receiver.recv_timeout(WAIT);
    match closed {
        Ok(()) => {}
        Err(_) => {
            // Release the stuck handler so the old server can finish, then fail the test.
            release.open();
            stopping.join().expect("the stopping thread ran");
            served.join().expect("the serving thread ran")?;
            panic!("stopping did not close the door while a handler was stuck");
        }
    }
    // The door is closed while the server still waits for its stuck handler.
    assert!(
        !served.is_finished(),
        "the server must wait for its handler"
    );
    let late = connect(&address, PATIENCE);
    // Let the handler finish; the server ends after it.
    release.open();
    stopping.join().expect("the stopping thread ran");
    served.join().expect("the serving thread ran")?;
    let refused = late.err().expect("a late client is refused at once");
    assert_eq!(
        refused.kind(),
        ErrorKind::ConnectionRefused,
        "the late client hears the end: {refused}"
    );
    return Ok(());
}
