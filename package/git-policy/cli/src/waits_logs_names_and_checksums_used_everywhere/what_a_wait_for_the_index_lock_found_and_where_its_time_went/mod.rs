//! Writes down what a wait for Git's index lock found,
//! with the marker the lock carries,
//! how old the lock is,
//! whether the holder it names is running,
//! gone or unknown,
//! and which processes have it open,
//! and keeps the figures the wait's own time is split into,
//! so the commit service's log line about the wait is written from them.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_index_found.rs`:
//!   what an acquisition of the index lock found when it had to wait,
//!   for the service's log.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what_a_wait_for_the_index_lock_found_and_where_its_time_went/index.ts: one `export * from './file'` per module below.
//! ```
/// What an acquisition of the index lock found when it had to wait,
/// for the service's log.
pub mod service_index_found;
