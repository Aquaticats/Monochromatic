//! What:
//!  Real-Git reads through the injected concurrent worker process boundary.
//! Why:
//!  The baseline workloads need checked real-Git output and landed commit lookup without starting
//!  a process outside the typed process trait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! realGit({ repository, args });
//! landedCommit({ context, attempt });
//! ```

/// Import the captured bytes and process outcome records.
/// What:
///     `CapturedBytes` stores output bytes and `ProcessOutcome` stores exit facts and streams.
/// Why:
///     The real-Git read trait returns both outcome and raw output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RealGitRun = { outcome: ProcessOutcome; stdoutBytes: Buffer };
/// ```
use crate::concurrent_report_ledger_model::{
    CapturedBytes,
    ProcessOutcome,
};

/// Import the real-Git read target and runner trait.
/// What:
///     `GitReadTarget` names the worktree,
/// executable and environment,
///     `RealGitRun` carries the result and `checked_stdout` enforces zero exit.
/// Why:
///     The existing checked reader supplies TypeScript-compatible failure text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkedStdout, type GitReadTarget, type RunningRealGit } from './git-read-fixture.ts';
/// ```
use crate::concurrent_git_read_target::{
    GitReadTarget,
    RealGitRun,
    RunningRealGit,
    checked_stdout,
};

/// Import landed commit lookup.
/// What:
///     `landed_commit` runs the fixed-string token log query and trims its output.
/// Why:
///     The kill baseline reuses the existing query instead of repeating its flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { landedCommit } from './landed-commit-fixture.ts';
/// ```
use crate::concurrent_git_read_landed_commit::landed_commit;

/// Import the finished attempt record.
/// What:
///     `AttemptRecord` owns the token the landed commit lookup brackets.
/// Why:
///     The kill baseline passes its finished victim record unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptRecord;

/// Import the live scenario repository.
/// What:
///     `ScenarioRepository` holds the real-Git path,
/// complete environment and worktree.
/// Why:
///     The adapter projects those fields into a `GitReadTarget`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;

/// Import the process trait and command record.
/// What:
///     `ConcurrentWorkerProcess` starts a command and `ProcessSpec` carries its exact arguments,
/// directory and complete environment.
/// Why:
///     Every real-Git start goes through the injected process boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process.ts';
/// ```
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
};

/// Import the future trait for the runner implementation.
/// What:
///     `Future` is the awaitable result the runner trait returns.
/// Why:
///     The implementation forwards the process wait without boxing an extra layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<RealGitRun>
/// ```
use std::future::Future;

/// Import borrowed filesystem path type.
/// What:
///     `Path` borrows the working directory the runner receives.
/// Why:
///     The trait signature passes a borrowed command directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string
/// ```
use std::path::Path;

/// What:
///  Run real Git through a concurrent worker process.
/// Why:
///  The existing checked readers need a `RunningRealGit`,
///  and this adapter supplies one over the typed worker process trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { run: (target, args, cwd) => runProcess({ command: target.realGit, args, cwd, env: target.realEnv }) };
/// ```
pub(super) struct ProcessRealGit<'a> {
    /// Injected process boundary.
    pub(super) process: &'a dyn ConcurrentWorkerProcess,
}

/// What:
///  Implementation of the real-Git runner trait over the worker process.
/// Why:
///  Checked reads and landed commit lookup share one command execution path.
impl RunningRealGit for ProcessRealGit<'_> {
    /// What:
    ///  Start real Git,
    ///  wait for its outcome and return the typed result.
    /// Why:
    ///  The trait carries both parsed streams and exact output bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runProcess({ command: target.realGit, args, cwd, env: target.realEnv });
    /// ```
    fn run<'a>(
        &'a self,
        target: &'a GitReadTarget,
        args: &'a [String],
        cwd: &'a Path,
    ) -> impl Future<Output = Result<RealGitRun, String>> + Send + 'a {
        return async move {
            let spec: ProcessSpec = ProcessSpec {
                command: target.real_git.clone(),
                args: args.to_vec(),
                cwd: cwd.to_path_buf(),
                env: target.real_env.clone(),
            };
            let running = self.process.start(&spec).await?;
            let outcome: ProcessOutcome = running.settle().await?;
            let stdout_bytes: CapturedBytes = CapturedBytes(outcome.stdout.as_bytes().to_vec());
            return Ok(RealGitRun {
                outcome,
                stdout_bytes,
            });
        };
    }
}

/// What:
///  Project the real-Git fields of a live scenario repository.
/// Why:
///  Every workload real-Git read uses the same worktree,
///  executable and environment projection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const target = { worktree: repository.worktree, realGit: repository.realGit, realEnv: repository.realEnv };
/// ```
pub(super) fn target_of(repository: &ScenarioRepository) -> GitReadTarget {
    return GitReadTarget {
        worktree: repository.worktree.clone(),
        real_git: repository.real_git.clone(),
        real_env: repository.real_env.clone(),
    };
}

/// What:
///  Run one real-Git command that must exit zero and return its standard output.
/// Why:
///  The checker positive control issues exact Git commands and reads their output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await realGit({ repository, args });
/// ```
pub(super) async fn checked_git(
    repository: &ScenarioRepository,
    process: &dyn ConcurrentWorkerProcess,
    args: &[&str],
) -> Result<String, String> {
    let target: GitReadTarget = target_of(repository);
    let owned: Vec<String> = args.iter().map(|word| return (*word).to_owned()).collect();
    let runner = ProcessRealGit {
        process,
    };
    return checked_stdout(
        &runner,
        &target,
        owned.as_slice(),
        target.worktree.as_path(),
    )
    .await;
}

/// What:
///  Find the local-branch commit carrying one attempt's token.
/// Why:
///  The kill baseline reuses the existing landed-commit query through the same process adapter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landedCommit({ context, attempt });
/// ```
pub(super) async fn landed_commit_text(
    repository: &ScenarioRepository,
    process: &dyn ConcurrentWorkerProcess,
    attempt: &AttemptRecord,
) -> Result<String, String> {
    let target: GitReadTarget = target_of(repository);
    let runner = ProcessRealGit {
        process,
    };
    return landed_commit(&runner, &target, attempt).await;
}
