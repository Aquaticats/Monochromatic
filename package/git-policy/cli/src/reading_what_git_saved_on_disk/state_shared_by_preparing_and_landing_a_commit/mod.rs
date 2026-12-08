//! The repository state that preparing and landing a commit both name.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `repository_state_of_a_transaction.rs`:
//!   the schema-version-2 journal records of one commit transaction and their filenames.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // state_shared_by_preparing_and_landing_a_commit/index.ts: one `export * from './file'` per module below.
//! ```
/// The schema-version-2 journal records of one commit transaction and their filenames.
pub mod repository_state_of_a_transaction;
