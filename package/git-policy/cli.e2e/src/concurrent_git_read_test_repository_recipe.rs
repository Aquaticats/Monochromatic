//! What:
//!  Test-only recipe materialization for the captured Git read repository.
//! Why:
//!  The fixture JSON names each operation and commit symbolically,
//!  so the test helper builds the same real history and isolated environment every run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture recipe builder for git-read-cases.json
//! ```

/// Import the Git read target and its shared checked command helper.
/// What:
///     `GitReadTarget` names the worktree and environment,
///     and `checked_stdout` runs Git through the shared watched runner.
/// Why:
///     Recipe setup runs real Git through the same command boundary as the reads under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './repository-fixture.ts';
/// ```
use crate::concurrent_git_read_target::{
    GitReadTarget,
    WatchedRealGitRunner,
    checked_stdout,
};

/// Import serialization traits for the captured recipe.
/// What:
///     `Deserialize` maps the repository operations and their camelCase fields.
/// Why:
///     The fixture JSON is the single source of the deterministic repository recipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde::Deserialize;

/// Import JSON value access for ignored recipe fields.
/// What:
///     `Value` holds the untyped repository identity object and operation variants.
/// Why:
///     Only operations and the default branch affect materialization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recipe: unknown = JSON.parse(text);
/// ```
use serde_json::Value;

/// Import the complete environment map,
/// filesystem and path types.
/// What:
///     `BTreeMap` owns the environment,
///     `fs` writes fixture files and `Path`/`PathBuf` name fixture directories.
/// Why:
///     Materialization stays inside one disposable directory with isolated configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile, rm, chmod, symlink } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::collections::BTreeMap;
/// What:
///  `fs` is the standard filesystem module,
///  which holds the write and remove calls the materializer makes inside the fixture folder.
///  Its sibling `std::io` holds the `io::Result` type they answer.
/// Why:
///  materializing the captured recipe writes its files,
///  links symbolic entries and removes what it replaces through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFile, rm, symlink } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  `PermissionsExt` is the Unix-only trait that gives `Permissions` its `from_mode` constructor,
///  taking permission bits as a number.
///  Its sibling on the standard type is `Permissions::readonly`,
///  which only answers whether writing is allowed.
/// Why:
///  the materializer sets a fixture file's mode from the number the captured recipe names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmod(path, 0o755);
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  `Path` is a borrowed filesystem path slice.
///  Its sibling `PathBuf` owns and grows a path,
///  and `&str` is plain text with no path rules.
/// Why:
///  the materializer takes the fixture directory as a borrowed path and passes its children to the filesystem calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string; // TS has no separate path type
/// ```
use std::path::Path;
/// What:
///  `PathBuf` is an owned,
///  growable filesystem path.
///  Its sibling `Path` is a borrowed slice of one,
///  and `String` is plain text with no path rules.
/// Why:
///  the materializer builds each fixture file's path as an owned value it then hands to the write and chmod calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// What:
///  `Duration` is a span of time a thread can sleep for,
///  or the ceiling of a command's wait.
///  Its sibling `Instant` measures a moment rather than a span.
/// Why:
///  the materializer bounds each Git command it runs with one duration value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a millisecond number passed as timeout
/// ```
use std::time::Duration;

/// Import the temporary directory builder.
/// What:
///     `TempDir` removes the fixture repository when the test ends.
/// Why:
///     The repository lives only for one verification run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtempDisposable(join(scratchRoot(), 'repo-'))
/// ```
use tempfile::Builder;
/// What:
///  `TempDir` is an owned temporary directory that is removed when its value is dropped.
///  Its sibling `tempfile::NamedTempFile` removes one temporary file instead.
/// Why:
///  the materializer returns this handle so the fixture directory lives exactly as
///  long as the repository handle that owns it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtempDisposable(join(scratchRoot(), 'repo-'))
/// ```
use tempfile::TempDir;

