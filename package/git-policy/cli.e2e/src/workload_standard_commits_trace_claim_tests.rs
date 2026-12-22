//! What:
//!  Native trace claim and connection seam controls.
//! Why:
//!  Path claims must wait for capture or landing by rule and release waiters on failure,
//!  and the public entry must report its missing process-number reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // claim wait and connection prerequisite controls
//! ```
use super::test_support::connection_support::{
    GatedConnectionWait,
    ImmediateSettledConnection,
};
use super::test_support::fixture_support::{
    TEST_WAIT_LIMIT,
    tracked_trace,
};
use super::test_support::process_support::NativeWorkerProcess;
use super::trace_claims::ClaimSignal;
use super::trace_runner::run_trace_operations;
use super::trace_test_support::{
    operation_of,
    trace_layout,
    wait_for_commit_started,
    wait_for_state,
};
use super::{
    run,
    run_with_connection,
};
use crate::concurrent_catalog_scenario_types::ScenarioContext;
use crate::concurrent_report_ledger::create_ledger;
use crate::concurrent_report_ledger_model::AttemptRecord;
use crate::seeded_random::SeededRandom;
use crate::trace_replay_committed_shapes::TraceReplayChangeKind;
use std::sync::Arc;
use std::time::Duration;
#[tokio::test(flavor = "multi_thread")]
async fn removal_of_a_created_path_waits_for_the_creating_landing() {
    let (_root, layout) = trace_layout();
    let first_gate = ClaimSignal::new();
    let process = NativeWorkerProcess::trace()
        .with_settle_gate("E2E-TOKEN-t0", Arc::clone(&first_gate));
    let mut ledger = create_ledger();
    let random = SeededRandom::new(4);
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
            "trace/p0",
            TraceReplayChangeKind::Delete,
            &[],
            &["trace/p0"],
        ),
    ];
    let connection = ImmediateSettledConnection;
    let driver = async {
        wait_for_commit_started(&process, "E2E-TOKEN-t0").await;
        tokio::time::sleep(Duration::from_millis(30)).await;
        {
            let state = process.state();
            let guard = state.lock().expect("the native process state lock is healthy");
            assert_eq!(
                guard.commit_starts.len(),
                1,
                "the removal operation waits for the creator landing"
            );
        }
        first_gate.raise();
    };
    let (run_result, ()) = tokio::time::timeout(
        TEST_WAIT_LIMIT,
        async {
            return tokio::join!(
                run_trace_operations(
                    &process,
                    &layout.repository,
                    &mut ledger,
                    &random,
                    operations.as_slice(),
                    2,
                    &connection,
                ),
                driver,
            );
        },
    )
    .await
    .expect("the gated run finishes within the test bound");
    let attempts: Vec<AttemptRecord> = run_result.expect("both operations finish");
    assert_eq!(attempts.len(), 2);
    for attempt in &attempts {
        assert_eq!(attempt.outcome.exit_code, 0.0, "{} exits zero", attempt.label);
    }
}

/// What:
///  Check that a modification waits for the creating operation's capture,
///  not its landing.
/// Why:
///  Every overlap other than removing a created path waits only for the earlier capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // blockerOf({ claim: { adds: true }, removes: false }) waits for captured
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn modification_waits_for_capture_while_the_creator_is_still_unsettled() {
    let (_root, layout) = trace_layout();
    let first_gate = ClaimSignal::new();
    let process = NativeWorkerProcess::trace()
        .with_settle_gate("E2E-TOKEN-t0", Arc::clone(&first_gate));
    let mut ledger = create_ledger();
    let random = SeededRandom::new(5);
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
            "trace/p0",
            TraceReplayChangeKind::Modify,
            &[],
            &["trace/p0"],
        ),
    ];
    let connection = ImmediateSettledConnection;
    let driver = async {
        wait_for_commit_started(&process, "E2E-TOKEN-t0").await;
        wait_for_state(
            &process,
            "the modifying commit starts after the creator capture",
            |state| {
                return state
                    .commit_starts
                    .iter()
                    .any(|token| return token == "E2E-TOKEN-t1");
            },
        )
        .await;
        assert!(
            !first_gate.is_raised(),
            "the creator landing is still held while the modifier runs"
        );
        first_gate.raise();
    };
    let (run_result, ()) = tokio::time::timeout(
        TEST_WAIT_LIMIT,
        async {
            return tokio::join!(
                run_trace_operations(
                    &process,
                    &layout.repository,
                    &mut ledger,
                    &random,
                    operations.as_slice(),
                    2,
                    &connection,
                ),
                driver,
            );
        },
    )
    .await
    .expect("the gated run finishes within the test bound");
    let attempts: Vec<AttemptRecord> = run_result.expect("both operations finish");
    assert_eq!(attempts.len(), 2);
}

