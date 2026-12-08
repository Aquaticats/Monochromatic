//! What:
//! Reads the words typed after `git` the way Git reads them,
//! and the words meant only for this wrapper.
//! Why:
//! How a command is read and which words only this wrapper knows
//! are one subject,
//! so they stand together.
//!
//! Child folders,
//! each using only child folders listed before it:
//!
//! - `the_words_meant_for_this_wrapper/`
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // understanding_the_git_command_you_typed/index.ts: one `export * from './child'` per child folder below.
//! ```

pub mod reading_options_the_way_git_does;
pub mod what_each_git_command_accepts;
