//! Tests the connection with real sockets,
//! each under a name of its own,
//! so tests that run at once do not meet.

/// The functions and address types under test,
/// from the file this one belongs to.
/// What:
///     `crate::` starts a path at this crate's own top.
///     `Address` is where the server listens,
/// `Bind` is the platform address inside it,
///     and `address_for` builds one from a program name and folder.
/// Why:
///     The tests call them,
///     and a test of the path code on Linux builds its own path address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Address, Bind, addressFor } from './connection_address_on_unix.ts';
/// ```
use crate::connection_address_on_unix::{
    Address,
    Bind,
    address_for,
};
/// Listen as a server.
/// What:
///     `listen` of the file under test.
/// Why:
///     The server's side of each test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listen } from './connection_listener_on_unix.ts';
/// ```
use crate::connection_listener_on_unix::listen;
/// Connect as a client.
/// What:
///     `connect` of the file under test.
/// Why:
///     The client's side of each test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect } from './connection_on_unix.ts';
/// ```
use crate::connection_on_unix::connect;
/// Open and create the test's file.
/// What:
///     `OpenOptions` builds the flags for opening a file.
/// Why:
///     The client opens the file the server writes into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::OpenOptions;
/// The reading and writing methods.
/// What:
///     `Read` gives `read_to_end`.
/// Why:
///     A method of a trait can be called only where the trait is imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from 'node:stream';
/// ```
use std::io::Read;
/// The writing methods.
/// What:
///     `Write` gives `write_all`.
/// Why:
///     See `Read`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from 'node:stream';
/// ```
use std::io::Write;
/// Borrow an open file's handle.
/// What:
///     `AsFd` gives the borrowed descriptor of an open file.
/// Why:
///     The client passes its file across the connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number from `fs.openSync`.
/// ```
use std::os::fd::AsFd;
/// A listening socket on Unix.
/// What:
///     `UnixListener` is a socket bound to an address that hands out connections.
/// Why:
///     The full-queue test makes a listener with a small queue,
/// and the stale-file tests leave a socket file behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:net';
/// ```
use std::os::unix::net::UnixListener;
/// One end of a Unix socket connection.
/// What:
///     `UnixStream` is a connection over a socket on this machine.
/// Why:
///     The full-queue test fills the listener's queue with two connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     A made-up runtime folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     No read of a test may wait forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     An address no other test or program uses.
///     `format!` builds text from a template;
///     the `!` marks a macro,
///     code that writes code.
/// Why:
///     The folder is never made:
///     only its path goes into the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unusedFolder = (name: string) => `/nonexistent/${name}-${process.pid}`;
/// ```
fn unused_folder(name: &str) -> String {
    return format!("/nonexistent/connection-test-{}-{name}", std::process::id());
}

/// What:
///     A short folder this test makes for a socket file.
///     `io::Result<PathBuf>` is "the folder,
///     or why it could not be made".
/// Why:
///     A Unix socket path fits in 107 bytes,
///     so the folder is made directly under the test harness's temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortDirectory = (name: string) => mkdirSync(join(tmpdir(), `${name}-${process.pid}`));
/// ```
fn short_directory(name: &str) -> std::io::Result<std::path::PathBuf> {
    // `TMPDIR` is the private temporary folder the test harness set before main.
    let temporary_folder = std::env::var_os("TMPDIR")
        .map(std::path::PathBuf::from)
        .expect("TMPDIR is set by the test harness");
    // `format!` builds the folder's unique name from this test's name and process number.
    let directory = temporary_folder.join(format!("c{}-{name}", std::process::id()));
    // `.create_dir_all` makes the folder and any parents above it.
    std::fs::create_dir_all(&directory)?;
    // `Ok(...)` wraps the folder as a success.
    return Ok(directory);
}

/// What:
///     The address of the socket file at `path`,
///     even on Linux,
///     whose usual address is an abstract name.
/// Why:
///     The path code is the same on every Unix,
///     so Linux tests cover what macOS will run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathAddress = (path: string) => ({ bind: { kind: 'path', path } });
/// ```
fn path_address(path: &Path) -> Address {
    // `path.to_path_buf()` copies the borrowed path into an owned one.
    // `Address(Bind::Path(...))` wraps it as the path kind of address.
    return Address(Bind::Path(path.to_path_buf()));
}

