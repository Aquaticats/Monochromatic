//! What:
//!  The lowest steps of the client of the commit service:
//! connecting to the service's address,
//! reading one line as a message,
//!  a close or silence,
//! writing a request within a bound,
//! and asking an older service to retire.
//! Why:
//!  The client (`service_client.rs`) and the start of the service (`service_server_start_by_the_wrapper.rs`) both need them;
//! a file
//!  that uses neither lets each use it without using the other in a circle.
//!  Every one of these steps waits in the kernel for a program that may have stopped,
//! so every one of them is
//!  bounded by the bound its caller names (`wait_ceilings.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stream = connect(address); const heard = listen(reader, within); writeWithin(stream, line, 5_000, 10_000);
//! ```

use crate::service_client_connect_within_a_bound::connect_within;
use crate::service_protocol::{
    MAX_LINE_BYTES,
    ServiceMessage,
    decode_service,
    encode_retire,
};
use crate::service_server::Bind;
use std::io::{
    BufRead,
    BufReader,
};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::time::{
    Duration,
    Instant,
};
/// How long the client waits for a service to start or to retire when it cannot ask the service manager how the start is going.
///  Ten times the slowest of 52 cold starts in this repository's commit timing log (`startWaitMs`,
/// longest 1041 ms,
///  median 47 ms,
/// 2026-11-03);
/// the 70 commits that also asked an older service to retire all reached the service within
///  that same 1041 ms (`reachMs`).
/// A client that can ask the manager has no such bound:
/// it ends when the manager says the
///  start failed.
pub const START_WAIT: Duration = Duration::from_secs(10);

/// What the client heard from the service in one read.
pub(crate) enum Heard {
    /// A message.
    Message(ServiceMessage),
    /// The service closed the connection,
    /// or sent something that is not a message.
    Closed,
    /// Nothing came within the silence bound.
    Silent,
}

pub(crate) fn connect(address: &Bind) -> std::io::Result<UnixStream> {
    // The connect itself is bounded, because a socket whose queue of unaccepted connections is full takes no connection
    //  until something accepts, which a stopped service never does (`wait_ceilings.rs`, `CONNECT_CEILING`).
    return connect_within(address);
}

/// What:
///  Opens a client's connection to the service at `address`,
///  and says what the process on the other end is.
/// Why:
///  This is the one place a client asks who took its connection,
/// so the question is asked once,
///  and the package's own controls reach a fixture's service through the same code the wrapper uses (rule `XPT`).
/// The connect itself is bounded (`connect`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reached = reach(address); // { kind: 'ours', stream } | { kind: 'nothing' } | { kind: 'other-account' }
/// ```
pub fn reach(address: &Bind) -> Reached {
    return match connect(address) {
        Ok(accepted) if connection_is_this_account(&accepted) => Reached::Ours(accepted),
        Ok(_another_account) => Reached::OtherAccount,
        Err(_nothing) => Reached::Nothing,
    };
}

/// What a connection to a service's address came to.
pub enum Reached {
    /// A process of this account accepted it.
    Ours(UnixStream),
    /// Nothing listens at the address.
    Nothing,
    /// A process of another account took it,
    /// which no service of this command can be.
    OtherAccount,
}

/// What:
///  Whether the process on the other end of a connection is this account's.
/// Why:
///   A socket file is protected by the directory it stands in,
/// whose mode keeps another account out,
/// and an abstract name has no file and no permission bits
/// (`service_address_of_a_worktree.rs`).
/// What both ends read instead is the kernel's own word about the other
/// (`SO_PEERCRED`):
/// a connection taken by another account is no service of this command,
/// and one whose peer cannot be read is not proven to be one.
/// The service asks the same question of every client before it reads a byte
///  (`service_server_connection_handling.rs`).
/// On a system with no abstract namespace every address is a socket file in a directory only this account may enter,
///  so the directory's own mode is the protection and there is nothing more to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// connectionIsThisAccount(stream) // getsockopt(SO_PEERCRED).uid === process.geteuid()
/// ```
#[cfg(target_os = "linux")]
pub(crate) fn connection_is_this_account(stream: &UnixStream) -> bool {
    return a_connection_of_the_account(the_users_id_on_the_other_end(stream), own_users_id());
}

/// The user id of this process.
#[cfg(target_os = "linux")]
fn own_users_id() -> u32 {
    // SAFETY: `geteuid` takes no arguments and cannot fail.
    return unsafe { libc::geteuid() };
}

