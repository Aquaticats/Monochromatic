//! Says which Git answers a version or help question, which repository the invocation's options and environment select, and which worktree the command targets.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_git_repository_and_worktree_one_command_works_on/index.ts: one `export * from './file'` per module below.
//! ```
/// The four top-level spellings after which the wrapper announces itself,
///  and the text it prints once Git has answered.
pub mod announced_query;

/// Worktree target classification for worktree-enforcing policies.
pub mod effective_target;

/// The repository a command line names by its global options,
/// as the arguments that name it in another process.
pub mod repository_selection;
