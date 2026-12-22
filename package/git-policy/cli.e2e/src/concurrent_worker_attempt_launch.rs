//! What:
//!  Commit attempt launch,
//!  settlement with ledger updates and auxiliary wrapper commands.
//! Why:
//!  The TypeScript worker records each attempt's captured paths,
//!  head,
//!  branch,
//!  token and outcome in one ledger record,
//!  and runs non-commit wrapper commands as auxiliary records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './worker-fixture.ts': StartedAttempt, PendingAttempt, trackAttempt, startAttempt, runWrapper
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    AuxiliaryRecord,
    CapturedPath,
    ProcessOutcome,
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
    read_index_entry,
    read_worktree,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::collections::BTreeMap;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::path::PathBuf;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::sync::Mutex;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::sync::OnceLock;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::time::Instant;

/// What:
///  The wrapper program name the TypeScript worker starts through PATH.
/// Why:
///  Explicit and amend attempts and auxiliary commands use plain `git`,
///  while foreign commits use the repository's real Git path.
pub const GIT_PROGRAM: &str = "git";

/// What:
///  The harness's monotonic origin for attempt start times.
/// Why:
///  `AttemptRecord.startedAt` is monotonic harness time,
///  and a single process-wide origin keeps later attempts ordered after earlier ones.
static HARNESS_ORIGIN: OnceLock<Instant> = OnceLock::new();

/// What:
///  Attempt fields known before the process settles.
/// Why:
///  The same fields feed `AttemptRecord` when the process outcome arrives,
///  and the ledger never sees a partial record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingAttempt = Omit<AttemptRecord, 'killed' | 'outcome' | 'startedAt'>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct PendingAttempt {
    /// Unique label within the scenario.
    pub label: String,
    /// Message token that identifies the attempt's commit.
    pub token: String,
    /// Selection mode.
    pub mode: AttemptMode,
    /// Paths a landed commit may change.
    pub selected_paths: Vec<String>,
    /// Bytes captured at invocation.
    pub captured: Vec<CapturedPath>,
    /// `HEAD` read immediately before the process started.
    pub head_before: String,
    /// Branch `HEAD` named at invocation.
    pub expected_branch: String,
    /// Whether auto-push applies to this attempt.
    pub requires_remote: bool,
}

/// What:
///  A started attempt that records itself when its process settles.
/// Why:
///  Scenarios keep the handle to kill the process or await its recorded outcome,
///  while the ledger receives exactly one finished record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { token, running, kill(), finished: Promise<AttemptRecord> }
/// ```
pub struct StartedAttempt {
    /// Attempt fields captured before the process started.
    pending: PendingAttempt,
    /// Running process handle.
    running: Box<dyn RunningWorkerProcess>,
    /// Monotonic start time in milliseconds.
    started_at: f64,
    /// Whether the harness deliberately killed this attempt.
    killed: AtomicBool,
    /// The finished record once settlement has been observed.
    recorded: Mutex<Option<AttemptRecord>>,
}

/// What:
///  Implementation of the trait for this type.
/// Why:
///  The methods answer the trait contract.
impl StartedAttempt {
    /// What:
    ///  Return the message token of this attempt.
    /// Why:
    ///  The token is the attempt handle's public identity before settlement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempt.token
    /// ```
    pub fn token(&self) -> &str {
        return self.pending.token.as_str();
    }

    /// What:
    ///  Borrow the running process handle.
    /// Why:
    ///  Callers that coordinate barriers inspect settlement or signal the process through the handle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempt.running
    /// ```
    pub fn running(&self) -> &dyn RunningWorkerProcess {
        return self.running.as_ref();
    }

