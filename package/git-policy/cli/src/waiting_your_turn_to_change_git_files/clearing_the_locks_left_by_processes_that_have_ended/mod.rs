//! Proves that the holder of a Git lock file has ended,
//! from the records the wrapper keeps of the processes it started and from Git's own PID file,
//! and removes the lock once that proof holds,
//! with the lines a person reads about the lock that was cleared and the lock that stands.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `git_retry_schedule_for_lock_files.rs`:
//!   waiting for a foreign index.lock under the classification rules and Git's backoff schedule.
//! - `next_holder_records_for_cleanup.rs`:
//!   continuing a bounded listing when the pass has no lock to judge.
//! - `boots_a_person_says_are_over.rs`:
//!   the boots a person has said are over,
//!   and the judgement of a record's holder with that word added.
//! - `lock_holder_record_reads.rs`:
//!   what the wrapper's records of the processes it started say about a lock's holder.
//! - `abandoned_lock_proving.rs`:
//!   the proof that one lock file is abandoned,
//!   and the one removal that acts on it.
//! - `abandoned_lock_words.rs`:
//!   the two lines a person reads about a lock:
//!   what was cleared,
//!   and what stands.
//! - `abandoned_locks.rs`:
//!   the pass a command makes over its repository's lock files.
//! - `the_note_that_lets_one_sweep_run_at_a_time.rs`:
//!   who sweeps the whole record folder now,
//!   and whether a sweep is due.
//! - `sweeping_every_holder_record_a_slice_at_a_time.rs`:
//!   the sweep of the whole record folder,
//!   which the commit service runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // clearing_the_locks_left_by_processes_that_have_ended/index.ts: one `export * from './file'` per module below.
//! ```
/// Waiting for a foreign index.lock under the classification rules and Git's backoff schedule.
pub mod git_retry_schedule_for_lock_files;

/// What a read of the abandoned lock's PID file reports,
/// with the arm a control changes one term of.
#[cfg(test)]
#[path = "lock_metadata_arm.rs"]
pub(crate) mod lock_metadata_arm;

/// Bounded names on one open directory and a saved position only for cleanup.
mod next_holder_records_for_cleanup;

/// The boots a person has said are over,
/// and what a record's holder is with that word added.
pub(crate) mod boots_a_person_says_are_over;

/// What the wrapper's records of the processes it started say about a lock's holder.
pub mod lock_holder_record_reads;

/// The proof that one lock file is abandoned,
/// and the one removal that acts on it.
pub mod abandoned_lock_proving;

/// The two lines a person reads about a lock:
/// what was cleared,
/// and what stands.
pub mod abandoned_lock_words;

/// Controls for the proof and the removal.
#[cfg(test)]
#[path = "abandoned_lock_proving_tests.rs"]
mod abandoned_lock_proving_tests;

/// The pass a command makes over its repository's lock files.
pub mod abandoned_locks;

/// Who sweeps the whole record folder now,
/// and whether a sweep is due.
mod the_note_that_lets_one_sweep_run_at_a_time;

/// The sweep of the whole record folder,
/// a slice at a time.
pub(crate) mod sweeping_every_holder_record_a_slice_at_a_time;
