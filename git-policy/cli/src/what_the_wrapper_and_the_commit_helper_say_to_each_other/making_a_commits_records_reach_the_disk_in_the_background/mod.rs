//! Makes the file syncs of the records a landing writes in a background task once the commit has answered,
//! one batch of handles at a time with a thread for each handle,
//! and lets a control wait until every queued sync is done.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_durable_the_background_sync_thread.rs`:
//!   the task that makes a landing's syncs after the landing answered,
//!   and the wait a control makes until its queue is empty.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // making_a_commits_records_reach_the_disk_in_the_background/index.ts: one `export * from './file'` per module below.
//! ```
/// Where the landing's own syncs wait:
/// queued for a background thread when the landing publishes,
/// made before return otherwise.
/// The task that makes a landing's syncs after the landing answered,
/// and the wait a control makes until its queue is empty.
pub mod service_durable_the_background_sync_thread;
