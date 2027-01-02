//! What:
//!  Controls for the open file kept in reserve.
//! Why:
//!  They show the reserve survives another open taking the freed number,
//!  and that the accepted connection's number becomes the next reserve.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('open file kept in reserve', () => {});
//! ```

/// What:
///  The helper that runs this control in a child process
///  and lowers that child's descriptor limit.
/// Why:
///  A soft limit belongs to the whole process,
///  so lowering it here would fail every other control of the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startedThisTestInAChild, thisProcessIsTheChild, childDirectory, setSoftLimit, leaveFree, restoreLimit, openDescriptors } from '@monochromatic-dev/disposable-test-folders/ts';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::{
    descriptor_limit_child_test_support::{
        TheDescriptorLimitThisProcessHad,
        child_directory,
        leave_free,
        open_descriptors,
        restore_limit,
        set_soft_limit,
        started_this_test_in_a_child,
        this_process_is_the_child,
    },
    disposable_test_folders::fixture,
};

/// What:
///  The standard library's files.
/// Why:
///  The test fills the file table and opens the file that steals the freed number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;

/// What:
///  Reading and writing a connection.
/// Why:
///  The client receives the refusal that was written on the accepted connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams.
/// ```
use std::io::{
    Read,
    Write,
};

/// What:
///  The number of the fixture folder's open file.
/// Why:
///  The socket is reached through `/proc/self/fd` to keep its path short enough for a Unix address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const fd: number = folder.fd;
/// ```
use std::os::fd::AsRawFd;

/// What:
///  Unix sockets.
/// Why:
///  The listener and the waiting client are real sockets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer, connect } from 'node:net';
/// ```
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};

/// What:
///  Paths.
/// Why:
///  The socket file lives in the disposable fixture folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::path::PathBuf;
/// What:
///  A length of time.
///  Its sibling is `Instant`,
///  a moment on the clock,
///  and a bare number whose unit is a guess.
/// Why:
///  The poll control bounds how long it waits for a ready descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///  What this file tests.
/// Why:
///  The library's own type and poll are the subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aClientWaits, OpenFileInReserve } from './index.ts';
/// ```
use crate::{
    OpenFileInReserve,
    a_client_waits,
    look_once,
};

/// What:
///  Whether this process is the child that may lower its descriptor limit.
/// Why:
///  The parent only starts the child and returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // if (!thisProcessIsTheChild()) { startedThisTestInAChild(modulePath, name); return; }
/// ```
const RACE_TEST_NAME: &str =
    "a_new_client_is_answered_and_the_reserve_survives_when_another_open_takes_the_freed_number";

/// What:
///  Giving up the held file once leaves none for the next call,
///  and the accepted connection's number is kept as the next reserve.
/// Why:
///  Every success path of the type is exercised without lowering the process limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('giving up twice says no reserve was held the second time', () => {});
/// ```
#[test]
fn giving_up_twice_says_no_reserve_was_held_the_second_time() {
    // What: `expect` panics with this message if opening the standing reserve fails.
    // Why:  the test needs a reserve before it can give it up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reserve = OpenFileInReserve.open();
    // ```
    let reserve: OpenFileInReserve = OpenFileInReserve::open().expect("a reserve can be opened");
    // What: `assert!` stops the control if the condition is false.
    // Why:  a new reserve is held before anything gives it up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reserve.isHeld()).toBe(true);
    // ```
    assert!(reserve.is_held(), "a new reserve is held");
    // What: `give_up` returns whether it removed a held file.
    // Why:  the first call frees the one held file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reserve.giveUp()).toBe(true);
    // ```
    assert!(reserve.give_up(), "the first give-up takes the held file");
    // What: `!` negates the boolean.
    // Why:  no file stands in reserve after the first give-up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reserve.isHeld()).toBe(false);
    // ```
    assert!(!reserve.is_held(), "the reserve is no longer held");
    // What: `assert!` checks the second give-up answered false.
    // Why:  a second give-up must not claim to have freed a descriptor it did not have.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reserve.giveUp()).toBe(false);
    // ```
    assert!(!reserve.give_up(), "the second give-up has none to take");
    // What: `UnixStream::pair` makes two connected ends of a Unix socket.
    // Why:  a connection of this test stands in for one accepted from a listener.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [connection, client] = socketPair();
    // ```
    let (connection, _client): (UnixStream, UnixStream) =
        UnixStream::pair().expect("a socket pair can be made");
    // What: `keep_number_of` consumes the connection and stores a file at its number.
    // Why:  the number of a taken connection becomes the next reserve.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reserve.keepNumberOf(connection);
    // ```
    reserve
        .keep_number_of(connection)
        .expect("the connection's number can be kept as the reserve");
    // What: `assert!` checks a reserve stands again.
    // Why:  the next full table needs the reserve the connection became.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reserve.isHeld()).toBe(true);
    // ```
    assert!(reserve.is_held(), "the kept number is the next reserve");
}