/// What:
///  Check that a failed operation still releases its claim signals.
/// Why:
///  A later overlapping operation must not hang when an earlier operation returns an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using _settled resolves both signals however the operation ends
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn failed_operation_releases_its_claim_signals() {
    let (_root, layout) = trace_layout();
    let process = NativeWorkerProcess::trace();
    let mut ledger = create_ledger();
    let random = SeededRandom::new(6);
    let blocker_path = layout.worktree.join("blocker");
    std::fs::write(blocker_path.as_path(), b"x\n")
        .expect("the blocking file is written");
    let operations = vec![
        operation_of(
            "t0",
            "blocker/child",
            TraceReplayChangeKind::Add,
            &[],
            &["blocker/child"],
        ),
        operation_of(
            "t1",
            "trace/p1",
            TraceReplayChangeKind::Add,
            &[],
            &["blocker/child"],
        ),
    ];
    let connection = ImmediateSettledConnection;
    let result = tokio::time::timeout(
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
    .expect("the failed run finishes rather than hanging on a claim");
    assert!(result.is_err(), "the directory write failure is reported");
}

/// What:
///  Check the integration seam refusal when the default entry has no process-number observer.
/// Why:
///  The exact public entry must report the missing prerequisite instead of a stub success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expectRejects(run('baseline-trace-sequential', context, process));
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn default_entry_reports_the_missing_connection_prerequisite() {
    let (_root, layout) = trace_layout();
    let process = NativeWorkerProcess::trace();
    let mut ledger = create_ledger();
    let mut random = SeededRandom::new(0);
    let trace = tracked_trace();
    let context = ScenarioContext {
        repository: &layout.repository,
        ledger: &mut ledger,
        random: &mut random,
        trace: &trace,
        git_version: "2.56.1",
    };
    let result = tokio::time::timeout(
        TEST_WAIT_LIMIT,
        run("baseline-trace-sequential", context, &process),
    )
    .await
    .expect("the default entry returns the missing prerequisite within the bound");
    let error = result.expect_err("the trace entry reports the missing connection observer");
    assert!(
        error.contains("process number"),
        "the error names the missing reader: {error}"
    );
}

/// What:
///  Check the explicit connection observer reaches the first trace operation.
/// Why:
///  The integration point is proven usable without the missing default observer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWithConnection(name, context, process, observer)
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn explicit_connection_observer_lets_trace_replay_reach_its_operations() {
    let (_root, layout) = trace_layout();
    let process = NativeWorkerProcess::trace();
    let mut ledger = create_ledger();
    let mut random = SeededRandom::new(0);
    let trace = tracked_trace();
    let connection = GatedConnectionWait::new(Vec::new());
    let context = ScenarioContext {
        repository: &layout.repository,
        ledger: &mut ledger,
        random: &mut random,
        trace: &trace,
        git_version: "2.56.1",
    };
    let result = tokio::time::timeout(
        TEST_WAIT_LIMIT,
        run_with_connection(
            "baseline-trace-sequential",
            context,
            &process,
            &connection,
        ),
    )
    .await
    .expect("the sequential trace workload finishes within the bound");
    let expectations = result.expect("the sequential trace workload succeeds");
    assert_eq!(expectations.len(), 1);
    assert_eq!(expectations[0].name, "all-commits-succeed");
    assert!(expectations[0].holds, "{}", expectations[0].detail);
    assert!(
        connection.calls() > 0,
        "the workload reached at least one connection wait"
    );
}
