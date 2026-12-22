//! What:
//!  Test-only recipe execution for the kept-evidence Git fixture.
//! Why:
//!  The committed fixture records config,
//!  writes,
//!  commits and reference creation as data,
//!  and tests rebuild the same disposable history from it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture recipe builder for fixtures/scenario-kept-evidence/git_cases.json
//! ```

/// Import the real-Git target and watched runner helper.
/// What:
///     `GitReadTarget` names the repository and environment,
///     `WatchedRealGitRunner` runs plain `git` and `checked_stdout` requires exit zero.
/// Why:
///     Recipe commands use the shared process-control path without a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runChecked } from './process-fixture.ts';
/// ```
use crate::concurrent_git_read_target::{
    GitReadTarget,
    WatchedRealGitRunner,
    checked_stdout,
};

/// Import the exact Git-argument helper.
/// What:
///     `git_arguments` converts short words into an owned argument vector.
/// Why:
///     Every recipe command is built from explicit arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = ['commit', '-q', '-m', message];
/// ```
use crate::concurrent_repository_real_git::git_arguments;

/// Import serde's deserialization trait for recipe records.
/// What:
///     `Deserialize` maps fixture JSON operations and the recipe wrapper.
/// Why:
///     The committed fixture is the single source of the repository recipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recipe = JSON.parse(text);
/// ```
use serde::Deserialize;

/// Import ordered maps for named commits and symbolic tokens.
/// What:
///     `BTreeMap` maps commit names to object IDs and object IDs to tokens.
/// Why:
///     Operation resolution and result normalization both need these maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commits = new Map(); const oidTokens = new Map();
/// ```
use std::collections::BTreeMap;

/// Import filesystem helpers for writing recipe files.
/// What:
///     `std::fs` creates parent directories and writes exact file text.
/// Why:
///     Every committed fixture file must exist in the disposable worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// Import borrowed and owned path types.
/// What:
///     `Path` borrows the worktree directory and `PathBuf` owns file and object paths.
/// Why:
///     The recipe writes files under the worktree and resolves commit tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One captured repository recipe operation.
/// Why:
///  The fixture records plain data for config,
///  writes,
///  commits and reference creation rather than shell commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecipeOperation = { kind: string; ... };
/// ```
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum RecipeOperation {
    /// Set one Git configuration key.
    Config {
        /// Configuration key.
        key: String,
        /// Configuration value.
        value: String,
    },
    /// Write one worktree file with exact UTF-8 text.
    Write {
        /// Repository-relative path.
        path: String,
        /// Exact file text.
        text: String,
    },
    /// Stage one path.
    Add {
        /// Repository-relative path.
        path: String,
    },
    /// Commit all staged changes with a named identity and exact message.
    Commit {
        /// Symbolic commit name.
        name: String,
        /// Exact commit message.
        message: String,
    },
    /// Create one local branch at a starting object.
    Branch {
        /// Branch name.
        name: String,
        /// Starting commit token or reference.
        at: String,
    },
    /// Check out a local branch.
    CheckoutBranch {
        /// Branch name.
        branch: String,
    },
    /// Check out one object in detached mode.
    CheckoutDetached {
        /// Starting commit token or reference.
        at: String,
    },
    /// Create one tag at a starting object.
    Tag {
        /// Tag name.
        name: String,
        /// Starting commit token or reference.
        at: String,
    },
    /// Point one reference at a commit.
    UpdateRef {
        /// Full reference name.
        name: String,
        /// Starting commit token or reference.
        at: String,
    },
}

/// What:
///  The captured repository recipe document.
/// Why:
///  The materializer rebuilds the exact history and refs shape the TypeScript capture used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositoryRecipe = { defaultBranch: string; operations: RecipeOperation[] };
/// ```
#[derive(Debug, Deserialize)]
pub(crate) struct RepositoryRecipe {
    /// Ordered repository operations.
    operations: Vec<RecipeOperation>,
}

/// What:
///  Resolve one recipe `at` token to an actual object ID or reference word.
/// Why:
///  Recipe operations name earlier commits symbolically and refs by their literal name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// token.startsWith('commit:') ? commits.get(token.slice(7)) : token
/// ```
fn resolve_at(
    commits: &BTreeMap<String, String>,
    at: &str,
) -> String {
    // What: Translate a `commit:<name>` token to the recorded commit ID.
    // Why: Later recipe operations need the actual object ID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (at.startsWith('commit:')) return commits.get(at.slice(7));
    // ```
    if let Some(name) = at.strip_prefix("commit:") {
        return match commits.get(name) {
            Some(oid) => oid.clone(),
            None => panic!("the recipe names an unknown commit token {at}"),
        };
    }
    // What: Keep a literal branch or reference name unchanged.
    // Why: Checkout and branch operations may start from a named ref.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return at;
    // ```
    return at.to_owned();
}

