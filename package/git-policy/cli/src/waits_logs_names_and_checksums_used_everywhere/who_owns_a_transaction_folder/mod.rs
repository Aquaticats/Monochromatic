//! The record of which process owns a commit-transaction folder, and the rule for owners in other containers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `process_numbers_in_other_containers.rs`:
//!   the PID namespace an owner record names,
//!   and the rule for owners of another one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // who_owns_a_transaction_folder/index.ts: one `export * from './file'` per module below.
//! ```
/// The PID namespace an owner record names,
/// and the rule for owners of another one.
pub mod process_numbers_in_other_containers;
