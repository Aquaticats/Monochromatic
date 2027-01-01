//! What:
//!  Captured-fixture controls for prepared commit barrier starts and timeout.
//! Why:
//!  The cases pin marker directories,
//!  later release files,
//!  phase environment,
//!  arrivals,
//!  finished attempts and invocation records against the TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prepared_commit_barrier_cases.json start controls
//! ```

use super::standin_tests::{
    ArrivalTestProcess,
    list_files,
    materialize_start_root,
};
use super::{
    marker_name,
    release_prepared_attempt,
    start_prepared_attempt,
    start_prepared_attempt_with_timeout,
};
use crate::concurrent_process_markers::MarkerWait;
use crate::concurrent_report_ledger::create_ledger;
use crate::concurrent_worker_test_support::{
    fresh_root,
    launch_repository,
    normalize_path,
    normalize_root,
};
use crate::scenario_arrival_barrier_reference_fixtures::{
    fixture_repository,
    prepared_fixture,
};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

/// What:
///  Replay every captured startPreparedAttempt case.
/// Why:
///  Marker setup,
///  phase environment,
///  arrivals,
///  attempts,
///  invocations and refusals must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.startPreparedAttempt) expect(actual).toEqual(testCase.output);
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn start_prepared_attempt_cases_match_capture() {
    let fixture = prepared_fixture();
    for test_case in &fixture.start_prepared_attempt {
        let scratch = fresh_root("scenario-arrival-barrier-prepared-");
        let root = scratch.path();
        materialize_start_root(root, test_case);
        let real_git: PathBuf = root.join("standin").join("realgit");
        let repository = fixture_repository(root, real_git, "case-branch");
        let mut worker_repository = launch_repository(root);
        worker_repository.branch = String::from("case-branch");
        let process = ArrivalTestProcess {
            head: test_case.input.head.clone(),
            real_git_fails: test_case.input.real_git_fails,
            mode: test_case.input.mode.clone(),
            invocations: Mutex::new(Vec::new()),
        };
        let outcome = start_prepared_attempt(
            &process,
            &repository,
            &worker_repository,
            test_case.input.label.as_str(),
            &test_case.input.paths,
        )
        .await;
        match &test_case.output.rejection {
            Some(expected_rejection) => {
                let message: String = match outcome {
                    Ok(_prepared) => panic!("the start case must reject"),
                    Err(message) => message,
                };
                assert_eq!(
                    normalize_root(message.as_str(), root),
                    expected_rejection.message,
                    "{}",
                    test_case.name
                );
                let directory: PathBuf = root
                    .join("markers")
                    .join(format!("{}-prepared", test_case.input.label));
                assert_eq!(
                    Some(list_files(directory.as_path())),
                    test_case.output.files_before_release,
                    "{}",
                    test_case.name
                );
                assert!(test_case.output.finished_attempt.is_none());
                assert_eq!(test_case.output.ledger_attempts, 0);
            }
            None => {
                let prepared = outcome.expect("the start case succeeds");
                assert_eq!(
                    normalize_path(prepared.directory.as_path(), root),
                    test_case.output.directory,
                    "{}",
                    test_case.name
                );
                assert_eq!(
                    prepared.arrival.as_str(),
                    test_case
                        .output
                        .arrival
                        .as_deref()
                        .expect("a successful case records an arrival"),
                    "{}",
                    test_case.name
                );
                assert_eq!(
                    Some(list_files(prepared.directory.as_path())),
                    test_case.output.files_before_release,
                    "{}",
                    test_case.name
                );
                if test_case.input.release {
                    release_prepared_attempt(prepared.directory.as_path())
                        .await
                        .expect("the prepared attempt releases");
                    assert_eq!(
                        Some(list_files(prepared.directory.as_path())),
                        test_case.output.files_after_release,
                        "{}",
                        test_case.name
                    );
                } else {
                    assert!(test_case.output.files_after_release.is_none());
                }
                let mut ledger = create_ledger();
                let mut record = prepared
                    .attempt
                    .finish(&mut ledger)
                    .await
                    .expect("the attempt settles");
                record.started_at = 0.0;
                record.outcome.duration_ms = 0.0;
                assert_eq!(
                    Some(record),
                    test_case.output.finished_attempt,
                    "{}",
                    test_case.name
                );
                assert_eq!(
                    ledger.snapshot().attempts.len() as u32,
                    test_case.output.ledger_attempts,
                    "{}",
                    test_case.name
                );
            }
        }
        assert_eq!(
            process.normalized_calls(root, true),
            test_case.output.standin_calls,
            "{}",
            test_case.name
        );
        assert_eq!(
            process.normalized_calls(root, false),
            test_case.output.real_git_calls,
            "{}",
            test_case.name
        );
    }
}

/// What:
///  Check that an absent marker times out through the shared marker wait.
/// Why:
///  The captured start cases cover marker and settled arrivals while this control exercises the remaining arrival branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForMarker({ path, timeoutMs: 0, isSettled: () => false })
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn prepared_start_times_out_without_a_marker() {
    let scratch = fresh_root("scenario-arrival-barrier-timeout-");
    let root = scratch.path();
    for directory in ["markers", "logs", "repo", "home", "tools", "runtime"] {
        fs::create_dir_all(root.join(directory)).expect("a case directory is created");
    }
    let paths: Vec<String> = vec![String::from("shared.txt")];
    let real_git: PathBuf = root.join("standin").join("realgit");
    let repository = fixture_repository(root, real_git, "main");
    let worker_repository = launch_repository(root);
    let process = ArrivalTestProcess {
        head: String::from("seed-timeout"),
        real_git_fails: false,
        mode: String::from("running"),
        invocations: Mutex::new(Vec::new()),
    };
    let prepared = start_prepared_attempt_with_timeout(
        &process,
        &repository,
        &worker_repository,
        "timeout",
        &paths,
        Duration::ZERO,
    )
    .await
    .expect("the timeout start returns");
    assert_eq!(prepared.arrival, MarkerWait::Timeout);
    assert!(!prepared.directory.join(marker_name()).exists());
}