/// What:
///  The user id the kernel reports for the process on the other end of a connection,
///  or nothing when the kernel would not say.
/// Why:
///   `SO_PEERCRED` is the kernel's own answer about the peer,
/// which a process cannot claim otherwise,
///  and it is the fact that stands in for the directory's mode on an address that has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const uid = getsockopt(stream, SOL_SOCKET, SO_PEERCRED).uid; // undefined when the call fails
/// ```
#[cfg(target_os = "linux")]
fn the_users_id_on_the_other_end(stream: &UnixStream) -> Option<u32> {
    use std::os::fd::AsRawFd;
    let mut credentials: libc::ucred = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut length: libc::socklen_t = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: the descriptor is the live connection this call holds, `credentials` is a `ucred` of the size it is given, and
    //  `length` is written with the bytes the kernel filled in, which is at most that size.
    let read: libc::c_int = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            std::ptr::from_mut(&mut credentials).cast(),
            &mut length,
        )
    };
    if read != 0 {
        return None;
    }
    return Some(credentials.uid);
}

/// What:
///  Whether the user id the kernel reported is the one this process runs as.
/// Why:
///   A connection another account's process took is no service of this command,
/// and a connection the kernel would not speak about is not proven to be one,
///  so both answer no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aConnectionOfTheAccount(1001, 1000) // false
/// ```
fn a_connection_of_the_account(
    their_user: Option<u32>,
    our_user: u32,
) -> bool {
    return their_user == Some(our_user);
}

/// `connection_is_this_account` where the account is the directory's to keep out,
/// so there is no second question to ask.
#[cfg(not(target_os = "linux"))]
pub(crate) fn connection_is_this_account(_stream: &UnixStream) -> bool {
    return true;
}

pub(crate) fn read_message(reader: &mut BufReader<UnixStream>) -> Option<ServiceMessage> {
    return match listen(reader) {
        Heard::Message(message) => Some(message),
        Heard::Closed | Heard::Silent => None,
    };
}

/// What:
///  Reads one line from the service and says whether it was a message,
/// a close,
/// or silence,
/// within the read timeout the connection carries.
/// Why:
///   A read that times out is the service saying nothing for the silence bound,
/// which is not the same as a service that
///  closed its end:
/// the first is asked again with the same request,
/// the second is a service that went away.
///  The line is read in chunks here rather than by one `read_line`,
///  because a service that sends a byte now and then and never ends its line keeps `read_line` inside one call for
///  ever:
/// each chunk it takes restarts the operating system's read timeout,
/// so no bound of the client is looked at again.
/// The
///  bound is the same read timeout the callers already give the connection,
/// counted from the first byte waited for,
///  so a line
///  that never ends ends the wait like a silence does,
/// and the caller reaches the service again on a new connection,
/// which
///  is what it does with a silence.
/// A line longer than the protocol allows is not a message,
/// so waiting for its end waits for bytes this client never accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const heard = listen(reader) // { message } | 'closed' | 'silent'
/// ```
pub(crate) fn listen(reader: &mut BufReader<UnixStream>) -> Heard {
    let within: Duration = match reader.get_ref().read_timeout() {
        Ok(Some(given)) => given,
        // A connection whose caller gave it no bound is read as one line, as it was before this file bounded a line: the
        //  callers that read an answer always set one.
        _ => return listen_one_line(reader),
    };
    let heard: Heard = listen_within(reader, within);
    // The connection keeps the bound its caller gave it, whatever part of it this line used, so the next line is waited for
    //  as long as this one was granted.
    let _restored = reader.get_ref().set_read_timeout(Some(within));
    return heard;
}