    /// What:
    ///  Kill the process tree and record the attempt as deliberately killed.
    /// Why:
    ///  A process that already settled keeps its real outcome;
    ///  only an unsettled attempt counts as killed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (running.isSettled()) return;
    /// state.killed = true;
    /// running.killGroup();
    /// ```
    pub async fn kill(&self) -> Result<(), String> {
        if self.running.is_settled() {
            return Ok(());
        }
        self.killed.store(true, Ordering::SeqCst);
        return self.running.kill().await;
    }

    /// What:
    ///  Await settlement and add the finished attempt to the ledger once.
    /// Why:
    ///  The returned record carries outcome,
    ///  start time and kill flag,
    ///  and repeated waits return the same record without adding it twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// state.killed = ...; const attempt = { ...pending, startedAt, outcome: await running.outcome, killed };
    /// ledger.addAttempt(attempt); return attempt;
    /// ```
    pub async fn finish(&self, ledger: &mut WorkloadLedger) -> Result<AttemptRecord, String> {
        let outcome: ProcessOutcome = self.running.settle().await?;
        let record = AttemptRecord {
            label: self.pending.label.clone(),
            token: self.pending.token.clone(),
            mode: self.pending.mode,
            selected_paths: self.pending.selected_paths.clone(),
            captured: self.pending.captured.clone(),
            started_at: self.started_at,
            head_before: self.pending.head_before.clone(),
            expected_branch: self.pending.expected_branch.clone(),
            outcome,
            killed: self.killed.load(Ordering::SeqCst),
            requires_remote: self.pending.requires_remote,
        };
        let mut slot = match self.recorded.lock() {
            Ok(guard) => guard,
            Err(_) => return Err(String::from("the attempt record lock is poisoned")),
        };
        if let Some(existing) = slot.as_ref() {
            return Ok(existing.clone());
        }
        *slot = Some(record.clone());
        ledger.add_attempt(record.clone());
        return Ok(record);
    }
}

/// What:
///  Read the monotonic harness time in milliseconds.
/// Why:
///  Attempt records keep a monotonic start time independent of wall-clock changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now()
/// ```
pub(crate) fn monotonic_milliseconds() -> f64 {
    let origin: &Instant = HARNESS_ORIGIN.get_or_init(Instant::now);
    return origin.elapsed().as_secs_f64() * 1000.0;
}

/// What:
///  Wrap a started process into an attempt that records itself on settlement.
/// Why:
///  Launch functions share settlement,
///  kill and ledger recording without repeating the bookkeeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// trackAttempt({ ledger, pending, running });
/// ```
pub fn track_attempt(
    pending: PendingAttempt,
    running: Box<dyn RunningWorkerProcess>,
    started_at: f64,
) -> StartedAttempt {
    return StartedAttempt {
        pending,
        running,
        started_at,
        killed: AtomicBool::new(false),
        recorded: Mutex::new(None),
    };
}

/// What:
///  Build the mode-specific commit arguments.
/// Why:
///  Explicit and amend commits pass their paths after `--`,
///  and index commits pass `--no-only`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { explicit: ['--', ...paths], amend: ['--amend', '--', ...paths], index: ['--no-only'] }[mode]
/// ```
fn mode_arguments(
    mode: AttemptMode,
    paths: &[String],
) -> Result<Vec<String>, String> {
    return match mode {
        AttemptMode::Explicit => {
            let mut arguments: Vec<String> = Vec::with_capacity(paths.len() + 1);
            arguments.push(String::from("--"));
            arguments.extend(paths.iter().cloned());
            Ok(arguments)
        }
        AttemptMode::Amend => {
            let mut arguments: Vec<String> = Vec::with_capacity(paths.len() + 2);
            arguments.push(String::from("--amend"));
            arguments.push(String::from("--"));
            arguments.extend(paths.iter().cloned());
            Ok(arguments)
        }
        AttemptMode::Index => Ok(vec![String::from("--no-only")]),
        AttemptMode::Foreign => Err(String::from(
            "a foreign commit starts through start_foreign_commit",
        )),
    };
}

