//! What:
//!  Holds the watch a caller starts,
//!  which prints a notice while a wait lasts and ends a child that shows no sign of work,
//!  and the two one-shot runs of a whole step that use it,
//!  one for a caller that blocks and one for a caller that is itself a task of the runtime.
//! Why:
//!  One folder of the program watch library,
//!  holding the files that answer one thing a caller asks it,
//!  so a reader finds a file by the question it answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `child_watch.rs`:
//!   A file of this library.
//! - `child_watch_one_shot_run.rs`:
//!   The one-shot run of a watched step,
//!   a command started with its output read whole through pipes,
//!   announced by a watch,
//!   and ended by it at the step's ceiling or when it shows no sign of work.
//! - `child_watch_output_watched_on_the_runtime.rs`:
//!   The watched one-shot run of `child_watch.rs` for a caller that is itself a task of the runtime,
//!   the child's start,
//!   its output and its end are awaited,
//!   so nothing of this wait blocks the worker that runs it.
//! - `child_watch_step_bounds_and_errors_values_a_control_hands.rs`:
//!   The values a control of the watcher hands it,
//!   looks a control states,
//!   decisions a control states,
//!   and the words a control writes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_watch_a_caller_starts_and_the_runs_that_use_it/index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// A file of this library.
pub mod child_watch;

/// The one-shot run of a watched step,
/// a command started with its output read whole through pipes,
/// announced by a watch,
/// and ended by it at the step's ceiling or when it shows no sign of work.
pub mod child_watch_one_shot_run;

/// The watched one-shot run of `child_watch.rs` for a caller that is itself a task of the runtime,
/// the child's start,
/// its output and its end are awaited,
/// so nothing of this wait blocks the worker that runs it.
pub mod child_watch_output_watched_on_the_runtime;

/// The values a control of the watcher hands it,
/// looks a control states,
/// decisions a control states,
/// and the words a control writes.
pub mod child_watch_step_bounds_and_errors_values_a_control_hands;

//endregion The files of this folder
