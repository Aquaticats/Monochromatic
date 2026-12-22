//! What:
//!  Trace staging and commit-order control over two in-flight add operations.
//! Why:
//!  Two adds must never overlap their shared index lock,
//!  while a commit must start before the last add ends to prove whole operations are not serialized.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // it('serializes staging runs so two adds never overlap each other\'s index lock')
//! ```

/// Import the fixture helper that builds a disposable repository record.
/// What:
///     `scenario_repository` and `scratch_directory` provide the isolated worktree and repository.
/// Why:
///     Trace operations write files under the repository worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scenarioRepository, scratchDirectory } from './fixture_cases.ts';
/// ```
use super::fixture_cases::{
    scenario_repository,
    scratch_directory,
};
/// Import the recording process stand-in.
/// What:
///     `StagingOrderProcess` records adds and commits and releases deterministic barriers.
/// Why:
///     Event order is asserted without child processes or sleep timing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StagingOrderProcess } from './recording_process.ts';
/// ```
use super::recording_process::StagingOrderProcess;
/// Import the connection result word.
/// What:
///     `ConnectionWait::Settled` says the attempt settled before a socket was observed.
/// Why:
///     The stand-in never creates a child socket and releases the captured claim immediately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return 'settled';
/// ```
use git_policy_cli_e2e::concurrent_leftovers_connection::ConnectionWait;
/// Import the ledger and its attempt record.
/// What:
///     `create_ledger` builds an empty ledger and
/// `AttemptRecord` is the finished attempt shape.
/// Why:
///     The test checks both auxiliary exits and attempt outcomes in the ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledger = createLedger();
/// ```
use git_policy_cli_e2e::concurrent_report_ledger::create_ledger;
use git_policy_cli_e2e::concurrent_report_ledger_model::AttemptRecord;
/// Import compatibility types for the trace operation runner.
/// What:
///     `ConcurrentWorkerProcess` is the process trait and
/// `RunningConnectionWait` observes each attempt's connection.
/// Why:
///     `run_trace_operations` accepts both as trait objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process';
/// ```
use git_policy_cli_e2e::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    RunningWorkerProcess,
    WorkerFuture,
};
/// Import the seeded random source for operation content.
/// What:
///     `SeededRandom` forks deterministic content per operation and path.
/// Why:
///     The trace runner computes change bytes before staging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const random = createSeededRandom(1);
/// ```
use git_policy_cli_e2e::seeded_random::SeededRandom;
/// Import the committed trace shape constructors.
/// What:
///     `TraceReplayChangeKind` and `TraceReplayShapeChange` build one add change.
/// Why:
///     Each operation writes one added file matching the TypeScript test fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'add', path: 0, mode: 'file', size: 40, binary: false, added: 2, deleted: 0 }
/// ```
use git_policy_cli_e2e::trace_replay_committed_shapes::{
    TraceReplayChangeKind,
    TraceReplayShapeChange,
};
/// Import the planned operation record.
/// What:
///     `TraceOperation` carries label,
///     changes,
///     adds and selected paths.
/// Why:
///     `run_trace_operations` executes one planned operation per trace commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function operationOf(label, path, adds) { return { label, changes: [...], adds, selected: [path] }; }
/// ```
use git_policy_cli_e2e::trace_replay_planning::{
    TraceOperation,
    TraceOperationChange,
};
/// Import the public trace runner and connection trait re-export.
/// What:
///     `run_trace_operations` runs planned operations across bounded lanes and
/// `RunningConnectionWait` is the connection seam.
/// Why:
///     The control enters through the same trace runner the workloads call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTraceOperations } from './trace-execution-fixture.ts';
/// ```
use git_policy_cli_e2e::workload_standard_commits::{
    RunningConnectionWait,
    run_trace_operations,
};
/// Import the time duration for the test bound.
/// What:
///     `Duration` expresses the maximum wait for the whole trace run.
/// Why:
///     A serialized or deadlocked regression fails at a named bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_WAIT_LIMIT_MS = 5000;
/// ```
use std::time::Duration;

