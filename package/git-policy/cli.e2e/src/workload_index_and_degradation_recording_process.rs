//! What:
//!  A deterministic recording process stand-in for the captured workload cases.
//! Why:
//!  The fixture pins wrapper and real-Git arguments,
//!  directories,
//!  environments,
//!  exits and editor barrier markers without starting Git or a wrapper service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // inert stand-in programs that answer from a mode file and log each invocation
//! ```

/// Import the worker process boundary types.
/// What:
///     `ConcurrentWorkerProcess`,
/// `ProcessSpec`,
/// `RunningWorkerProcess` and `WorkerFuture` are the typed start and query contract.
/// Why:
///     Workloads depend on this trait instead of the concrete supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WorkerProcess { start; readBytes; checkedOutput }
/// ```
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
/// Import path normalization helpers.
/// What:
///     `normalize_path` and `normalize_root` replace the disposable root with `<root>`.
/// Why:
///     Captured invocations hold normalized paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.split(root).join('<root>')
/// ```
use crate::concurrent_worker_test_support::{
    normalize_path,
    normalize_root,
};
/// Import the captured invocation record.
/// What:
///     `FixtureInvocation` is the typed invocation shape the fixture stores.
/// Why:
///     Tests sort and compare recorded invocations against the fixture rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind; command; args; cwd; env }
/// ```
use crate::workload_index_and_degradation_reference_fixtures::FixtureInvocation;
/// Import the sorted environment map,
/// paths and the invocation lock.
/// What:
///     `BTreeMap<String, String>` is the sorted environment map,
///     `Path` and `PathBuf` name program paths and `Mutex` protects the recorded list.
/// Why:
///     Invocation environments and concurrent recordings need these types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // single-threaded invocation log
/// ```
use std::collections::BTreeMap;
/// What:
///     `Path` is a borrowed filesystem path used here for the disposable case root;
///     its sibling `PathBuf` would own a copy this stand-in never needs.
/// Why:
///     the stand-in derives normalized paths from one borrowed root.
use std::path::Path;
/// What:
///     `Mutex` is the mutual-exclusion lock that guards the shared invocation list;
///     its sibling `RefCell` would not be safe to share across threads.
/// Why:
///     the recorded invocations vector is written from concurrent calls.
use std::sync::Mutex;

/// Import the answer builders for wrapper and real-Git commands.
/// What:
///     The child module implements `answer_wrapper` and `answer_real_git` for this type.
/// Why:
///     Splitting the response table keeps each source file under the line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stand-in response table
/// ```
#[path = "workload_index_and_degradation_recording_answers.rs"]
mod answers;

/// What:
///  The stand-in behavior selected by a captured fixture mode word.
/// Why:
///  Each rejected and accepted path has one explicit mode instead of hidden state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandinMode = string;
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StandinMode {
    /// Index writer accepted path with successful adds and commits.
    IndexWritersNormal,
    /// Index writer with a staged blob id that differs from the worktree.
    StagedLost,
    /// Index writer whose commits exit one with stdout and stderr.
    CommitsFail,
    /// Index writer whose adds exit 128.
    AddsFail,
    /// Index writer whose stage inspection refuses.
    IndexQueryFails,
    /// Fails-fast accepted path.
    FailsFastNormal,
    /// Fails-fast held commit that settles without writing its marker.
    NoMarker,
    /// Fails-fast whose head read after release returns a moved head.
    HeadMoves,
    /// Fails-fast whose winner commit refuses.
    WinnerFails,
    /// Fails-fast whose head read after release refuses.
    HeadReadFails,
    /// Burst where even workers land and odd workers fail fast.
    BurstEven,
    /// Burst where every worker lands.
    AllLand,
    /// Burst where every worker fails with another finding.
    BadFailures,
    /// Burst whose real-Git head reads refuse.
    RealGitFails,
}

