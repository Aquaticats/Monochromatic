//! What:
//!  Captured-fixture controls and launcher controls for the scenario queue helpers.
//! Why:
//!  Queued expectations and start defaults must match the TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('queuedExpectation') and describe('startQueued')
//! ```

use super::{
    QUEUED_IN_ORDER_NAME,
    QueueConnection,
    QueuedAttempt,
    QueuedAttemptLauncher,
    QueuedAttemptRequest,
    QueuedAttemptToken,
    queued_expectation,
    start_queued,
};
use crate::concurrent_catalog_scenario_lifecycle::ConcurrentCatalogFuture;
use crate::concurrent_report_ledger_model::AttemptMode;
use serde_json::Value;
use std::future::Future;
use std::sync::Mutex;

/// What:
///  Minimal started attempt carrying its token.
/// Why:
///  queuedExpectation reads only the token from each started attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { token: string }
/// ```
#[derive(Debug)]
struct TestAttempt {
    /// Attempt token.
    token: String,
}

impl QueuedAttemptToken for TestAttempt {
    fn token(&self) -> &str {
        return self.token.as_str();
    }
}

/// What:
///  Run one future on a current-thread Tokio runtime.
/// Why:
///  The queue start helper is async.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await promise;
/// ```
fn block_on<F: Future>(future: F) -> F::Output {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the test runtime builds");
    return runtime.block_on(future);
}

/// What:
///  Check every captured queuedExpectation result.
/// Why:
///  Holds,
///  token joining and the leading space detail must match the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(queuedExpectation(queued)).toEqual(row.expected);
/// ```
#[test]
fn queued_expectation_matches_captured_cases() {
    let root: Value = serde_json::from_str(include_str!(
        "../fixtures/concurrent-catalog/behavior-cases.json"
    ))
    .expect("the behavior fixture is JSON");
    let cases: &Vec<Value> = root["queuedExpectation"]
        .as_array()
        .expect("queuedExpectation cases are a list");
    for test_case in cases {
        let id: &str = test_case["id"].as_str().expect("case id is text");
        let mut queued: Vec<QueuedAttempt<TestAttempt>> = Vec::new();
        for entry in test_case["queued"]
            .as_array()
            .expect("queued entries are a list")
        {
            queued.push(QueuedAttempt {
                attempt: TestAttempt {
                    token: entry["token"]
                        .as_str()
                        .expect("token is text")
                        .to_owned(),
                },
                queued: entry["queued"].as_bool().expect("queued is boolean"),
            });
        }
        let expected = queued_expectation(queued.as_slice());
        assert_eq!(expected.name, QUEUED_IN_ORDER_NAME, "{id}");
        assert_eq!(
            expected.name,
            test_case["expected"]["name"].as_str().expect("expected name"),
            "{id}"
        );
        assert_eq!(
            expected.holds,
            test_case["expected"]["holds"]
                .as_bool()
                .expect("expected holds"),
            "{id}"
        );
        assert_eq!(
            expected.detail,
            test_case["expected"]["detail"].as_str().expect("expected detail"),
            "{id}"
        );
    }
}

/// What:
///  Recorded launcher facts for start_queued controls.
/// Why:
///  Tests check the resolved request mode and connection verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recorded = { request: null, waits: 0 };
/// ```
struct LauncherState {
    /// Request received by start_attempt.
    request: Option<QueuedAttemptRequest>,
    /// Number of wait_for_connection calls.
    waits: usize,
}

/// What:
///  Controllable launcher returning one connection outcome or failure.
/// Why:
///  start_queued logic is verified without processes or sockets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeLauncher implements QueueLauncher { ... }
/// ```
struct FakeLauncher {
    /// Shared recorded facts.
    state: Mutex<LauncherState>,
    /// Connection outcome to return.
    connection: QueueConnection,
    /// Optional start failure.
    start_error: Option<String>,
    /// Optional wait failure.
    wait_error: Option<String>,
}

impl QueuedAttemptLauncher for FakeLauncher {
    type Context = ();
    type Started = TestAttempt;

    fn start_attempt<'a>(
        &'a self,
        _context: &'a Self::Context,
        request: &'a QueuedAttemptRequest,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Started, String>> {
        let owned_request: QueuedAttemptRequest = request.clone();
        return Box::pin(async move {
            let mut state = self.state.lock().expect("the launcher lock is unpoisoned");
            state.request = Some(owned_request.clone());
            if let Some(message) = &self.start_error {
                return Err(message.clone());
            }
            return Ok(TestAttempt {
                token: format!("token-{}", owned_request.label),
            });
        });
    }

    fn wait_for_connection<'a>(
        &'a self,
        _started: &'a Self::Started,
    ) -> ConcurrentCatalogFuture<'a, Result<QueueConnection, String>> {
        return Box::pin(async move {
            let mut state = self.state.lock().expect("the launcher lock is unpoisoned");
            state.waits += 1;
            if let Some(message) = &self.wait_error {
                return Err(message.clone());
            }
            return Ok(self.connection);
        });
    }
}

