//! What:
//!  Negative and repeated-settlement controls for the worker launch functions.
//! Why:
//!  Refused modes and starts must not invent process invocations or ledger records,
//!  and a finished attempt keeps one record when its handle is awaited again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rejected startAttempt / runWrapper and repeated finished promise awaits
//! ```

use crate::concurrent_report_ledger::create_ledger;
use crate::concurrent_report_ledger_model::AttemptMode;
use crate::concurrent_worker_attempt_launch::{
    run_wrapper,
    start_attempt,
};
use crate::concurrent_worker_recording_process::{
    FakeStart,
    RecordingProcess,
};
use crate::concurrent_worker_test_support::{
    fresh_root,
    launch_repository,
    write_input_files,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

/// Reject a foreign attempt passed to the wrapper start route.
#[tokio::test(flavor = "multi_thread")]
async fn start_attempt_rejects_foreign_mode() {
    let scratch = fresh_root("concurrent-worker-foreign-reject-");
    let root = scratch.path();
    let repository = launch_repository(root);
    let process = RecordingProcess {
        head_output: String::from("head\n"),
        real_git_responses: Vec::new(),
        start_behavior: FakeStart::Exit {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
        },
        invocations: Mutex::new(Vec::new()),
        kill_calls: Arc::new(AtomicUsize::new(0)),
    };
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let outcome = start_attempt(
        &process,
        &repository,
        "foreign",
        &[],
        AttemptMode::Foreign,
        &environment,
        &[],
    )
    .await;
    let error = match outcome {
        Ok(_) => panic!("a foreign attempt is rejected by start_attempt"),
        Err(message) => message,
    };
    assert!(
        error.contains("foreign"),
        "the refusal names the foreign route: {error}"
    );
    assert_eq!(
        process
            .invocations
            .lock()
            .expect("the invocation log lock is healthy")
            .len(),
        0,
        "a rejected mode starts no process"
    );
}

/// Finish records one attempt once,
/// even when the same handle is awaited twice.
#[tokio::test(flavor = "multi_thread")]
async fn finish_records_an_attempt_only_once() {
    let scratch = fresh_root("concurrent-worker-finish-once-");
    let root = scratch.path();
    let no_files: Value = serde_json::from_str("[]").expect("the empty file list is JSON");
    write_input_files(root, &no_files);
    let repository = launch_repository(root);
    let process = RecordingProcess {
        head_output: String::from("head\n"),
        real_git_responses: Vec::new(),
        start_behavior: FakeStart::Exit {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
        },
        invocations: Mutex::new(Vec::new()),
        kill_calls: Arc::new(AtomicUsize::new(0)),
    };
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let attempt = start_attempt(
        &process,
        &repository,
        "once",
        &[],
        AttemptMode::Explicit,
        &environment,
        &[],
    )
    .await
    .expect("the explicit attempt starts");
    let mut ledger = create_ledger();
    let first = attempt
        .finish(&mut ledger)
        .await
        .expect("the first finish settles");
    let second = attempt
        .finish(&mut ledger)
        .await
        .expect("the second finish settles");
    assert_eq!(first, second, "both finishes return the same record");
    assert_eq!(
        ledger.snapshot().attempts.len(),
        1,
        "one attempt is recorded"
    );
    assert_eq!(ledger.snapshot().attempts[0], first);
}

/// A refused auxiliary start records no auxiliary command.
#[tokio::test(flavor = "multi_thread")]
async fn run_wrapper_start_refusal_records_nothing() {
    let scratch = fresh_root("concurrent-worker-wrapper-refuse-");
    let root = scratch.path();
    let no_files: Value = serde_json::from_str("[]").expect("the empty file list is JSON");
    write_input_files(root, &no_files);
    let repository = launch_repository(root);
    let process = RecordingProcess {
        head_output: String::new(),
        real_git_responses: Vec::new(),
        start_behavior: FakeStart::Error {
            message: String::from("could not start git"),
        },
        invocations: Mutex::new(Vec::new()),
        kill_calls: Arc::new(AtomicUsize::new(0)),
    };
    let mut ledger = create_ledger();
    let outcome = run_wrapper(
        &process,
        &repository,
        &mut ledger,
        "refused",
        &[String::from("status")],
        true,
    )
    .await;
    let error = match outcome {
        Ok(_) => panic!("the refused wrapper start is rejected"),
        Err(message) => message,
    };
    assert_eq!(error, "could not start git");
    assert!(
        ledger.snapshot().auxiliaries.is_empty(),
        "no auxiliary is recorded"
    );
}
