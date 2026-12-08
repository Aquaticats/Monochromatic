//! Repairs the packages and tools installed in a copied folder, without a network, so they work at its new place, and prints each command it runs.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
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
