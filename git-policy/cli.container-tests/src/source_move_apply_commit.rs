//! What:
//!  The move's one commit boundary:
//!  uncommitted-path refusal,
//!  unstaging and committing.
//! Why:
//!  Before its first write a real move refuses a dirty path,
//!  a stopped move unstages only paths the starting commit holds,
//!  and the final commit names its message and every path explicitly.
//!  Captured from `native-source-folder-move-committing-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // refuseUncommittedPaths, unstagePaths, commitMove
//! ```

/// Import the crate-relative repository path spelling.
use crate::source_move_apply_commit_paths::repository_path;
/// Import the shared failure type.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the shared Git boundary and backend trait.
use crate::source_move_apply_git_command::GitBackend;
/// Import the narrow Git context record.
use crate::source_move_apply_options::GitContext;
/// Import serialization for the captured index answer shape.
use serde::Serialize;
/// Import the borrowed path type.
use std::path::Path;

/// What:
///  `GitAnswer` is the index answer a stop reports.
///  Its sibling an optional string would make the no-answer sentinel easy to confuse.
/// Why:
///  The TypeScript returns either a caught Git error sentence or its no-answer symbol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string | typeof NO_GIT_ANSWER;
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum GitAnswer {
    /// The sentinel answer when nothing staged or Git staged successfully.
    NoAnswer,
    /// What Git answered when unstaging failed.
    Answer {
        /// The caught failure sentence.
        text: String,
    },
}

/// What:
///  `refuse_uncommitted_paths` refuses a move whose written paths hold uncommitted changes.
///  Its sibling `refuse_dirty_tree` checks the source root before reading the move.
/// Why:
///  A move reads its plan from the tree,
///  so every path it will write must match the start commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseUncommittedPaths({ options, paths, startCommit });
/// ```
pub fn refuse_uncommitted_paths(
    crate_root: &Path,
    context: &GitContext,
    paths: &[String],
    start_commit: &str,
    backend: &dyn GitBackend,
) -> Result<(), SourceMoveApplyError> {
    // What: Each written path as a repository-root path.
    // Why: Git pathspecs are relative to the repository root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = paths.map(path => repositoryPath({ crateRoot, repositoryRoot, path }));
    // ```
    let mut named: Vec<String> = Vec::new();
    for path in paths {
        named.push(repository_path(
            crate_root,
            context.repository_root.as_path(),
            path.as_str(),
        )?);
    }
    // What: The status command words for exactly those paths.
    // Why: The porcelain answer names every changed or untracked written path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['status', '--porcelain', '--untracked-files=all', '--', ...named]
    // ```
    let mut args: Vec<String> = vec![
        "status".to_string(),
        "--porcelain".to_string(),
        "--untracked-files=all".to_string(),
        "--".to_string(),
    ];
    args.extend(named.iter().cloned());
    let status: String =
        crate::source_move_apply_git_command::git(context, args.as_slice(), backend)?;
    if status.is_empty() {
        return Ok(());
    }
    // What: How many lines the trimmed status answer holds.
    // Why: The refusal sentence counts them as the TypeScript split length does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // status.split('\n').length;
    // ```
    let line_count: usize = status.split('\n').count();
    return Err(SourceMoveApplyError::refusal(format!(
        "the move writes {} paths, and {} of them hold an uncommitted change against {}, so the move is refused before its first write:\n{}",
        named.len(),
        line_count,
        start_commit,
        status
    )));
}

/// What:
///  `unstage_paths` asks Git to reset only starting-commit paths the move may have staged.
///  Its sibling resetting every written path would fail on new files the commit never held.
/// Why:
///  A refused stage leaves paths in the index and a stop puts that index back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unstagePaths({ options, startCommit, written });
/// ```
pub fn unstage_paths(
    crate_root: &Path,
    context: &GitContext,
    start_commit: &str,
    written: &[String],
    backend: &dyn GitBackend,
) -> Result<GitAnswer, SourceMoveApplyError> {
    if written.is_empty() {
        return Ok(GitAnswer::NoAnswer);
    }
    // What: Each written path as a repository-root path.
    // Why: The tree query and reset pathspecs use repository-root spellings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = written.map(...);
    // ```
    let mut named: Vec<String> = Vec::new();
    for path in written {
        named.push(repository_path(
            crate_root,
            context.repository_root.as_path(),
            path.as_str(),
        )?);
    }
    // What: The words listing paths the starting commit holds under those names.
    // Why: Only paths the commit holds can be reset without Git failing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['ls-tree', '--name-only', '-r', startCommit, '--', ...named]
    // ```
    let mut list_args: Vec<String> = vec![
        "ls-tree".to_string(),
        "--name-only".to_string(),
        "-r".to_string(),
        start_commit.to_string(),
        "--".to_string(),
    ];
    list_args.extend(named);
    let held: String =
        match crate::source_move_apply_git_command::git(context, list_args.as_slice(), backend) {
            Ok(stdout) => stdout,
            Err(error) => {
                return Ok(GitAnswer::Answer {
                    text: error.message().to_string(),
                });
            }
        };
    // What: Every non-empty line of the tree answer.
    // Why: A trailing newline does not name a path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // held.split('\n').filter(path => path !== '');
    // ```
    let held_paths: Vec<String> = held
        .split('\n')
        .filter(|path| return !path.is_empty())
        .map(|path| return path.to_string())
        .collect();
    if held_paths.is_empty() {
        return Ok(GitAnswer::NoAnswer);
    }
    // What: The quiet reset words for the held paths.
    // Why: It returns the staged held paths to the starting commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['reset', '--quiet', startCommit, '--', ...paths]
    // ```
    let mut reset_args: Vec<String> = vec![
        "reset".to_string(),
        "--quiet".to_string(),
        start_commit.to_string(),
        "--".to_string(),
    ];
    reset_args.extend(held_paths);
    if let Err(error) =
        crate::source_move_apply_git_command::git(context, reset_args.as_slice(), backend)
    {
        return Ok(GitAnswer::Answer {
            text: error.message().to_string(),
        });
    }
    return Ok(GitAnswer::NoAnswer);
}

/// What:
///  `commit_move` makes the move's one commit and answers the new `HEAD` hash.
///  Its sibling returning before `rev-parse` would not name the commit it made.
/// Why:
///  The report names the commit hash the wrapper answered after its commit succeeded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commitMove({ options, paths });
/// ```
pub fn commit_move(
    context: &GitContext,
    message: Option<&str>,
    paths: &[String],
    backend: &dyn GitBackend,
) -> Result<String, SourceMoveApplyError> {
    // What: The commit words with the message and every explicit pathspec.
    // Why: The commit names no bulk flag and an absent message becomes the empty word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ['commit', '--message', options.message ?? '', '--', ...paths]
    // ```
    let mut commit_args: Vec<String> = vec![
        "commit".to_string(),
        "--message".to_string(),
        message.unwrap_or("").to_string(),
        "--".to_string(),
    ];
    commit_args.extend(paths.iter().cloned());
    crate::source_move_apply_git_command::git(context, commit_args.as_slice(), backend)?;
    // What: The words asking for the new commit's hash.
    // Why: A failed commit above already returned and never asks this question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await git({ options, args: ['rev-parse', 'HEAD'] });
    // ```
    let hash_args: Vec<String> = vec!["rev-parse".to_string(), "HEAD".to_string()];
    return crate::source_move_apply_git_command::git(context, hash_args.as_slice(), backend);
}
