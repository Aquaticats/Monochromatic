//! Repairs the packages and tools installed in a copied folder, without a network, so they work at its new place, and prints each command it runs.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `quoting_bytes_for_a_shell_command.rs`:
//!   quoting of bytes printed inside a shell command for a person to run.
//! - `standard_error_descriptor.rs`:
//!   the process's own standard error descriptor,
//!   written without the lock the standard library's shared handle takes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // repairing_installed_packages/index.ts: one `export * from './file'` per module below.
//! ```
/// The process's own standard error descriptor,
/// written without the lock the standard library's shared handle takes.
pub mod standard_error_descriptor;

/// Quoting of bytes printed inside a shell command for a person to run.
#[cfg(target_os = "linux")]
pub mod quoting_bytes_for_a_shell_command;