/// What:
///     A listening socket whose queue of one already holds the two connections the kernel lets in.
/// Why:
///     A connect waits only while that queue is full,
///     so a full queue is what shows the bound has anything to end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listenerWithAQueueOfOne(path: string): Server { /* socket, bind, listen(1) */ }
/// ```
fn listener_with_a_queue_of_one(socket: &Path) -> std::io::Result<UnixListener> {
    // `socket_with` makes a stream socket that closes at exec; `?` returns its failure.
    let descriptor = rustix::net::socket_with(
        rustix::net::AddressFamily::UNIX,
        rustix::net::SocketType::STREAM,
        rustix::net::SocketFlags::empty(),
        None,
    )?;
    // `SocketAddrUnix::new` turns the path into the kernel's address structure.
    let address = rustix::net::SocketAddrUnix::new(socket)?;
    // `bind` attaches the socket to the path.
    rustix::net::bind(&descriptor, &address)?;
    // `listen` with a depth of one makes the queue hold two connections after the kernel's extra slot.
    rustix::net::listen(&descriptor, 1)?;
    // `UnixListener::from` takes ownership of the descriptor.
    return Ok(UnixListener::from(descriptor));
}

/// What:
///     How long a test's connect may take before it is a failure.
/// Why:
///     No connect of a test waits forever,
///     and a working server takes a connection in microseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATIENCE = 10_000;
/// ```
const PATIENCE: Duration = Duration::from_secs(10);

/// What:
///     A program name every test of this file builds its address from.
/// Why:
///     The address is made from a program's name and the account's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM = 'a-test-program';
/// ```
const PROGRAM: &str = "a-test-program";

/// What:
///     One folder gives one address;
///     two folders give two;
///     a second listener on a taken address gets nothing.
///     `#[test]` marks a test;
///     `-> std::io::Result<()>` lets it use `?`.
/// Why:
///     Two runtime folders must never share a server,
///     and one must never have two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one listener for each folder', () => { });
/// ```
#[test]
fn one_folder_has_one_listener_and_two_folders_have_two() -> std::io::Result<()> {
    // `&unused_folder("first")` lends the text, which `Path::new` views as a path.
    let first = address_for(PROGRAM, Path::new(&unused_folder("first")))?;
    let second = address_for(PROGRAM, Path::new(&unused_folder("second")))?;
    // `assert!` fails the test when the condition is false; `.is_some()` is true when there is a listener.
    let holder = listen(&first)?;
    assert!(holder.is_some());
    assert!(listen(&address_for(PROGRAM, Path::new(&unused_folder("first")))?)?.is_none());
    assert!(listen(&second)?.is_some());
    return Ok(());
}

/// What:
///     A served connection carries bytes both ways;
///     after a stop nobody can connect,
///     and the address is free again.
/// Why:
///     A server of a newer build takes the address the moment it was told the old one stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('stop frees the address', async () => { });
/// ```
#[test]
fn a_stopped_listener_refuses_and_frees_its_address() -> std::io::Result<()> {
    let address = address_for(PROGRAM, Path::new(&unused_folder("stopped")))?;
    // `.expect(text)` takes the value out of an `Option` or fails the test with that text.
    let listener = listen(&address)?.expect("a free address");
    let stop = listener.stop_handle();
    // What:     `std::thread::spawn` runs the closure on a new thread and answers a handle; `move` gives it the
    //           listener. `|mut connection| ...` is an arrow function whose parameter may change.
    // Why:      Serving blocks, so it needs a thread of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const served = listener.serve((connection) => { connection.write('hello'); connection.end(); });
    // ```
    let served = std::thread::spawn(move || {
        // What:     `2` is the number of handlers that may run at once, which this test never reaches.
        // Why:      One client connects here, so a second place is free.
        return listener.serve(2, |mut connection| {
            // `let _` discards the answer; `b"hello"` writes bytes as text.
            let _ = connection.write_all(b"hello");
            connection.finish();
        });
    });
    let mut client = connect(&address, PATIENCE)?;
    client.set_read_limit(Duration::from_secs(10))?;
    // `Vec::new()` is an empty list the read fills; `&mut` lends it to be written.
    let mut received = Vec::new();
    client.read_to_end(&mut received)?;
    assert_eq!(received, b"hello");

    stop.stop_and_wait();
    // `.is_err()` is true when the connection was refused.
    assert!(connect(&address, PATIENCE).is_err());
    assert!(listen(&address)?.is_some());
    // `.join()` waits for the thread and answers what it returned.
    served.join().expect("the serving thread ran")?;
    return Ok(());
}

