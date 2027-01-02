//! Controls for the bound on a connection to the commit service:
//! a socket that accepts comes back at once,
//! a socket whose queue of unaccepted connections is full ends the wait at the bound,
//! and a failure names the address the service was looked for at.

use super::super::service_server_socket_who_listens::{
    AddressHolder,
    address_holder,
    address_holder_within,
};
use super::*;
use std::os::unix::net::UnixListener;
use std::time::Instant;

/// The longest a control waits for anything,
/// so a broken bound fails it instead of holding the run.
const PATIENCE: Duration = Duration::from_secs(60);

/// What:
///  How long this thread has run on a processor so far,
///  or zero where the kernel does not say so.
/// Why:
///  A wait that asks again and again keeps a processor busy,
///  which the clock on the wall does not show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const processorTime = () => process.cpuUsage().user;
/// ```
fn processor_time_of_this_thread() -> Duration {
    // The first word of `schedstat` is the time on a processor in nanoseconds; only Linux has the file.
    let text: String = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    let nanoseconds: u64 = text
        .split_whitespace()
        .next()
        .and_then(|word| word.parse().ok())
        .unwrap_or(0);
    return Duration::from_nanos(nanoseconds);
}

/// A directory whose path is short enough for a socket name.
fn short_directory(name: &str) -> std::path::PathBuf {
    let home: std::path::PathBuf =
        std::path::PathBuf::from(std::env::var_os("HOME").expect("a home directory"));
    let directory: std::path::PathBuf = home
        .join("temp/agent")
        .join(format!("cw-{}-{name}", std::process::id()));
    let _stale = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("short directory");
    return directory;
}

/// What:
///  A listening socket nothing accepts on,
///  with two connections already waiting in its queue of one.
/// Why:
///   A connect waits only for room in that queue,
/// so a full queue is the one state in which the bound has anything to end.
/// The listener and the connections that fill the queue are kept alive by the value that returns them:
///  a closed listener would make the connect refuse instead of wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const full = aFullQueue('full-queue'); // two connections went in, a third waits
/// ```
struct FullQueue {
    /// The directory the socket is in,
    /// removed at the end.
    directory: std::path::PathBuf,
    /// The socket name.
    socket: std::path::PathBuf,
    /// What keeps the connections of the queue alive.
    _held: Vec<std::os::unix::net::UnixStream>,
    /// The listener itself,
    /// which is what the queue belongs to.
    listener: UnixListener,
}

impl Drop for FullQueue {
    fn drop(&mut self) {
        let _removed = std::fs::remove_dir_all(self.directory.as_path());
    }
}

/// What:
///  A listening socket whose queue of unaccepted connections holds one,
///  which the standard library's bind does not let a caller choose.
/// Why:
///   Every other listener in this file takes the queue's default depth,
/// and the wait this file bounds is reached at a depth a control fills in a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listener = listenerWithAQueueOfOne(path); // socket, bind, listen(1)
/// ```
fn listener_with_a_queue_of_one(socket: &std::path::Path) -> UnixListener {
    use std::os::fd::FromRawFd as _;
    use std::os::unix::ffi::OsStrExt as _;
    let bytes: &[u8] = socket.as_os_str().as_bytes();
    // SAFETY: `socket` takes three integers and touches no memory of this process.
    let descriptor: libc::c_int =
        unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0) };
    assert!(
        descriptor >= 0,
        "a descriptor for the listener: {}",
        std::io::Error::last_os_error()
    );
    // SAFETY: `sockaddr_un` is a plain structure of integers and a byte array, for which all zero bytes are a valid value.
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_family =
        libc::sa_family_t::try_from(libc::AF_UNIX).expect("the address family fits");
    for (slot, byte) in address.sun_path.iter_mut().zip(bytes.iter()) {
        *slot = libc::c_char::from_ne_bytes([*byte]);
    }
    let length: libc::socklen_t =
        libc::socklen_t::try_from(size_of::<libc::sa_family_t>() + bytes.len() + 1)
            .expect("the address length fits");
    // SAFETY: the descriptor is open, and the address with its length is one this function built and the call only reads.
    let bound: libc::c_int = unsafe { libc::bind(descriptor, (&raw const address).cast(), length) };
    assert_eq!(
        bound,
        0,
        "the listener is bound: {}",
        std::io::Error::last_os_error()
    );
    // SAFETY: `listen` takes the open descriptor and a depth.
    let listening: libc::c_int = unsafe { libc::listen(descriptor, 1) };
    assert_eq!(
        listening,
        0,
        "the listener listens: {}",
        std::io::Error::last_os_error()
    );
    // SAFETY: the descriptor is a listening socket this function opened, and it is handed to the listener alone.
    return unsafe { UnixListener::from_raw_fd(descriptor) };
}

