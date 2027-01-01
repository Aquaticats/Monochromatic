//! Holds what a queued work item is called and how it is timed:
//! the kinds and the handler names,
//! the digest a push's id carries,
//! the ids the queue still owes work for,
//! the folders an item moves through with the names of its claim files,
//! the clocks its lease is judged by,
//! and the verdict a handler or a refused commit leaves beside it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `claim_time.rs`:
//!   the clocks a claim's lease is judged by,
//!   and the lease itself.
//! - `work_item_kinds_and_their_names.rs`:
//!   the kinds of work a landed object can ask for,
//!   the names that pick a consumer's handler,
//!   and what a handler of that work came to.
//! - `work_item_ids_and_names.rs`:
//!   the digest a push's id carries for its branch,
//!   and what may follow the kind in an id.
//! - `work_item_state_directories_and_claim_names.rs`:
//!   the state folders of the work queue,
//!   the names of claim files,
//!   and the listing of a folder oldest first.
//! - `work_item_holding_the_verdicts_and_the_promotion.rs`:
//!   the verdicts written into a held record,
//!   the promotion that makes the record runnable,
//!   and the two ways a record leaves the queue.
//! - `work_item_queued_ids.rs`:
//!   the ids the queue still owes work for,
//!   asked by a producer that writes a record and by a consumer that takes a name away.
//! - `work_item.rs`:
//!   the one name a caller uses for the record,
//!   the steps that take and settle it,
//!   and the files they are declared beside.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_names_states_lease_and_verdicts_of_a_queued_work_item/index.ts: one `export * from './file'` per module below.
//! ```
/// The one name a caller uses for the record,
/// the steps that take and settle it,
/// and the files they are declared beside.
pub mod work_item;

/// The digest a push's id carries for its branch,
/// and what may follow the kind in an id.
pub mod work_item_ids_and_names;

/// The kinds of work a landed object can ask for,
/// and the names that pick a consumer's handler.
pub mod work_item_kinds_and_their_names;

/// The state folders of the work queue,
/// the names of claim files,
/// and the listing of a folder oldest first.
pub mod work_item_state_directories_and_claim_names;

/// The verdicts written into a held record,
/// the promotion that makes the record runnable,
/// and the two ways a record leaves the queue.
pub mod work_item_holding_the_verdicts_and_the_promotion;

/// The ids the queue still owes work for,
/// asked by a producer that writes a record and by a consumer that takes a name away.
pub mod work_item_queued_ids;

/// The clocks a claim's lease is judged by.
pub mod claim_time;
