//! Reads one command's options exactly as Git reads them.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `command_options_types.rs`:
//!   what one argument region is read into:
//!   a row of Git's option table,
//!   the parse switches,
//!   every accepted use and the refusal kinds.
//! - `command_options_long_resolution.rs`:
//!   which row one long token names:
//!   exact names,
//!   unique abbreviations and `no-` negation.
//! - `option_values.rs`:
//!   the shared decision of which bytes are an option's value.
//! - `long_options.rs`:
//!   long-option matching:
//!   one token read into the tokenizer's record of the options Git applied.
//! - `clusters_of_short_options.rs`:
//!   short-option clusters and their attached or following values.
//! - `reading_a_command_line_option_by_option.rs`:
//!   git 2.56.0 `parse-options` tokenization of one command's argument region.
//! - `questions_about_typed_options.rs`:
//!   final-state and position questions over a tokenized region.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_options_the_way_git_does/index.ts: one `export * from './file'` per module below.
//! ```
/// What one argument region is read into:
///  a row of Git's option table,
///  the parse switches,
///  every accepted use and the refusal kinds.
pub mod command_options_types;

/// Git 2.56.0 `parse-options` tokenization of one command's argument region.
pub mod reading_a_command_line_option_by_option;

/// Which row one long token names:
///  exact names,
///  unique abbreviations and `no-` negation.
pub(crate) mod command_options_long_resolution;

/// Long-option matching:
///  one token read into the tokenizer's record of the options Git applied.
pub(crate) mod long_options;

/// Final-state and position questions over a tokenized region.
pub mod questions_about_typed_options;

/// Short-option clusters and their attached or following values.
pub(crate) mod clusters_of_short_options;

/// The shared decision of which bytes are an option's value.
pub(crate) mod option_values;