/// A socket whose queue of one already holds the two connections the kernel lets in.
fn a_full_queue(name: &str) -> FullQueue {
    let directory: std::path::PathBuf = short_directory(name);
    let socket: std::path::PathBuf = directory.join("s");
    let listener: UnixListener = listener_with_a_queue_of_one(socket.as_path());
    // The kernel lets one more connection into a queue than the depth asked for, so the third one is the one that waits.
    let mut held: Vec<std::os::unix::net::UnixStream> = Vec::new();
    for _ in 0..2 {
        held.push(
            std::os::unix::net::UnixStream::connect(socket.as_path())
                .expect("a connection into the queue"),
        );
    }
    return FullQueue {
        directory,
        socket,
        _held: held,
        listener,
    };
}

/// A connect to a socket whose listener accepts comes back well within the bound and gives a usable socket.
#[test]
fn a_socket_that_accepts_takes_the_connection() {
    let directory: std::path::PathBuf = short_directory("accepts");
    let socket: std::path::PathBuf = directory.join("s");
    let listener: UnixListener = UnixListener::bind(socket.as_path()).expect("bind");
    let accepted = std::thread::spawn(move || {
        let _taken = listener.accept();
    });
    let began: Instant = Instant::now();
    let connected: std::io::Result<std::os::unix::net::UnixStream> =
        connect_within_for(&Bind::Path(socket.clone()), PATIENCE);
    assert!(
        connected.is_ok(),
        "a socket whose listener accepts takes the connection"
    );
    assert!(
        began.elapsed() < CONNECT_CEILING,
        "it comes back within the bound"
    );
    accepted.join().expect("the accept thread ends");
    let _removed = std::fs::remove_dir_all(directory.as_path());
}

/// What:
///  A connect into a queue nothing accepts waits no longer than the bound it was given.
/// Why:
///   This is the wait that has no end in the standard library's connect:
/// measured on this host on 2026-11-12,
/// a blocking connect into a queue of one that already held two connections was still waiting after 2,000 ms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => connectWithinFor(address, 200)).toThrow(/took no connection within/)
/// ```
#[test]
fn a_queue_nothing_accepts_ends_the_wait_at_its_bound() {
    let full: FullQueue = a_full_queue("full-queue");
    let given: Duration = Duration::from_millis(200);
    let busy_before: Duration = processor_time_of_this_thread();
    let began: Instant = Instant::now();
    let refused: std::io::Result<std::os::unix::net::UnixStream> =
        connect_within_for(&Bind::Path(full.socket.clone()), given);
    let took: Duration = began.elapsed();
    let busy: Duration = processor_time_of_this_thread().saturating_sub(busy_before);
    assert!(
        busy < given / 4,
        "the wait sleeps while the queue is full, and used {busy:?} of a processor in {given:?}"
    );
    let error: std::io::Error = refused.expect_err("a queue nothing accepts takes no connection");
    assert_eq!(
        error.kind(),
        std::io::ErrorKind::TimedOut,
        "the wait ends at the bound: {error}"
    );
    assert!(
        took >= given,
        "the wait is what it was given, and not less: {took:?}"
    );
    assert!(
        took < given + CONNECT_CEILING,
        "the wait ends near its bound: {took:?}"
    );
    let words: String = error.to_string();
    assert!(
        words.contains(full.socket.display().to_string().as_str()),
        "the failure names the address: {words}"
    );
    assert!(
        words.contains("took no connection within 200 ms"),
        "the failure names the wait: {words}"
    );
}

