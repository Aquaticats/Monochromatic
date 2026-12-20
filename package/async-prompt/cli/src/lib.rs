//! What:
//! The library behind the `async-prompt` program:
//! the program's name and the command line that starts it.
//! Why:
//! Kept apart from `main.rs`,
//! so tests can call each step without starting a process.
//! Each folder uses only folders declared before it,
//! and the links in its `uses` folder say which.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './naming_the_program';
//! export * from './reading_the_command_line';
//! ```

/// Names the program:
/// the one text a person types and a version line starts with.
pub mod naming_the_program;

/// Reads the command line of the program:
/// describes it and turns the typed arguments into an exit code.
pub mod reading_the_command_line;

/// Keeps what each folder needed between prompts:
/// the rows each width needed and each slow segment's last shown value.
pub mod keeping_what_a_folder_needed;
