//! Answers two questions other files ask about what is running: which of two release texts of this program is the newer one, and whether any process on the machine has a file open for writing.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `file_open_for_write_by_any_process.rs`:
//!   whether any process has a file open for writing,
//!   found with a read lease that is taken and given back at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // which_release_is_newer_and_whether_a_writer_holds_a_file_open/index.ts: one `export * from './file'` per module below.
//! ```
/// Whether any process has a file open for writing,
/// found with a read lease that is taken and given back at once.
pub mod file_open_for_write_by_any_process;
