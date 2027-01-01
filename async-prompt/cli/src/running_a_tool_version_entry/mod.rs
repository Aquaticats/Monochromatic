//! What:
//! Decides whether a tool-version entry is switched on,
//! starts the command it names as a child its caller can end,
//! and turns that command's output into the version text.
//! Why:
//! A version entry is data the configuration declares:
//! its switches,
//! its command and its output pattern.
//! A prompt must reproduce what Starship detects and shows,
//! never install a toolchain or wait on the terminal,
//! and take no value from a child that failed or was ended early.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `deciding_whether_an_entry_is_switched_on.rs`:
//!   checks folder names,
//!   extensions,
//!   folders and environment variables,
//!   with `!` exclusions.
//! - `the_precautions_a_tool_command_runs_with.rs`:
//!   names the environment settings every command of a prompt runs with.
//! - `a_commands_output_as_version_text.rs`:
//!   chooses stdout or stderr,
//!   rejects text that is not UTF-8,
//!   and applies the output pattern.
//! - `starting_a_command_its_caller_can_end.rs`:
//!   starts the command with a prompt's folder and precautions,
//!   ends it on request,
//!   and waits for its version.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_a_tool_version_entry/index.ts
//! export * from './deciding_whether_an_entry_is_switched_on';
//! export * from './the_precautions_a_tool_command_runs_with';
//! export * from './a_commands_output_as_version_text';
//! export * from './starting_a_command_its_caller_can_end';
//! ```

/// Decides whether an entry is switched on in a folder and an environment.
pub mod deciding_whether_an_entry_is_switched_on;

/// Holds the environment settings every tool command of a prompt runs with.
pub mod the_precautions_a_tool_command_runs_with;

/// Turns a finished command's output into the version text an entry shows.
pub mod a_commands_output_as_version_text;

/// Starts an entry's command as a child its caller can end and waits for its version.
pub mod starting_a_command_its_caller_can_end;
