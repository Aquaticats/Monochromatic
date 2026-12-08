//! The root modes of the one wrapper executable, and the sweep that attaches and unmounts the standing clone mounts.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_path_inside_a_printed_command.rs`:
//!   a path as the one word a shell reads back,
//!   for a command this program prints for a person to paste.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_root_modes_that_attach_and_unmount_zfs_clones/index.ts: one `export * from './file'` per module below.
//! ```
/// A path as the one word a shell reads back,
/// for a command this program prints for a person to paste.
pub mod a_path_inside_a_printed_command;
