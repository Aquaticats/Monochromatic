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
/// Podman's state is a few kilobytes,
/// and 64 KiB holds any realistic one while a broken input cannot fill memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_STATE = 64 * 1024;
/// ```
pub(super) const LONGEST_STATE: usize = 64 * 1024;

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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAITING_LIMIT = 10_000;
/// ```
pub const WAITING_LIMIT: Duration = Duration::from_secs(10);

/// What:
/// How many connections the door handles at the same time.
/// Why:
/// A container holds a few dozen parallel secure connections,
/// and 64 of them at once leaves room while bounding the door's threads and sockets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_CONNECTIONS_AT_ONCE = 64;
/// ```
pub const MOST_CONNECTIONS_AT_ONCE: usize = 64;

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
