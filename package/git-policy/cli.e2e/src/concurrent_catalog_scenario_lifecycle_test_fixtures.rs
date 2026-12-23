//! What:
//!  Deterministic clocks,
//!  observations and catalog lookup helpers for scenario lifecycle tests.
//! Why:
//!  Lifecycle tests pin skip rows,
//!  timing,
//!  notes and verdicts without live Git or services.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // injectable clock and observation fixtures
//! ```

use super::super::ConcurrentCatalogClock;
use crate::commit_invariants_observation::{
    AttemptObservation,
    FsckObservation,
    RunObservation,
};
use crate::commit_shape_trace::CommitShapeTrace;
use crate::concurrent_catalog_scenario_catalog::scenario_catalog;
use crate::concurrent_catalog_scenario_types::ScenarioDefinition;
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    ProcessOutcome,
};
use serde_json::Value;
use std::collections::VecDeque;
use std::future::Future;
use std::path::PathBuf;
use std::sync::Mutex;

/// What:
///  Run one future on a current-thread Tokio runtime.
/// Why:
///  Lifecycle tests block on the async runner without extra threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await promise;
/// ```
pub fn block_on<F: Future>(future: F) -> F::Output {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the current-thread test runtime builds");
    return runtime.block_on(future);
}

/// What:
///  Build an empty committed trace for workloads that do not inspect it.
/// Why:
///  Lifecycle tests exercise repository,
///  timeout and verdict behavior rather than trace replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { schemaVersion: 1, source: '', commitCount: 0, pathCount: 0, commits: [] }
/// ```
pub fn empty_trace() -> CommitShapeTrace {
    return CommitShapeTrace {
        schema_version: 1,
        source: String::new(),
        commit_count: 0,
        path_count: 0,
        commits: Vec::new(),
    };
}

/// What:
///  Create a disposable work root under the crate target folder.
/// Why:
///  Scenario roots must not land in the process folder or the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.mkdtemp(join(crateRoot, 'target', 'lifecycle-'))
/// ```
pub fn scratch_work_root() -> tempfile::TempDir {
    let parent: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&parent).expect("the crate target folder exists");
    return tempfile::tempdir_in(parent).expect("a disposable work root is created");
}

/// What:
///  Find one catalog entry by name.
/// Why:
///  Lifecycle tests run real catalog definitions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// SCENARIO_CATALOG.find(d => d.name === name)
/// ```
pub fn definition_named<'a>(
    catalog: &'a [ScenarioDefinition],
    name: &str,
) -> &'a ScenarioDefinition {
    return catalog
        .iter()
        .find(|entry| return entry.name == name)
        .expect("the named scenario is in the catalog");
}

/// What:
///  Read the real catalog for lifecycle tests.
/// Why:
///  Tests select entries from the committed catalog rather than hand-built metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// SCENARIO_CATALOG
/// ```
pub fn real_catalog() -> Vec<ScenarioDefinition> {
    return scenario_catalog();
}

/// What:
///  Read the captured skip matrix rows.
/// Why:
///  Each skipped row pins the exact skip result before any side effect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('skip-matrix.json', 'utf8')).rows
/// ```
pub fn skip_matrix_rows() -> Vec<Value> {
    let root: Value = serde_json::from_str(include_str!(
        "../fixtures/concurrent-catalog/skip-matrix.json"
    ))
    .expect("the skip matrix fixture is JSON");
    return root["rows"]
        .as_array()
        .expect("matrix rows are a list")
        .clone();
}

/// What:
///  Empty observation that satisfies every invariant.
/// Why:
///  Deterministic tests start from a clean observation and add one condition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { attempts: [], auxiliaries: [], worktree: [], staged: [], leftovers: [], unsettledWork: [], fsck: { exitCode: 0, output: '' }, expectations: [] }
/// ```
pub fn empty_observation() -> RunObservation {
    return RunObservation {
        attempts: Vec::new(),
        auxiliaries: Vec::new(),
        worktree: Vec::new(),
        staged: Vec::new(),
        leftovers: Vec::new(),
        unsettled_work: Vec::new(),
        fsck: FsckObservation {
            exit_code: 0,
            output: String::new(),
        },
        expectations: Vec::new(),
    };
}

/// What:
///  Build one simple ledger attempt record.
/// Why:
///  Lifecycle tests set labels,
///  exit codes and failure stderr for notes and digests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function attempt(label, exitCode, killed, stderr): AttemptRecord
/// ```
pub fn attempt_record(
    label: &str,
    exit_code: f64,
    killed: bool,
    stderr: &str,
) -> AttemptRecord {
    return AttemptRecord {
        label: label.to_owned(),
        token: format!("{label}-token"),
        mode: AttemptMode::Explicit,
        selected_paths: Vec::new(),
        captured: Vec::new(),
        started_at: 0.0,
        head_before: "0000000000000000000000000000000000000000".to_owned(),
        expected_branch: String::from("main"),
        outcome: ProcessOutcome {
            exit_code,
            signal: None,
            stdout: String::new(),
            stderr: stderr.to_owned(),
            duration_ms: 1.0,
        },
        killed,
        requires_remote: false,
    };
}

/// What:
///  Build one simple attempt observation.
/// Why:
///  Lifecycle tests set result summary fields without constructing landings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function attemptObservation(label, exitCode, killed): AttemptObservation
/// ```
pub fn attempt_observation(
    label: &str,
    exit_code: i32,
    killed: bool,
) -> AttemptObservation {
    return AttemptObservation {
        label: label.to_owned(),
        exit_code,
        killed,
        selected_paths: Vec::new(),
        landings: Vec::new(),
        event_issues: Vec::new(),
        landed_event_oid: None,
        requires_remote: false,
        push_rejection_surfaced: false,
    };
}

/// What:
///  A clock returning a fixed sequence of millisecond readings.
/// Why:
///  Tests pin duration calculation without depending on wall time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clock = { values: [100, 250], nowMilliseconds() { return this.values.shift() ?? last; } };
/// ```
pub struct SteppingClock {
    /// Readings in order;
    /// the last reading repeats when only one value remains.
    values: Mutex<VecDeque<f64>>,
}

impl SteppingClock {
    /// What:
    ///  Build a clock from its reading sequence.
    /// Why:
    ///  Each scenario reads the clock once at start and once when it ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SteppingClock([100, 250])
    /// ```
    pub fn new(values: &[f64]) -> Self {
        return Self {
            values: Mutex::new(values.iter().copied().collect()),
        };
    }
}

impl ConcurrentCatalogClock for SteppingClock {
    fn now_milliseconds(&self) -> f64 {
        let mut queue = self.values.lock().expect("the stepping clock lock is unpoisoned");
        if queue.len() > 1 {
            return queue.pop_front().expect("the queue holds a reading");
        }
        return *queue.front().expect("the stepping clock has a reading");
    }
}
