//! Keeps small files that say "this landed commit still needs a push" so a crash loses nothing.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `claim_time.rs`:
//!   the clocks a claim's lease is judged by.
//! - `work_item_kinds_and_their_names.rs`:
//!   the kinds of work a landed object can ask for,
//!   and the names that pick a consumer's handler.
//! - `work_item_ids_and_names.rs`:
//!   the digest a push's id carries for its branch,
//!   and what may follow the kind in an id.
//! - `work_item_state_directories_and_claim_names.rs`:
//!   the state folders of the work queue,
//!   the names of claim files,
//!   and the listing of a folder oldest first.
//! - `work_item_record.rs`:
//!   the durable work-item record of asynchronous work (review,
//!   push,
//!   maintenance) left for a resident consumer:
//!   its fields,
//!   its one JSON line and the reader of that line.
//! - `work_item_names_a_writer_writes.rs`:
//!   the names one queued item says its writer writes at the top of a worktree.
//! - `work_item_claim_taking.rs`:
//!   the steps that take one pending record out of the queue,
//!   and the stamp that keeps a claim's lease readable.
//! - `work_item_settling.rs`:
//!   moving a held item's claim to its state,
//!   starting the claim's lease again,
//!   and the age of the oldest pending item.
//! - `work_item_holding_the_verdicts_and_the_promotion.rs`:
//!   the verdicts written into a held record,
//!   the promotion that makes the record runnable,
//!   and the two ways a record leaves the queue.
//! - `work_item_enqueue.rs`:
//!   writing one producer's record,
//!   or a round of them,
//!   to the queue,
//!   and finding what is already there.
//! - `work_item_holding.rs`:
//!   the steps of a work item that waits for its producer's approval.
//! - `work_item_queued_ids.rs`:
//!   the ids the queue still owes work for,
//!   asked by a producer that writes a record and by a consumer that takes a name away.
//! - `work_item.rs`:
//!   the one name a caller uses for the record,
//!   the steps that take and settle it,
//!   and the files they are declared beside.
//! - `work_item_recovery.rs`:
//!   the answers work item recovery holds.
//! - `service_handoff_queued_push_words.rs`:
//!   the words a waiting push record is named with:
//!   the bound a running service looks in and how long the record has waited.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // work_left_for_the_service_to_finish_later/index.ts: one `export * from './file'` per module below.
//! ```
/// The durable work-item record of asynchronous work (review,
/// push,
/// maintenance) left for a resident consumer:
/// its fields,
/// its one JSON line and the reader of that line.
pub mod work_item_record;

/// The steps that take one pending record out of the queue,
/// and the stamp that keeps a claim's lease readable.
pub mod work_item_claim_taking;

/// Moving a held item's claim to its state,
/// starting the claim's lease again,
/// and the age of the oldest pending item.
pub mod work_item_settling;

/// The one name a caller uses for the record,
/// the steps that take and settle it,
/// and the files they are declared beside.
pub mod work_item;

/// What one queued item says its writer writes at the top of a worktree,
/// which is what a removal holds a folder at a freed name to.
pub mod work_item_names_a_writer_writes;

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

pub mod work_item_recovery;

/// Writing one producer's record,
/// or a round of them,
/// to the queue,
/// and finding what is already there.
pub mod work_item_enqueue;

/// The verdicts written into a held record,
/// the promotion that makes the record runnable,
/// and the two ways a record leaves the queue.
pub mod work_item_holding_the_verdicts_and_the_promotion;

/// The steps of a work item that waits for its producer's approval.
pub mod work_item_holding;

/// The ids the queue still owes work for,
/// asked by a producer that writes a record and by a consumer that takes a name away.
pub mod work_item_queued_ids;

/// The clocks a claim's lease is judged by.
pub mod claim_time;

/// The words a waiting push record is named with:
/// the bound a running service looks in and how long the record has waited.
pub mod service_handoff_queued_push_words;
