//! What:
//!  The sequential and concurrent trace replay workloads.
//! Why:
//!  Both select a seeded trace window,
//!  seed pre-existing paths through real Git,
//!  replay planned operations and return their expectation records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // traceSequential and traceConcurrent from the two scenario files
//! ```

/// Import the committed trace model and its change shapes.
/// What:
///     `CommitShapeTrace` is the parsed committed trace,
///     `ShapeChange` holds one change and `ShapeChangeKind` and `ShapeMode` are its closed change and tree mode enums.
/// Why:
///     The scenario context carries the committed trace document,
///     and the replay planner consumes boundary records converted from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommitShapeTrace, ShapeChange, ShapeChangeKind, ShapeMode } from './commit-shape-trace-fixture.ts';
/// ```
use crate::commit_shape_trace::{
    CommitShapeTrace,
    ShapeChange,
    ShapeChangeKind,
    ShapeMode,
};
/// Import the trace replay boundary records and enums.
/// What:
///     `TraceReplayTrace`,
///     `TraceReplayCommitShape`,
///     `TraceReplayShapeChange`,
///     `TraceReplayChangeKind` and `TraceReplayShapeMode` are the planner's input types.
/// Why:
///     The replay modules use these boundary records instead of reading miner document types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommitShape } from './commit-shape-trace-fixture.ts';
/// ```
use crate::trace_replay_committed_shapes::{
    TraceReplayChangeKind,
    TraceReplayCommitShape,
    TraceReplayShapeChange,
    TraceReplayShapeMode,
    TraceReplayTrace,
};
/// Import window selection and operation planning.
/// What:
///     `select_trace_window` chooses eligible trace commits,
///     and `plan_trace_operations` turns them into operations and seed files.
/// Why:
///     The workloads reuse the merged pure planning implementation instead of copying its rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planTraceOperations, selectTraceWindow } from './trace-replay-fixture.ts';
/// ```
use crate::trace_replay_planning::plan_trace_operations;
/// What:
/// `select_trace_window` chooses the eligible trace commits for one scenario window;
/// its sibling the whole trace would include commits outside the window.
/// Why:
/// both trace scenarios select their trace commits through this helper.
use crate::trace_replay_window::select_trace_window;
/// Import the trace seeding helper and change cap constant.
/// What:
///     `seed_trace_paths` writes and commits seed files through real Git,
///     and `TRACE_MAX_CHANGES` is the per-commit change cap.
/// Why:
///     Both trace scenarios seed exactly the planned pre-existing paths before replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { seedTracePaths, TRACE_MAX_CHANGES } from './scenario-setup-fixture.ts';
/// ```
use crate::scenario_preparation_constants::TRACE_MAX_CHANGES;
/// What:
/// `seed_trace_paths` writes and commits the planned pre-existing seed files through real Git;
/// its sibling the replay itself expects those files to exist already.
/// Why:
/// both trace scenarios seed their pre-existing paths before replay.
use crate::scenario_preparation_trace_seeding::seed_trace_paths;
/// Import the expectation record type and helpers.
/// What:
///     `Expectations` is the scenario workload result list,
///     `all_succeeded` and `landed_or_conflicted` build the expectation records and
///     `ALL_COMMITS_SUCCEED_NAME` names them.
/// Why:
///     The sequential trace scenario accepts only zero exits,
///     while concurrent replay also accepts reported conflicts and accepted outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allSucceeded, landedOrConflicted } from './scenario-expectation-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_outcome::{
    ALL_COMMITS_SUCCEED_NAME,
    all_succeeded,
    landed_or_conflicted,
};
/// What:
/// `Expectations` is the scenario workload result list;
/// its sibling a single boolean would lose the named expectation rows.
/// Why:
/// the trace scenarios return their expectation list in this type.
use crate::concurrent_catalog_scenario_types::Expectations;
/// Import the mutable ledger and seeded random source.
/// What:
///     `WorkloadLedger` records writes,
///     staging,
///     attempts and auxiliaries,
///     and `SeededRandom` derives the window fork and per-change forks.
/// Why:
///     Trace seeding and operation execution update the ledger and draw seeded content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkloadLedger } from './ledger-fixture.ts';
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
/// `SeededRandom` forks the window source and per-change sources;
/// its sibling a fixed seed would not vary with the printed number.
/// Why:
/// the trace scenarios derive their window and change contents from this source.
use crate::seeded_random::SeededRandom;
/// Import the worker process and repository traits.
/// What:
///     `ConcurrentWorkerProcess` starts commands and `ConcurrentWorkerRepository` exposes repository metadata.
/// Why:
///     The trace workloads are parameterized over the existing worker interfaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process';
/// import type { ConcurrentWorkerRepository } from './worker-repository';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// What:
/// `ConcurrentWorkerRepository` is the repository metadata trait a worker invocation reads;
/// its sibling a concrete repository would need the live Git folders.
/// Why:
/// the trace scenarios read the worktree and environments through this trait.
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
/// Import the process command adapter and connection seam.
/// What:
///     `WorkerProcessCommands` adapts the worker process to repository commands,
///     and `RunningConnectionWait` observes attempt connection.
/// Why:
///     Trace seeding runs real Git commands through the worker interface and replay waits at the seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // realGit and waitForConnection
/// ```
use super::connection::{
    RunningConnectionWait,
    WorkerProcessCommands,
};
/// Import the bounded trace operation runner.
/// What:
///     `run_trace_operations` applies planned operations with a given concurrency bound.
/// Why:
///     Both trace scenarios share that execution adapter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTraceOperations } from './trace-execution-fixture.ts';
/// ```
use super::trace_runner::run_trace_operations;
/// Import the shared trace constants.
/// What:
///     `BASELINE_TRACE_COMMITS`,
/// `CONCURRENT_TRACE_COMMITS`,
/// `BASELINE_TRACE_CONCURRENCY` and `TRACE_CONCURRENCY` bound each workload.
/// Why:
///     The window lengths and in-flight bounds are fixed by the TypeScript definitions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASELINE_TRACE_COMMITS = 12;
/// const CONCURRENT_TRACE_COMMITS = 16;
/// ```
use super::{
    BASELINE_TRACE_COMMITS,
    BASELINE_TRACE_CONCURRENCY,
    CONCURRENT_TRACE_COMMITS,
    TRACE_CONCURRENCY,
};