/// What:
///  Build a fake launcher with one connection outcome and no failures.
/// Why:
///  Each start_queued test needs only its mode or waiting condition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new FakeLauncher(connection)
/// ```
fn launcher(connection: QueueConnection) -> FakeLauncher {
    return FakeLauncher {
        state: Mutex::new(LauncherState {
            request: None,
            waits: 0,
        }),
        connection,
        start_error: None,
        wait_error: None,
    };
}

/// What:
///  Check the default explicit mode and each connection verdict.
/// Why:
///  Only connected returns queued true;
///  settled and timeout return false.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect((await startQueued({...})).queued).toBe(...)
/// ```
#[test]
fn start_queued_defaults_to_explicit_and_reports_connection() {
    let outcomes: [(QueueConnection, bool); 3] = [
        (QueueConnection::Connected, true),
        (QueueConnection::Settled, false),
        (QueueConnection::Timeout, false),
    ];
    for (connection, expected_queued) in outcomes {
        let fake = launcher(connection);
        let paths: Vec<String> = vec![String::from("a.txt")];
        let queued = block_on(start_queued(
            &fake,
            &(),
            "first",
            paths.as_slice(),
            None,
        ))
        .expect("start queued succeeds");
        assert_eq!(queued.queued, expected_queued);
        assert_eq!(queued.attempt.token, "token-first");
        let state = fake.state.lock().expect("launcher lock");
        assert_eq!(state.waits, 1);
        let request = state.request.as_ref().expect("request recorded");
        assert_eq!(request.mode, AttemptMode::Explicit);
        assert_eq!(request.label, "first");
        assert_eq!(request.paths, paths);
    }
}

/// What:
///  Check explicit mode choices,
///  foreign refusal and launcher error propagation.
/// Why:
///  Queued helpers cover every accepted mode and must not start foreign work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(startQueued({ mode: 'foreign' })).rejects.toThrow()
/// ```
#[test]
fn start_queued_accepts_modes_and_refuses_foreign_or_failures() {
    for mode in [AttemptMode::Amend, AttemptMode::Explicit, AttemptMode::Index] {
        let fake = launcher(QueueConnection::Connected);
        let queued = block_on(start_queued(
            &fake,
            &(),
            "m",
            &[],
            Some(mode),
        ))
        .expect("known non-foreign mode starts");
        assert!(queued.queued);
        let state = fake.state.lock().expect("launcher lock");
        assert_eq!(state.request.as_ref().expect("request").mode, mode);
    }
    let foreign = launcher(QueueConnection::Connected);
    let error = block_on(start_queued(
        &foreign,
        &(),
        "f",
        &[],
        Some(AttemptMode::Foreign),
    ))
    .expect_err("foreign mode is refused");
    assert!(error.contains("foreign"));
    foreign.update_no_request();
    let mut start_failure = launcher(QueueConnection::Connected);
    start_failure.start_error = Some(String::from("start failed"));
    let start_error = block_on(start_queued(
        &start_failure,
        &(),
        "s",
        &[],
        None,
    ))
    .expect_err("start failure returns");
    assert_eq!(start_error, "start failed");
    let mut wait_failure = launcher(QueueConnection::Connected);
    wait_failure.wait_error = Some(String::from("wait failed"));
    let wait_error = block_on(start_queued(
        &wait_failure,
        &(),
        "w",
        &[],
        None,
    ))
    .expect_err("wait failure returns");
    assert_eq!(wait_error, "wait failed");
}

/// What:
///  Helpers for asserting the foreign refusal never started an attempt.
/// Why:
///  Failure to validate before starting would leak a foreign commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fake.request).toBeUndefined();
/// ```
impl FakeLauncher {
    /// What:
    ///  Assert no start request was recorded.
    /// Why:
    ///  The foreign mode check happens before calling the launcher.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expect(state.request).toBeUndefined();
    /// ```
    fn update_no_request(&self) {
        let state = self.state.lock().expect("the launcher lock is unpoisoned");
        assert!(state.request.is_none());
        assert_eq!(state.waits, 0);
    }
}
