//! Saves a copy of work that a command would throw away, records what was discarded, keeps the report and the audit lines a person reads, and removes old copies.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `branch_delete_audit.rs`:
//!   the facts one audit line of a deleted branch carries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_the_copies_and_audit_of_discarded_work/index.ts: one `export * from './file'` per module below.
//! ```
/// The facts one audit line of a deleted branch carries.
pub mod branch_delete_audit;