/// What:
///  Map a captured scenario and mode word to one stand-in mode.
/// Why:
///  Unknown combinations are rejected instead of guessing a response.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const modes = { 'interleaved-index-writers': { normal: ... } };
/// ```
pub(crate) fn mode_for_case(
    scenario: &str,
    mode: &str,
) -> Result<StandinMode, String> {
    return match (scenario, mode) {
        ("interleaved-index-writers", "normal") => Ok(StandinMode::IndexWritersNormal),
        ("interleaved-index-writers", "staged-lost") => Ok(StandinMode::StagedLost),
        ("interleaved-index-writers", "commits-fail") => Ok(StandinMode::CommitsFail),
        ("interleaved-index-writers", "adds-fail") => Ok(StandinMode::AddsFail),
        ("interleaved-index-writers", "index-query-fails") => Ok(StandinMode::IndexQueryFails),
        ("replay-unavailable-fails-fast", "normal") => Ok(StandinMode::FailsFastNormal),
        ("replay-unavailable-fails-fast", "no-marker") => Ok(StandinMode::NoMarker),
        ("replay-unavailable-fails-fast", "head-moves") => Ok(StandinMode::HeadMoves),
        ("replay-unavailable-fails-fast", "winner-fails") => Ok(StandinMode::WinnerFails),
        ("replay-unavailable-fails-fast", "head-read-fails") => Ok(StandinMode::HeadReadFails),
        ("replay-unavailable-disjoint-burst", "burst-even") => Ok(StandinMode::BurstEven),
        ("replay-unavailable-disjoint-burst", "all-land") => Ok(StandinMode::AllLand),
        ("replay-unavailable-disjoint-burst", "bad-failures") => Ok(StandinMode::BadFailures),
        ("replay-unavailable-disjoint-burst", "realgit-fails") => Ok(StandinMode::RealGitFails),
        _ => Err(format!("unknown stand-in case {scenario}/{mode}")),
    };
}

/// What:
///  Recording worker process stand-in for the captured workload cases.
/// Why:
///  It records every start and query and answers from one selected mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // inert wrapper and real-Git stand-ins recording arguments, directory and environment
/// ```
pub(crate) struct WorkloadRecordingProcess {
    /// Selected behavior mode.
    pub(crate) mode: StandinMode,
    /// Recorded process specifications in call order.
    pub(crate) invocations: Mutex<Vec<ProcessSpec>>,
}

/// Methods that record and answer one stand-in invocation.
impl WorkloadRecordingProcess {
    /// What:
    ///  Clone one specification into the recorded list.
    /// Why:
    ///  Tests compare wrapper and real-Git invocations after the run returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// invocations.push(spec);
    /// ```
    fn record(
        &self,
        spec: &ProcessSpec,
    ) {
        let mut guard = match self.invocations.lock() {
            Ok(found) => found,
            Err(_poisoned) => return,
        };
        guard.push(spec.clone());
    }

    /// What:
    ///  Build the normalized invocation records for comparison.
    /// Why:
    ///  The fixture stores `<root>` in paths and environments and sorts rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rows.sort(compareJSON).map(normalizeRoot)
    /// ```
    pub(crate) fn normalized_invocations(
        &self,
        root: &Path,
    ) -> Vec<FixtureInvocation> {
        let guard = match self.invocations.lock() {
            Ok(found) => found,
            Err(_poisoned) => return Vec::new(),
        };
        let mut rows: Vec<FixtureInvocation> = Vec::with_capacity(guard.len());
        for spec in guard.iter() {
            let is_wrapper: bool = spec.command.as_os_str() == "git";
            let kind: String = if is_wrapper {
                String::from("wrapper")
            } else {
                String::from("real-git")
            };
            let mut env: BTreeMap<String, String> = BTreeMap::new();
            for (name, value) in &spec.env {
                env.insert(name.clone(), normalize_root(value.as_str(), root));
            }
            rows.push(FixtureInvocation {
                kind,
                command: normalize_path(spec.command.as_path(), root),
                args: spec.args.clone(),
                cwd: normalize_path(spec.cwd.as_path(), root),
                env,
            });
        }
        rows.sort();
        return rows;
    }
}

/// What:
///  Implementation of the worker process boundary for the stand-in.
/// Why:
///  The workloads run through one typed seam shared with production supervision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = { start, readBytes, checkedOutput };
/// ```
impl ConcurrentWorkerProcess for WorkloadRecordingProcess {
    /// What:
    ///  Record one started command and return its stand-in handle.
    /// Why:
    ///  Wrapper adds and commits start through this operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const running = startProcess(spec);
    /// ```
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        return Box::pin(async move {
            self.record(spec);
            if spec.command.as_os_str() == "git" {
                return self.answer_wrapper(spec);
            }
            return Err(format!(
                "unexpected started program: {}",
                spec.command.display()
            ));
        });
    }

    /// What:
    ///  Record and reject an unsupported byte read.
    /// Why:
    ///  These three scenarios capture explicit paths and never read index blobs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runBytes(spec);
    /// ```
    fn read_bytes<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        return Box::pin(async move {
            self.record(spec);
            return Err(format!(
                "unexpected byte read: {} {}",
                spec.command.display(),
                spec.args.join(" ")
            ));
        });
    }

    /// What:
    ///  Record and answer one real-Git checked query.
    /// Why:
    ///  Head reads and index checks use this operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runChecked(spec);
    /// ```
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        return Box::pin(async move {
            self.record(spec);
            if spec.command.as_os_str() == "git" {
                return Err(format!("unexpected wrapper query: {}", spec.args.join(" ")));
            }
            return self.answer_real_git(spec);
        });
    }
}