/// What:
///     A client learns the number of the process that listens,
///     which here is this very test.
/// Why:
///     The tests of the programs tell one server from another by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the listener is this process', () => { });
/// ```
#[test]
fn the_other_end_of_a_client_is_the_listening_process() -> std::io::Result<()> {
    let address = address_for(PROGRAM, Path::new(&unused_folder("process")))?;
    let listener = listen(&address)?.expect("a free address");
    let stop = listener.stop_handle();
    // What:     `std::sync::Barrier::new(2)` makes a meeting place for two threads; `wait` stops each until both come.
    // Why:      The handler waits here so the server keeps the connection open while the client asks its number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const meeting = new Promise<void>((resolve) => { resolve(); });
    // ```
    let meeting = std::sync::Arc::new(std::sync::Barrier::new(2));
    // `Arc::clone` copies the shared handle, not the barrier it points to.
    let handler_meeting = std::sync::Arc::clone(&meeting);
    let served = std::thread::spawn(move || {
        return listener.serve(1, move |_connection| {
            handler_meeting.wait();
        });
    });
    let client = connect(&address, PATIENCE)?;
    // What:     `std::process::id()` is this process's number, a `u32`; `i32::try_from` converts it to the signed
    //           type the kernel answers in, and `Ok(...)` wraps it for the comparison.
    // Why:      Listener and client are both this test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(client.processOfTheOtherEnd()).toBe(process.pid);
    // ```
    assert_eq!(
        Ok(client.process_of_the_other_end()?),
        i32::try_from(std::process::id())
    );
    // The test arrives at the meeting place too, which lets the handler finish.
    meeting.wait();
    stop.stop_and_wait();
    served.join().expect("the serving thread ran")?;
    return Ok(());
}

/// What:
///     A connection says the other end has not left while it is still open,
///     and has left after it closes.
/// Why:
///     A server must not open a window for a client that left during a slow file lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the other end has left', () => { });
/// ```
#[test]
fn a_connection_says_when_the_other_end_has_left() -> std::io::Result<()> {
    let address = address_for(PROGRAM, Path::new(&unused_folder("has-left")))?;
    let listener = listen(&address)?.expect("a free address");
    let stop = listener.stop_handle();
    // What:     `std::sync::mpsc::channel()` makes two lists of two ends for sending values between threads.
    // Why:      Each side waits for the other's next step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [acceptedSender, acceptedReceiver] = new MessageChannel();
    // const [droppedSender, droppedReceiver] = new MessageChannel();
    // const [answerSender, answerReceiver] = new MessageChannel();
    // ```
    let (accepted_sender, accepted_receiver) = std::sync::mpsc::channel();
    let (dropped_sender, dropped_receiver) = std::sync::mpsc::channel();
    let (answer_sender, answer_receiver) = std::sync::mpsc::channel();
    // What:     `std::sync::Mutex::new(value)` puts a value behind a lock so threads may share it as a reference.
    // Why:      Channels can be sent between threads but not shared by reference, which a closure handed to
    //           several handler threads needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // No equivalent: JavaScript has one thread, so a channel is shared directly.
    // ```
    let shared_accepted_sender = std::sync::Mutex::new(accepted_sender);
    let shared_dropped_receiver = std::sync::Mutex::new(dropped_receiver);
    let shared_answer_sender = std::sync::Mutex::new(answer_sender);
    // The serving thread asks once before the client goes and once after.
    let served = std::thread::spawn(move || {
        return listener.serve(1, move |connection| {
            // What:     `connection.has_left()` peeks at the client's stream; `Ok(before)` unwraps the `Result`.
            // Why:      The client is still connected here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const before = connection.hasLeft();
            // ```
            let before = connection.has_left();
            // `send(())` hands the unit value over the channel; `.lock()` takes the mutex guard for the call.
            shared_accepted_sender
                .lock()
                .expect("hold the accepted sender")
                .send(())
                .expect("say the connection was accepted");
            // `.recv()` blocks until the test says the client is closed; the lock is lent for that wait.
            shared_dropped_receiver
                .lock()
                .expect("hold the dropped receiver")
                .recv()
                .expect("wait until the client left");
            let after = connection.has_left();
            // `(before, after)` is a pair of the two answers.
            shared_answer_sender
                .lock()
                .expect("hold the answer sender")
                .send((before, after))
                .expect("send the two answers");
            connection.finish();
        });
    });
    let client = connect(&address, PATIENCE)?;
    accepted_receiver.recv().expect("the server accepted");
    // `drop` closes the client's end, as a client that ends does.
    drop(client);
    dropped_sender.send(()).expect("say the client left");
    let (before, after) = answer_receiver.recv().expect("read the two answers");
    assert!(!before.expect("ask before the client left"));
    assert!(after.expect("ask after the client left"));
    stop.stop_and_wait();
    // `.join()` waits for the serving thread and answers its result.
    served.join().expect("the serving thread ran")?;
    return Ok(());
}

