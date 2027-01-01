//! The control words only this wrapper understands,
//! the names of the policies it ships,
//! and the directory a command was started in.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `names_of_the_built_in_policies.rs`:
//!   the fixed registry of shipped policies.
//! - `control_words_for_the_wrapper.rs`
//! - `start_directory.rs`:
//!   the directory a command was started in,
//!   read from the process once where the command begins and handed to the code that needs it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_control_words_policy_names_and_process_start_directory/index.ts: one `export * from './file'` per module below.
//! ```
/// The directory a command was started in,
///  read from the process once where the command begins
///  and handed to the code that needs it.
pub mod start_directory;

/// Wrapper-only control spellings,
///  their meanings,
///  and removal before the subcommand.
pub mod control_words_for_the_wrapper;

/// The fixed registry of shipped policies.
pub mod names_of_the_built_in_policies;
