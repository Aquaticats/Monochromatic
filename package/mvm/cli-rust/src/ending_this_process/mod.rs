//! What:
//!     Names an ending signal,
//!     and ends this program by the signal that asked it to end.
//! Why:
//!     The command line program answers one call in one process,
//!     and only the program's entry may use these;
//!     a server answers many calls and must never end itself for one.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_signal_that_ended_this_process.rs`:
//!   Names the ending signal and ends this process by it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ending-this-process/index.ts: process.kill(process.pid, signal) and the signal's name.
//! ```

/// Names the ending signal and ends this process by it.
pub(crate) mod the_signal_that_ended_this_process;
