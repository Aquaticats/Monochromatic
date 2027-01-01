//! What:
//!  Start one explicit-path commit attempt with empty extra environment and arguments.
//! Why:
//!  Baseline and trace workloads start explicit commits through the same worker boundary,
//!  and each attempt must capture its worktree paths and head before launching Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await startAttempt({ ...context, label, paths, mode: 'explicit', env: {}, extraArgs: [] });
//! ```

/// Import the attempt selection mode.
/// What:
///     `AttemptMode` names explicit,
///     index,
///     amend and foreign commit modes.
/// Why:
///     The shared starter always selects explicit-path mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AttemptMode = 'explicit' | 'index' | 'amend' | 'foreign';
/// ```
use crate::concurrent_report_ledger_model::AttemptMode;
/// Import the shared attempt launcher and its started handle.
/// What:
///     `start_attempt` captures paths and head and starts the wrapper commit,
///     while `StartedAttempt` exposes settlement and ledger recording.
/// Why:
///     This helper delegates the actual launch to the merged worker module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAttempt, type StartedAttempt } from './worker-fixture';
/// ```
use crate::concurrent_worker_attempt_launch::{
    StartedAttempt,
    start_attempt,
};
/// Import the process boundary trait.
/// What:
///     `ConcurrentWorkerProcess` starts the wrapper process and runs real-Git queries.
/// Why:
///     The helper is parameterized over the injected worker process interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the repository metadata trait.
/// What:
///     `ConcurrentWorkerRepository` exposes the worktree,
///     branch,
///     environments and real-Git path.
/// Why:
///     Attempt launch reads the repository through this existing trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerRepository } from './worker-repository';
/// ```
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
/// Import the ordered environment map type.
/// What:
///     `BTreeMap` stores the empty extra environment for an explicit attempt.
/// Why:
///     The shared launcher requires a map even when the scenario adds no variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = Record<string, string>;
/// ```
use std::collections::BTreeMap;

/// What:
///  Start one explicit-path attempt with no extra environment or commit arguments.
/// Why:
///  The baseline commit and trace workloads start explicit commits with the same defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startAttempt({ repository, ledger, label, paths, mode: 'explicit' })
/// ```
pub(crate) async fn start_explicit_attempt(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    label: &str,
    paths: &[String],
) -> Result<StartedAttempt, String> {
    // What: Build the empty extra environment map.
    // Why: Explicit baseline and trace attempts add no editor or wrapper variables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = {};
    // ```
    let environment: BTreeMap<String, String> = BTreeMap::new();
    // What: Build the empty extra commit argument list.
    // Why: The shared launcher appends only the explicit selection arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extraArgs = [];
    // ```
    let extra_arguments: Vec<String> = Vec::new();
    // What: Delegate to the existing attempt launcher with explicit mode.
    // Why: The shared launcher captures paths and head and books settlement in the ledger.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await startAttempt({ process, repository, label, paths, mode: 'explicit', env: environment, extraArgs: extra_arguments });
    // ```
    return start_attempt(
        process,
        repository,
        label,
        paths,
        AttemptMode::Explicit,
        &environment,
        &extra_arguments,
    )
    .await;
}
