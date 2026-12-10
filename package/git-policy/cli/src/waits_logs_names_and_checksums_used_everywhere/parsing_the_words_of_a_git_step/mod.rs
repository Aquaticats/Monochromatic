//! Parses the words of one Git step:
//! the subcommand and where it stands past the global options,
//! the words after it,
//! and their split into the options before a `--`,
//! the other words before it,
//! and the words after it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `transaction_git_step_words.rs`:
//!   the subcommand of a Git step,
//!   the words after it,
//!   and their split into options,
//!   names and paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parsing_the_words_of_a_git_step/index.ts: one `export * from './file'` per module below.
//! ```
/// The subcommand of a Git step,
/// the words after it,
/// and their split into options,
/// names and paths.
pub mod transaction_git_step_words;
