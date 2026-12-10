//! Holds the values a commit's preparation and the service's landing both name,
//! the base,
//! the symbolic head,
//! the mode,
//! the conclusion,
//! the ref storage format and one policy-added path,
//! and the reading of the monotonic clock each capture is stamped with.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `transaction_journal.rs`:
//!   the schema-version-2 journal records of one commit transaction and their filenames.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured/index.ts: one `export * from './file'` per module below.
//! ```
/// The schema-version-2 journal records of one commit transaction and their filenames.
pub mod transaction_journal;
