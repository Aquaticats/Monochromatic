//! Holds the facts and the answer one ignored-file copy shares with the command that settles it:
//! what the run is handed,
//! the steps it asks real Git for,
//! the settlement it answers with,
//! and the summary line and exit status a person reads.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_copy.rs`:
//!   the copy's contract:
//!   the facts a settlement is handed,
//!   the steps it asks its Git runner for,
//!   the settlement it answers with,
//!   and the summary line and exit status a person reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what_one_ignored_file_copy_is_handed_and_answers/index.ts: one `export * from './file'` per module below.
//! ```
/// The copy's contract:
/// the facts a settlement is handed,
/// the steps it asks its Git runner for,
/// and the settlement it answers with.
#[cfg(unix)]
pub mod worktree_copy;
