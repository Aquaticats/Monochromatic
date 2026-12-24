//! What:
//!  Normalized captured record types and ledger snapshot helpers.
//! Why:
//!  The committed TypeScript corpus stores invocation records and ledger snapshots with `<root>` placeholders,
//!  sorted worktree entries and zeroed timing fields.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // normalized fixture records of scenario-preparation
//! ```

use super::git_fixtures::{
    normalize_path,
    normalize_text,
};
use git_policy_cli_e2e::concurrent_report_ledger::WorkloadLedger;
use git_policy_cli_e2e::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
    ContentState,
    ProcessOutcome,
};
/// Import the repository command and process spec records.
/// What:
///     `RepositoryCommand` and `ProcessSpec` carry arguments,
///     directory and complete environment.
/// Why:
///     Normalization produces one captured invocation shape for both boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommandSpec } from './process-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_command::RepositoryCommand;
use git_policy_cli_e2e::concurrent_worker_process::ProcessSpec;
use serde::{
    Deserialize,
    Serialize,
};
use std::collections::BTreeMap;
use std::path::Path;

/// What:
///  One captured invocation without its program path.
/// Why:
///  The TypeScript capture logged arguments,
///  working directory and complete environment for each intercepted Git call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { args: readonly string[]; cwd: string; env: Record<string, string> };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct CapturedInvocation {
    /// Argument vector.
    pub args: Vec<String>,
    /// Working directory text normalized to `<root>`.
    pub cwd: String,
    /// Complete environment map normalized to `<root>`.
    pub env: BTreeMap<String, String>,
}

/// What:
///  One captured worktree ledger entry.
/// Why:
///  The fixture stores ledger worktree entries as path and content state objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; content: ContentState }
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ExpectedWorktreeEntry {
    /// Repository path.
    pub path: String,
    /// Content state recorded by the ledger.
    pub content: ContentState,
}

/// What:
///  The normalized ledger snapshot shape of the captured corpus.
/// Why:
///  Worktree entries sort by path and timing fields normalize to zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { worktree; staged; attempts; auxiliaries }
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ExpectedLedger {
    /// Worktree entries sorted by path.
    pub worktree: Vec<ExpectedWorktreeEntry>,
    /// Deliberately staged paths in insertion order.
    pub staged: Vec<String>,
    /// Finished attempts in completion order.
    pub attempts: Vec<AttemptRecord>,
    /// Finished auxiliary commands in completion order.
    pub auxiliaries: Vec<AuxiliaryRecord>,
}

/// What:
///  Normalize environment values to the captured root placeholder.
/// Why:
///  Captured environment maps replace temporary roots with `<root>`.
pub fn normalized_environment(
    root: &Path,
    environment: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut normalized: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in environment {
        normalized.insert(name.clone(), normalize_text(root, value.as_str()));
    }
    return normalized;
}

/// What:
///  Normalize one repository command to the captured invocation shape.
/// Why:
///  Expected invocation rows compare args,
///  cwd and complete environment.
pub fn normalized_command(
    root: &Path,
    command: &RepositoryCommand,
) -> CapturedInvocation {
    return CapturedInvocation {
        args: command.args.clone(),
        cwd: normalize_path(root, command.cwd.as_path()),
        env: normalized_environment(root, &command.env),
    };
}

/// What:
///  Normalize one process spec to the captured invocation shape.
/// Why:
///  Partial staging builds a process spec rather than a repository command.
pub fn normalized_process(
    root: &Path,
    spec: &ProcessSpec,
) -> CapturedInvocation {
    return CapturedInvocation {
        args: spec.args.clone(),
        cwd: normalize_path(root, spec.cwd.as_path()),
        env: normalized_environment(root, &spec.env),
    };
}

/// What:
///  Normalize a ledger snapshot to the captured sorted and zeroed shape.
/// Why:
///  Fixture rows compare worktree entries sorted by path and timing fields at zero.
pub fn normalized_ledger(ledger: &WorkloadLedger) -> ExpectedLedger {
    let snapshot = ledger.snapshot();
    let mut worktree: Vec<ExpectedWorktreeEntry> = Vec::with_capacity(snapshot.worktree.len());
    for (path, content) in snapshot.worktree {
        worktree.push(ExpectedWorktreeEntry {
            path,
            content,
        });
    }
    worktree.sort_by(|left, right| return left.path.cmp(&right.path));
    let mut attempts: Vec<AttemptRecord> = snapshot.attempts;
    for attempt in &mut attempts {
        attempt.started_at = 0.0;
        attempt.outcome.duration_ms = 0.0;
    }
    let mut auxiliaries: Vec<AuxiliaryRecord> = snapshot.auxiliaries;
    for auxiliary in &mut auxiliaries {
        auxiliary.outcome.duration_ms = 0.0;
    }
    return ExpectedLedger {
        worktree,
        staged: snapshot.staged,
        attempts,
        auxiliaries,
    };
}

/// What:
///  Rebuild the failed process outcome from a captured command error message.
/// Why:
///  The fixture stores the final error message rather than separate stream fields.
pub fn failure_outcome(message: &str) -> ProcessOutcome {
    let mut parts = message.splitn(2, '\n');
    let first: &str = parts.next().expect("the error message has a first line");
    let remainder: &str = parts.next().unwrap_or("");
    let code_text: &str = first
        .rsplit(' ')
        .next()
        .expect("the error first line ends with an exit code");
    let exit_code: i64 = code_text
        .parse::<i64>()
        .expect("the captured exit code is an integer");
    return ProcessOutcome {
        exit_code: exit_code as f64,
        signal: None,
        stdout: String::new(),
        stderr: remainder.to_owned(),
        duration_ms: 0.0,
    };
}
