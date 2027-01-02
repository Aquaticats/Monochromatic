//! What:
//!  Asks a running server to end,
//!  through the shared first message that every server of this library hears.
//! Why:
//!  A program's own stop request should not be written again by every caller,
//!  and the request must be heard even when every place of the server is taken.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export function askTheServerToEnd(address, build, wait): void;
//! ```

/// The bounded read of the server's answer.
/// What:
///     `read_answer` reads the answer on a thread bounded by the caller's remaining time.
/// Why:
///     The connection carries no call to clear a read limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAnswer } from './the_starter_claim_and_the_build_answer.js';
/// ```
#[cfg(unix)]
use super::the_starter_claim_and_the_build_answer::read_answer;
/// The build and the request codec.
/// What:
///     `Build` is the build the request carries and `send_ask_to_end` writes the request.
/// Why:
///     The server compares the build and answers the request in the same exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Build, send_ask_to_end } from '../the_build_a_client_and_a_server_compare/the_build_and_its_messages.js';
/// ```
use crate::the_build_a_client_and_a_server_compare::the_build_and_its_messages::Build;
/// Import the answer words and request writer Unix code reads.
/// What:
///     `BuildAnswer` is the server's same or giving-way word,
///     and `send_ask_to_end` writes the request.
/// Why:
///     The Unix branch sends the request and reads the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BuildAnswer, sendAskToEnd } from '../the_build_a_client_and_a_server_compare/the_build_and_its_messages.js';
/// ```
#[cfg(unix)]
use crate::the_build_a_client_and_a_server_compare::the_build_and_its_messages::{
    BuildAnswer,
    send_ask_to_end,
};
/// The connection library's address,
/// connection and connect call.
/// What:
///     `Address` names a server,
///     `Connection` is one conversation,
///     and `connect` connects within a bound and checks the peer.
/// Why:
///     The request connects to the running server's door.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect, type Address, type Connection } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::{
    Address,
    Connection,
    connect,
};
/// The standard library's input and output failures.
/// What:
///     `io` is the module whose `Result` carries a connect,
/// write or read failure.
/// Why:
///     Connecting,
/// sending and reading can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;
/// A span of time.
/// What:
///     `Duration` is a length of time with its unit in the type.
/// Why:
///     The caller bounds the connect and the wait for the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: milliseconds.
/// ```
use std::time::Duration;
/// The clock's moment.
/// What:
///     `Instant` is a moment on a forward-only clock.
/// Why:
///     The connect and the answer share one bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
#[cfg(unix)]
use std::time::Instant;

/// What:
///     Connects to the server at `address`,
///     sends `build` and the request that the server end,
///     and waits within `wait` for the answer `same`.
///     On Windows it answers as the connection library does today.
/// Why:
///     Every server built on `serve_until_end` hears this request in its build exchange,
///     even when every place is taken,
///     and answers `same` when it accepted the end.
///
/// # Errors
///
/// A failed connect or write is returned;
/// a server that answers `give-way` is a refused connection;
/// a server that answers `full`,
/// is full;
/// and a server that answers nothing within `wait` is a timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askTheServerToEnd(address: Address, build: Build, wait: number): void;
/// ```
pub fn ask_the_server_to_end(
    address: &Address,
    #[cfg(unix)] build: &Build,
    #[cfg(windows)] _build: &Build,
    wait: Duration,
) -> io::Result<()> {
    #[cfg(windows)]
    {
        let _connection: Connection = connect(address, wait)?;
        return Ok(());
    }
    #[cfg(unix)]
    {
        let began: Instant = Instant::now();
        let mut connection: Connection = connect(address, wait)?;
        send_ask_to_end(&mut connection, build)?;
        let left: Duration = wait.saturating_sub(began.elapsed());
        let (_answered_connection, answer) = read_answer(connection, left)?;
        return match answer {
            Some(BuildAnswer::Same) => Ok(()),
            Some(BuildAnswer::GiveWay) => Err(io::Error::new(
                io::ErrorKind::ConnectionRefused,
                "the server gave way or is already ending",
            )),
            Some(BuildAnswer::Full) => Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "the server is full",
            )),
            None => Err(io::Error::new(
                io::ErrorKind::ConnectionRefused,
                "the server ended before it answered the request",
            )),
        };
    }
}
