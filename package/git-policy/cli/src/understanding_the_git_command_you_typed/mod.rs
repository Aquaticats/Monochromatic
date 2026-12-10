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
//! - `understanding_the_git_command_you_typed/the_control_words_policy_names_and_process_start_directory/`
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // understanding_the_git_command_you_typed/index.ts: one `export * from './child'` per child folder below.
//! ```

pub mod reading_options_the_way_git_does;
pub mod spellings_that_switch_the_wrapper_off;
pub mod the_control_words_policy_names_and_process_start_directory;
pub mod the_words_meant_for_this_wrapper;
pub mod what_each_git_command_accepts;
