//! What:
//!  One call that returns a connection to a running server,
//!  or starts the server and returns a connection when nobody answers.
//! Why:
//!  Every command of a program with a client and a server asks the same question:
//!  is the server of this build there,
//!  and if not,
//!  make exactly one server exist and connect to it.
//!  The call keeps the caller's bound,
//!  takes one starter claim so twenty callers start one server,
//!  and sends the build first so an older server can give way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export function connectOrStart(address, server, build, wait): Connection;
//! ```

/// The standard library's input and output.
/// What:
///     `io` is the module whose `Result` carries a read or write failure.
/// Why:
///     Connecting,
/// starting and reading an answer can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// The connection library's address,
/// connection and connect call.
/// What:
///     `Address` names a server,
///     `Connection` is one conversation,
///     and `connect` connects within a bound and checks the peer.
/// Why:
///     The call uses the shared connection library for every connection,
///     and Windows answers with the library's own not-built failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect, type Address, type Connection } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::{
    Address,
    Connection,
};
/// The connection library's connect call.
/// What:
///     `connect` answers the not-built failure on Windows today.
/// Why:
///     Windows passes the call straight to the connection library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect } from 'connection-between-a-client-and-its-server/connection';
/// ```
#[cfg(windows)]
use connection_between_a_client_and_its_server::connection::connect;
/// A span of time.
/// What:
///     `Duration` is a length of time with its unit in the type (sibling `Instant`,
/// a moment).
/// Why:
///     The caller bounds every wait of this call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;
/// What:
///     The build a client asks a server for.
/// Why:
///     The call sends it as the first message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Build } from '../the_build_a_client_and_a_server_compare/the_build_and_its_messages.js';
/// ```
use crate::the_build_a_client_and_a_server_compare::the_build_and_its_messages::Build;
/// What:
///     What a start is handed,
///     from the start folder beside this one.
/// Why:
///     The call starts a server through that folder's one start-and-wait call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BackgroundServer } from '../starting_a_background_server_apart_from_the_command_that_needs_it/server_start_as_a_process_of_its_own.js';
/// ```
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::BackgroundServer;
/// The Unix body of the call,
/// from the file before this one.
/// Why:
///     The starter claim,
/// the reader thread and the start-and-wait are Unix calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connectOrStartOnUnix } from './connecting_on_unix.js';
/// ```
#[cfg(unix)]
use super::connecting_on_unix::connect_or_start_on_unix;

/// What:
///     Connects to the server at `address`,
///     or starts `server` when none answers,
///     and returns a connection of `build` within `wait`.
///     On Windows it answers as the connection library does today.
/// Why:
///     Every command of a program with a client and a server asks for one connection here:
///     a running server of this build is reached without starting another,
///     one starter claim prevents twenty callers from making many servers,
///     another build gives way and the call waits for the next,
///     and a start that ends or never answers is reported with its log within the bound.
///
/// # Errors
///
/// A server of another user is refused,
/// a connection failure is returned,
/// the log cannot be used,
/// or the started server ended before answering or did not answer within `wait`
/// (the message names its log).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectOrStart(address: Address, server: BackgroundServer, build: Build, wait: number): Connection;
/// ```
pub fn connect_or_start(
    address: &Address,
    #[cfg(unix)] server: &BackgroundServer,
    #[cfg(windows)] _server: &BackgroundServer,
    #[cfg(unix)] build: &Build,
    #[cfg(windows)] _build: &Build,
    wait: Duration,
) -> io::Result<Connection> {
    #[cfg(windows)]
    {
        return connect(address, wait);
    }
    #[cfg(unix)]
    {
        return connect_or_start_on_unix(address, server, build, wait);
    }
}

/// Controls of the call stay out of the release executable.
#[cfg(all(test, unix))]
#[path = "connect_or_start_tests.rs"]
mod tests;