/// What:
///  A descriptor with nothing ready is reported as nobody waiting,
///  and one with a byte ready is reported as a waiting client.
/// Why:
///  Both answers of the poll decide whether the server gives its reserve up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a client waits only when the descriptor is ready', () => {});
/// ```
#[test]
fn a_client_waits_only_when_the_descriptor_is_ready() {
    // What: `UnixStream::pair` makes two connected ends of a Unix socket.
    // Why:  a byte written to one end makes the other end readable without a path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [listening, mut client] = socketPair();
    // ```
    let (listening, mut client): (UnixStream, UnixStream) =
        UnixStream::pair().expect("a socket pair can be made");
    // What: `a_client_waits` polls the first end for the duration with nothing written.
    // Why:  no client waits on a quiet descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(aClientWaits(listening, Duration.fromMillis(1))).toBe(false);
    // ```
    let quiet: bool = a_client_waits(&listening, Duration::from_millis(1))
        .expect("polling the quiet descriptor succeeds");
    assert!(!quiet, "no client waits on a quiet descriptor");
    // What: `write_all` puts one byte on the other end.
    // Why:  the first end now has something ready to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // client.writeAll(new Uint8Array([1]));
    // ```
    client.write_all(b"x").expect("the byte is written");
    // What: `a_client_waits` polls the now-ready end.
    // Why:  a ready descriptor is what a server with a full table checks before giving up its reserve.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(aClientWaits(listening, Duration.fromMillis(1))).toBe(true);
    // ```
    let waiting: bool = a_client_waits(&listening, Duration::from_millis(1))
        .expect("polling the ready descriptor succeeds");
    assert!(waiting, "a ready descriptor has a waiting client");
}

