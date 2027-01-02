//! What:
//!     The bound on how many bytes one recipe may hold.
//! Why:
//!     A recipe travels to a machine as a message,
//!     so its bound is the message bound the connection crate enforces.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // bounds.ts
//! export const MAX_RECIPE_BYTES = MAX_MESSAGE_BYTES;
//! ```

/// What:
///     `MAX_MESSAGE_BYTES` is the largest message the client and server send each other.
///     The sibling of `MAX_FIELDS`,
///     which bounds the count of fields of one message.
/// Why:
///     A recipe is one thing mvm sends to its machine's server,
///     so no recipe may exceed what one message can carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_MESSAGE_BYTES } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::messages::MAX_MESSAGE_BYTES;

/// What:
///     `MAX_RECIPE_BYTES` is the largest recipe in bytes,
///     64 MiB,
///     taken from the largest message a machine can be sent.
///     The sibling of `MAX_MESSAGE_BYTES`,
///     which bounds one message of the connection.
/// Why:
///     A folder of a gigabyte is refused by the bound before it fills memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_RECIPE_BYTES = MAX_MESSAGE_BYTES;
/// ```
pub const MAX_RECIPE_BYTES: usize = MAX_MESSAGE_BYTES;
