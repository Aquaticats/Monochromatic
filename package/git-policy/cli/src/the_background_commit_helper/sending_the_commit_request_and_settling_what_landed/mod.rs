//! Holds the pieces of one commit request that the wrapper and the background helper share:
//! the request for a commit Git built and the request for one the service built from the message in the command line,
//! the branch write that settles a held batch,
//! the look for the commit a lost answer hid,
//! and the words a landed commit leaves for the person.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `held_commit_settle_move.rs`:
//!   the one branch write of a settlement,
//!   the reference a batch's commit is kept on until that write,
//!   and what the batch owes around it.
//! - `service_commit_looking_for_what_landed.rs`:
//!   the look for the commit a request that was already sent made,
//!   once its answer was lost.
//! - `service_commit_requests_and_landing_report.rs`:
//!   the requests of a service commit and what a landed commit leaves for the person.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // sending_the_commit_request_and_settling_what_landed/index.ts: one `export * from './file'` per module below.
//! ```
/// The one branch write of a settlement,
/// and what the batch owes around it.
pub mod held_commit_settle_move;

/// The look for the commit a request that was already sent made,
/// once its answer was lost.
pub mod service_commit_looking_for_what_landed;

/// The requests of a service commit and what a landed commit leaves for the person.
pub mod service_commit_requests_and_landing_report;