/// What:
///  Maximum time for the trace staging control to finish.
/// Why:
///  A stuck operation or barrier must fail with a named timeout instead of hanging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_WAIT_LIMIT_MS = 5000;
/// ```
const TEST_WAIT_LIMIT: Duration = Duration::from_secs(5);
/// What:
///  Shift or path prefix used by both test operations.
/// Why:
///  The captured TypeScript test uses disjoint trace paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = 'trace/p0';
/// ```
const FIRST_PATH: &str = "trace/p0";
/// What:
///  Path of the second test operation.
/// Why:
///  Two disjoint adds need distinct paths to stage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = 'trace/p1';
/// ```
const SECOND_PATH: &str = "trace/p1";
/// What:
///  Token of the first operation's commit.
/// Why:
///  The recording stand-in recognizes the first commit by this token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const token = 'E2E-TOKEN-t0';
/// ```
const FIRST_TOKEN: &str = "E2E-TOKEN-t0";
/// What:
///  Token of the second operation's commit.
/// Why:
///  The recording stand-in recognizes the second commit by this token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const token = 'E2E-TOKEN-t1';
/// ```
const SECOND_TOKEN: &str = "E2E-TOKEN-t1";

/// What:
///  Connection observer that reports every attempt settled immediately.
/// Why:
///  The stand-in records no live socket and the trace claim may release at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { waitForConnection: async () => 'settled' }
/// ```
struct ImmediateSettledConnection;

/// Implement the connection seam for the recording process.
impl RunningConnectionWait for ImmediateSettledConnection {
    /// What:
    ///  Report the attempt as settled without inspecting the process.
    /// Why:
    ///  The trace control exercises staging and commit order rather than socket observation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return 'settled';
    /// ```
    fn wait_for_connection<'a>(
        &'a self,
        _running: &'a dyn RunningWorkerProcess,
    ) -> WorkerFuture<'a, ConnectionWait> {
        return Box::pin(async {
            return Ok(ConnectionWait::Settled);
        });
    }
}

/// What:
///  Build one single-add operation matching the trace unit test fixture.
/// Why:
///  Both operations carry the same shape,
///  one addition,
///  one add and one selected path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function operationOf(label, path, adds) {
///   return { label, changes: [{ path, shape: { kind: 'add', path: 0, mode: 'file', size: 40, binary: false, added: 2, deleted: 0 } }], adds, selected: [path] };
/// }
/// ```
fn operation_of(
    label: &str,
    path: &str,
) -> TraceOperation {
    let shape = TraceReplayShapeChange {
        kind: TraceReplayChangeKind::Add,
        path: 0.0,
        from: None,
        mode: git_policy_cli_e2e::trace_replay_committed_shapes::TraceReplayShapeMode::File,
        size: 40.0,
        binary: false,
        added: 2.0,
        deleted: 0.0,
    };
    let change = TraceOperationChange {
        path: path.to_owned(),
        from: None,
        shape,
    };
    return TraceOperation {
        label: label.to_owned(),
        changes: vec![change],
        adds: vec![path.to_owned()],
        selected: vec![path.to_owned()],
    };
}