/// What:
///  `listen`,
///  reading for no longer than `within`.
/// Why:
///   The bound is one look at the clock between two chunks,
/// so bytes that never become a message move nothing and a
///  line that ends after them ends the wait like a silence does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listenWithin(reader, 5_000) // { message } | 'closed' | 'silent'
/// ```
fn listen_within(
    reader: &mut BufReader<UnixStream>,
    within: Duration,
) -> Heard {
    let until: Instant = Instant::now() + within;
    let mut line: Vec<u8> = Vec::new();
    loop {
        let left: Duration = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Heard::Silent;
        }
        // No read waits past the bound, so every chunk the operating system hands over costs one look at the clock.
        let _timeout = reader.get_ref().set_read_timeout(Some(left));
        let available: usize = match reader.fill_buf() {
            // What: The connection carried no byte, which is the service's end closed.
            // Why:  A read that answers nothing is told apart from one that waits, and the words say which of the two a
            //       control met.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (bytes.length === 0) { noteAClose('eof'); return 'closed'; }
            // ```
            Ok(bytes) if bytes.is_empty() => {
                crate::service_step_instants::note_a_close("eof");
                return Heard::Closed;
            }
            Ok(bytes) => bytes.len(),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                return Heard::Silent;
            }
            // What: A read a signal interrupted took no byte and says nothing about the service: the loop looks at the
            //       clock again and waits for the same line under the same bound.
            // Why:  The kernel answers a signal delivered to the thread that waits in a read with `EINTR`, and this process
            //       runs a crate's tests as threads of one process, so a client on a busy machine meets it:
            //       on 2026-12-06 the capped threaded run of `landing::service_land` read
            //       `Interrupted system call (os error 4)` as the service's close, sent one request four times, and ended a
            //       withdrawal as "not known whether the commit was made" 1.3 ms after asking it
            //       (`doc/troubleshooting/git-policy-cli-a-client-read-a-signal-as-the-services-close.md`).
            //       The write of a request already looks at the clock again for the same answer (`write_within`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.kind === 'interrupted') continue; // the same line, the same bound
            // ```
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
                crate::service_step_instants::note_a_close(
                    format!("interrupted-and-read-again/{error}").as_str(),
                );
                continue;
            }
            // What: The read failed for a reason that is neither a close by the other end, the silence bound nor a signal.
            // Why:  A connection that answered an error nothing can read again is the service having closed its end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // noteAClose(`error/${error.code}`); return 'closed';
            // ```
            Err(error) => {
                crate::service_step_instants::note_a_close(
                    format!("error/{:?} {error}", error.kind()).as_str(),
                );
                return Heard::Closed;
            }
        };
        let taken: usize = match reader
            .buffer()
            .iter()
            .position(|byte| return *byte == b'\n')
        {
            Some(end) => end + 1,
            None => available,
        };
        line.extend_from_slice(&reader.buffer()[..taken]);
        reader.consume(taken);
        if line.len() > MAX_LINE_BYTES {
            // What: A line longer than the protocol allows is no message this client accepts.
            // Why:  The bytes are dropped here rather than read for ever, and a control reads that this end is the one that
            //       gave up.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // noteAClose('too-long'); return 'closed';
            // ```
            crate::service_step_instants::note_a_close("too-long");
            return Heard::Closed;
        }
        if line.last() != Some(&b'\n') {
            continue;
        }
        let Ok(text) = String::from_utf8(line) else {
            crate::service_step_instants::note_a_close("not-text");
            return Heard::Closed;
        };
        // What: What the line came to: a message, or bytes this build cannot read as one.
        // Why:  A line that decodes to no message closes the connection as a close does, and a control reads which of the two
        //       it met.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const message = decode(text); if (message === undefined) noteAClose('not-a-message'); return message ?? 'closed';
        // ```
        let decoded: Result<ServiceMessage, String> = decode_service(text.trim_end_matches('\n'));
        // What: What a line that is text but no message of this build came to.
        // Why:  The bytes are dropped as a close is, and the reason says that the service wrote something this build cannot
        //       read rather than that it went away.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (decoded.error) noteAClose(`not-a-message: ${decoded.error}`);
        // ```
        if let Err(reason) = &decoded {
            crate::service_step_instants::note_a_close(format!("not-a-message: {reason}").as_str());
        }
        // What: The message, or the close a line this build cannot read is.
        // Why:  A caller's `address_book_answers` reads one variant or the other and cannot see both.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return decoded.value !== undefined ? { message: decoded.value } : 'closed';
        // ```
        return match decoded {
            Ok(message) => Heard::Message(message),
            Err(_) => Heard::Closed,
        };
    }
}

