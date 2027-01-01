//! What:
//!  Captured-fixture controls for worker rewrites,
//!  start delays,
//!  finish and sequential or concurrent runs.
//! Why:
//!  The TypeScript capture pins exact rewritten bytes,
//!  launch arguments,
//!  ledger snapshots and rejection paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // captured rewritePaths, startWorkers, finishAll, runDisjointWorkers, runSequentialWorkers cases
//! ```

use super::fixture_support::{
    apply_setup,
    assert_rejection,
    check_files,
    expected_invocations,
    fixture,
    jitter_from_case,
    normalized_invocations,
    optional_attempts,
    optional_tokens,
    plans_from_case,
    process_for_case,
    seed_from_case,
};
use crate::concurrent_report_ledger::{
    WorkloadLedger,
    create_ledger,
};
use crate::concurrent_report_ledger_model::AttemptRecord;
use crate::concurrent_worker_recording_process::RecordingProcess;
use crate::concurrent_worker_test_support::{
    ExpectedSnapshot,
    TestRepository,
    fresh_root,
    launch_repository,
    normalize_attempt,
    normalized_snapshot,
};
use crate::scenario_worker_plans_workers::{
    ScenarioWorkerPlansError,
    WorkerPlan,
    finish_all,
    rewrite_paths,
    run_disjoint_workers,
    run_sequential_workers,
    start_workers,
};
use crate::seeded_random::SeededRandom;
use serde_json::Value;
use std::path::Path;

/// Replay every captured worker state transition case.
#[tokio::test(flavor = "multi_thread")]
async fn worker_state_cases_match_captured_cases() {
    let root_value: Value = fixture();
    let cases = root_value["cases"]
        .as_array()
        .expect("worker state cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("a state case names itself");
        let kind: &str = case["kind"].as_str().expect("a state case names its kind");
        let scratch = fresh_root("scenario-worker-plans-");
        let fixture_root: &Path = scratch.path();
        apply_setup(fixture_root, &case["setup"]);
        let repository: TestRepository = launch_repository(fixture_root);
        let process: RecordingProcess = process_for_case(case);
        let plans: Vec<WorkerPlan> = plans_from_case(case);
        let mut ledger: WorkloadLedger = create_ledger();
        let random: SeededRandom = SeededRandom::new(seed_from_case(case));
        let mut rejection: Option<ScenarioWorkerPlansError> = None;
        let mut tokens: Option<Vec<String>> = None;
        let mut attempts: Option<Vec<AttemptRecord>> = None;
        let mut repeated_attempts: Option<Vec<AttemptRecord>> = None;
        if kind == "rewritePaths" {
            if let Err(error) =
                rewrite_paths(&repository, &mut ledger, &random, plans.as_slice()).await
            {
                rejection = Some(error);
            }
        } else if kind == "startWorkersFinish" {
            match start_workers(
                &process,
                &repository,
                &random,
                plans.as_slice(),
                jitter_from_case(case),
            )
            .await
            {
                Err(error) => rejection = Some(error),
                Ok(started) => {
                    let mut started_tokens: Vec<String> = Vec::with_capacity(started.len());
                    for attempt in &started {
                        started_tokens.push(attempt.token().to_owned());
                    }
                    tokens = Some(started_tokens);
                    match finish_all(started.as_slice(), &mut ledger).await {
                        Err(error) => rejection = Some(error),
                        Ok(records) => attempts = Some(normalize_records(records)),
                    }
                    let finish_twice: bool = case
                        .get("repeatedAttempts")
                        .is_some_and(|value| return !value.is_null());
                    if finish_twice && rejection.is_none() {
                        match finish_all(started.as_slice(), &mut ledger).await {
                            Err(error) => rejection = Some(error),
                            Ok(records) => repeated_attempts = Some(normalize_records(records)),
                        }
                    }
                }
            }
        } else if kind == "startWorkers" {
            match start_workers(
                &process,
                &repository,
                &random,
                plans.as_slice(),
                jitter_from_case(case),
            )
            .await
            {
                Err(error) => rejection = Some(error),
                Ok(started) => {
                    let mut started_tokens: Vec<String> = Vec::with_capacity(started.len());
                    for attempt in &started {
                        started_tokens.push(attempt.token().to_owned());
                    }
                    tokens = Some(started_tokens);
                }
            }
        } else if kind == "runSequentialWorkers" {
            match run_sequential_workers(
                &process,
                &repository,
                &random,
                &mut ledger,
                plans.as_slice(),
            )
            .await
            {
                Err(error) => rejection = Some(error),
                Ok(records) => attempts = Some(normalize_records(records)),
            }
        } else if kind == "runDisjointWorkers" {
            match run_disjoint_workers(
                &process,
                &repository,
                &random,
                &mut ledger,
                plans.as_slice(),
                jitter_from_case(case),
            )
            .await
            {
                Err(error) => rejection = Some(error),
                Ok(records) => attempts = Some(normalize_records(records)),
            }
        } else {
            panic!("unknown worker state case kind {kind}");
        }
        assert_eq!(tokens, optional_tokens(case), "{name} tokens");
        assert_eq!(
            attempts,
            optional_attempts(case, "attempts"),
            "{name} attempts"
        );
        assert_eq!(
            repeated_attempts,
            optional_attempts(case, "repeatedAttempts"),
            "{name} repeated attempts"
        );
        assert_rejection(&rejection, &case["rejection"], name);
        assert_eq!(
            normalized_snapshot(&ledger.snapshot()),
            expected_snapshot(case),
            "{name} ledger"
        );
        check_files(fixture_root, &case["files"], name);
        assert_eq!(
            normalized_invocations(&process, fixture_root, kind),
            expected_invocations(case),
            "{name} invocations"
        );
    }
}

/// Normalize finished attempt timing fields for captured comparison.
fn normalize_records(records: Vec<AttemptRecord>) -> Vec<AttemptRecord> {
    let mut normalized: Vec<AttemptRecord> = Vec::with_capacity(records.len());
    for record in records {
        normalized.push(normalize_attempt(record));
    }
    return normalized;
}

/// Parse the expected normalized ledger snapshot from one case.
fn expected_snapshot(case: &Value) -> ExpectedSnapshot {
    return serde_json::from_value(case["ledger"].clone()).expect("the expected ledger parses");
}
