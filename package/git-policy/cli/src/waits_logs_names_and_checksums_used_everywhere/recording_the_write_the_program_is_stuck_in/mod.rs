//! Writes a small file that names the write the program is stuck in,
//! keeps the detail of what that write does for as long as it lasts,
//! and removes the file when the write ends.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `current_step_record.rs`:
//!   the record a run keeps of the write it is inside when that write is never ended,
//!   the detail that says what the write does,
//!   and the step file that tells waiting clients what the service is stuck in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recording_the_write_the_program_is_stuck_in/index.ts: one `export * from './file'` per module below.
//! ```
/// The record a run keeps of the write it is inside when that write is never ended,
/// the detail that says what the write does,
/// and the step file that tells waiting clients what the service is stuck in.
pub mod current_step_record;