/// What:
///  Start a wrapper commit attempt and capture its paths and head before launch.
/// Why:
///  Explicit and amend commits capture worktree bytes,
///  index commits capture stage-zero index bytes,
///  and every attempt reads `HEAD` before starting Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startAttempt({ repository, ledger, label, paths, mode, env, extraArgs });
/// ```
pub async fn start_attempt(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    label: &str,
    paths: &[String],
    mode: AttemptMode,
    env: &BTreeMap<String, String>,
    extra_args: &[String],
) -> Result<StartedAttempt, String> {
    if mode == AttemptMode::Foreign {
        return Err(String::from(
            "a foreign commit starts through start_foreign_commit",
        ));
    }
    let mut captured: Vec<CapturedPath> = Vec::with_capacity(paths.len());
    for path in paths {
        if mode == AttemptMode::Index {
            captured.push(read_index_entry(process, repository, path).await?);
        } else {
            captured.push(read_worktree(repository, path).await?);
        }
    }
    let head_before: String = real_git_output(process, repository, &["rev-parse", "HEAD"])
        .await?
        .trim()
        .to_owned();
    let token: String = attempt_token(label);
    let message: String = format!("e2e {label} [{token}]");
    let mut arguments: Vec<String> = vec![
        String::from("commit"),
        String::from("--quiet"),
        String::from("--message"),
        message,
    ];
    arguments.extend(extra_args.iter().cloned());
    arguments.extend(mode_arguments(mode, paths)?);
    let mut attempt_env: BTreeMap<String, String> = repository.wrapper_environment().clone();
    for (name, value) in env {
        attempt_env.insert(name.clone(), value.clone());
    }
    attempt_env.insert(String::from("E2E_TOKEN"), token.clone());
    let spec = ProcessSpec {
        command: PathBuf::from(GIT_PROGRAM),
        args: arguments,
        cwd: repository.worktree().to_path_buf(),
        env: attempt_env,
    };
    let running: Box<dyn RunningWorkerProcess> = process.start(&spec).await?;
    let pending = PendingAttempt {
        label: label.to_owned(),
        token,
        mode,
        selected_paths: paths.to_vec(),
        captured,
        head_before,
        expected_branch: repository.branch().to_owned(),
        requires_remote: mode != AttemptMode::Amend,
    };
    return Ok(track_attempt(
        pending,
        running,
        monotonic_milliseconds(),
    ));
}

/// What:
///  Run one wrapper command to settlement and record it as an auxiliary.
/// Why:
///  Observation checks auxiliary wrapper commands against their required success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runWrapper({ repository, ledger, label, args, mustSucceed });
/// ```
pub async fn run_wrapper(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    ledger: &mut WorkloadLedger,
    label: &str,
    args: &[String],
    must_succeed: bool,
) -> Result<ProcessOutcome, String> {
    let spec = ProcessSpec {
        command: PathBuf::from(GIT_PROGRAM),
        args: args.to_vec(),
        cwd: repository.worktree().to_path_buf(),
        env: repository.wrapper_environment().clone(),
    };
    let running: Box<dyn RunningWorkerProcess> = process.start(&spec).await?;
    let outcome: ProcessOutcome = running.settle().await?;
    ledger.add_auxiliary(AuxiliaryRecord {
        label: label.to_owned(),
        outcome: outcome.clone(),
        must_succeed,
        wrapper: true,
    });
    return Ok(outcome);
}

/// What:
///  Controls that replay the captured launch and editor-attempt cases.
/// Why:
///  The fixture covers argument order,
///  complete environments,
///  captures,
///  ledger records and kill behavior without a wrapper service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_worker_launch_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_worker_launch_tests.rs"]
mod tests;

/// What:
///  Negative and repeated-settlement controls for launch functions.
/// Why:
///  Refused starts and modes must leave the ledger and invocation log unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_worker_launch_negative_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_worker_launch_negative_tests.rs"]
mod negative_tests;
