//! Reads and checks one line a client sent the commit service:
//! the length ceiling,
//! the protocol version,
//! the kind of request,
//! and every name,
//! path,
//! mode and object name the message carries,
//! so a damaged or unknown line is refused rather than guessed at.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_protocol_decode_a_zfs_retry.rs`:
//!   checks the fields of a retry before looking up its claim.
//! - `service_protocol_decode_lines_to_messages.rs`:
//!   reads one line of the protocol as a client message or a service message,
//!   checking every field.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_line_a_client_sent_as_a_message/index.ts: one `export * from './file'` per module below.
//! ```
#[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
mod service_protocol_decode_a_zfs_retry;
pub mod service_protocol_decode_lines_to_messages;
