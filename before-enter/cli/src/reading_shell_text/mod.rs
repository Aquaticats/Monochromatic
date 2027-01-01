//! What:
//! Understands a typed line the way its shell does:
//! its commands,
//! words,
//! quotes and variables.
//! Why:
//! bash,
//! zsh,
//! fish and pwsh read the same text differently,
//! and everything that knows how is in here.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `shell_names.rs`
//! - `words_in_a_line.rs`
//! - `reading_a_quoted_word.rs`
//! - `pwsh_quotes_and_shapes_left_as_typed.rs`
//! - `writing_a_quoted_word.rs`
//! - `variable_assignments.rs`
//! - `pwsh_line_syntax.rs`
//! - `pwsh_line_scanner.rs`
//! - `commands_in_a_line.rs`
//! - `shell_text_inside_a_command.rs`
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
//! export * from './shell_text_inside_a_command';
//! ```

/// The shells,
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

/// The quotes of PowerShell and the shapes that make a line of it run as typed.
pub mod pwsh_quotes_and_shapes_left_as_typed;

/// The small reads of a PowerShell line that the scanner builds on.
pub mod pwsh_line_syntax;

/// Finds the commands of a PowerShell line and says when it cannot.
pub mod pwsh_line_scanner;

/// Finds every command in a line,
/// also those inside loops and substitutions.
pub mod commands_in_a_line;

/// Finds the text that a command hands to another shell,
/// as `bash -c` and `eval` do.
pub mod shell_text_inside_a_command;
