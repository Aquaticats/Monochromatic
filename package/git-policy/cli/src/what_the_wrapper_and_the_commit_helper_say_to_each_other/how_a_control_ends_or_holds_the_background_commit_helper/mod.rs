//! Lets a control end the background commit helper at a named point or hold a step of it still,
//! and names the points,
//! the batch count and the queued-request files such a control reads.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_fault.rs`:
//!   test-only fault points of the commit service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how_a_control_ends_or_holds_the_background_commit_helper/index.ts: one `export * from './file'` per module below.
//! ```
/// Test-only fault points of the commit service.
pub mod service_fault;
