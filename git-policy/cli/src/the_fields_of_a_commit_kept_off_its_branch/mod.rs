//! The fields a held commit record carries.
//! Why:
//!  The record,
//! settlement,
//! service,
//! notices,
//! merge and worktree removal all name the `Held` type,
//!  so it lives in a folder of its own below every folder that uses it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `held_commit_fields.rs`:
//!   the `Held` type one commit kept off its branch is recorded as.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_fields_of_a_commit_kept_off_its_branch/index.ts: one `export * from './file'` per module below.
//! ```
/// The fields a held commit record carries.
pub mod held_commit_fields;
