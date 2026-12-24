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

/// What:
///  `ConcurrentCatalogClock` is the trait answering the current reading of a monotonic clock in milliseconds.
///  Its sibling `ElapsedMillisecondsClock` in the runtime module is the monotonic
///  implementation the runner uses in production.
/// Why:
///  `SteppingClock` below implements it with a fixed reading sequence,
///  so a lifecycle test pins a scenario's duration without waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentCatalogClock } from '../concurrent-catalog-scenario-runtime.ts';
/// ```
use super::super::ConcurrentCatalogClock;
/// What:
///  `RunObservation` is everything one finished run reports:
///  attempts,
///  auxiliaries,
///  worktree and staged paths,
///  leftovers,
///  unsettled work,
///  the `fsck` result and the expectations;
///  `AttemptObservation` is one observed attempt,
///  and `FsckObservation` is the `fsck` exit code and output.
///  Its sibling `empty_observation` in another module builds a passing one.
/// Why:
///  the observation helpers in this module build and adjust these three records for lifecycle tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptObservation, FsckObservation, RunObservation } from './commit-invariants-observation.ts';
/// ```
use crate::commit_invariants_observation::{
    AttemptObservation,
    FsckObservation,
    RunObservation,
};
/// What:
///  `CommitShapeTrace` is the committed record of one run's commit shapes:
///  its schema version,
///  source,
///  commit and path counts and the commits themselves.
///  Its sibling `empty_trace` below builds the empty one.
/// Why:
///  the empty trace below is what a lifecycle workload reports as its trace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommitShapeTrace } from './commit-shape-trace.ts';
/// ```
use crate::commit_shape_trace::CommitShapeTrace;
/// What:
///  `scenario_catalog` builds the whole committed scenario catalog from its rows.
///  Its sibling `real_catalog` below calls it for the lifecycle tests.
/// Why:
///  `real_catalog` below reads the real catalog through it,
///  so the tests run the committed entries and not hand-built metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scenarioCatalog } from './concurrent-catalog-scenario-catalog.ts';
/// ```
use crate::concurrent_catalog_scenario_catalog::scenario_catalog;
/// What:
///  `ScenarioDefinition` is one catalog entry's metadata:
///  its unique name,
///  group,
///  summary,
///  minimum Git version,
///  replay-plumbing dependency and expected violations.
///  Its sibling `ScenarioContext` in the same module is what a workload receives instead.
/// Why:
///  `definition_named` and `real_catalog` below answer and walk definitions,
///  and the catalogs' tests pick entries by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioDefinition } from './concurrent-catalog-scenario-types.ts';
/// ```
use crate::concurrent_catalog_scenario_types::ScenarioDefinition;
/// What:
///  `AttemptRecord` is the ledger's record of one finished attempt,
///  `ProcessOutcome` is that attempt's exit code,
///  optional signal,
///  both output streams and duration,
///  and `AttemptMode` says how the attempt selected its content,
///  such as `amend` or `index`.
///  Its sibling `AttemptObservation` above is the observed shape the report reads.
/// Why:
///  the attempt fixtures in this module build these three to plant attempts in a ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptMode, AttemptRecord, ProcessOutcome } from './concurrent-report-ledger-model.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    ProcessOutcome,
};
/// What:
///  `Value` is `serde_json`'s tree for any JSON value,
///  with `Object`,
///  `Array`,
///  `String`,
///  `Number`,
///  `Bool` and `Null` variants.
///  Its sibling in that crate is the `from_str` function that parses text into it.
/// Why:
///  the skip matrix reader below parses the captured fixture document into this tree
///  and walks its rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed: unknown = JSON.parse(text);
/// ```
use serde_json::Value;
/// What:
///  `VecDeque` is a growable queue that pushes and pops at both ends in constant time.
///  Its sibling `Vec` pushes and pops at the end only,
///  and `HashSet` keeps no order at all.
/// Why:
///  `SteppingClock` below stores its readings as a queue and pops the next one from the front,
///  keeping the last reading for every later read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readings: number[] = [...];
/// ```
use std::collections::VecDeque;
/// What:
///  `Future` is the standard trait of an operation that answers later,
///  which `async` blocks implement.
///  Its sibling `Pin` in the runtime module holds one in place.
/// Why:
///  `block_on` below accepts any function that produces one of these,
///  which is what the lifecycle runner's async entry point returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<T>
/// ```
use std::future::Future;
/// What:
///  `PathBuf` is an owned,
///  growable filesystem path.
///  Its sibling `Path` is a borrowed slice of one,
///  and `String` is plain text with no path rules.
/// Why:
///  the scratch work root below returns its disposable folder as an owned path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// What:
///  `Mutex` is a lock that lets one thread at a time read or change a value,
///  guarding the value it holds.
///  Its sibling `RwLock` allows several readers at once but only one writer.
/// Why:
///  `SteppingClock` below holds its reading queue behind one `Mutex`,
///  so its clock method can pop a reading through a shared reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let readings: number[] = [...];
/// ```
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

/// What:
///  This `impl` block gives `SteppingClock` its constructor,
///  which turns a slice of readings into the queue the clock pops from.
/// Why:
///  each test names the exact readings its scenario's start and end should get,
///  so the reported duration is a value the test chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SteppingClock {
///   constructor(values: number[]) { ... }
/// }
/// ```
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

/// What:
///  This `impl` block makes `SteppingClock` a `ConcurrentCatalogClock`:
///  `now_milliseconds` pops the next reading from the front of the queue,
///  and repeats the last one once only one is left.
/// Why:
///  a scenario reads the clock at its start and at its end,
///  so a two-reading sequence pins its whole duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SteppingClock implements ConcurrentCatalogClock {
///   nowMilliseconds() { return readings.length > 1 ? readings.shift()! : readings[0]; }
/// }
/// ```
impl ConcurrentCatalogClock for SteppingClock {
    /// What:
    ///  `now_milliseconds` locks the reading queue,
    ///  pops the front reading while more than one is queued,
    ///  and otherwise answers the single reading left.
    /// Why:
    ///  a two-reading clock then gives its first value at the start and its second at the end of a scenario,
    ///  and a one-reading clock gives the same value both times.
    fn now_milliseconds(&self) -> f64 {
        let mut queue = self
            .values
            .lock()
            .expect("the stepping clock lock is unpoisoned");
        if queue.len() > 1 {
            return queue.pop_front().expect("the queue holds a reading");
        }
        return *queue.front().expect("the stepping clock has a reading");
    }
}
