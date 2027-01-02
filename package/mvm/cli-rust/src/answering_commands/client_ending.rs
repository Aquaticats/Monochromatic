//! What:
//!     Turns a client's ending signal into one message on its connection
//!     and ends the client by that signal after the server answers.
//! Why:
//!     A command in the server ends only for the client that asked it,
//!     and the client ends as it does without a server.

/// Import who asked for a command and its ending wish.
/// What:
///     `WhoAsked` holds the caller's ending request,
///     whose signal may be recorded while the client waits.
///     Its sibling `AskedToEnd` holds that request alone.
/// Why:
///     The watcher reads the signal the client's handler recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the connection's message codec.
/// What:
///     `write_message` writes one bounded field list on a connection.
///     Its sibling `read_message` reads one.
/// Why:
///     The watcher sends the ending message to the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::messages::write_message;

/// Import the connection type of the client's socket.
/// What:
///     `Connection` is one client conversation with the account's server.
///     Its sibling `Connection::try_clone` gives another handle to the same socket.
/// Why:
///     The watcher writes its one message on a handle of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::Connection;

/// Import the function that ends this program by the signal its caller sent.
/// What:
///     `end_this_process_with_the_signal_that_came` restores a signal's default action and raises it.
///     Its sibling `libc::raise` returns when the signal is caught again.
/// Why:
///     A client whose signal ended its command in the server ends as it does without a server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endThisProcessWithTheSignalThatCame } from '../ending-this-process/the-signal-that-ended-this-process.ts';
/// ```
use crate::ending_this_process::the_signal_that_ended_this_process::end_this_process_with_the_signal_that_came;

/// Import the shared flag and atomic ordering for the watcher thread.
/// What:
///     `Arc` shares one stop flag with the watcher thread,
///     `AtomicBool` is a flag two threads read and write without a lock,
///     and `Ordering` names the memory order of those accesses.
///     Its sibling `Arc<Mutex<bool>>` guards the flag with a lock.
/// Why:
///     The main thread stops the watcher after the answer arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a shared object with a boolean field.
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

/// Import the thread handle and pause of the ending watcher.
/// What:
///     `JoinHandle` names a started thread the main thread joins,
///     and `Duration` names the pause between two looks at the ending signal.
///     Their sibling `Instant` is a moment on the clock.
/// Why:
///     The watcher stops before the call returns and looks every few milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setInterval and clearInterval.
/// ```
use std::{
    thread,
    time::Duration,
};

/// The first field of the client's message that asks the server to end its command.
/// What:
///     `end` says the second field is the ending signal's number in decimal text.
/// Why:
///     A signal that reaches the client ends only its own command in the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const END_WORD = Buffer.from('end');
/// ```
pub(crate) const END_WORD: &[u8] = b"end";

/// The first field of the server's answer when the caller ended the command.
/// What:
///     `signal` says the second field is the ending signal's name as `signal_name` spells it.
/// Why:
///     The client ends by the same signal a client without a server ends by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNAL_WORD = Buffer.from('signal');
/// ```
pub(crate) const SIGNAL_WORD: &[u8] = b"signal";

/// Milliseconds between two looks at the ending signal during the wait.
/// What:
///     `ENDING_LOOK_MS` is the watcher's pause.
/// Why:
///     A signal must reach the server within a few milliseconds of arriving.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENDING_LOOK_MS = 5;
/// ```
const ENDING_LOOK_MS: u64 = 5;

/// Read one ending signal's number from the name the server sends.
/// What:
///     `fn signal_number_of` maps `SIGINT`,
/// `SIGTERM` and `SIGHUP` to their numbers.
///     Its sibling `signal_name` maps a number back to its name.
/// Why:
///     The server names the signal in its answer and the client raises it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signalNumberOf = (name: string) => name === 'SIGINT' ? 2 : name === 'SIGTERM' ? 15 : name === 'SIGHUP' ? 1 : undefined;
/// ```
pub(crate) fn signal_number_of(name: &str) -> Option<i32> {
    return match name {
        // Built in: the interrupt signal.
        "SIGINT" => Some(libc::SIGINT),
        // Built in: the termination signal.
        "SIGTERM" => Some(libc::SIGTERM),
        // Built in: the closed-terminal signal.
        "SIGHUP" => Some(libc::SIGHUP),
        // Any other name is not an ending signal this program sends.
        _ => Option::None,
    };
}

/// End this process by its caller's signal when one was recorded.
/// What:
///     `pub(crate) fn end_when_asked` raises the recorded signal and never returns when one arrived.
/// Why:
///     A signal that ended the client's command must end the client the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endWhenAsked(who: WhoAsked): void { if (who.endingSignal !== undefined) endThisProcessWithTheSignalThatCame(who); }
/// ```
pub(crate) fn end_when_asked(who: &WhoAsked) {
    if who.ending_signal().is_some() {
        end_this_process_with_the_signal_that_came(who);
    }
}

/// Start the watcher that sends this process's ending signal to the server.
/// What:
///     `pub(crate) fn send_ending_signal_when_asked` clones the connection and starts a thread
///     that writes one `end` message when who asked records a signal,
///     and answers the stop flag and the thread's handle.
/// Why:
///     The server ends the client's command when its signal arrives,
///     and the client stops watching once the answer arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendEndingSignalWhenAsked(who, connection) { const stop = { value: false }; const handle = spawn(() => { while (!stop.value) { const signal = who.endingSignal; if (signal !== undefined) { writeMessage(connection.dup(), [END_WORD, String(signal)]); return; } sleep(5); } }); return [stop, handle]; }
/// ```
pub(crate) fn send_ending_signal_when_asked(
    who: &WhoAsked,
    connection: &Connection,
) -> Option<(Arc<AtomicBool>, thread::JoinHandle<()>)> {
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let mut end_connection: Connection = connection.try_clone().ok()?;
    let watcher_stop: Arc<AtomicBool> = Arc::clone(&stop);
    let watcher_who: WhoAsked = who.clone();
    let handle: thread::JoinHandle<()> = thread::Builder::new()
        .name("client-end-watch".to_owned())
        .spawn(move || {
            loop {
                if watcher_stop.load(Ordering::SeqCst) {
                    return;
                }
                if let Some(signal) = watcher_who.ending_signal() {
                    let text: String = signal.to_string();
                    let _ = write_message(&mut end_connection, &[END_WORD, text.as_bytes()]);
                    return;
                }
                thread::sleep(Duration::from_millis(ENDING_LOOK_MS));
            }
        })
        .ok()?;
    return Some((stop, handle));
}
