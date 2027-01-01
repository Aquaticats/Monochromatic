//! Decides what finishes a landing:
//! which reference locks still refuse a held commit's branch write and whether that write may be tried now,
//! whether an open batch a killed or failed landing left may be replayed,
//! and what a landed commit leaves the command to report.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `held_commit_settle_what_stands_in_the_way.rs`:
//!   the reference locks that can refuse the branch write,
//!   the ones standing,
//!   and whether an earlier held commit still stands ahead.
//! - `held_commit_settle_answers_without_moving.rs`:
//!   the answers a held commit's settlement gives without moving the branch:
//!   a commit that stays kept and the command that takes it,
//!   a record whose batch has no intent left,
//!   the detached-HEAD expectation and refusal,
//!   and the wait for the commit service's own index hold.
//! - `held_commit_settle.rs`:
//!   moving the branch of a held commit once nothing stands in the way,
//!   and finishing what the landing owes after the move.
//! - `held_commit_settle_waits_for_locks.rs`:
//!   the wait for the commit service's own index hold over a held commit,
//!   and the held commit of one branch that still waits for locks.
//! - `service_land_finish.rs`:
//!   the batches a restart finishes or drops,
//!   and what it reports about each.
//! - `service_landed_aftermath.rs`:
//!   what a landed commit leaves the command to do:
//!   its result and the work after it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives/index.ts: one `export * from './file'` per module below.
//! ```
/// What a landed commit leaves the command to do:
/// its result and the work after it.
pub mod service_landed_aftermath;

/// The batches a restart finishes or drops,
/// and what it reports about each.
pub mod service_land_finish;

/// The reference locks that can refuse a held commit's branch write,
/// and whether a settlement may remove one at all.
pub mod held_commit_settle_what_stands_in_the_way;

/// The answers a held commit's settlement gives without moving the branch:
/// a commit that stays kept and the command that takes it,
/// a record whose batch has no intent left,
/// the detached-HEAD expectation and refusal,
/// and the wait for the commit service's own index hold.
pub(crate) mod held_commit_settle_answers_without_moving;

/// Moving the branch of a held commit once nothing stands in the way,
/// and finishing what the landing owes after the move.
pub mod held_commit_settle;

/// The wait for the commit service's own index hold over a held commit,
/// and the held commit of one branch that still waits for locks.
pub(crate) mod held_commit_settle_waits_for_locks;