/// What:
///     The same program and folder give the same address;
///     another program or folder gives another,
///     and each takes its own listener.
/// Why:
///     Two programs of one account must never reach each other's server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one address for each program and folder', () => { });
/// ```
#[test]
fn an_address_belongs_to_one_program_in_one_folder() -> std::io::Result<()> {
    let folder = unused_folder("address");
    let held = listen(&address_for(PROGRAM, Path::new(&folder))?)?;
    assert!(held.is_some());
    // The same program in the same folder finds the taken address.
    assert!(listen(&address_for(PROGRAM, Path::new(&folder))?)?.is_none());
    // Another program in that folder has an address of its own and can listen there.
    let other_program = address_for("another-program", Path::new(&folder))?;
    assert!(listen(&other_program)?.is_some());
    return Ok(());
}

/// What:
///     A server accepts many clients one after another,
///     each answering its own read.
/// Why:
///     A server that keeps running serves programs one account makes at once,
///     not one at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('each client is answered', () => { });
/// ```
#[test]
fn a_server_answers_each_client_in_turn() -> std::io::Result<()> {
    let address = address_for(PROGRAM, Path::new(&unused_folder("many")))?;
    let listener = listen(&address)?.expect("a free address");
    let stop = listener.stop_handle();
    // What:     a thread serves while the test makes three clients.
    // Why:      Accepting blocks, so it needs a thread of its own.
    let served = std::thread::spawn(move || {
        // `4` leaves a place free for each of the three clients this test makes.
        return listener.serve(4, |mut connection| {
            let _ = connection.write_all(b"answer");
            connection.finish();
        });
    });
    for round in 0..3 {
        let mut client = connect(&address, PATIENCE)?;
        client.set_read_limit(Duration::from_secs(10))?;
        let mut received = Vec::new();
        client.read_to_end(&mut received)?;
        assert_eq!(received, b"answer", "client {round}");
    }
    stop.stop_and_wait();
    served.join().expect("the serving thread ran")?;
    return Ok(());
}

/// What:
///     A client that nobody answers gets a refused connection at once.
/// Why:
///     A client must know to start a server instead of waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('nobody answers', () => { });
/// ```
#[test]
fn a_client_hears_at_once_that_nobody_answers() -> std::io::Result<()> {
    let address = address_for(PROGRAM, Path::new(&unused_folder("nobody")))?;
    assert!(connect(&address, PATIENCE).is_err());
    return Ok(());
}

/// What:
///     The user check answers true only for this process's user.
/// Why:
///     It is the one comparison both sides rely on to refuse another user's peer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('another user is another user', () => { });
/// ```
#[test]
fn only_this_processes_user_is_this_user() -> std::io::Result<()> {
    // `geteuid()` is the user this process acts as.
    let this_user = rustix::process::geteuid();
    assert!(super::is_this_user(this_user.as_raw()));
    // `saturating_add(1)` is the next user number, never this process's.
    assert!(!super::is_this_user(this_user.as_raw().saturating_add(1)));
    return Ok(());
}