/// What:
///  Check staging serialization and commit/add event order across two in-flight operations.
/// Why:
///  Peak active adds alone would pass a runner that serializes whole operations;
///  the commit start before the last add end proves operations overlap beyond staging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('serializes staging runs so two adds never overlap each other\'s index lock')
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn staging_adds_stay_serialized_while_a_commit_starts_before_the_last_add_ends() {
    // What: Create a disposable root for the trace worktree.
    // Why: Change writes need a private directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await using root = await mkdtempDisposable(...);
    // ```
    let root = scratch_directory("trace-staging-order-");
    // What: Build the live repository record around the root.
    // Why: `run_trace_operations` reads worktree paths and environments through this record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository = { worktree: root.path, branch: 'main', ... };
    // ```
    let repository = scenario_repository(root.path().to_path_buf(), "main");
    // What: Create the recording process for the two adds and their commits.
    // Why: Its barriers make the event order deterministic without sleeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const process = new StagingOrderProcess({ firstAdd: 'trace/p0', secondAdd: 'trace/p1' });
    // ```
    let process =
        StagingOrderProcess::for_operations(FIRST_PATH, SECOND_PATH, FIRST_TOKEN, SECOND_TOKEN);
    let worker: &dyn ConcurrentWorkerProcess = &process;
    // What: Start with an empty ledger and captured seed one.
    // Why: The operations write deterministic bytes and record attempts and auxiliary adds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ledger = createLedger(); const random = createSeededRandom(1);
    // ```
    let mut ledger = create_ledger();
    let random = SeededRandom::new(1);
    // What: Build the two single-add operations.
    // Why: Both stages use one shared staging queue inside the runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const operations = [operationOf('t0', 'trace/p0', ['trace/p0']), operationOf('t1', 'trace/p1', ['trace/p1'])];
    // ```
    let operations = vec![
        operation_of("t0", FIRST_PATH),
        operation_of("t1", SECOND_PATH),
    ];
    let connection = ImmediateSettledConnection;
    // What: Run both operations concurrently with a bounded test timeout.
    // Why: The deterministic gates finish only when staging and commits overlap as required.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempts = await runTraceOperations({ context, operations, concurrency: 2 });
    // ```
    let attempts: Vec<AttemptRecord> = tokio::time::timeout(
        TEST_WAIT_LIMIT,
        run_trace_operations(
            worker,
            &repository,
            &mut ledger,
            &random,
            operations.as_slice(),
            2,
            &connection,
        ),
    )
    .await
    .expect("the trace staging control finishes within its bound")
    .expect("both trace operations succeed");
    assert_eq!(attempts.len(), 2);
    for attempt in &attempts {
        assert_eq!(
            attempt.outcome.exit_code, 0.0,
            "{} exits zero",
            attempt.label
        );
    }
    // What: Check both staging auxiliaries exited zero.
    // Why: A lost index lock would record exit 128 and an add-locked event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exits = Object.fromEntries(auxiliaries.map((a) => [a.label, a.outcome.exitCode]));
    // expect(exits).toEqual({ 't0 add': 0, 't1 add': 0 });
    // ```
    let snapshot = ledger.snapshot();
    let mut add_exits: Vec<(String, f64)> = Vec::new();
    for auxiliary in &snapshot.auxiliaries {
        add_exits.push((auxiliary.label.clone(), auxiliary.outcome.exit_code));
    }
    add_exits.sort_by(|left, right| return left.0.cmp(&right.0));
    assert_eq!(
        add_exits,
        vec![(String::from("t0 add"), 0.0), (String::from("t1 add"), 0.0),]
    );
    // What: Read the recorded event lines from the stand-in.
    // Why: Event order proves both serialization and operation overlap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const events = await eventsOf(log);
    // ```
    let events: Vec<String> = process.events();
    // What: Check that no add reported an index lock refusal.
    // Why: The TypeScript assertion forbids any `add-locked:` event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(events.some((line) => line.startsWith('add-locked:'))).toBe(false);
    // ```
    let mut saw_locked: bool = false;
    for event in &events {
        if event.starts_with("add-locked:") {
            saw_locked = true;
        }
    }
    assert!(!saw_locked, "no add may report an index lock refusal");
    assert_eq!(
        process.max_active_adds(),
        1,
        "two staging adds never overlap"
    );
    // What: Locate first commit start and last add end.
    // Why: A commit must start before the last add ends to prove operations overlap beyond staging.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(events.findIndex((l) => l.startsWith('commit-start:'))).toBeLessThan(events.findLastIndex((l) => l.startsWith('add-end:')));
    // ```
    let first_commit_start: usize = events
        .iter()
        .position(|event| return event.starts_with("commit-start:"))
        .expect("at least one commit started");
    let last_add_end: usize = events
        .iter()
        .rposition(|event| return event.starts_with("add-end:"))
        .expect("both adds ended");
    assert!(
        first_commit_start < last_add_end,
        "a commit started before the last add ended: {events:?}"
    );
    // What: Locate last commit start and first commit end.
    // Why: Both commits must be in flight together rather than serialized end to end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(events.findLastIndex((l) => l.startsWith('commit-start:'))).toBeLessThan(events.findIndex((l) => l.startsWith('commit-end:')));
    // ```
    let last_commit_start: usize = events
        .iter()
        .rposition(|event| return event.starts_with("commit-start:"))
        .expect("both commits started");
    let first_commit_end: usize = events
        .iter()
        .position(|event| return event.starts_with("commit-end:"))
        .expect("at least one commit ended");
    assert!(
        last_commit_start < first_commit_end,
        "both commits overlap: {events:?}"
    );
    // What: Count starts and ends for both adds and commits.
    // Why: The order assertions above need every event and no missing command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(events.filter((l) => l.startsWith('add-start:'))).toHaveLength(2);
    // ```
    let mut add_starts: usize = 0;
    let mut add_ends: usize = 0;
    let mut commit_starts: usize = 0;
    let mut commit_ends: usize = 0;
    for event in &events {
        if event.starts_with("add-start:") {
            add_starts += 1;
        }
        if event.starts_with("add-end:") {
            add_ends += 1;
        }
        if event.starts_with("commit-start:") {
            commit_starts += 1;
        }
        if event.starts_with("commit-end:") {
            commit_ends += 1;
        }
    }
    assert_eq!(add_starts, 2);
    assert_eq!(add_ends, 2);
    assert_eq!(commit_starts, 2);
    assert_eq!(commit_ends, 2);
}
