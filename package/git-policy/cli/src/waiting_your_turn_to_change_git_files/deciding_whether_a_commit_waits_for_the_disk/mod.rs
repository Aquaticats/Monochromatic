//! Decides whether the writes of a landing are queued for the background task or made before the landing answers,
//! flushes the index only when core.fsync names it,
//! and carries the controls that prove what a landing which publishes queues and what one which publishes nothing makes at once.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_durable.rs`:
//!   where the landing's own syncs wait:
//!   queued for a background thread when the landing publishes,
//!   made before return otherwise.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // deciding_whether_a_commit_waits_for_the_disk/index.ts: one `export * from './file'` per module below.
//! ```
pub mod service_durable;