/// What:
///  Map a miner change kind to the replay change kind.
/// Why:
///  The planner and executor read the replay enum while the scenario context holds the miner document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// change.kind // 'add' | 'delete' | 'modify' | 'rename'
/// ```
fn replay_kind_of(kind: ShapeChangeKind) -> TraceReplayChangeKind {
    return match kind {
        ShapeChangeKind::Add => TraceReplayChangeKind::Add,
        ShapeChangeKind::Delete => TraceReplayChangeKind::Delete,
        ShapeChangeKind::Modify => TraceReplayChangeKind::Modify,
        ShapeChangeKind::Rename => TraceReplayChangeKind::Rename,
    };
}

/// What:
///  Map a miner tree mode to the replay tree mode.
/// Why:
///  Eligibility checks the replay enum while the committed trace stores the miner enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// change.mode // 'executable' | 'file' | 'gitlink' | 'symlink'
/// ```
fn replay_mode_of(mode: ShapeMode) -> TraceReplayShapeMode {
    return match mode {
        ShapeMode::Executable => TraceReplayShapeMode::Executable,
        ShapeMode::File => TraceReplayShapeMode::File,
        ShapeMode::Gitlink => TraceReplayShapeMode::Gitlink,
        ShapeMode::Symlink => TraceReplayShapeMode::Symlink,
    };
}

/// What:
///  Convert one committed change shape into a replay shape change.
/// Why:
///  The boundary carries numeric JavaScript number spelling and the replay change kind and mode enums.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: change.kind, path: change.path, from: change.from, mode: change.mode, size: change.size, binary: change.binary, added: change.added, deleted: change.deleted }
/// ```
fn replay_shape_of(change: &ShapeChange) -> TraceReplayShapeChange {
    // What: Convert the miner change kind to the replay change kind.
    // Why: Planning and content synthesis dispatch on the replay enum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = change.kind;
    // ```
    let kind: TraceReplayChangeKind = replay_kind_of(change.kind);
    // What: Widen the path ID to a double like the JavaScript number the reference reads.
    // Why: Trace path spelling depends on the exact numeric value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = change.path;
    // ```
    let path: f64 = change.path as f64;
    // What: Convert an optional rename source path ID to a double.
    // Why: A present source path changes seeds,
    //  writes and selected paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const from = change.from === undefined ? undefined : change.from;
    // ```
    let from: Option<f64> = change.from.map(|value| return value as f64);
    // What: Convert the tree mode to the replay mode enum.
    // Why: Eligibility accepts only plain files and executables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = change.mode;
    // ```
    let mode: TraceReplayShapeMode = replay_mode_of(change.mode);
    // What: Convert recorded size and line counts to doubles.
    // Why: The content generators use JavaScript number arithmetic and range validation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const size = change.size;
    // ```
    let size: f64 = change.size as f64;
    let added: f64 = change.added as f64;
    let deleted: f64 = change.deleted as f64;
    // What: Return the replay shape change with all converted fields.
    // Why: The planner receives the same information as the TypeScript trace record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind, path, from, mode, size, binary: change.binary, added, deleted };
    // ```
    return TraceReplayShapeChange {
        kind,
        path,
        from,
        mode,
        size,
        binary: change.binary,
        added,
        deleted,
    };
}

