//! Holds what one judged reference lock and one clearing pass are recorded as,
//! the measured limits a judgement may rest on,
//! and the words and the safe command a person is given when a lock is removed or left alone.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `stale_ref_lock_found.rs`:
//!   the record of one judged reference lock and the outcome of a clearing pass.
//! - `stale_ref_lock_judge_limits.rs`:
//!   the shipped limits a judgement rests on,
//!   with the measurements each was chosen from.
//! - `stale_ref_lock_message.rs`:
//!   what the wrapper prints about reference locks,
//!   and the quoted command that clears one it will not remove.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_record_limits_and_printed_words_of_a_judged_lock/index.ts: one `export * from './file'` per module below.
//! ```
/// The record of one judged reference lock and the outcome of a clearing pass.
pub mod stale_ref_lock_found;

/// The shipped limits a judgement rests on,
/// with the measurements each was chosen from.
pub mod stale_ref_lock_judge_limits;

/// What the wrapper prints about reference locks,
/// and the quoted command that clears one it will not remove.
pub mod stale_ref_lock_message;
