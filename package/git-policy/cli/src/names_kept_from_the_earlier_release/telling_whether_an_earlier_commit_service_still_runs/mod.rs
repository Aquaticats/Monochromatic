//! Reads one process's command line,
//! up to the longest line a program can carry,
//! and describes a running program that may be an earlier release's background commit program,
//! so a command holds back rather than saving one commit twice.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `earlier_service_unsure_program.rs`:
//!   the description of one running program that the look for an earlier commit service could not rule out,
//!   for the message that names it.
//! - `earlier_service_command_line_read.rs`:
//!   what one process of the process table says about itself:
//!   its command line up to the largest line any program can carry,
//!   and the report of a line that cannot be proved.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // telling_whether_an_earlier_commit_service_still_runs/index.ts: one `export * from './file'` per module below.
//! ```
/// What one process of the process table says about itself:
/// its command line up to the largest line any program can carry,
/// and the report of a line that cannot be proved.
pub mod earlier_service_command_line_read;

/// The description of one running program that the look for an earlier commit service could not rule out,
/// for the message that names it.
pub mod earlier_service_unsure_program;
