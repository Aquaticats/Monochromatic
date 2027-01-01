//! What:
//! Runs one prompt's worker process and starts it from `async-prompt start`:
//! the result texts after their rewrites,
//! the readers of the seven code-backed tool versions,
//! the result and last-value writer,
//! the worker that runs every slow segment at once on Linux,
//! and the start command that detaches it as a new process group's leader.
//! Why:
//! The shell's hook calls `start` before each prompt,
//! and the worker does the slow work while the shell shows what is known at once.
//! The design makes the worker and every process it starts one process group,
//! ends it when the shell's pipe closes,
//! and lets bash's worker end by itself when every segment has its result.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_segment_result_after_its_rewrites.rs`:
//!   turns a finished Git status or Google Cloud value and a tool version into result text.
//! - `reading_a_code_backed_tool_version.rs`:
//!   reads the rust,
//!   python,
//!   c,
//!   java,
//!   gradle,
//!   terraform and package values through their code.
//! - `writing_a_result_and_its_last_value.rs`:
//!   writes one result into the prompt's folder and records it in the folder's state file.
//! - `telling_the_shell_process_from_its_ancestors.rs`:
//!   reads a process's command name,
//!   walks its ancestors and reads what the shell is blocked on.
//! - `bytes_that_paint_the_reserved_rows.rs`:
//!   builds the bytes that draw rows above the prompt row and put the cursor back.
//! - `painting_the_reserved_rows.rs`:
//!   paints the rows bash or PowerShell on Linux reserved from the rows `render` would draw now.
//! - `keeping_this_worker_in_a_job_object.rs`:
//!   creates the Windows job object that ends every process when its last handle closes,
//!   assigns the worker to it before any child starts,
//!   and holds its handle.
//! - `worker_events_and_the_liveness_path.rs`:
//!   holds the events the worker's main loop waits for and the fish liveness path it removes.
//! - `hearing_from_the_shell_through_its_pipe.rs`:
//!   reads the pipe the shell holds open and reports the prompt's end and what fish has drawn.
//! - `asking_fish_to_draw_until_every_result_is_shown.rs`:
//!   knows whether fish still has a result to draw and when to ask it again.
//! - `starting_every_slow_segment.rs`:
//!   starts every slow segment the configuration names at once.
//! - `a_worker_that_runs_a_prompts_slow_segments.rs`:
//!   starts every slow segment at once,
//!   writes each result as it arrives,
//!   ends the group on pipe closure,
//!   and in bash ends when every result is in.
//! - `descriptors_inherited_from_the_shell.rs`:
//!   removes the hook-created pipe paths and marks other inherited descriptors close-on-exec.
//! - `starting_the_worker_and_returning_at_once.rs`:
//!   reads the configuration,
//!   creates the results folder,
//!   starts the worker
//!   as a process-group leader through rustix,
//!   and prints the folder path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_a_prompt_worker/index.ts
//! export * from './a_segment_result_after_its_rewrites';
//! export * from './reading_a_code_backed_tool_version';
//! export * from './writing_a_result_and_its_last_value';
//! export * from './telling_the_shell_process_from_its_ancestors';
//! export * from './bytes_that_paint_the_reserved_rows';
//! export * from './painting_the_reserved_rows';
//! export * from './worker_events_and_the_liveness_path';
//! export * from './hearing_from_the_shell_through_its_pipe';
//! export * from './asking_fish_to_draw_until_every_result_is_shown';
//! export * from './starting_every_slow_segment';
//! export * from './a_worker_that_runs_a_prompts_slow_segments';
//! export * from './descriptors_inherited_from_the_shell';
//! export * from './starting_the_worker_and_returning_at_once';
//! ```

/// Turns a finished slow segment value into its result text after rewrites and visible names.
pub mod a_segment_result_after_its_rewrites;

/// Reads the value of one code-backed tool-version segment through its code.
pub mod reading_a_code_backed_tool_version;

/// Writes one result into the prompt's results folder and records its last value.
pub mod writing_a_result_and_its_last_value;

/// Reads a process's command name,
/// walks its ancestors and reads what the shell is blocked on.
pub mod telling_the_shell_process_from_its_ancestors;

/// Builds the bytes that draw rows above the prompt row and put the cursor back.
pub mod bytes_that_paint_the_reserved_rows;

/// Paints the prompt's reserved rows for bash or PowerShell on Linux.
pub mod painting_the_reserved_rows;

/// Holds the Windows job object that ends every process in it when its last handle closes.
#[cfg(windows)]
pub mod keeping_this_worker_in_a_job_object;

/// Holds the events the worker's main loop waits for and the fish liveness path it removes.
pub mod worker_events_and_the_liveness_path;

/// Reads the pipe the shell holds open and reports the prompt's end and what fish has drawn.
#[cfg(unix)]
pub mod hearing_from_the_shell_through_its_pipe;

/// Knows whether fish still has a result to draw and when to ask it again.
pub mod asking_fish_to_draw_until_every_result_is_shown;

/// Starts every slow segment the configuration names at once.
pub mod starting_every_slow_segment;

/// Runs the worker's slow segments at once and ends its group or itself as the design says.
pub mod a_worker_that_runs_a_prompts_slow_segments;

/// Removes the hook-created pipe paths and marks other inherited descriptors close-on-exec.
pub mod descriptors_inherited_from_the_shell;

/// Starts one prompt's worker as a new process group's leader and returns at once.
pub mod starting_the_worker_and_returning_at_once;
