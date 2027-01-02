//! Which process holds a claim of a queued push,
//! and whether that process or a program it started for the push still runs.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `claimant_record_and_its_push_programs.rs`:
//!   what a process writes down about itself before it claims a push,
//!   and what a later service reads from it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // who_claimed_a_queued_push_and_whether_it_still_runs/index.ts: export * from './claimant_record_and_its_push_programs';
//! ```
/// What a claiming process writes down about itself,
/// and what a later service reads from it.
pub mod claimant_record_and_its_push_programs;
