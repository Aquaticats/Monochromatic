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
/// An address and the platform address inside it.
/// What:
///     `Address` is what a server listens on and a client connects to;
///     `Bind::Path` makes a socket file,
/// which lets a test connect without the library's answer.
/// Why:
///     The open-file test queues a raw connection before lowering its own limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Address, Bind } from './connection_address_on_unix.ts';
/// ```
use crate::connection_address_on_unix::{
    Address,
    Bind,
};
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
/// The client's side of the connection and the full answer's field.
/// What:
///     `connect` takes a connection only after the server's answer,
///     and `CONNECTION_ANSWER_FULL` is the one field of the message that turns the next client away.
/// Why:
///     The tests read the three answers the server can give,
///     including the raw message when no descriptor is left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONNECTION_ANSWER_FULL, connect } from './connection_on_unix.ts';
/// ```
use crate::connection_on_unix::{
    CONNECTION_ANSWER_FULL,
    connect,
};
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
use std::path::PathBuf;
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
use std::os::fd::AsRawFd;
/// One end of a raw Unix socket connection.
/// What:
///     `UnixStream` is a connection over a socket on this machine.
/// Why:
///     The open-file test connects before the server reads,
/// so it uses the raw call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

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
fn unused_folder(
    name: &str,
) -> String {
    // The process number keeps two test processes apart.
    return format!("/nonexistent/connection-listener-test-{}-{name}", std::process::id());
}

/// An address whose platform shape is a socket file at `path`.
/// What:
///     `Address(Bind::Path(...))` wraps the path address.
/// Why:
///     A raw client can connect to a socket file without the library's handshake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathAddress = (path: string) => ({ bind: { kind: 'path', path } });
/// ```
fn path_address(
    path: &Path,
) -> Address {
    return Address(Bind::Path(path.to_path_buf()));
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
fn short_directory(
    name: &str,
) -> std::io::Result<PathBuf> {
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
    // `module_path!` starts with the crate's name, which libtest leaves out of a test's name.
    let module_name: &str = module_path!()
        .split_once("::")
        .map_or(module_path!(), |(_crate_name, rest)| return rest);
    // `format!` builds libtest's exact test name from this module and the function's name.
    let test_path: String = format!("{module_name}::{test_name}");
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
        rustix::process::setrlimit(self.resource, self.saved)
            .expect("put the process limit back");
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
///     Setting the open-file limit to that count makes the next accept fail with EMFILE.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openFileCount = () => readdirSync('/proc/self/fd').length - 1;
/// ```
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
    let full = second.err().expect("a full server turns the next client away");
    // `ErrorKind::WouldBlock` is the kind `connect` gives a full server.
    assert_eq!(full.kind(), ErrorKind::WouldBlock, "the next client hears full: {full}");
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
    assert_eq!(full.kind(), ErrorKind::WouldBlock, "the next client hears full: {full}");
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
fn a_client_that_stops_mid_message_holds_its_place_and_the_next_client_hears_full() -> std::io::Result<()> {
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
    assert_eq!(full.kind(), ErrorKind::WouldBlock, "the next client hears full: {full}");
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
        Err(mpsc::RecvTimeoutError::Disconnected) => panic!("the connecting thread ended without an answer"),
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
#[test]
fn no_open_file_left_turns_away_the_next_client_and_keeps_serving() -> std::io::Result<()> {
    return run_in_child("no_open_file_left_turns_away_the_next_client_and_keeps_serving", || {
        let directory = short_directory("emfile")?;
        let socket = directory.join("s");
        let address = path_address(&socket);
        let listener = listen(&address)?.expect("a free address");
        let stop = listener.stop_handle();
        // The reserved descriptor's number bounds the lowered limit below the listener's own descriptors.
        let reserve_number: u64 = listener
            .reserve
            .as_ref()
            .expect("the listener holds its reserved descriptor")
            .as_raw_fd() as u64;
        // A raw connection waits in the queue without waiting for the library's answer.
        let mut raw = UnixStream::connect(&socket)?;
        raw.set_read_timeout(Some(WAIT))?;
        // Fill free descriptor numbers below the open count, so lowering the limit makes the next accept fail.
        let fillers = fill_descriptor_holes()?;
        // Start the serving thread before lowering the limit, so its own start opens no descriptor.
        let start_gate = Gate::new();
        let handler_gate = Arc::clone(&start_gate);
        let served = std::thread::spawn(move || {
            handler_gate.wait();
            return listener.serve(1, |mut connection| {
                let _ = connection.write_all(b"answer");
                connection.finish();
            });
        });
        // Lower the limit just past the reserve's number, so closing the reserve frees the one slot accept needs.
        let limit = lower_limit(rustix::process::Resource::Nofile, reserve_number + 1);
        start_gate.open();
        // The server turns the queued raw client away with its full message.
        let turn_away = read_message(&mut raw);
        // Restoring the limit lets the server open its reserved descriptor and serve again.
        drop(limit);
        drop(fillers);
        let next = connect(&address, PATIENCE);
        // `match` cleans up the server before reporting a failure.
        let mut next_connection = match next {
            Ok(connection) => connection,
            Err(error) => {
                stop.stop_and_wait();
                let outcome = served.join().expect("the serving thread ran");
                outcome?;
                let _ = std::fs::remove_dir_all(&directory);
                return Err(error);
            }
        };
        next_connection.set_read_limit(WAIT)?;
        let mut answer = Vec::new();
        next_connection.read_to_end(&mut answer)?;
        stop.stop_and_wait();
        let outcome = served.join().expect("the serving thread ran");
        let _ = std::fs::remove_dir_all(&directory);
        outcome?;
        assert_eq!(answer, b"answer");
        let fields = turn_away?.expect("the turned-away client is told something");
        assert_eq!(fields, vec![CONNECTION_ANSWER_FULL.to_vec()]);
        return Ok(());
    });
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
    return run_in_child("no_thread_left_turns_away_the_next_client_and_keeps_serving", || {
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
            eprintln!("skipped: this user may exceed RLIMIT_NPROC, so no thread start was refused");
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
        let full = first.err().expect("a server with no thread left turns the next client away");
        assert_eq!(full.kind(), ErrorKind::WouldBlock, "the next client hears full: {full}");
        return Ok(());
    });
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
    assert!(!served.is_finished(), "the server must wait for its handler");
    let late = connect(&address, PATIENCE);
    // Let the handler finish; the server ends after it.
    release.open();
    stopping.join().expect("the stopping thread ran");
    served.join().expect("the serving thread ran")?;
    let refused = late.err().expect("a late client is refused at once");
    assert_eq!(refused.kind(), ErrorKind::ConnectionRefused, "the late client hears the end: {refused}");
    return Ok(());
}