/// Import the repository record,
/// its constant and the recipe dependency.
/// What:
///     `TestRepository` holds the materialized paths and commit maps,
///     and `REAL_GIT` is the absolute real Git path.
/// Why:
///     The materializer returns the shared test repository handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TestRepository, REAL_GIT } from './concurrent_git_read_test_repository.ts';
/// ```
use crate::concurrent_git_read_test_repository::REAL_GIT;
/// What:
///  `TestRepository` is the materialized fixture repository handle:
///  its temporary folder,
///  its isolated environment,
///  its commit map and its worktree path.
///  Its sibling `REAL_GIT` above is the absolute path of the real Git executable the fixture runs.
/// Why:
///  the materializer below builds this handle and answers it to the test that then runs the captured reads against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TestRepository } from './concurrent-git-read-test-repository.ts';
/// ```
use crate::concurrent_git_read_test_repository::TestRepository;

/// What:
///  One captured recipe operation with its exact message or file bytes.
/// Why:
///  The fixture records plain data so no shell command text is interpreted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecipeOperation = { kind: 'config' | 'write' | ... }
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
    /// Write one worktree file with a mode and exact bytes.
    Write {
        /// Repository-relative path.
        path: String,
        /// Exact file bytes.
        bytes: Vec<u8>,
        /// Git file mode text.
        mode: String,
    },
    /// Remove one worktree file.
    Delete {
        /// Repository-relative path.
        path: String,
    },
    /// Commit all changes with a named identity and exact message.
    Commit {
        /// Symbolic commit name used in fixtures.
        name: String,
        /// Exact commit message.
        message: String,
        /// Whether an empty commit is allowed.
        #[serde(rename = "allowEmpty")]
        allow_empty: bool,
    },
    /// Create one local branch at the current commit.
    Branch {
        /// Branch name.
        name: String,
    },
    /// Check out one local branch.
    Checkout {
        /// Branch name.
        branch: String,
    },
    /// Create a no-fast-forward merge commit of a branch.
    Merge {
        /// Symbolic commit name used in fixtures.
        name: String,
        /// Branch merged into the current branch.
        branch: String,
        /// Exact merge commit message.
        message: String,
    },
    /// Create a local bare repository holding all branches.
    BareRemote {
        /// Repository-relative bare repository path.
        path: String,
    },
}

/// What:
///  The captured repository recipe.
/// Why:
///  The test helper rebuilds the exact history shape the TypeScript capture used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositoryRecipe = { defaultBranch: string; operations: RecipeOperation[] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RepositoryRecipe {
    /// Initial branch name.
    default_branch: String,
    /// Ordered repository operations.
    operations: Vec<RecipeOperation>,
}

/// What:
///  Run one checklist Git command that must exit zero and return trimmed output.
/// Why:
///  Recipe setup stops at the first failed operation with the command's error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = await gitChecked(args, cwd);
/// ```
async fn checked_git(
    target: &GitReadTarget,
    cwd: &Path,
    items: &[&str],
) -> Result<String, String> {
    let args: Vec<String> = items
        .iter()
        .map(|item| return String::from(*item))
        .collect();
    return checked_stdout(&WatchedRealGitRunner, target, args.as_slice(), cwd).await;
}

/// What:
///  Convert one filesystem error into the boundary error string.
/// Why:
///  Naming one helper keeps error conversion out of implicit-return closures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.toString()
/// ```
fn error_text<E: std::fmt::Display>(error: E) -> String {
    return error.to_string();
}

/// What:
///  Remove a fixture file and ignore only an already absent path.
/// Why:
///  Writes and deletes replace an existing fixture path cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(path, { force: true });
/// ```
fn remove_if_present(path: &Path) -> Result<(), String> {
    if let Err(error) = fs::remove_file(path)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(error_text(error));
    }
    return Ok(());
}

/// What:
///  State passed through recipe operations.
/// Why:
///  Commit names and the wall-clock spacing rule accumulate across operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { commits, oidTokens, committedCount }
/// ```
struct RecipeState {
    /// Symbolic commit name to actual ID.
    commits: BTreeMap<String, String>,
    /// Actual ID to symbolic token.
    oid_tokens: BTreeMap<String, String>,
    /// Number of commits or merges already created.
    committed_count: usize,
}

