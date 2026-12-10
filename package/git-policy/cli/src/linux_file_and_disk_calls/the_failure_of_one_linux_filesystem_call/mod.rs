//! The failure one Linux filesystem call answers with,
//! as the operation,
//! the path and the operating system's error number,
//! the reading that says whether that number means the disk lacks the feature,
//! and the NUL-terminated C string one of those calls takes.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `fs_primitive_error.rs`:
//!   the typed failure of one Linux filesystem primitive:
//!   the call,
//!   the path and the error number.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_failure_of_one_linux_filesystem_call/index.ts: one `export * from './file'` per module below.
//! ```
/// The typed failure of one Linux filesystem primitive:
///  the call,
/// the path and the error number.
#[cfg(target_os = "linux")]
pub mod fs_primitive_error;
