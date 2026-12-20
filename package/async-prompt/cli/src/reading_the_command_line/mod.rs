//! What:
//! Reads the command line of `async-prompt`:
//! describes the command line and turns its arguments into an exit code.
//! Why:
//! The program is called with options,
//! and this folder holds everything that decides what those options do.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `command_line.rs`:
//!   the description of the command line that clap reads and builds its help from.
//! - `running_the_command_line.rs`:
//!   the function that parses the arguments and returns the exit code.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_command_line/index.ts
//! export * from './command_line';
//! export * from './running_the_command_line';
//! ```

/// The description of the command line and its options.
pub mod command_line;

/// Parses the arguments and returns the program's exit code.
pub mod running_the_command_line;
