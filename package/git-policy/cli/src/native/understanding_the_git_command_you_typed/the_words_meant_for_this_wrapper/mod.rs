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
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // the_words_meant_for_this_wrapper/index.ts: one `export * from './file'` per module below.
//! ```

/// The fixed registry of shipped policies.
pub mod names_of_the_built_in_policies;
