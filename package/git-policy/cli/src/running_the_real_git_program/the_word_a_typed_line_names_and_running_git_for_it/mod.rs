//! Works out the Git command a typed line becomes, through the wrapper's own read of the configuration and Git's alias and `git-<word>` rules, and runs real Git for it: the version check, one captured query, and the step of a transaction on either face of the runtime.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `transaction_git.rs`:
//!   running real Git for transaction,
//!   recovery and landing work.
//! - `git_metadata.rs`:
//!   captured read-only real-Git queries over raw bytes.
//! - `transaction_git_awaiting.rs`:
//!   running real Git for a caller that is itself a task of the runtime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_word_a_typed_line_names_and_running_git_for_it/index.ts: one `export * from './file'` per module below.
//! ```
/// The value of a Git alias,
///  split as Git splits it,
///  and read from `git config --null` without losing a byte.
pub mod alias_value;

/// The command a Git alias really runs:
///  the expansion of ordinary aliases,
///  and the executable Git selects first.
pub mod external_git_command;

/// The Git directory Git gives the Git inside a `!` alias's shell,
///  and whether it gives one at all,
///  in a file of its own so the search beside it stays under the linter's line limit.
pub mod external_git_command_the_git_dir_the_shell_reads;

/// The Git version check run once before work that depends on Git's behavior.
pub mod git_version;

/// The Git command a forwarded invocation runs,
///  after ordinary alias expansion.
pub mod forwarded_command;

/// Captured read-only real-Git queries over raw bytes.
pub mod git_metadata;

/// Running real Git for transaction,
///  recovery and landing work.
pub mod transaction_git;

/// Running real Git for a caller that is itself a task of the runtime.
pub mod transaction_git_awaiting;