/// What:
///     A file the client opened is passed to the server,
///     which writes into it and the client then reads the words.
/// Why:
///     The server writes straight to the terminal and files the client already opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the server writes into the client file', () => { });
/// ```
#[test]
fn the_server_writes_into_a_file_the_client_opened() -> std::io::Result<()> {
    let address = address_for(PROGRAM, Path::new(&unused_folder("open-file")))?;
    let listener = listen(&address)?.expect("a free address");
    let stop = listener.stop_handle();
    // What:     a channel lets the test wait until the server has written.
    // Why:      The client's read of the file must come after the server's write.
    let (written_sender, written_receiver) = std::sync::mpsc::channel();
    // `Mutex::new` lets handler threads share the sender by reference.
    let shared_written_sender = std::sync::Mutex::new(written_sender);
    let served = std::thread::spawn(move || {
        return listener.serve(1, move |connection| {
            // What:     the connection hands over the descriptors the client sent.
            // Why:      One file was sent.
            let files = connection
                .receive_open_files()
                .expect("receive the open file");
            assert_eq!(files.len(), 1);
            // What:     `File::from(OwnedFd)` owns the received handle; writing through it writes the client's file.
            // Why:      This is the server writing into the file the client opened.
            let mut received_file =
                std::fs::File::from(files.into_iter().next().expect("one file"));
            received_file
                .write_all(b"written by the server")
                .expect("write into the client's file");
            shared_written_sender
                .lock()
                .expect("hold the written sender")
                .send(())
                .expect("say the file was written");
            connection.finish();
        });
    });
    // What:     `TMPDIR` is the private temporary folder the test harness set before main.
    // Why:      The test file must not land in a shared folder.
    let temporary_folder = std::env::var_os("TMPDIR")
        .map(std::path::PathBuf::from)
        .expect("TMPDIR is set by the test harness");
    let path = temporary_folder.join(format!(
        "connection-between-a-client-and-its-server-open-file-{}",
        std::process::id()
    ));
    let client_file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .read(true)
        .write(true)
        .open(&path)?;
    let client = connect(&address, PATIENCE)?;
    // `.as_fd()` borrows the open file without giving up ownership.
    client.send_open_files(&[client_file.as_fd()])?;
    written_receiver.recv().expect("the server wrote the file");
    // `std::fs::read` reads the whole file back through its path.
    let words = std::fs::read(&path)?;
    assert_eq!(words, b"written by the server");
    drop(client_file);
    let _ = std::fs::remove_file(&path);
    stop.stop_and_wait();
    // What:     the server closure returns an error on a failed write; `.join()` carries it out.
    // Why:      A failed write must fail the test.
    served.join().expect("the serving thread ran")?;
    return Ok(());
}

/// What:
///     How long this thread has run on a processor so far,
///     or zero where the kernel does not say so.
/// Why:
///     A wait that asks again and again keeps a processor busy,
///     which the clock on the wall does not show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const processorTime = () => process.cpuUsage().user;
/// ```
fn processor_time_of_this_thread() -> Duration {
    // The first word of `schedstat` is the time on a processor in nanoseconds; only Linux has the file.
    let text = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    let nanoseconds: u64 = text
        .split_whitespace()
        .next()
        .and_then(|word| return word.parse().ok())
        .unwrap_or(0);
    return Duration::from_nanos(nanoseconds);
}

