//! Reads one typed invocation for the words meant for this wrapper,
//! the management command after the wrapper's own word or the control flags written anywhere around the Git command,
//! and reports how the rest of it was read.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `management_arguments.rs`:
//!   the words the wrapper's own management namespace answers with:
//!   the usage,
//!   the help,
//!   the action an invocation becomes and why one was refused.
//!
//! - `management_arguments_the_operands_of_each_command.rs`:
//!   the operands of `check` and `fix`,
//!   and of the retired trust commands.
//!
//! - `management_arguments_choosing_the_commands_grammar.rs`:
//!   the grammar of `git monochromatic-git-policy-cli <command>`,
//!   whose leading word selects one command's own parse.
//!
//! - `wrapper_invocation_optional_locks.rs`:
//!   the subcommands of Git that take no lock,
//!   and whether an invocation disabled them.
//!
//! - `wrapper_invocation_namespace_help.rs`:
//!   whether the invocation is the namespace's help question.
//! - `wrapper_invocation.rs`:
//!   remove every wrapper control from one invocation,
//!   before and after the subcommand,
//!   and say how the command's own arguments were read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_wrapper_words_out_of_one_invocation/index.ts: one `export * from './file'` per module below.
//! ```
/// The words the `git monochromatic-git-policy-cli` argument grammar answers with.
pub mod management_arguments;

/// The operands of each management command.
pub mod management_arguments_the_operands_of_each_command;

/// The `git monochromatic-git-policy-cli` argument grammar,
/// and the command word that selects one command's parse.
pub mod management_arguments_choosing_the_commands_grammar;

/// The subcommands of Git that take no lock,
/// and whether an invocation disabled them.
pub mod wrapper_invocation_optional_locks;

/// Whether the invocation is the namespace's help question.
pub mod wrapper_invocation_namespace_help;

/// Removal of every wrapper control from one invocation,
///  by position.
pub mod wrapper_invocation;
