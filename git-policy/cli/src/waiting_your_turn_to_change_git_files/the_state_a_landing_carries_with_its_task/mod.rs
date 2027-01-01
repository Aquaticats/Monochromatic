//! Holds the state one landing keeps while it runs,
//! carried by the task that runs the landing,
//! or by the one thread in the synchronous service loop,
//! and never by the thread the code happens to be on,
//! so two landings that interleave on one thread cannot overwrite one another's state.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `landing_state_carried_by_its_task.rs`:
//!   the state one landing keeps,
//!   carried by the task that runs the landing and not by a thread.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_state_a_landing_carries_with_its_task/index.ts: one `export * from './file'` per module below.
//! ```
/// The state one landing keeps,
/// carried by the task that runs the landing and not by a thread.
pub mod landing_state_carried_by_its_task;
