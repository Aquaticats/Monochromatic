//! What:
//!  Starting a foreign real-Git commit that bypasses the wrapper.
//! Why:
//!  The concurrent suite injects a real-Git `commit --all` whose editor holds `index.lock`,
//!  records its captured worktree bytes and head,
//!  and may enable `core.lockfilePid` for Git 2.54 and later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './foreign-commit-fixture.ts': startForeignCommit
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger_model::AttemptMode;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_attempt_launch::{
    PendingAttempt,
    StartedAttempt,
    monotonic_milliseconds,
    track_attempt,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_repository::{
    ConcurrentWorkerRepository,
    real_git_output,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_worktree::{
    attempt_token,
    read_worktree,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::collections::BTreeMap;

/// What:
///  Start a real-Git `commit --all` that bypasses the wrapper and records the attempt.
/// Why:
///  A foreign commit holds the real index lock through its editor;
///  the harness captures selected worktree bytes,
///  reads head and branch,
///  and records the outcome when it settles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startForeignCommit({ repository, ledger, label, paths, lockfilePid });
/// ```
pub async fn start_foreign_commit(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    label: &str,
    paths: &[String],
    lockfile_pid: bool,
) -> Result<StartedAttempt, String> {
    let token: String = attempt_token(label);
    let mut captured = Vec::with_capacity(paths.len());
    for path in paths {
        captured.push(read_worktree(repository, path).await?);
    }
    let head_before: String = real_git_output(process, repository, &["rev-parse", "HEAD"])
        .await?
        .trim()
        .to_owned();
    let mut arguments: Vec<String> = Vec::new();
    if lockfile_pid {
        arguments.push(String::from("-c"));
        arguments.push(String::from("core.lockfilePid=true"));
    }
    arguments.push(String::from("commit"));
    arguments.push(String::from("--quiet"));
    arguments.push(String::from("--all"));
    let mut attempt_env: BTreeMap<String, String> = repository.real_environment().clone();
    attempt_env.insert(String::from("E2E_TOKEN"), token.clone());
    attempt_env.insert(
        String::from("GIT_EDITOR"),
        repository.editor_program().to_string_lossy().into_owned(),
    );
    let spec = ProcessSpec {
        command: repository.real_git().to_path_buf(),
        args: arguments,
        cwd: repository.worktree().to_path_buf(),
        env: attempt_env,
    };
    let running: Box<dyn RunningWorkerProcess> = process.start(&spec).await?;
    let pending = PendingAttempt {
        label: label.to_owned(),
        token,
        mode: AttemptMode::Foreign,
        selected_paths: paths.to_vec(),
        captured,
        head_before,
        expected_branch: repository.branch().to_owned(),
        requires_remote: false,
    };
    return Ok(track_attempt(
        pending,
        running,
        monotonic_milliseconds(),
    ));
}

/// What:
///  Controls that replay the captured foreign commit cases.
/// Why:
///  The fixture fixes the argument order,
///  complete environment,
///  captures and ledger record for foreign attempts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_worker_foreign_commit_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_worker_foreign_commit_tests.rs"]
mod tests;