/// What:
///  A connect into a full queue that is given room while it waits takes the connection at once.
/// Why:
///  The kernel wait must wake when the listener accepts one connection,
///  and must not spend a processor while the queue stays full.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waiting = connectWithinFor(address, 2_000); // waits
/// acceptOneConnection(); // room comes
/// await waiting; // connected at once, with no processor spent waiting
/// ```
#[test]
fn a_connect_takes_the_connection_when_room_comes_while_it_waits() {
    let full: FullQueue = a_full_queue("room-comes");
    let given: Duration = Duration::from_secs(2);
    let (sender, receiver) = std::sync::mpsc::channel();
    let socket: std::path::PathBuf = full.socket.clone();
    let waiting = std::thread::spawn(move || {
        let busy_before: Duration = processor_time_of_this_thread();
        let began: Instant = Instant::now();
        let outcome: std::io::Result<()> =
            connect_within_for(&Bind::Path(socket), given).map(|_connected| ());
        let busy: Duration = processor_time_of_this_thread().saturating_sub(busy_before);
        let _sent = sender.send((outcome, busy, began.elapsed()));
    });
    // The queue is full, so the connect waits; pause so it is waiting before the listener makes room.
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        matches!(
            receiver.try_recv(),
            Err(std::sync::mpsc::TryRecvError::Empty)
        ),
        "the connect waits while the queue is full"
    );
    let room: Instant = Instant::now();
    let _accepted: std::os::unix::net::UnixStream = full
        .listener
        .accept()
        .expect("the listener accepts one connection and frees a slot");
    let (outcome, busy, waited) = receiver
        .recv_timeout(PATIENCE)
        .expect("the connect ends once room comes");
    let after_room: Duration = room.elapsed();
    waiting.join().expect("the connect thread ends");
    outcome.expect("the connect succeeds once room comes");
    assert!(
        after_room < Duration::from_secs(1),
        "the connect takes the room it is given at once: {after_room:?}"
    );
    assert!(
        busy < Duration::from_millis(50),
        "the wait sleeps while the queue is full, and used {busy:?} of a processor in {waited:?}"
    );
}

/// A connect to a name nothing listens at fails at once and names the address.
#[test]
fn a_name_nothing_listens_at_fails_and_names_the_address() {
    let directory: std::path::PathBuf = short_directory("nothing");
    let socket: std::path::PathBuf = directory.join("nothing.sock");
    let refused: std::io::Result<std::os::unix::net::UnixStream> =
        connect_within_for(&Bind::Path(socket.clone()), PATIENCE);
    let error: std::io::Error = refused.expect_err("a name nothing listens at takes no connection");
    let words: String = error.to_string();
    assert!(
        words.contains(socket.display().to_string().as_str()),
        "the failure names the address: {words}"
    );
    let _removed = std::fs::remove_dir_all(directory.as_path());
}

/// What:
///  A socket the kernel names rather than a file is connected to the same way.
/// Why:
///   A service started for a development or a control run listens at such a name,
/// and the one bound covers both kinds of address.
#[cfg(target_os = "linux")]
#[test]
fn a_name_the_kernel_holds_takes_the_connection() {
    use std::os::linux::net::SocketAddrExt as _;
    let name: String = format!("cwa-{}-{}", std::process::id(), "bound");
    let listener: UnixListener = UnixListener::bind_addr(
        &std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes())
            .expect("an abstract name"),
    )
    .expect("bind");
    let accepted = std::thread::spawn(move || {
        let _taken = listener.accept();
    });
    let connected: std::io::Result<std::os::unix::net::UnixStream> =
        connect_within_for(&Bind::Abstract(name), PATIENCE);
    assert!(
        connected.is_ok(),
        "an abstract name whose listener accepts takes the connection: {:?}",
        connected.err()
    );
    accepted.join().expect("the accept thread ends");
}

/// What:
///  The bound of one connect is the silence a service that is working may keep.
/// Why:
///   A socket that has taken no connection for five beats is one nothing accepts on,
/// and a connect costs a few microseconds when something does accept it,
/// so the bound costs a working commit nothing.
#[test]
fn the_connect_bound_is_the_silence_a_working_service_keeps() {
    assert_eq!(CONNECT_CEILING, Duration::from_secs(5));
    assert_eq!(
        CONNECT_CEILING,
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HEARTBEAT_SILENCE
    );
    assert!(
        connect_within_for(
            &Bind::Path(std::path::PathBuf::from("/nonexistent")),
            PATIENCE
        )
        .is_err(),
        "a name nothing listens at takes no connection"
    );
}

