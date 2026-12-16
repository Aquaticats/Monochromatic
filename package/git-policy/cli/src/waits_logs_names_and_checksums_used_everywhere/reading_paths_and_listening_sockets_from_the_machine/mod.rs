//! Reads what the machine itself says before a look at an earlier service can answer:
//! the bytes of a path as a command line spells it,
//! the part of that path the file system knows,
//! the identity of each journal folder,
//! and whether a socket of an earlier release's unit is listening now.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `earlier_service_look_paths.rs`:
//!   the questions about the file system that the look at an earlier commit service asks:
//!   the bytes that spell a path,
//!   the part of a path the file system knows,
//!   and the identity of each earlier journal that exists.
//! - `earlier_unix_sockets_that_listen.rs`:
//!   whether a socket of an earlier release's unit listens,
//!   read from the table of unix sockets.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_paths_and_listening_sockets_from_the_machine/index.ts: one `export * from './file'` per module below.
//! ```
/// The questions about the file system that the look at an earlier commit service asks:
/// the bytes that spell a path,
/// the part of a path the file system knows,
/// and the identity of each earlier journal that exists.
pub mod earlier_service_look_paths;

/// Whether a socket of an earlier release's unit listens,
/// read from the table of unix sockets.
pub mod earlier_unix_sockets_that_listen;