/// What:
///  One line read in a single call,
///  for a connection no caller gave a bound.
/// Why:
///   The behaviour every reader had before a line was read in chunks is kept for the one kind of caller that names no
///  bound at all,
/// so this file changes nothing for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readLine(reader).then((line) => line.length > 0 ? decode(line) : 'closed')
/// ```
fn listen_one_line(reader: &mut BufReader<UnixStream>) -> Heard {
    let mut line: String = String::new();
    loop {
        match reader.read_line(&mut line) {
            Ok(read) if read > 0 => {
                // What: The line that came, as its message or as the close a line this build cannot read is.
                // Why:  `decode_service` answers a `Result`, and a caller reads one variant or the other.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const decoded = decode(line); return decoded.value !== undefined ? { message: decoded.value } : 'closed';
                // ```
                return match decode_service(line.trim_end_matches('\n')) {
                    Ok(message) => Heard::Message(message),
                    Err(_) => Heard::Closed,
                };
            }
            // What: Nothing came and the connection ended.
            // Why:  A read of no byte is the other end's close.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'closed';
            // ```
            Ok(_) => return Heard::Closed,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                return Heard::Silent;
            }
            // What: A read a signal interrupted is read again, as a bounded read is (`listen_within`).
            // Why:  A connection no caller gave a bound is still read by a thread a signal may reach.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.kind === 'interrupted') continue;
            // ```
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
                crate::service_step_instants::note_a_close(
                    format!("interrupted-and-read-again/{error}").as_str(),
                );
                continue;
            }
            // What: Any other failure of the read is the connection having closed.
            // Why:  Nothing here can read such an error again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'closed';
            // ```
            Err(_) => return Heard::Closed,
        }
    }
}

/// What became of writing one line into the connection:
/// every byte went in,
/// or the step gave up and why.
/// Why:
///   A write of a request waits for the service to read it,
/// and a service that stopped reading never takes a byte,
///  so the step that writes says which of the two ends it reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Wrote = 'all' | 'nothing-taken' | 'too-slow' | 'ended'
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Wrote {
    /// Every byte went into the connection.
    All,
    /// The service took no byte for the whole silence window:
    /// it stopped reading.
    NothingTaken,
    /// The service took bytes but the whole line did not go in within the ceiling.
    TooSlow,
    /// The connection ended before the whole line went in.
    Ended,
}

/// What:
///  Writes every byte of `bytes` into the connection,
/// giving up when the service takes nothing for `silence` or when the whole write outlasts `ceiling`.
/// Why:
///   One `write_all` of a request waits in the kernel until the other end reads it,
/// and a service that stopped
///   reading never does:
/// a request of one mebibyte fills both buffers of the connection (233,152 bytes measured here) and then
///  waits with no end,
/// so no bound of the client is ever looked at again
/// (`wait_ceilings.rs`,
///  `REQUEST_WRITE_SILENCE`).
/// The wait is on progress,
///  not on a clock:
///  a service that takes bytes is reading,
/// so the silence window starts
///  again with every byte the kernel accepts,
/// and only the whole write has a ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeWithin(socket, bytes, 5_000, 10_000) // 'all' | 'nothing-taken' | 'too-slow' | 'ended'
/// ```
pub(crate) fn write_within(
    stream: &UnixStream,
    bytes: &[u8],
    silence: Duration,
    ceiling: Duration,
) -> Wrote {
    let began: Instant = Instant::now();
    let mut written: usize = 0;
    let mut took_a_byte: Instant = began;
    while written < bytes.len() {
        let whole_left: Duration = ceiling.saturating_sub(began.elapsed());
        let silence_left: Duration = silence.saturating_sub(took_a_byte.elapsed());
        if whole_left.is_zero() {
            return Wrote::TooSlow;
        }
        if silence_left.is_zero() {
            return Wrote::NothingTaken;
        }
        let mut waiting: libc::pollfd = libc::pollfd {
            fd: stream.as_raw_fd(),
            events: libc::POLLOUT,
            revents: 0,
        };
        let millis: libc::c_int =
            libc::c_int::try_from(whole_left.min(silence_left).as_millis().max(1))
                .unwrap_or(libc::c_int::MAX);
        // SAFETY: `waiting` is one valid `pollfd` for the call, which reads and writes only that.
        let ready: libc::c_int = unsafe { libc::poll(&raw mut waiting, 1, millis) };
        if ready < 0 {
            // A signal that came first is not the end of the write, so the loop looks at the clock again.
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return Wrote::Ended;
        }
        // Nothing to write to a connection that reported a hang-up or an error; the send below would say the same.
        if ready == 0 {
            continue;
        }
        // One send at a time, and never waiting in the kernel: the room the poll just proved is what it takes, and a send
        //  that would wait returns instead, so this loop keeps the clock it reads.
        // SAFETY: the pointer and length are this function's own slice, and `MSG_DONTWAIT` and `MSG_NOSIGNAL` are flags the
        //  kernel takes for a send on a connected socket.
        let sent: isize = unsafe {
            libc::send(
                stream.as_raw_fd(),
                bytes[written..].as_ptr().cast(),
                bytes.len() - written,
                libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL,
            )
        };
        if sent < 0 {
            let failed: std::io::Error = std::io::Error::last_os_error();
            if failed.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            if failed.kind() == std::io::ErrorKind::WouldBlock {
                // The socket takes nothing yet: the loop waits for room again, under the two bounds.
                continue;
            }
            return Wrote::Ended;
        }
        if sent == 0 {
            return Wrote::Ended;
        }
        written += usize::try_from(sent).unwrap_or(usize::MAX);
        took_a_byte = Instant::now();
    }
    return Wrote::All;
}