/// What:
///  A path with a letter above 127 in it is reached by the bounded connect,
///  and the look says the living listener is `Living`.
/// Why:
///  A byte converted through a signed `c_char` became a zero,
///  the kernel read a shorter name,
///  and a living service answered no such file.
#[test]
fn a_path_with_a_letter_above_127_is_reached_and_is_living() {
    use std::os::unix::ffi::OsStrExt as _;
    let directory: std::path::PathBuf = short_directory("unicode");
    let socket: std::path::PathBuf = directory.join("\u{fc}.sock");
    assert!(
        socket.as_os_str().as_bytes().contains(&0xC3),
        "the path holds a byte above 127"
    );
    let _listener: UnixListener = UnixListener::bind(socket.as_path()).expect("bind");
    let address: Bind = Bind::Path(socket.clone());
    let connected: std::io::Result<std::os::unix::net::UnixStream> =
        connect_within_for(&address, PATIENCE);
    assert!(
        connected.is_ok(),
        "the bounded connect reaches a path with a letter above 127: {:?}",
        connected.err()
    );
    assert_eq!(
        address_holder(&address),
        AddressHolder::Living,
        "the look says the living listener is Living"
    );
    let _removed = std::fs::remove_dir_all(directory.as_path());
}

/// What:
///  A name too long for the structure is refused and the refusal names it.
/// Why:
///  An older function cut the name at the structure's end without a word,
///  and the kernel then answered about a different name;
///  a refusal says what happened instead of looking somewhere else.
#[test]
fn a_name_too_long_for_the_structure_is_refused() {
    let long_name: String = "x".repeat(500);
    let refusal: std::io::Error = connect_within_for(&Bind::Abstract(long_name), PATIENCE)
        .expect_err("a name too long for one structure is refused");
    assert_eq!(
        refusal.kind(),
        std::io::ErrorKind::InvalidInput,
        "the refusal is an invalid input: {refusal}"
    );
    let words: String = refusal.to_string();
    assert!(
        words.contains("is too long for one socket address structure"),
        "the refusal says the address is too long: {words}"
    );
    let long_path: std::path::PathBuf = std::path::PathBuf::from(format!("/{}", "y".repeat(500)));
    let refusals: std::io::Error = connect_within_for(&Bind::Path(long_path), PATIENCE)
        .expect_err("a path too long for one structure is refused");
    assert_eq!(
        refusals.kind(),
        std::io::ErrorKind::InvalidInput,
        "a path too long is refused too: {refusals}"
    );
}

/// What:
///  A look at a full queue says `Unknown` within the bound it was given.
/// Why:
///  A socket whose queue nothing accepts keeps a connect waiting with no end in the standard library,
///  and a failed look must end at its own bound and judge nothing.
#[test]
fn a_look_at_a_full_queue_says_unknown_within_its_bound() {
    let full: FullQueue = a_full_queue("look-full");
    let given: Duration = Duration::from_millis(50);
    let began: Instant = Instant::now();
    let holder: AddressHolder = address_holder_within(&Bind::Path(full.socket.clone()), given);
    let took: Duration = began.elapsed();
    assert_eq!(holder, AddressHolder::Unknown, "the look judges nothing");
    assert!(took >= given, "the look waited what it was given: {took:?}");
    assert!(
        took < given + CONNECT_CEILING,
        "the look ends near its bound: {took:?}"
    );
}

/// A retry has no wait budget.
/// A full listen queue has to return the kernel's refusal without polling it.
#[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
#[test]
fn a_zfs_retry_cannot_wait_for_space_in_the_commit_server_queue() {
    let full = a_full_queue("retry-full");
    let failure = connect_within_for(&Bind::Path(full.socket.clone()), Duration::ZERO)
        .expect_err("the unserved listener has no room for the retry");
    assert_eq!(failure.kind(), std::io::ErrorKind::WouldBlock);
}
