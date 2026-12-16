//! Works out the Git command a typed line becomes,
//! through the wrapper's own read of the configuration and Git's alias and `git-<word>` rules,
//! and runs real Git for it:
//! the version check,
//! one captured query,
//! and the step of a transaction on either face of the runtime.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `transaction_git.rs`:
//!   running real Git for transaction,
//!   recovery and landing work.
//!
//! - `git_metadata.rs`:
//!   captured read-only real-Git queries over raw bytes.
//!
//! - `transaction_git_awaiting.rs`:
//!   running real Git for a caller that is itself a task of the runtime.
//!
//! - `alias_value.rs`:
//!   the value of a Git alias:
//!   the value Git keeps,
//!   read from one `git config --null --list`;
//!   that value split the way Git splits it;
//!   and the words of a `!` shell alias's value.
//!
//! - `external_git_command.rs`:
//!   whether Git reaches an executable named `git-<word>` before it looks for an alias of that word.
//!
//! - `external_git_command_the_git_dir_the_shell_reads.rs`:
//!   the Git directory Git gives the Git inside a `!` alias's shell as `GIT_DIR`,
//!   and the readings that decide whether Git gives it one at all.
//!
//! - `git_version.rs`:
//!   the real Git version check,
//!   run once per invocation before work that depends on Git's behavior:
//!   a commit,
//!   hooks and locks.
//!
//! - `forwarded_command.rs`:
//!   the Git command a forwarded invocation actually runs,
//!   after ordinary alias expansion.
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
