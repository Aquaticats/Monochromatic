//! What:
//!  Holds the processes below one process,
//!  read from the kernel with the start time that proves each is still that process and signalled after its root is stopped;
//!  the device number and the inode number that name the file an open descriptor refers to;
//!  and the connected TCP sockets of this machine,
//!  with the bytes each has sent,
//!  had acknowledged and received,
//!  and the sockets a process holds.
//! Why:
//!  One folder of the program watch library,
//!  holding the files that answer one thing a caller asks it,
//!  so a reader finds a file by the question it answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `process_tree.rs`:
//!   A file of this library.
//! - `tcp_sockets.rs`:
//!   A file of this library.
//! - `the_file_a_descriptor_holds_open.rs`:
//!   The device number and the inode number of the file an open descriptor of a process refers to.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets/index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// A file of this library.
pub mod process_tree;

/// A file of this library.
pub mod tcp_sockets;

/// The device number and the inode number of the file an open descriptor of a process refers to.
pub mod the_file_a_descriptor_holds_open;

//endregion The files of this folder
