//! Writes,
//! spells,
//! bounds and reads back the one note that tells the service which repository still has after-commit work to run,
//! answers whose repository a Git directory is,
//! lists the repositories the notes name,
//! and holds the kinds of work the service runs and what each wake message brings.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_claim_watch_note_format.rs`:
//!   the bytes of one note the claim watch keeps:
//!   the format words,
//!   the bound on its length,
//!   and the spelling of a path in hexadecimal.
//! - `service_claim_watch_whose_repository_it_is.rs`:
//!   whether a Git directory is the repository of the instance whose journal a note is written into.
//! - `service_claim_watch_writing_a_note.rs`:
//!   writing a note:
//!   the landing's own write,
//!   and the store's write under the first free name.
//! - `service_work_kinds_and_a_wake.rs`:
//!   the kinds of work the service runs,
//!   how many times an item is tried,
//!   and what a wake message brings.
//! - `service_claim_watch_watched_repositories.rs`:
//!   which repositories the notes of one claim watch name,
//!   read without keeping anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names/index.ts: one `export * from './file'` per module below.
//! ```
/// The bytes of one note the claim watch keeps:
/// the format words,
/// the bound on its length,
/// and the spelling of a path in hexadecimal.
pub mod service_claim_watch_note_format;

/// What the notes of one claim watch say about the repositories they name,
/// read without keeping anything.
pub mod service_claim_watch_watched_repositories;

/// Writing a note:
/// the landing's own write,
/// and the store's write under the first free name.
pub mod service_claim_watch_writing_a_note;

/// Whether a Git directory is the repository of the instance whose journal a note is written into.
pub mod service_claim_watch_whose_repository_it_is;

/// The kinds of work the service runs,
/// how many times an item is tried,
/// and what a wake message brings.
pub mod service_work_kinds_and_a_wake;
