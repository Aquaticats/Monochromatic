//! What:
//!  Native trace execution controls for staging serialization,
//!  lane concurrency and failed adds.
//! Why:
//!  The TypeScript trace-replay unit test pins these interleavings,
//!  and the Rust adapter must preserve them without Node or shell fixture programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runTraceOperations staging controls from trace-replay.unit.test.ts
//! ```
use super::test_support::connection_support::ImmediateSettledConnection;
use super::test_support::fixture_support::TEST_WAIT_LIMIT;
use super::test_support::process_support::NativeWorkerProcess;
use super::trace_runner::run_trace_operations;
use super::trace_test_support::{
    operation_of,
    trace_layout,
};
use crate::concurrent_report_ledger::create_ledger;
use crate::seeded_random::SeededRandom;
use crate::trace_replay_committed_shapes::TraceReplayChangeKind;
use std::collections::BTreeMap;
/// it('serializes staging runs so two adds never overlap each other\'s index lock')
/// ```rust
#[tokio::test(flavor = "multi_thread")]
async fn staging_adds_are_serialized_across_in_flight_operations() {
    let (_root, layout) = trace_layout();
    let process = NativeWorkerProcess::trace().with_add_sleep_milliseconds(20);
    let mut ledger = create_ledger();
    let random = SeededRandom::new(1);
    let operations = vec![
        operation_of(
            "t0",
            "trace/p0",
            TraceReplayChangeKind::Add,
            &["trace/p0"],
            &["trace/p0"],
        ),
        operation_of(
            "t1",
            "trace/p1",
            TraceReplayChangeKind::Add,
            &["trace/p1"],
            &["trace/p1"],
        ),
    ];
    let connection = ImmediateSettledConnection;
    let attempts = tokio::time::timeout(
        TEST_WAIT_LIMIT,
        run_trace_operations(
            &process,
            &layout.repository,
            &mut ledger,
            &random,
            operations.as_slice(),
            2,
            &connection,
        ),
    )
    .await
    .expect("the serialized staging run finishes within the test bound")
    .expect("both operations succeed");
    assert_eq!(attempts.len(), 2);
    for attempt in &attempts {
        assert_eq!(
            attempt.outcome.exit_code, 0.0,
            "{} exits zero",
            attempt.label
        );
    }
    let snapshot = ledger.snapshot();
    let mut labels: Vec<&str> = snapshot
        .auxiliaries
        .iter()
        .map(|auxiliary| return auxiliary.label.as_str())
        .collect();
    labels.sort();
    assert_eq!(labels, vec!["t0 add", "t1 add"]);
    for auxiliary in &snapshot.auxiliaries {
        assert_eq!(
            auxiliary.outcome.exit_code, 0.0,
            "{} auxiliary exit",
            auxiliary.label
        );
    }
    let state = process.state();
    let guard = state
        .lock()
        .expect("the native process state lock is healthy");
    assert_eq!(guard.max_active_adds, 1, "two staging adds never overlap");
}

/// What:
///  Check that operations without staging still run concurrently.
/// Why:
///  The TypeScript unit test pins that a staging queue does not serialize commits without adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps operations without staging concurrent')
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn operations_without_staging_remain_concurrent() {
    let (_root, layout) = trace_layout();
    let process = NativeWorkerProcess::trace().with_commit_sleep_milliseconds(30);
    let mut ledger = create_ledger();
    let random = SeededRandom::new(2);
    let operations = vec![
        operation_of(
            "t0",
            "trace/p0",
            TraceReplayChangeKind::Add,
            &[],
            &["trace/p0"],
        ),
        operation_of(
            "t1",
            "trace/p1",
            TraceReplayChangeKind::Add,
            &[],
            &["trace/p1"],
        ),
    ];
    let connection = ImmediateSettledConnection;
    let attempts = tokio::time::timeout(
        TEST_WAIT_LIMIT,
        run_trace_operations(
            &process,
            &layout.repository,
            &mut ledger,
            &random,
            operations.as_slice(),
            2,
            &connection,
        ),
    )
    .await
    .expect("the concurrent operations finish within the test bound")
    .expect("both operations succeed");
    assert_eq!(attempts.len(), 2);
    for attempt in &attempts {
        assert_eq!(
            attempt.outcome.exit_code, 0.0,
            "{} exits zero",
            attempt.label
        );
    }
    let state = process.state();
    let guard = state
        .lock()
        .expect("the native process state lock is healthy");
    assert_eq!(
        guard.commit_starts.len(),
        2,
        "both operations start one commit each"
    );
    assert_eq!(guard.commit_ends, 2, "both started commits settle once");
    assert!(
        guard.max_active_commits >= 2,
        "both commits were in flight at once, peak was {}",
        guard.max_active_commits
    );
}

/// What:
///  Check that a failed add is recorded once and the next add still runs.
/// Why:
///  The TypeScript unit test pins exit 128,
///  no retry of the failed path and continued staging of the next operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('records a failed add without retrying it and still runs the next add')
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn failed_add_is_recorded_without_retry_and_next_add_runs() {
    let (_root, layout) = trace_layout();
    let process = NativeWorkerProcess::trace().with_failed_add_path("trace/p0");
    let mut ledger = create_ledger();
    let random = SeededRandom::new(3);
    let operations = vec![
        operation_of(
            "t0",
            "trace/p0",
            TraceReplayChangeKind::Add,
            &["trace/p0"],
            &["trace/p0"],
        ),
        operation_of(
            "t1",
            "trace/p1",
            TraceReplayChangeKind::Add,
            &["trace/p1"],
            &["trace/p1"],
        ),
    ];
    let connection = ImmediateSettledConnection;
    let attempts = tokio::time::timeout(
        TEST_WAIT_LIMIT,
        run_trace_operations(
            &process,
            &layout.repository,
            &mut ledger,
            &random,
            operations.as_slice(),
            2,
            &connection,
        ),
    )
    .await
    .expect("the failed staging run finishes within the test bound")
    .expect("the failed add is recorded rather than thrown");
    assert_eq!(attempts.len(), 2);
    let snapshot = ledger.snapshot();
    let mut exits: BTreeMap<String, f64> = BTreeMap::new();
    for auxiliary in &snapshot.auxiliaries {
        exits.insert(auxiliary.label.clone(), auxiliary.outcome.exit_code);
    }
    assert_eq!(exits.get("t0 add"), Some(&128.0));
    assert_eq!(exits.get("t1 add"), Some(&0.0));
    let state = process.state();
    let guard = state
        .lock()
        .expect("the native process state lock is healthy");
    assert_eq!(
        guard.add_starts.get("trace/p0"),
        Some(&1),
        "the failed add is never retried"
    );
}
