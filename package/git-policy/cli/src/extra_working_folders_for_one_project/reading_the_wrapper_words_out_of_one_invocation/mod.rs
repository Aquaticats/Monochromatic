//! Reads one typed invocation for the words meant for this wrapper,
//! the management command after the wrapper's own word or the control flags written anywhere around the Git command,
//! and reports how the rest of it was read.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `management_arguments.rs`:
//!   the grammar of `git monochromatic-git-policy-cli <command>`,
//!   the wrapper's own management namespace.
//!
//! - `wrapper_invocation.rs`:
//!   remove every wrapper control from one invocation,
//!   before and after the subcommand,
//!   and say how the command's own arguments were read.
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