/// What:
///     A client that connects into a full queue returns within the bound it was given,
///     and sleeps while it waits.
/// Why:
///     A server whose queue is full accepts nothing,
///     and a connect that waits in the kernel holds the client for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a full queue ends the connect at its bound', () => { });
/// ```
#[test]
fn a_full_queue_ends_a_client_wait_within_its_bound() -> std::io::Result<()> {
    // `short_directory` makes a folder short enough for the socket path.
    let directory = short_directory("full-queue")?;
    // `join("s")` names the socket's file inside it.
    let socket = directory.join("s");
    // `_listener` keeps the queue and its listener alive until the test ends.
    let _listener = listener_with_a_queue_of_one(&socket)?;
    // `Vec::new()` is an empty list to keep the two filled queue slots alive.
    let mut held: Vec<UnixStream> = Vec::new();
    for _round in 0..2 {
        // `UnixStream::connect` takes a queue slot; `?` returns a failed connection.
        held.push(UnixStream::connect(&socket)?);
    }
    // `path_address` builds the address of this socket file.
    let address = path_address(&socket);
    // A channel carries the connecting thread's answer back to this test.
    let (sender, receiver) = std::sync::mpsc::channel();
    // `.clone()` copies the address for the thread to own.
    let address_for_thread = address.clone();
    // `Instant::now()` marks the start so the test can see the wait lasted its bound.
    let began = std::time::Instant::now();
    // The bound the test gives its connect.
    let within = Duration::from_millis(200);
    // `std::thread::spawn` starts the connect so a blocking call cannot hold this test.
    std::thread::spawn(move || {
        // `busy_before` is what this thread has used of a processor before the call.
        let busy_before = processor_time_of_this_thread();
        // `connect` is the call under test; `.map` turns a connection into nothing to keep it simple.
        let outcome = connect(&address_for_thread, within).map(|_connection| ());
        // `busy` is what the call itself used.
        let busy = processor_time_of_this_thread().saturating_sub(busy_before);
        // `let _` drops a send failure when the test already ended.
        let _ = sender.send((outcome, busy));
    });
    // `recv_timeout` waits only two seconds, so an unbounded wait fails the test instead of hanging.
    let (outcome, busy) = receiver
        .recv_timeout(Duration::from_secs(2))
        .expect("the connect did not return within its bound");
    // A call that asks again and again is busy for nearly the whole bound; one that sleeps uses a tiny part of it.
    assert!(
        busy < within / 4,
        "the client sleeps while it waits, and was busy for {busy:?} of {within:?}"
    );
    // `.expect_err` demands that the full queue refused the connection.
    let error = outcome.expect_err("a full queue takes no connection");
    // `ErrorKind::TimedOut` is the answer the bound's end gives.
    assert_eq!(
        error.kind(),
        std::io::ErrorKind::TimedOut,
        "the wait ends at the bound: {error}"
    );
    // `began.elapsed()` is how long the connect took; it must be at least the bound.
    assert!(
        began.elapsed() >= within,
        "the wait is what it was given: {:?}",
        began.elapsed()
    );
    // The test's folder is removed; failures before this line leave it to the test harness's own cleanup.
    let _ = std::fs::remove_dir_all(&directory);
    return Ok(());
}

/// What:
///     A lock file a killed server left beside its stale socket file does not stop the next server.
/// Why:
///     A killed process leaves its files behind,
///     and a file whose existence is the lock would block every later server for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a lock file left by a killed server does not block the next server', () => { });
/// ```
#[test]
fn a_lock_file_left_by_a_killed_server_does_not_block_the_next_server() -> std::io::Result<()> {
    // `short_directory` makes a folder short enough for the socket path.
    let directory = short_directory("stale-lock")?;
    // `join("s")` names the socket's file inside it.
    let socket = directory.join("s");
    // `UnixListener::bind` makes a socket file, and dropping the listener leaves the file as a killed server does.
    let stale = UnixListener::bind(&socket)?;
    drop(stale);
    // `with_extension` names the lock file beside the socket file the old code made.
    let lock_path = socket.with_extension("sock.taking-over");
    // `std::fs::write` leaves an empty lock file as a killed taker does.
    std::fs::write(&lock_path, b"")?;
    // `path_address` builds the address of this socket file.
    let address = path_address(&socket);
    // `listen` is the server start under test; `?` returns a failure.
    let listener = listen(&address)?;
    // `.is_some()` demands that the next server got the address.
    assert!(
        listener.is_some(),
        "the next server takes the stale socket file over"
    );
    // `drop` closes the listener before the folder goes.
    drop(listener);
    // The test's folder is removed.
    let _ = std::fs::remove_dir_all(&directory);
    return Ok(());
}
