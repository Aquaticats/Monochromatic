//! What:
//!  Controls that replay the captured attempt and auxiliary command cases.
//! Why:
//!  The fixture pins argument order,
//!  environment composition,
//!  captures,
//!  ledger records,
//!  editor wiring and kill behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // captured startAttempt, runWrapper and kill cases from worker-fixture.ts
//! ```

use crate::concurrent_report_ledger::create_ledger;
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    ProcessOutcome,
};
use crate::concurrent_worker_attempt_launch::{
    run_wrapper,
    start_attempt,
};
use crate::concurrent_worker_editor_attempt::editor_attempt_for_worker;
use crate::concurrent_worker_recording_input::recording_process_from_input;
use crate::concurrent_worker_test_support::{
    ExpectedInvocation,
    ExpectedSnapshot,
    fresh_root,
    launch_repository,
    normalize_attempt,
    normalize_outcome,
    normalized_snapshot,
    write_input_files,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::atomic::Ordering;

/// Read the committed launch fixture.
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-worker/launch_cases.json"
    ))
    .expect("the launch fixture is JSON");
}

/// Parse one attempt mode word.
fn attempt_mode(word: &str) -> AttemptMode {
    return match word {
        "amend" => AttemptMode::Amend,
        "explicit" => AttemptMode::Explicit,
        "index" => AttemptMode::Index,
        "foreign" => AttemptMode::Foreign,
        _ => panic!("unknown attempt mode {word}"),
    };
}

/// Read the attempt options for one action from the fixture.
fn action_options(
    action: &Value,
    repository: &crate::concurrent_worker_test_support::TestRepository,
) -> (Vec<String>, BTreeMap<String, String>) {
    if let Some(trailer) = action["editorTrailer"].as_bool() {
        let options = editor_attempt_for_worker(&repository.scripted_editor_program, trailer)
            .expect("the editor environment is UTF-8");
        return (options.extra_arguments, options.environment);
    }
    let extra_arguments: Vec<String> = if action["extraArgs"].is_array() {
        serde_json::from_value(action["extraArgs"].clone()).expect("extraArgs are strings")
    } else {
        Vec::new()
    };
    let environment: BTreeMap<String, String> = if action["env"].is_object() {
        serde_json::from_value(action["env"].clone()).expect("action env is a string map")
    } else {
        BTreeMap::new()
    };
    return (extra_arguments, environment);
}

