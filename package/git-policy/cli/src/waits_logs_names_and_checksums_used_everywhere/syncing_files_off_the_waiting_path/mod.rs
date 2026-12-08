//! Decides where the service's file flushes wait.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_durable_the_background_sync_thread.rs`:
//!   the task that makes a landing's syncs after the landing answered,
//!   and the wait a control makes until its queue is empty.
//! - `syncs_off_the_waiting_path.rs`:
//!   where the landing's own syncs wait:
//!   queued for a background thread when the landing publishes,
//!   made before return otherwise.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // syncing_files_off_the_waiting_path/index.ts: one `export * from './file'` per module below.
//! ```
/// Where the landing's own syncs wait:
/// queued for a background thread when the landing publishes,
/// made before return otherwise.
/// The task that makes a landing's syncs after the landing answered,
/// and the wait a control makes until its queue is empty.
pub mod service_durable_the_background_sync_thread;

pub mod syncs_off_the_waiting_path;
