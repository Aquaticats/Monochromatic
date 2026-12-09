//! What:
//!  Waits for a step whose ceiling's SIGKILL did not end it,
//!  reaps it there,
//!  and says once,
//!  naming the process,
//!  that the kernel has not released it.
//! Why:
//!  One folder of the program watch library,
//!  holding the files that answer one thing a caller asks it,
//!  so a reader finds a file by the question it answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `wait_after_the_stop_saying_the_kernel_holds_it.rs`:
//!   The wait for a step whose ceiling's `SIGKILL` did not end it,
//!   the step is reaped here,
//!   and while the kernel has not released it,
//!   one line says so,
//!   naming the process the kernel is holding.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reaping_a_step_that_a_kill_signal_did_not_end/index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// The wait for a step whose ceiling's `SIGKILL` did not end it,
/// the step is reaped here,
/// and while the kernel has not released it,
/// one line says so,
/// naming the process the kernel is holding.
pub mod wait_after_the_stop_saying_the_kernel_holds_it;

//endregion The files of this folder
