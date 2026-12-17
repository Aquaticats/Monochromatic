//! What:
//! Understands a typed line the way its shell does:
//! its commands,
//! words,
//! quotes and variables.
//! Why:
//! bash,
//! zsh and fish read the same text differently,
//! and everything that knows how is in here.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `shell_names.rs`
//! - `words_in_a_line.rs`
//! - `reading_a_quoted_word.rs`
//! - `writing_a_quoted_word.rs`
//! - `variable_assignments.rs`
//! - `commands_in_a_line.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './shell_names';
//! export * from './words_in_a_line';
//! export * from './reading_a_quoted_word';
//! export * from './writing_a_quoted_word';
//! export * from './variable_assignments';
//! export * from './commands_in_a_line';
//! ```

/// The three shells,
/// and how their names are read and written.
pub mod shell_names;

/// Splits text into words the way a shell does.
pub mod words_in_a_line;

/// Turns a typed word into the value behind its quotes.
pub mod reading_a_quoted_word;

/// Writes a value so that the shell passes it on unchanged.
pub mod writing_a_quoted_word;

/// Reads `NAME=value` and knows which names are allowed.
pub mod variable_assignments;

/// Finds every command in a line,
/// also those inside loops and substitutions.
pub mod commands_in_a_line;
