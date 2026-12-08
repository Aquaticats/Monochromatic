//! What:
//! The names of the built-in policies,
//! and the words this wrapper answers to besides Git’s own.
//! Why:
//! A word only this wrapper understands is read here,
//! beside the names of the policies it can ask for.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `names_of_the_built_in_policies.rs`:
//!   the fixed registry of shipped policies.
//! - `start_directory.rs`:
//!   the directory a command was started in,
//!   read from the process once where the command begins and handed to the code that needs it.
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // the_words_meant_for_this_wrapper/index.ts: one `export * from './file'` per module below.
//! ```

/// The fixed registry of shipped policies.
pub mod names_of_the_built_in_policies;

/// The directory a command was started in,
///  read from the process once where the command begins
///  and handed to the code that needs it.
pub mod start_directory;
