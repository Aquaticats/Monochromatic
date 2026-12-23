//! What:
//!  Real Git by absolute path for scenario fixture setup and observation.
//! Why:
//!  The TypeScript `real-git-fixture.ts` bypasses the wrapper,
//!  runs Git in the repository's real environment,
//!  and writes configuration one key at a time because each write takes `config.lock`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { configure, realGit, type RealGitTarget } from './real-git-fixture.ts';
//! ```

/// Import the sorted environment map.
/// What:
///     `BTreeMap` is a sorted string map whose siblings are `HashMap` and `Vec`.
/// Why:
///     Real Git receives the repository's complete captured environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NodeJS } from 'node:process';
/// ```
use std::collections::BTreeMap;

/// Import the borrowed and owned path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` is its owned sibling.
/// Why:
///     A real-Git target borrows the repository's paths and a command owns its copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the command record and the checked runner helper.
/// What:
///     `RepositoryCommand` is one exact child command and `run_checked` returns stdout or the captured failure text.
/// Why:
///     Both operations issue exact Git commands through the injected runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runChecked, type CommandSpec } from './process-fixture.ts';
/// ```
use crate::concurrent_repository_command::{
    RepositoryCommand,
    RepositoryCommandRunner,
    run_checked,
};

/// Import the ready repository record.
/// What:
///     `ScenarioRepository` carries the real Git path,
///     real environment and worktree a target can borrow.
/// Why:
///     Setup and workload code project a target from a ready repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;

/// What:
///  Borrowed repository fields that real-Git runs need.
/// Why:
///  `realGit` and `configure` accept either a bootstrap target before the
///  repository exists or a finished repository's fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Pick<ScenarioRepository, 'realEnv' | 'realGit' | 'worktree'>
/// ```
#[derive(Clone, Copy, Debug)]
pub struct RealGitTarget<'a> {
    /// Absolute real Git executable.
    pub real_git: &'a Path,
    /// Complete environment without the wrapper on PATH.
    pub real_env: &'a BTreeMap<String, String>,
    /// Working directory used when a call gives no override.
    pub worktree: &'a Path,
}

/// What:
///  This `impl` block adds one constructor to `RealGitTarget`,
///  which borrows the real Git path,
///  environment and worktree out of an already materialized repository record.
/// Why:
///  workload and setup calls pass a finished repository directly,
///  so they need no separate field copying at each call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// RealGitTarget.fromRepository(repository)
/// ```
impl<'a> RealGitTarget<'a> {
    /// What:
    ///  Borrow the three real-Git fields of a ready repository.
    /// Why:
    ///  Workload and setup calls pass a finished repository directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const target = { realGit: repository.realGit, realEnv: repository.realEnv, worktree: repository.worktree };
    /// ```
    pub fn of_repository(repository: &'a ScenarioRepository) -> Self {
        return Self {
            real_git: repository.real_git.as_path(),
            real_env: &repository.real_env,
            worktree: repository.worktree.as_path(),
        };
    }
}

/// What:
///  Convert short string words into an owned Git argument vector.
/// Why:
///  Exact commands carry `Vec<String>` while call sites spell literal arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = ['config', key, value];
/// ```
pub fn git_arguments(words: &[&str]) -> Vec<String> {
    return words
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
}

/// What:
///  Run real Git by absolute path in a scenario repository and fail on non-zero exit.
/// Why:
///  Fixture setup and observation must never go through the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return await runChecked({ command: repository.realGit, args, cwd: cwd ?? repository.worktree, env: repository.realEnv });
/// ```
pub async fn real_git<R: RepositoryCommandRunner + ?Sized>(
    runner: &R,
    repository: &RealGitTarget<'_>,
    args: &[String],
    cwd: Option<&Path>,
) -> Result<String, String> {
    // What: choose the explicit directory or the target's worktree.
    // Why:  some Git commands run in the scenario root or another worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = cwd ?? repository.worktree;
    // ```
    let directory: PathBuf = match cwd {
        Some(path) => path.to_path_buf(),
        None => repository.worktree.to_path_buf(),
    };
    // What: assemble one exact command with the target's complete environment.
    // Why:  the runner owns process control and this module only names the command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spec = { command: repository.realGit, args, cwd: directory, env: repository.realEnv };
    // ```
    let command: RepositoryCommand = RepositoryCommand {
        program: repository.real_git.to_path_buf(),
        args: args.to_vec(),
        cwd: directory,
        env: repository.real_env.clone(),
    };
    return run_checked(runner, &command).await;
}

/// What:
///  Write repository config keys one at a time.
/// Why:
///  Each `git config` write takes `config.lock`,
///  so concurrent writes would race and sequential calls preserve Git's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [key, value] of entries) await realGit({ repository, args: ['config', key, value] });
/// ```
pub async fn configure<R: RepositoryCommandRunner + ?Sized>(
    runner: &R,
    repository: &RealGitTarget<'_>,
    entries: &[(String, String)],
) -> Result<(), String> {
    for (key, value) in entries {
        // What: build the exact `git config key value` argument vector.
        // Why:  each pair is one atomic config write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await realGit({ repository, args: ['config', key, value] });
        // ```
        let args: Vec<String> = vec![
            "config".to_owned(),
            key.clone(),
            value.clone(),
        ];
        let _stdout: String = real_git(runner, repository, &args, None).await?;
    }
    return Ok(());
}