/// What:
///  With the file table full and another open taking the freed number on purpose,
///  a new client is still accepted and answered and the reserve stands again.
/// Why:
///  Closing the reserve,
///  accepting,
///  closing the connection and opening `/dev/null` lost the reserve,
///  and the service went deaf until a silent client went away by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a new client is answered and the reserve survives when another open takes the freed number', () => {});
/// ```
#[test]
fn a_new_client_is_answered_and_the_reserve_survives_when_another_open_takes_the_freed_number() {
    // What: `this_process_is_the_child` tells the parent from the child.
    // Why:  only the child lowers its descriptor limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!thisProcessIsTheChild()) { ... return; }
    // ```
    if !this_process_is_the_child() {
        // What: `fixture` makes a disposable folder for the socket file.
        // Why:  the socket path is short and belongs to this test only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = fixture('open-file-kept-in-reserve');
        // ```
        let folder: PathBuf = fixture("open-file-kept-in-reserve");
        // What: `started_this_test_in_a_child` runs this same test in a child process with the folder.
        // Why:  the parent returns after starting it and the child fails the parent if it fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // startedThisTestInAChild(modulePath, RACE_TEST_NAME, folder);
        // ```
        started_this_test_in_a_child(module_path!(), RACE_TEST_NAME, Some(folder.as_path()));
        // What: `return` ends the parent's run of this test.
        // Why:  the child holds the lowered limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What: `child_directory` reads the fixture folder the parent passed.
    // Why:  this child binds its socket inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = childDirectory()!;
    // ```
    let folder: PathBuf = child_directory().expect("the child knows its fixture folder");
    // What: `File::open` opens the folder to borrow its descriptor number.
    // Why:  the socket's path is reached through `/proc/self/fd` so it fits a Unix address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folderFile = openSync(folder);
    // ```
    let folder_file: File = File::open(&folder).expect("the fixture folder opens");
    // What: `format!` writes the short folder path through the open folder's number.
    // Why:  the fixture path is longer than a Unix socket address allows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const short = `/proc/self/fd/${folderFile.fd}`;
    // ```
    let short: PathBuf = PathBuf::from(format!("/proc/self/fd/{}", folder_file.as_raw_fd()));
    // What: `join` adds the socket file's name to the short folder.
    // Why:  the listener binds a file of this control's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const doorPath = join(short, 'door');
    // ```
    let door: PathBuf = short.join("door");
    // What: `UnixListener::bind` listens on a path and returns the listener.
    // Why:  the control uses a real Unix listener like a server of ours.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listener = unix.createServer().listen(doorPath);
    // ```
    let listener: UnixListener = UnixListener::bind(&door).expect("the listener can be bound");
    // What: `OpenFileInReserve::open` makes the reserve before the table is full.
    // Why:  a full table has no room left to open the standing file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reserve = OpenFileInReserve.open();
    // ```
    let reserve: OpenFileInReserve = OpenFileInReserve::open().expect("a reserve can be opened");
    // What: `UnixStream::connect` queues a client in the listener's backlog.
    // Why:  the listener has a waiting client to accept when the reserve is given up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const client = connect(doorPath);
    // ```
    let mut client: UnixStream =
        UnixStream::connect(&door).expect("a client waits in the listener's queue");
    // What: `open_descriptors` counts the descriptors this process holds now.
    // Why:  the limit is set to that count so the next open fails with EMFILE.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = openDescriptors();
    // ```
    let count: u64 = u64::try_from(open_descriptors()).expect("a descriptor count fits in u64");
    // What: `set_soft_limit` lowers the soft descriptor limit in this child process.
    // Why:  the table becomes exactly full when `leave_free` fills its gaps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = setSoftLimit(count);
    // ```
    let before: TheDescriptorLimitThisProcessHad = set_soft_limit(count);
    // What: `leave_free` opens files until EMFILE and returns the files that fill the table.
    // Why:  dropping the returned list would free their numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filled = leaveFree(0);
    // ```
    let filled: Vec<File> = leave_free(0);
    // What: `expect_err` asserts the accept failed and gives the failure.
    // Why:  the table must really be full before the race is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const full = expectErr(() => listener.accept());
    // ```
    let full: std::io::Error = listener
        .accept()
        .expect_err("the full table refuses an accept");
    // What: `assert_eq!` compares the error number with `EMFILE`.
    // Why:  only `EMFILE` shows the limit is the cause.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(full.code).toBe('EMFILE');
    // ```
    assert_eq!(
        full.raw_os_error(),
        Some(libc::EMFILE),
        "the filled table answers EMFILE: {full}"
    );
    // What: `give_up` frees the reserve's descriptor number.
    // Why:  that freed number is the one the racing open is about to take.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reserve.giveUp()).toBe(true);
    // ```
    assert!(reserve.give_up(), "the reserve is given up for the race");
    // What: `File::open` stands in for another thread's open while the number is free.
    // Why:  this makes the race happen on purpose: the freed number goes to this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thief = openSync('/dev/null');
    // ```
    let thief: File = File::open("/dev/null").expect("another open takes the freed number");
    // What: `accept` is called again while the thief holds the freed number.
    // Why:  the accept must fail with EMFILE and the reserve is now lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lost = expectErr(() => listener.accept());
    // ```
    let lost: std::io::Error = listener
        .accept()
        .expect_err("the stolen number leaves the accept with no place");
    // What: `assert_eq!` checks the second accept failed for the same reason.
    // Why:  the race really took the freed number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(lost.code).toBe('EMFILE');
    // ```
    assert_eq!(
        lost.raw_os_error(),
        Some(libc::EMFILE),
        "the stolen number leaves EMFILE: {lost}"
    );
    // What: `tokio::runtime::Builder` makes a small runtime for the recovery future.
    // Why:  `win_back` is async although the accept loop of a caller is sync or async.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = createRuntime();
    // ```
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a test runtime can be made");
    // What: `None` stands for no silent connection ended yet.
    // Why:  the callback returns false once, then ends the one that holds the thief's number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let thiefSlot = thief;
    // ```
    let mut thief_slot: Option<File> = Some(thief);
    // What: `block_on` finishes an async future on this test runtime.
    // Why:  the control awaits the recovery without an async test attribute.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withoutAny = runtime.blockOn(reserve.winBack(async () => false));
    // ```
    let without_any: bool = runtime
        .block_on(reserve.win_back(|| {
            // What: `async move` makes a future of a boolean; dropping the slot frees its number.
            // Why:  the callback says whether it ended a silent connection.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // async () => false;
            // ```
            return async move { return false };
        }))
        .expect("win_back reports no unrelated error");
    // What: `assert!` checks the failed winning answered false.
    // Why:  with no silent connection ended no number is free again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(withoutAny).toBe(false);
    // ```
    assert!(
        !without_any && !reserve.is_held(),
        "no silent connection ended leaves no reserve"
    );
    // What: `block_on` runs `win_back` again, this time with a callback that drops the thief.
    // Why:  dropping the thief frees its number for the duplicate of the standing file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const won = runtime.blockOn(reserve.winBack(async () => { drop(thief); return true; }));
    // ```
    let won: bool = runtime
        .block_on(reserve.win_back(|| {
            let thief_held: Option<File> = thief_slot.take();
            return async move {
                let ended: bool = thief_held.is_some();
                drop(thief_held);
                return ended;
            };
        }))
        .expect("win_back has no unrelated error");
    // What: `assert!` checks the reserve was won back.
    // Why:  the service must not stay without its reserve.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(won).toBe(true);
    // ```
    assert!(
        won,
        "the reserve is won back after a silent connection ends"
    );
    // What: `assert!` checks a file stands in reserve.
    // Why:  winning back means a held file, not just an answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reserve.isHeld()).toBe(true);
    // ```
    assert!(
        reserve.is_held(),
        "the reserve is held after winning it back"
    );
    // What: `give_up` frees the slot for the waiting client's accept.
    // Why:  the listener accepts the queued client into the only free number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reserve.giveUp();
    // ```
    assert!(reserve.give_up(), "the reserve is given up for the client");
    // What: `accept` returns the waiting connection and the client's address.
    // Why:  the new client must be taken even with the old table full.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [connection, address] = listener.accept();
    // ```
    let (mut connection, _address): (UnixStream, std::os::unix::net::SocketAddr) = listener
        .accept()
        .expect("the waiting client is accepted with the freed number");
    // What: `write_all` writes the caller's refusal on the connection.
    // Why:  the library never writes words itself; the caller does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // connection.writeAll('refused\n');
    // ```
    connection
        .write_all(b"refused\n")
        .expect("the client is answered in the caller's words");
    // What: `keep_number_of` turns the connection's own number into the next reserve.
    // Why:  the client's number never stands free for another open to take.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reserve.keepNumberOf(connection);
    // ```
    reserve
        .keep_number_of(connection)
        .expect("the connection's number becomes the next reserve");
    // What: `assert!` checks the reserve stands after the answer.
    // Why:  the next full table has a door left to answer with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reserve.isHeld()).toBe(true);
    // ```
    assert!(
        reserve.is_held(),
        "the reserve is held after the connection's number was kept"
    );
    // What: `read_exact` reads the answer the client expects.
    // Why:  the acceptance is shown by what the client hears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = client.readExact(8);
    // ```
    let mut answer: [u8; 8] = [0; 8];
    client
        .read_exact(&mut answer)
        .expect("the client hears the answer");
    // What: `assert_eq!` checks the bytes the client read.
    // Why:  the caller's refusal must reach the waiting client whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answer.toString()).toBe('refused\n');
    // ```
    assert_eq!(&answer, b"refused\n", "the client heard the caller's words");
    // What: `drop` frees the files that filled the table so the limit can be raised.
    // Why:  `restore_limit` raises a limit larger than the held descriptors need not be below them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // filled.forEach((file) => file.close());
    // ```
    drop(filled);
    // What: `restore_limit` puts back the limit this child started with.
    // Why:  the child ends cleanly with the limit it had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // restoreLimit(before);
    // ```
    restore_limit(before);
}

/// What:
///  A future without an answer is asked one single time,
///  and one that has its answer gives it.
/// Why:
///  A server that gave its reserve up must not wait for a client with one number free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // it('asks once', async () => {});
/// ```
#[tokio::test]
async fn a_future_is_asked_once_and_not_waited_for() {
    let mut asked: u32 = 0;
    let unanswered = std::future::poll_fn(|_context| {
        asked += 1;
        return std::task::Poll::<()>::Pending;
    });
    assert_eq!(look_once(unanswered).await, None);
    assert_eq!(asked, 1);
    assert_eq!(
        look_once(std::future::ready("a client")).await,
        Some("a client")
    );
}
