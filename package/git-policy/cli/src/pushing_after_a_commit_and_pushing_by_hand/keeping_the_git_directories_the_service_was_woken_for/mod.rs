//! Keeps the Git directories a woken commit service still owes after-commit work for,
//! in the instance's own journal on disk so that a service which starts again looks at them by itself,
//! and reads that store back saying which notes are kept,
//! which are removed and which could not be read at all.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_claim_watch_reading_the_store.rs`:
//!   the reading of the claim watch's store:
//!   which notes are kept,
//!   which are removed as certainly of no use,
//!   and what could not be read at all.
//! - `service_claim_watch.rs`:
//!   the Git directories the service looks at by itself when it starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_the_git_directories_the_service_was_woken_for/index.ts: one `export * from './file'` per module below.
//! ```
/// The reading of the claim watch's store:
/// which notes are kept,
/// which are removed as certainly of no use,
/// and what could not be read at all.
pub mod service_claim_watch_reading_the_store;

/// The Git directories the service looks at by itself when it starts.
pub mod service_claim_watch;
