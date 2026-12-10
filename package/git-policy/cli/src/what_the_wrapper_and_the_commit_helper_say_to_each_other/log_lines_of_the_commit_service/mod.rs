//! The lines that say where time went in a commit and which Git runs the service started.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `inner_git_words.rs`:
//!   where the words of a Git run the wrapper or the service started on its own go,
//!   now that none carries `--quiet`.
//! - `service_durable_syncs.rs`:
//!   the syncs one landing made,
//!   what each was for and how long it took,
//!   and the words its answer gives for them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // log_lines_of_the_commit_service/index.ts: one `export * from './file'` per module below.
//! ```
/// The syncs one landing made,
/// what each was for and how long it took,
/// and the words its answer gives for them.
pub mod service_durable_syncs;

/// Where the words of a Git run the wrapper or the service started on its own go,
/// now that none carries `--quiet`.
pub mod inner_git_words;
