//! What:
//!  One new client's bounded wait to connect and to read a word from the server.
//! Why:
//!  Every state fails the same way when the server takes nobody,
//!  so the connection and word waits live here once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // probeNewClient(server, boundMs);
//! ```

/// What:
///  What a new client met on its connection.
///  Its sibling is the connection trait the closure reads.
/// Why:
///  The verdict says whether the connection was silent or closed without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ServerAnswer } from './index.ts';
/// ```
use crate::ServerAnswer;
/// What:
///  One connection from a new client to the server.
///  Its siblings are the Unix and loopback sockets that implement it.
/// Why:
///  The setup and wait hold connections whose reads and writes have a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ServerConnection } from './index.ts';
/// ```
use crate::ServerConnection;
/// What:
///  The server and the steps a client uses to reach it.
///  Its sibling is the six states module,
///  which brings the server into each state first.
/// Why:
///  This wait needs the connect callback,
///  the first words,
///  and the answer check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ServerUnderCheck } from './index.ts';
/// ```
use crate::ServerUnderCheck;
/// What:
///  Input and output failures.
///  Its sibling is `fmt::Error`,
///  which is only for formatting.
/// Why:
///  Connecting,
///  setting a timeout,
///  and reading can all fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// What:
///  Sending the caller's first words to a connection.
///  Its sibling is `Read`,
///  the reading half.
/// Why:
///  A new client writes before it waits for the server's word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from 'node:stream';
/// ```
use std::io::Write;
/// What:
///  A point in time and a length of time.
///  Their siblings are `SystemTime`,
///  the wall clock,
///  and plain numbers.
/// Why:
///  Each wait has a deadline made from its bound and the current instant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Date.now() and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  How long a failed connect or silent attempt waits before trying a fresh client.
///  Its sibling is the bound,
///  which may be much longer.
/// Why:
///  Ten milliseconds finds a server that starts late quickly without spinning the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RETRY_PAUSE_MS = 10;
/// ```
const RETRY_PAUSE: Duration = Duration::from_millis(10);

/// What:
///  The time left until `deadline`,
///  or a timeout error when it has passed.
///  Its sibling is `Instant::duration_since`,
///  which panics or saturates on the past.
/// Why:
///  Every timeout and retry pause in one wait reads the same remaining bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remainingBefore(deadline: Instant): Duration {
///   const left = deadline - Date.now();
///   if (left <= 0) throw new Error('the bound ran out');
///   return left;
/// }
/// ```
pub(crate) fn remaining_before(deadline: Instant) -> io::Result<Duration> {
    match deadline.checked_duration_since(Instant::now()) {
        Some(remaining) if !remaining.is_zero() => return Ok(remaining),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the bound ran out before the server took a connection",
            ));
        }
    }
}

/// What:
///  Opens one new client connection before `deadline`,
///  retrying failed connects.
///  Its sibling is `probe_new_client`,
///  which also sends words and waits for an answer.
/// Why:
///  Setting up a state after a fresh start must wait boundedly for the server to listen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectBefore(server, deadline): ServerConnection {
///   while (true) {
///     const left = remainingBefore(deadline);
///     try { return server.connect(left); } catch {}
///     sleep(min(left, RETRY_PAUSE_MS));
///   }
/// }
/// ```
pub(crate) fn connect_before(
    server: &ServerUnderCheck<'_>,
    deadline: Instant,
) -> io::Result<Box<dyn ServerConnection>> {
    loop {
        let remaining: Duration = remaining_before(deadline)?;
        match (server.connect)(remaining) {
            Ok(connection) => return Ok(connection),
            Err(error) => {
                if Instant::now() >= deadline {
                    return Err(error);
                }
                let left: Duration = deadline.saturating_duration_since(Instant::now());
                std::thread::sleep(left.min(RETRY_PAUSE));
            }
        }
    }
}

/// What:
///  Says whether a connect failure is a door that is closed.
///  Its sibling is a door that takes the connection and says nothing.
/// Why:
///  A server that is ending may refuse the connection or remove its socket,
///  and either is a right answer for the ending state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isClosedDoor(error: Error): boolean {
///   return error.code === 'ECONNREFUSED' || error.code === 'ENOENT';
/// }
/// ```
fn is_closed_door(error: &io::Error) -> bool {
    return error.kind() == io::ErrorKind::ConnectionRefused
        || error.kind() == io::ErrorKind::NotFound;
}

/// What:
///  Waits up to `bound` for one new client to connect,
///  send `first_words`,
///  and get a word.
///  Its sibling is the setup wait,
///  which only connects and holds a connection.
/// Why:
///  This is the failure every state names:
///  the server took nobody within the bound,
///  and the verdict says what the client met and after how long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeNewClient(server, boundMs, aClosedDoorIsAnAnswer): number {
///   const start = Date.now();
///   const deadline = start + boundMs;
///   let met = 'no connection';
///   while (Date.now() < deadline) {
///     try {
///       const c = server.connect(deadline - Date.now());
///       c.setTimeout(deadline - Date.now());
///       c.write(server.firstWords);
///       const answer = server.saidSomething(c);
///       if (answer === 'said something') return Date.now() - start;
///       met = answer === 'said nothing' ? 'a connection without a word' : 'a connection closed without a word';
///     } catch (error) {
///       if (aClosedDoorIsAnAnswer && isClosedDoor(error)) return Date.now() - start;
///       met = 'no connection';
///     }
///     sleep(min(deadline - Date.now(), 10));
///   }
///   throw new Error(`a new client met ${met} after ${Date.now() - start} ms`);
/// }
/// ```
pub(crate) fn probe_new_client(
    server: &ServerUnderCheck<'_>,
    bound: Duration,
    a_closed_door_is_an_answer: bool,
) -> Result<Duration, String> {
    let start: Instant = Instant::now();
    let deadline: Instant = start + bound;
    let mut met: &str = "no connection";
    loop {
        let remaining: Duration = match remaining_before(deadline) {
            Ok(remaining) => remaining,
            Err(_) => {
                return Err(format!(
                    "a new client met {met} after {:?}",
                    start.elapsed()
                ));
            }
        };
        match (server.connect)(remaining) {
            Ok(mut connection) => {
                let write_bounded: bool = connection.set_write_timeout(remaining).is_ok();
                let read_bounded: bool = connection.set_read_timeout(remaining).is_ok();
                if write_bounded && read_bounded {
                    let _ = connection.write_all(server.first_words);
                    match (server.said_something)(connection.as_mut()) {
                        ServerAnswer::SaidSomething => return Ok(start.elapsed()),
                        ServerAnswer::SaidNothing => met = "a connection without a word",
                        ServerAnswer::ClosedWithoutWord => {
                            met = "a connection closed without a word";
                        }
                    }
                } else {
                    met = "a connection without a word";
                }
            }
            Err(error) => {
                if a_closed_door_is_an_answer && is_closed_door(&error) {
                    return Ok(start.elapsed());
                }
                met = "no connection";
            }
        }
        let now: Instant = Instant::now();
        if now >= deadline {
            return Err(format!(
                "a new client met {met} after {:?}",
                now.duration_since(start)
            ));
        }
        let left: Duration = deadline.saturating_duration_since(now);
        std::thread::sleep(left.min(RETRY_PAUSE));
    }
}