/// What:
///  Convert the committed trace document into the trace replay boundary trace.
/// Why:
///  Scenario workloads receive the committed `CommitShapeTrace` but the replay modules read `TraceReplayTrace`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { commits: trace.commits.map(commit => ({ changes: commit.changes.map(change => ({ ...change })) })) }
/// ```
pub(crate) fn replay_trace_of(trace: &CommitShapeTrace) -> TraceReplayTrace {
    // What: Convert commits in trace order.
    // Why: Window selection filters and slices this ordered list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commits = [];
    // ```
    let mut commits: Vec<TraceReplayCommitShape> = Vec::with_capacity(trace.commits.len());
    for commit in &trace.commits {
        // What: Convert each commit's changes in diff order.
        // Why: Planning and content synthesis preserve change order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changes = commit.changes.map(replayShapeOf);
        // ```
        let mut changes: Vec<TraceReplayShapeChange> = Vec::with_capacity(commit.changes.len());
        for change in &commit.changes {
            changes.push(replay_shape_of(change));
        }
        commits.push(TraceReplayCommitShape {
            changes,
        });
    }
    // What: Return the replay trace boundary record.
    // Why: Window selection and planning consume this converted trace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { commits };
    // ```
    return TraceReplayTrace {
        commits,
    };
}

/// What:
///  Run the sequential trace replay baseline scenario.
/// Why:
///  It replays twelve consecutive eligible trace commits one at a time and requires every commit to exit zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { operations, seeds } = planTraceOperations(selectTraceWindow({ trace, random: context.random.fork('window'), length: 12, maxChanges: TRACE_MAX_CHANGES }));
/// await seedTracePaths({ context, seeds });
/// const attempts = await runTraceOperations({ context, operations, concurrency: 1 });
/// return [allSucceeded({ name: 'all-commits-succeed', attempts })];
/// ```
pub(crate) async fn run_baseline_trace_sequential(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    ledger: &mut WorkloadLedger,
    random: &mut SeededRandom,
    trace: &CommitShapeTrace,
    connection: &dyn RunningConnectionWait,
) -> Result<Expectations, String> {
    // What: Convert the committed trace into the replay boundary record.
    // Why: The merged planner and window selector take replay records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const replayTrace = trace;
    // ```
    let replay_trace: TraceReplayTrace = replay_trace_of(trace);
    // What: Fork the window choice from the workload source.
    // Why: The TypeScript scenario forks the label `window` for selection only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const windowRandom = context.random.fork('window');
    // ```
    let mut window_random: SeededRandom = random.fork("window");
    // What: Select twelve consecutive eligible commits using the 16-change cap.
    // Why: The baseline window length and change cap are fixed scenario constants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const window = selectTraceWindow({ trace: replayTrace, random: windowRandom, length: 12, maxChanges: TRACE_MAX_CHANGES });
    // ```
    let window = match select_trace_window(
        &replay_trace,
        &mut window_random,
        BASELINE_TRACE_COMMITS,
        TRACE_MAX_CHANGES as f64,
    ) {
        Ok(commits) => commits,
        Err(error) => return Err(error.to_string()),
    };
    // What: Plan operations and seed files from the selected window.
    // Why: The plan carries repository paths,
    //  add lists and selected path lists for every trace commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { operations, seeds } = planTraceOperations(window);
    // ```
    let plan = plan_trace_operations(window.as_slice());
    // What: Adapt the worker process to the repository command runner trait.
    // Why: `seed_trace_paths` runs real Git commands through this injected boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // realGit({ repository, args })
    // ```
    let commands = WorkerProcessCommands {
        process,
    };
    // What: Write and commit the planned pre-existing seed files through real Git.
    // Why: Modification and deletion changes need their paths before the replay window starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await seedTracePaths({ context, seeds });
    // ```
    seed_trace_paths(
        &commands,
        repository,
        &mut *ledger,
        &*random,
        plan.seeds.as_slice(),
    )
    .await?;
    // What: Replay all planned operations one at a time.
    // Why: Sequential replay has concurrency one and returns finished attempts in operation order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempts = await runTraceOperations({ context, operations: plan.operations, concurrency: 1 });
    // ```
    let attempts = run_trace_operations(
        process,
        repository,
        &mut *ledger,
        &*random,
        plan.operations.as_slice(),
        BASELINE_TRACE_CONCURRENCY,
        connection,
    )
    .await?;
    // What: Build the every-commit-succeeded expectation record.
    // Why: The sequential baseline accepts no failed attempt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [allSucceeded({ name: 'all-commits-succeed', attempts })];
    // ```
    return Ok(vec![all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        attempts.as_slice(),
    )]);
}

