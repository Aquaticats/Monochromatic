//! Writes the marker the commit service puts in the index lock it holds,
//! the identity of the process named there (its process number,
//! when it started,
//! and the boot,
//! process namespace and machine those mean something in),
//! the marked lock files kept ready before a landing asks for one,
//! and the record of every process the wrapper started in a repository,
//! so a later command can tell a holder that still runs from one that has ended.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `next_holder_records_for_cleanup.rs`:
//!   continuing a bounded listing when the pass has no lock to judge.
//! - `service_index_marker.rs`:
//!   the marker the service writes into the index lock and the questions asked of a marker.
//! - `service_index_identity.rs`:
//!   who a marker's holder is:
//!   the identity a process writes,
//!   and the answers a reader gives (gone,
//!   running,
//!   unknown).
//! - `boots_a_person_says_are_over.rs`:
//!   the boots a person has said are over,
//!   and the judgement of a record's holder with that word added.
//! - `lock_holder_records.rs`:
//!   the record a command writes about the processes it starts in a repository,
//!   and the proof that one of them is gone.
//! - `lock_holder_record_reads.rs`:
//!   what the wrapper's records of the processes it started say about a lock's holder.
//! - `service_index_prestage_the_markers_made_ahead.rs`:
//!   the marker this service keeps made ahead:
//!   the marked file,
//!   its slot,
//!   the record of every file made,
//!   and the step that makes and records one.
//! - `which_namespaces_this_process_stands_in.rs`:
//!   which user namespace and which process namespace the reading process stands in,
//!   which the commit service asks before it removes a folder and a command before it removes a lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_proof_that_says_which_process_holds_a_lock/index.ts: one `export * from './file'` per module below.
//! ```
/// Bounded names on one open directory and a saved position only for cleanup.
pub(crate) mod next_holder_records_for_cleanup;

/// The marker the service writes into the index lock and the questions asked of a marker.
pub mod service_index_marker;

/// The marker of the next batch's index lock,
/// made and flushed while the service is idle.
/// The marker this service keeps made ahead:
/// its slot,
/// the record of every file made,
/// and the step that makes and records one.
pub mod service_index_prestage_the_markers_made_ahead;

/// Who a marker's holder is:
/// the identity a process writes,
/// and the answers a reader gives (gone,
/// running,
/// unknown).
pub mod service_index_identity;

/// Which user namespace and process namespace the reading process stands in,
/// read from the process table it was given.
pub mod which_namespaces_this_process_stands_in;

/// The boots a person has said are over,
/// and what a record's holder is with that word added.
pub(crate) mod boots_a_person_says_are_over;

/// The record a command writes about the processes it starts in a repository,
/// and the proof that one of them is gone.
pub mod lock_holder_records;

/// What the wrapper's records of the processes it started say about a lock's holder.
pub mod lock_holder_record_reads;
