//! What:
//! The limits that the door takes from a reason beside each one.
//! Why:
//! A broken program or a broken service cannot hold the door for ever.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A module of constants.
//! ```

/// What:
/// A length of time.
/// Why:
/// The waiting limit is written as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// The longest state that Podman sends on standard input,
/// in bytes.
/// Why:
/// The state names the container,
/// its bundle and its annotations;
/// Kubernetes allows 256 KiB of annotations and Podman passes them on,
/// so 1 MiB leaves room for them while a broken input cannot fill memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_STATE = 1024 * 1024;
/// ```
pub(super) const LONGEST_STATE: usize = 1024 * 1024;

/// What:
/// How much of a request the door reads before it answers,
/// in bytes.
/// Why:
/// One CONNECT line with its headers fits well under 16 KiB,
/// and a program that sends more cannot make the door buffer it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_REQUEST = 16 * 1024;
/// ```
pub const LONGEST_REQUEST: usize = 16 * 1024;

/// What:
/// How much of an answer the service may send before the status line is read,
/// in bytes.
/// Why:
/// Its head is like the program's head,
/// and a service that sends more is broken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_SERVICE_ANSWER = 16 * 1024;
/// ```
pub(super) const LONGEST_SERVICE_ANSWER: usize = 16 * 1024;

/// What:
/// How long the door waits for a request or an answer,
/// in seconds.
/// Why:
/// Both the program and the service are local and answer at once;
/// a connection that says nothing for 10 seconds gives its place to another one.
/// It is the same limit that the service keeps for every door.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { WAITING_LIMIT } from '../passing_requests_on/how_busy_it_is';
/// ```
pub use crate::passing_requests_on::how_busy_it_is::WAITING_LIMIT;

/// What:
/// How long a program waits for a place while every place of the door is taken.
/// Why:
/// A connection that says nothing gives its place back after `WAITING_LIMIT`,
/// so waiting a little longer than that finds one,
/// unless all of them are really used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FREE_PLACE_LIMIT = WAITING_LIMIT + 5_000;
/// ```
pub(super) const FREE_PLACE_LIMIT: Duration = Duration::from_secs(WAITING_LIMIT.as_secs() + 5);

/// What:
/// How long the door sleeps between two looks for a free place.
/// Why:
/// It looks only while a program waits,
/// and it still notices quickly that the container has ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FREE_PLACE_PAUSE = 20;
/// ```
pub(super) const FREE_PLACE_PAUSE: Duration = Duration::from_millis(20);

/// What:
/// How long the door pauses after an accept that failed for another reason than an interruption.
/// Why:
/// A connection that ended before it was accepted,
/// or a moment without a free descriptor,
/// must not spin the accept loop on the same failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCEPT_ERROR_PAUSE = 50;
/// ```
pub(super) const ACCEPT_ERROR_PAUSE: Duration = Duration::from_millis(50);

/// What:
/// How long the door waits for the request of a program it is about to refuse.
/// Why:
/// A program sends its request as soon as it is connected,
/// and both are on this computer,
/// so it is there within milliseconds.
/// Meanwhile the door takes nobody else,
/// so a program that says nothing must not hold it for long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSED_REQUEST_LIMIT = 100;
/// ```
pub(super) const REFUSED_REQUEST_LIMIT: Duration = Duration::from_millis(100);

/// What:
/// How many open files one connection needs at most.
/// Why:
/// The program side and its far side are each copied in both directions,
/// so four open files are held while a tunnel carries data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESCRIPTORS_PER_CONNECTION = 4;
/// ```
pub(super) const DESCRIPTORS_PER_CONNECTION: u64 = 4;

/// What:
/// How many open files the helper keeps for itself besides connections.
/// Why:
/// Its three standard streams,
/// the listening socket,
/// the helpers' channel,
/// the pidfd and the wake pair need room,
/// with a little space left over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESCRIPTORS_FOR_THE_HELPER_ITSELF = 16;
/// ```
pub(super) const DESCRIPTORS_FOR_THE_HELPER_ITSELF: u64 = 16;

/// What:
/// The least number of connections the door allows at once.
/// Why:
/// One connection must always pass so a low open file limit cannot stop the door completely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEAST_CONNECTIONS_AT_ONCE = 1;
/// ```
const LEAST_CONNECTIONS_AT_ONCE: usize = 1;

/// What:
/// How many connections the door handles at the same time from its open file limit.
/// Why:
/// A package manager opens more than a fixed handful of connections,
/// and the helper's own limit says how many fit beside its needed files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mostConnectionsAtOnce(openFileLimit: bigint): number;
/// ```
pub(super) fn most_connections_at_once(open_file_limit: u64) -> usize {
    // What:
    // The open files that remain for connections after the helper's own share.
    // Why:
    // The bound must leave the helper room to run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const room = openFileLimit > rest ? openFileLimit - rest : 0n;
    // ```
    let room: u64 = open_file_limit.saturating_sub(DESCRIPTORS_FOR_THE_HELPER_ITSELF);
    // What:
    // How many whole connections fit in that room.
    // Why:
    // Each connection holds up to its share of open files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = room / DESCRIPTORS_PER_CONNECTION;
    // ```
    let count: u64 = room / DESCRIPTORS_PER_CONNECTION;
    // What:
    // The count as this platform's array and loop size.
    // Why:
    // The door counts its connections with `usize`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = Number(count);
    // ```
    let bound: usize = usize::try_from(count).unwrap_or(usize::MAX);
    return bound.max(LEAST_CONNECTIONS_AT_ONCE);
}

/// What:
/// How many connections the listener keeps waiting before the door accepts them.
/// Why:
/// Connections at the door's bound wait in this kernel queue,
/// so it is its own number and not the bound of active connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LISTENER_QUEUE_LENGTH = 256;
/// ```
pub(super) const LISTENER_QUEUE_LENGTH: usize = 256;

/// What:
/// The largest message between the two helpers,
/// in bytes.
/// Why:
/// A message holds a site and port or a short sentence saying what failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_INNER_MESSAGE = 4096;
/// ```
pub(super) const LONGEST_INNER_MESSAGE: usize = 4096;

/// What:
/// The one byte that goes with a connection handed to the helper inside.
/// Why:
/// The helper inside waits for the door first,
/// and then for one message per connection with its socket beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REQUEST_SOCKET_MESSAGE = 'R';
/// ```
pub(super) const REQUEST_SOCKET_MESSAGE: &[u8] = b"R";

/// What:
/// The longest error message the helper writes before the command returns,
/// in bytes.
/// Why:
/// The command reports a failure in one short sentence to Podman.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_STARTUP_ANSWER = 8 * 1024;
/// ```
pub(super) const LONGEST_STARTUP_ANSWER: usize = 8 * 1024;