/// What:
///  Run the concurrent trace replay scenario.
/// Why:
///  It replays sixteen consecutive trace commits with four in flight and accepts landed or reported conflict outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { operations, seeds } = planTraceOperations(selectTraceWindow({ trace, random: context.random.fork('window'), length: 16, maxChanges: TRACE_MAX_CHANGES }));
/// await seedTracePaths({ context, seeds });
/// const attempts = await runTraceOperations({ context, operations, concurrency: 4 });
/// return [landedOrConflicted({ name: 'all-commits-succeed', attempts })];
/// ```
pub(crate) async fn run_concurrent_trace_replay(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    ledger: &mut WorkloadLedger,
    random: &mut SeededRandom,
    trace: &CommitShapeTrace,
    connection: &dyn RunningConnectionWait,
) -> Result<Expectations, String> {
    // What: Convert the committed trace into the replay boundary record.
    // Why: Window selection and planning consume the replay trace type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const replayTrace = trace;
    // ```
    let replay_trace: TraceReplayTrace = replay_trace_of(trace);
    // What: Fork the window choice from the workload source.
    // Why: Window selection draws from its own independent seeded child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const windowRandom = context.random.fork('window');
    // ```
    let mut window_random: SeededRandom = random.fork("window");
    // What: Select sixteen consecutive eligible commits with the 16-change cap.
    // Why: The concurrent window length and change cap are fixed scenario constants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const window = selectTraceWindow({ trace: replayTrace, random: windowRandom, length: 16, maxChanges: TRACE_MAX_CHANGES });
    // ```
    let window = match select_trace_window(
        &replay_trace,
        &mut window_random,
        CONCURRENT_TRACE_COMMITS,
        TRACE_MAX_CHANGES as f64,
    ) {
        Ok(commits) => commits,
        Err(error) => return Err(error.to_string()),
    };
    // What: Plan operations and seed files from the selected window.
    // Why: The plan's operation order drives the lane cursor and claim ordering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { operations, seeds } = planTraceOperations(window);
    // ```
    let plan = plan_trace_operations(window.as_slice());
    // What: Adapt the worker process to the repository command runner trait.
    // Why: Seed path setup runs real Git through the supplied worker boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // realGit({ repository, args })
    // ```
    let commands = WorkerProcessCommands {
        process,
    };
    // What: Write and commit the planned pre-existing seed files through real Git.
    // Why: The concurrent window's modifications and deletions address those paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await seedTracePaths({ context, seeds });
    // ```
    seed_trace_paths(
        &commands,
        repository,
        &mut *ledger,
        &*random,
        plan.seeds.as_slice(),
    )
    .await?;
    // What: Replay all planned operations with four in-flight lanes.
    // Why: Concurrent claims and staging serialization require more than one lane.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempts = await runTraceOperations({ context, operations: plan.operations, concurrency: 4 });
    // ```
    let attempts = run_trace_operations(
        process,
        repository,
        &mut *ledger,
        &*random,
        plan.operations.as_slice(),
        TRACE_CONCURRENCY,
        connection,
    )
    .await?;
    // What: Build the landed-or-conflicted expectation record.
    // Why: Concurrent replay accepts reported conflicts,
    //  already-committed bytes and bounded branch movement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [landedOrConflicted({ name: 'all-commits-succeed', attempts })];
    // ```
    return Ok(vec![landed_or_conflicted(
        ALL_COMMITS_SUCCEED_NAME,
        attempts.as_slice(),
    )]);
}
