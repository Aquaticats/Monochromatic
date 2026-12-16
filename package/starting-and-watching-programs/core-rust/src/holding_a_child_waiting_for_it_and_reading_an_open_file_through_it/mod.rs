//! What:
//!  Holds the child a caller owns,
//!  adopted at its start so no later failure can lose it and awaited on the runtime through a descriptor that names it;
//!  waits for a child at a ceiling,
//!  by the thread that owns it,
//!  so a query that never answers is ended by its owner;
//!  and reads the file an open descriptor refers to,
//!  as a device and an inode,
//!  in a child the reader stops waiting for at a ceiling.
//! Why:
//!  One folder of the program watch library,
//!  holding the files that answer one thing a caller asks it,
//!  so a reader finds a file by the question it answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `child_waited_for_within_a_ceiling.rs`:
//!   A child waited for by the thread that owns it,
//!   with a ceiling,
//!   so a query that never answers is ended by its owner.
//! - `child_awaited_through_a_pidfd.rs`:
//!   A child started with the standard library and awaited on the tokio runtime through a pidfd (a file descriptor that the kernel makes readable when the process it names exits),
//!   with no thread and no signal handler of its own.
//! - `open_file_of_a_descriptor_in_a_child.rs`:
//!   The device and the inode of the file an open descriptor of another process refers to,
//!   read in a child of this process that the reader stops waiting for at a ceiling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // holding_a_child_waiting_for_it_and_reading_an_open_file_through_it/index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// A child waited for by the thread that owns it,
/// with a ceiling,
/// so a query that never answers is ended by its owner.
pub mod child_waited_for_within_a_ceiling;

/// A child started with the standard library and awaited on the tokio runtime through a pidfd (a file descriptor that the kernel makes readable when the process it names exits),
/// with no thread and no signal handler of its own.
pub mod child_awaited_through_a_pidfd;

/// The device and the inode of the file an open descriptor of another process refers to,
/// read in a child of this process that the reader stops waiting for at a ceiling.
pub mod open_file_of_a_descriptor_in_a_child;

//endregion The files of this folder