/// What:
///  Whether a line from the service has already arrived:
/// a line the reader still holds,
/// bytes the connection has,
/// or the service's close.
/// Why:
///   A waiting notice tells a person about a wait that is still on,
/// and a client that speaks before reading what has already arrived tells of a wait that is over:
/// a client the machine held up said its commit
///  was inside a write after the service had landed it.
/// The asking is `MSG_DONTWAIT` on the connection the client already holds,
/// so it waits for nothing and
///  leaves what arrived to the read that follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aMessageIsAlreadyHere(reader) // false only when a read would wait
/// ```
pub(crate) fn a_message_is_already_here(reader: &mut BufReader<UnixStream>) -> bool {
    if !reader.buffer().is_empty() {
        return true;
    }
    let mut first: [u8; 1] = [0; 1];
    // SAFETY: `first` is a buffer the call writes at most one byte into, and the descriptor is the live connection the
    //  reader holds its own reference to.
    let peeked: isize = unsafe {
        libc::recv(
            reader.get_ref().as_raw_fd(),
            first.as_mut_ptr().cast(),
            first.len(),
            libc::MSG_PEEK | libc::MSG_DONTWAIT,
        )
    };
    if peeked >= 0 {
        // A closed connection is answered at once as well: the read that follows returns with the close rather than waiting
        //  for a line the closed service will never send.
        return true;
    }
    // Only a connection with nothing to read leaves the read that follows waiting, and a notice is for that wait alone.
    return !matches!(
        std::io::Error::last_os_error().kind(),
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
    );
}

/// What:
///  Asks the service at `address` to finish its batch and exit,
/// when one answers;
/// nothing else is waited for.
/// Why:
///   The single service of the earlier releases is replaced by one service per worktree.
/// Who is asked is the caller's decision and never this function's:
/// a client keeps a service whose release is at least as new as its own,
/// and asks only a lesser one,
/// or one whose release text it cannot order,
/// to leave (`service_release_order.rs`).
/// It is asked politely first,
/// in the
///  protocol version it announced,
/// so that a batch it is landing is finished;
/// the manager then stops its units.
/// An address
///  nobody listens at,
/// or a service that does not greet,
/// is no one to ask.
/// The address is the one the service holds,
///  and a service holds either a socket file or an abstract name
/// (`service_address_of_a_worktree.rs`):
/// it took a path here once,
/// and under an abstract name the ask was delivered to a file that cannot exist,
/// so the unload never retired the service and spent its whole wait on a batch that was not landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await askToRetire(address) // { path } or { abstractName }
/// ```
pub fn ask_to_retire(address: &Bind) {
    // A connect that waits in the kernel for a queue nothing empties is no one to ask, and the wait has an end.
    let Ok(stream) = crate::service_client_connect_within_a_bound::connect_within(address) else {
        return;
    };
    let _timeout = stream.set_read_timeout(Some(START_WAIT));
    let mut reader: BufReader<UnixStream> = BufReader::new(stream);
    let Some(ServiceMessage::Welcome {
        version,
        ..
    }) = read_message(&mut reader)
    else {
        return;
    };
    let mut retire: String = encode_retire(version);
    retire.push('\n');
    // The one line of the ask is written under the same bounds as any other, so a service that stops reading holds nothing.
    let _sent = write_within(
        reader.get_ref(),
        retire.as_bytes(),
        crate::wait_ceilings::REQUEST_WRITE_SILENCE,
        crate::wait_ceilings::REQUEST_WRITE_CEILING,
    );
}

/// Controls of the bounds of one exchange and of the account on the other end stay out of the release executable.
#[cfg(test)]
#[path = "service_client_listen_and_ask_to_retire_tests.rs"]
mod tests;