/// What:
///  Run one recipe Git command and expect success.
/// Why:
///  A failed recipe command makes the fixture unusable and should stop the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runChecked({ command: 'git', args, cwd, env });
/// ```
pub(crate) async fn checked_git(
    target: &GitReadTarget,
    args: &[&str],
    cwd: &Path,
) -> String {
    // What: Build the exact argument vector and run through the watched runner.
    // Why: Recipe commands use plain `git` and the fixture's isolated environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runChecked({ command: 'git', args, cwd, env });
    // ```
    let owned_arguments: Vec<String> = git_arguments(args);
    // What: Await the checked command and panic with its message on failure.
    // Why: A broken recipe fixture is a test setup failure rather than a case result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = await checkedStdout(runner, target, ownedArguments, cwd);
    // ```
    return checked_stdout(
        &WatchedRealGitRunner,
        target,
        owned_arguments.as_slice(),
        cwd,
    )
    .await
    .expect("a fixture Git command succeeds");
}

/// What:
///  Execute every recipe operation over the disposable worktree.
/// Why:
///  The materializer needs only the resulting commit map and symbolic token map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function applyRecipe(target, worktree, recipe): Promise<{ commits; oidTokens }>
/// ```
pub(crate) async fn apply_recipe(
    target: &GitReadTarget,
    worktree: &Path,
    recipe: RepositoryRecipe,
) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    // What: Start empty maps of named commits and their symbolic tokens.
    // Why: Each commit records its object ID for operation resolution and fixture normalization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commits = new Map(); const oidTokens = new Map();
    // ```
    let mut commits: BTreeMap<String, String> = BTreeMap::new();
    let mut oid_tokens: BTreeMap<String, String> = BTreeMap::new();
    // What: Execute the recipe operations in order.
    // Why: Order defines parents,
    //  checked-out branches and the references each case observes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const operation of recipe.operations) { ... }
    // ```
    for operation in recipe.operations {
        match operation {
            RecipeOperation::Config {
                key,
                value,
            } => {
                let _output: String = checked_git(
                    target,
                    &["config", key.as_str(), value.as_str()],
                    worktree,
                )
                .await;
            }
            RecipeOperation::Write {
                path,
                text,
            } => {
                let file: PathBuf = worktree.join(path.as_str());
                if let Some(parent) = file.parent() {
                    fs::create_dir_all(parent).expect("the fixture file directory is created");
                }
                fs::write(file.as_path(), text.as_bytes()).expect("the fixture file is written");
            }
            RecipeOperation::Add {
                path,
            } => {
                let _output: String =
                    checked_git(target, &["add", "--", path.as_str()], worktree).await;
            }
            RecipeOperation::Commit {
                name,
                message,
            } => {
                let _commit_output: String = checked_git(
                    target,
                    &["commit", "-q", "-m", message.as_str()],
                    worktree,
                )
                .await;
                let oid: String = checked_git(target, &["rev-parse", "HEAD"], worktree)
                    .await
                    .trim()
                    .to_owned();
                oid_tokens.insert(oid.clone(), format!("commit:{name}"));
                commits.insert(name, oid);
            }
            RecipeOperation::Branch {
                name,
                at,
            } => {
                let start: String = resolve_at(&commits, at.as_str());
                let _output: String = checked_git(
                    target,
                    &["branch", name.as_str(), start.as_str()],
                    worktree,
                )
                .await;
            }
            RecipeOperation::CheckoutBranch {
                branch,
            } => {
                let _output: String =
                    checked_git(target, &["checkout", "-q", branch.as_str()], worktree).await;
            }
            RecipeOperation::CheckoutDetached {
                at,
            } => {
                let start: String = resolve_at(&commits, at.as_str());
                let _output: String = checked_git(
                    target,
                    &["checkout", "-q", "--detach", start.as_str()],
                    worktree,
                )
                .await;
            }
            RecipeOperation::Tag {
                name,
                at,
            } => {
                let start: String = resolve_at(&commits, at.as_str());
                let _output: String = checked_git(
                    target,
                    &["tag", name.as_str(), start.as_str()],
                    worktree,
                )
                .await;
            }
            RecipeOperation::UpdateRef {
                name,
                at,
            } => {
                let start: String = resolve_at(&commits, at.as_str());
                let _output: String = checked_git(
                    target,
                    &["update-ref", name.as_str(), start.as_str()],
                    worktree,
                )
                .await;
            }
        }
    }
    // What: Return both maps to the fixture handle.
    // Why: Tests resolve tokens and normalize actual object IDs with them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { commits, oidTokens };
    // ```
    return (commits, oid_tokens);
}
