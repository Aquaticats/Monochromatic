//! Reads one typed invocation for the words meant for this wrapper, the management command after the wrapper's own word or the control flags written anywhere around the Git command, and reports how the rest of it was read.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_wrapper_words_out_of_one_invocation/index.ts: one `export * from './file'` per module below.
//! ```
/// The `git monochromatic-git-policy-cli` argument grammar.
pub mod management_arguments;

/// Removal of every wrapper control from one invocation,
///  by position.
pub mod wrapper_invocation;