/// Replay every captured start attempt,
/// kill and auxiliary wrapper case.
#[tokio::test(flavor = "multi_thread")]
async fn launch_cases_match_captured_cases() {
    let root: Value = fixture();
    let cases = root["cases"].as_array().expect("launch cases are a list");
    for case in cases {
        let name = case["name"].as_str().expect("a launch case has a name");
        let input = &case["input"];
        let action = &input["action"];
        let kind = action["kind"].as_str().expect("an action names its kind");
        if kind == "startForeignCommit" {
            continue;
        }
        let scratch = fresh_root("concurrent-worker-launch-");
        let fixture_root = scratch.path();
        write_input_files(fixture_root, &input["files"]);
        let repository = launch_repository(fixture_root);
        let process = recording_process_from_input(input);
        let mut ledger = create_ledger();
        let mut rejection: Option<String> = None;
        let mut attempt_record: Option<AttemptRecord> = None;
        let mut wrapper_outcome: Option<ProcessOutcome> = None;
        match kind {
            "startAttempt" | "startAttemptNewKill" | "startAttemptKillAfterSettled" => {
                let label = action["label"].as_str().expect("start action names label");
                let paths: Vec<String> = serde_json::from_value(action["paths"].clone())
                    .expect("start action paths are strings");
                let mode = attempt_mode(action["mode"].as_str().expect("start action names mode"));
                let (extra_arguments, environment) = action_options(action, &repository);
                match start_attempt(
                    &process,
                    &repository,
                    label,
                    &paths,
                    mode,
                    &environment,
                    &extra_arguments,
                )
                .await
                {
                    Err(message) => rejection = Some(message),
                    Ok(attempt) => {
                        if kind == "startAttemptNewKill" {
                            assert!(!attempt.running().is_settled(), "{name} holds before kill");
                            attempt.kill().await.expect("the held attempt kills");
                        }
                        let record = attempt
                            .finish(&mut ledger)
                            .await
                            .expect("the attempt settles");
                        if kind == "startAttemptKillAfterSettled" {
                            attempt.kill().await.expect("the settled kill is a no-op");
                        }
                        attempt_record = Some(normalize_attempt(record));
                    }
                }
            }
            "runWrapper" => {
                let label = action["label"]
                    .as_str()
                    .expect("wrapper action names label");
                let args: Vec<String> = serde_json::from_value(action["args"].clone())
                    .expect("wrapper action args are strings");
                let must_succeed = action["mustSucceed"]
                    .as_bool()
                    .expect("wrapper action names mustSucceed");
                match run_wrapper(
                    &process,
                    &repository,
                    &mut ledger,
                    label,
                    &args,
                    must_succeed,
                )
                .await
                {
                    Err(message) => rejection = Some(message),
                    Ok(outcome) => wrapper_outcome = Some(normalize_outcome(outcome)),
                }
            }
            other => panic!("unknown launch action {other}"),
        }
        let expected_rejection = &case["result"]["rejection"];
        if expected_rejection.is_null() {
            assert!(rejection.is_none(), "{name} rejection {rejection:?}");
        } else {
            let expected_message = expected_rejection["message"]
                .as_str()
                .expect("the rejected case has a message");
            assert_eq!(rejection.as_deref(), Some(expected_message), "{name}");
        }
        let expected_value = &case["result"]["value"];
        if expected_value.is_null() {
            assert!(attempt_record.is_none(), "{name} has no attempt record");
            assert!(wrapper_outcome.is_none(), "{name} has no wrapper outcome");
        } else if kind == "runWrapper" {
            let expected: ProcessOutcome = serde_json::from_value(expected_value.clone())
                .expect("the expected wrapper outcome parses");
            assert_eq!(
                wrapper_outcome.expect("the wrapper outcome exists"),
                expected,
                "{name}"
            );
        } else {
            let expected: AttemptRecord = serde_json::from_value(expected_value.clone())
                .expect("the expected attempt record parses");
            assert_eq!(
                attempt_record.expect("the attempt record exists"),
                expected,
                "{name}"
            );
        }
        let expected_snapshot: ExpectedSnapshot =
            serde_json::from_value(case["result"]["ledger"].clone())
                .expect("the expected ledger snapshot parses");
        assert_eq!(
            normalized_snapshot(&ledger.snapshot()),
            expected_snapshot,
            "{name} ledger"
        );
        let actual_invocations = process.normalized_invocations(fixture_root);
        let wrapper_actual: Vec<ExpectedInvocation> = actual_invocations
            .iter()
            .filter(|invocation| return invocation.command == "git")
            .cloned()
            .collect();
        let real_git_actual: Vec<ExpectedInvocation> = actual_invocations
            .iter()
            .filter(|invocation| return invocation.command != "git")
            .cloned()
            .collect();
        let wrapper_expected: Vec<ExpectedInvocation> =
            serde_json::from_value(case["result"]["wrapperInvocations"].clone())
                .expect("expected wrapper invocations parse");
        let real_git_expected: Vec<ExpectedInvocation> =
            serde_json::from_value(case["result"]["realGitInvocations"].clone())
                .expect("expected real Git invocations parse");
        assert_eq!(
            wrapper_actual, wrapper_expected,
            "{name} wrapper invocations"
        );
        assert_eq!(
            real_git_actual, real_git_expected,
            "{name} real Git invocations"
        );
        if kind == "startAttemptNewKill" {
            assert_eq!(
                process.kill_calls.load(Ordering::SeqCst),
                1,
                "{name} kill calls"
            );
        }
        if kind == "startAttemptKillAfterSettled" {
            assert_eq!(
                process.kill_calls.load(Ordering::SeqCst),
                0,
                "{name} kill calls"
            );
        }
    }
}