/// What:
///  Keep commit time order strictly increasing without setting any Git date variable.
/// Why:
///  `git log --branches` orders commits by commit time,
///  and the capture recipe waits for a new wall-clock second between commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (committedCount > 0) await sleep(1100);
/// ```
async fn separate_commit_second(state: &mut RecipeState) {
    if state.committed_count > 0 {
        tokio::time::sleep(Duration::from_millis(1100)).await;
    }
    state.committed_count += 1;
}

/// What:
///  Materialize the captured repository recipe in a fresh disposable root.
/// Why:
///  Real Git reads run against real objects with the fixture's exact paths and history shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await applyOperation(operation)
/// ```
pub(crate) async fn materialize_test_repository(
    recipe_value: &Value,
    scratch_base: &Path,
) -> Result<TestRepository, String> {
    let recipe: RepositoryRecipe =
        serde_json::from_value(recipe_value.clone()).map_err(error_text)?;
    let temp: TempDir = Builder::new()
        .prefix("concurrent-git-read-")
        .tempdir_in(scratch_base)
        .map_err(error_text)?;
    let root: PathBuf = temp.path().to_path_buf();
    let home: PathBuf = root.join("home");
    fs::create_dir_all(home.join(".config").as_path()).map_err(error_text)?;
    let mut env: BTreeMap<String, String> = BTreeMap::new();
    env.insert("HOME".to_owned(), home.to_string_lossy().into_owned());
    env.insert(
        "XDG_CONFIG_HOME".to_owned(),
        home.join(".config").to_string_lossy().into_owned(),
    );
    env.insert("GIT_CONFIG_NOSYSTEM".to_owned(), String::from("1"));
    env.insert(
        "GIT_CONFIG_GLOBAL".to_owned(),
        String::from(crate::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG),
    );
    env.insert("LANG".to_owned(), String::from("C"));
    env.insert("LC_ALL".to_owned(), String::from("C"));
    env.insert("PATH".to_owned(), String::from("/usr/bin:/bin"));
    let worktree: PathBuf = root.join("repo");
    fs::create_dir_all(worktree.as_path()).map_err(error_text)?;
    let target = GitReadTarget {
        worktree: worktree.clone(),
        real_git: PathBuf::from(REAL_GIT),
        real_env: env.clone(),
    };
    let initial_branch: String = format!("--initial-branch={}", recipe.default_branch);
    let _init: String = checked_git(
        &target,
        worktree.as_path(),
        &["init", "--quiet", initial_branch.as_str()],
    )
    .await?;
    let mut state = RecipeState {
        commits: BTreeMap::new(),
        oid_tokens: BTreeMap::new(),
        committed_count: 0,
    };
    for operation in recipe.operations {
        match operation {
            RecipeOperation::Config {
                key,
                value,
            } => {
                let _answer: String = checked_git(
                    &target,
                    worktree.as_path(),
                    &["config", key.as_str(), value.as_str()],
                )
                .await?;
            }
            RecipeOperation::Write {
                path,
                bytes,
                mode,
            } => {
                let file: PathBuf = worktree.join(path.as_str());
                let directory: PathBuf = file.parent().unwrap_or(worktree.as_path()).to_path_buf();
                fs::create_dir_all(directory.as_path()).map_err(error_text)?;
                if mode.as_str() == "120000" {
                    remove_if_present(file.as_path())?;
                    let destination: String = String::from_utf8(bytes).map_err(error_text)?;
                    std::os::unix::fs::symlink(destination.as_str(), file.as_path())
                        .map_err(error_text)?;
                } else {
                    fs::write(file.as_path(), bytes.as_slice()).map_err(error_text)?;
                    let permissions: u32 = if mode.as_str() == "100755" {
                        0o755
                    } else {
                        0o644
                    };
                    fs::set_permissions(file.as_path(), fs::Permissions::from_mode(permissions))
                        .map_err(error_text)?;
                }
            }
            RecipeOperation::Delete {
                path,
            } => {
                let file: PathBuf = worktree.join(path.as_str());
                remove_if_present(file.as_path())?;
            }
            RecipeOperation::Commit {
                name,
                message,
                allow_empty,
            } => {
                separate_commit_second(&mut state).await;
                let _added: String =
                    checked_git(&target, worktree.as_path(), &["add", "--all"]).await?;
                let message_path: PathBuf = root.join(format!("message-{name}.txt"));
                fs::write(message_path.as_path(), message.as_bytes()).map_err(error_text)?;
                let message_text: String = message_path.to_string_lossy().into_owned();
                let mut items: Vec<&str> = vec!["commit", "--quiet"];
                if allow_empty {
                    items.push("--allow-empty");
                }
                items.push("--cleanup=verbatim");
                items.push("--file");
                items.push(message_text.as_str());
                let _committed: String =
                    checked_git(&target, worktree.as_path(), items.as_slice()).await?;
                let oid: String = checked_git(&target, worktree.as_path(), &["rev-parse", "HEAD"])
                    .await?
                    .trim()
                    .to_owned();
                state.commits.insert(name.clone(), oid.clone());
                state.oid_tokens.insert(oid, format!("commit:{name}"));
            }
            RecipeOperation::Branch {
                name,
            } => {
                let _branched: String =
                    checked_git(&target, worktree.as_path(), &["branch", name.as_str()]).await?;
            }
            RecipeOperation::Checkout {
                branch,
            } => {
                let _checked_out: String = checked_git(
                    &target,
                    worktree.as_path(),
                    &["checkout", "--quiet", branch.as_str()],
                )
                .await?;
            }
            RecipeOperation::Merge {
                name,
                branch,
                message,
            } => {
                separate_commit_second(&mut state).await;
                let _merged: String = checked_git(
                    &target,
                    worktree.as_path(),
                    &["merge", "--no-ff", "--no-commit", branch.as_str()],
                )
                .await?;
                let message_path: PathBuf = root.join(format!("message-{name}.txt"));
                fs::write(message_path.as_path(), message.as_bytes()).map_err(error_text)?;
                let message_text: String = message_path.to_string_lossy().into_owned();
                let _committed: String = checked_git(
                    &target,
                    worktree.as_path(),
                    &[
                        "commit",
                        "--quiet",
                        "--cleanup=verbatim",
                        "--file",
                        message_text.as_str(),
                    ],
                )
                .await?;
                let oid: String = checked_git(&target, worktree.as_path(), &["rev-parse", "HEAD"])
                    .await?
                    .trim()
                    .to_owned();
                state.commits.insert(name.clone(), oid.clone());
                state.oid_tokens.insert(oid, format!("commit:{name}"));
            }
            RecipeOperation::BareRemote {
                path,
            } => {
                let remote: PathBuf = root.join(path.as_str());
                fs::create_dir_all(remote.as_path()).map_err(error_text)?;
                let _initialized: String = checked_git(
                    &target,
                    remote.as_path(),
                    &["init", "--bare", "--quiet", "."],
                )
                .await?;
                let remote_text: String = remote.to_string_lossy().into_owned();
                let _pushed: String = checked_git(
                    &target,
                    worktree.as_path(),
                    &["push", "--quiet", remote_text.as_str(), "--all"],
                )
                .await?;
            }
        }
    }
    let empty_worktree: PathBuf = root.join("empty-repo");
    fs::create_dir_all(empty_worktree.as_path()).map_err(error_text)?;
    let _empty_init: String = checked_git(
        &target,
        empty_worktree.as_path(),
        &["init", "--quiet", initial_branch.as_str()],
    )
    .await?;
    let not_repo: PathBuf = root.join("not-a-repo");
    fs::create_dir_all(not_repo.as_path()).map_err(error_text)?;
    let missing_git: PathBuf = root.join("no-git-program");
    return Ok(TestRepository {
        _temp: temp,
        root,
        worktree,
        empty_worktree,
        not_repo,
        missing_git,
        env,
        commits: state.commits,
        oid_tokens: state.oid_tokens,
    });
}
