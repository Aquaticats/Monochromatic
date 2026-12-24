//! What:
//!  Controls for attempt tokens,
//!  editor option conversion and captured worktree operations.
//! Why:
//!  These fixtures pin token text,
//!  editor arguments and environment,
//!  worktree bytes,
//!  ledger intent and rejected filesystem operations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // captured worker-fixture and editor-attempt-fixture cases
//! ```

use crate::concurrent_report_ledger::create_ledger;
use crate::concurrent_report_ledger_model::CapturedPath;
use crate::concurrent_worker_editor_attempt::editor_attempt_for_worker;
use crate::concurrent_worker_recording_process::{
    FakeResponse,
    FakeStart,
    RecordingProcess,
};
use crate::concurrent_worker_test_support::{
    ExpectedSnapshot,
    TestRepository,
    fresh_root,
    normalized_snapshot,
};
use crate::concurrent_worker_worktree::{
    attempt_token,
    read_index_entry,
    read_worktree,
    write_worktree,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

/// Read a committed fixture file as JSON.
fn fixture(text: &str) -> Value {
    return serde_json::from_str(text).expect("the concurrent worker fixture is JSON");
}

/// Assert every captured attempt token.
#[test]
fn attempt_tokens_match_captured_cases() {
    let root: Value = fixture(include_str!(
        "../fixtures/concurrent-worker/attempt_tokens.json"
    ));
    let cases = root["cases"]
        .as_array()
        .expect("attempt token cases are a list");
    for case in cases {
        let label = case["label"].as_str().expect("a token case has a label");
        let expected = case["token"].as_str().expect("a token case has a token");
        assert_eq!(attempt_token(label), expected, "label {label:?}");
    }
}

/// Assert every captured editor option conversion.
#[test]
fn editor_attempt_options_match_captured_cases() {
    let root: Value = fixture(include_str!(
        "../fixtures/concurrent-worker/editor_options.json"
    ));
    let cases = root["cases"]
        .as_array()
        .expect("editor option cases are a list");
    for case in cases {
        let program = case["scriptedEditorProgram"]
            .as_str()
            .expect("editor option case names its program");
        let trailer = case["trailer"]
            .as_bool()
            .expect("editor option case names trailer");
        let actual = editor_attempt_for_worker(Path::new(program), trailer)
            .expect("the editor environment is UTF-8");
        let expected_arguments: Vec<String> =
            serde_json::from_value(case["output"]["extraArgs"].clone())
                .expect("expected editor arguments are strings");
        let expected_environment: BTreeMap<String, String> =
            serde_json::from_value(case["output"]["env"].clone())
                .expect("expected editor environment is a map");
        assert_eq!(
            actual.extra_arguments, expected_arguments,
            "trailer {trailer}"
        );
        assert_eq!(
            actual.environment, expected_environment,
            "trailer {trailer}"
        );
        assert_eq!(actual.environment.len(), expected_environment.len());
    }
}

/// Replay every captured worktree case with its normalized ledger snapshot.
#[tokio::test(flavor = "multi_thread")]
async fn worktree_cases_match_captured_cases() {
    let root: Value = fixture(include_str!(
        "../fixtures/concurrent-worker/worktree_cases.json"
    ));
    let cases = root["cases"].as_array().expect("worktree cases are a list");
    for case in cases {
        let name = case["name"].as_str().expect("a worktree case has a name");
        let scratch = fresh_root("concurrent-worker-worktree-");
        let fixture_root = scratch.path();
        let worktree = fixture_root.join("repo");
        fs::create_dir_all(&worktree).expect("the fixture worktree is made");
        let repository = TestRepository {
            worktree,
            branch: String::from("main"),
            real_git: fixture_root.join("standin").join("realgit"),
            real_environment: BTreeMap::new(),
            wrapper_environment: BTreeMap::new(),
            editor_program: fixture_root.join("tools").join("editor"),
            scripted_editor_program: fixture_root.join("tools").join("scripted-editor"),
        };
        let mut ledger = create_ledger();
        let steps = case["input"]["steps"].as_array().expect("steps are a list");
        let results = case["results"].as_array().expect("results are a list");
        for (step, expected) in steps.iter().zip(results.iter()) {
            let path = step["path"].as_str().expect("a step names its path");
            let kind = step["kind"].as_str().expect("a step names its kind");
            let ok = expected["ok"].as_bool().expect("a result names ok");
            if kind == "write" {
                let bytes: Option<Vec<u8>> = if step["bytes"].is_array() {
                    Some(
                        serde_json::from_value(step["bytes"].clone())
                            .expect("bytes are a byte array"),
                    )
                } else {
                    None
                };
                let outcome =
                    write_worktree(&repository, &mut ledger, path, bytes.as_deref()).await;
                if ok {
                    assert!(outcome.is_ok(), "{name} write {path}: {outcome:?}");
                    assert!(expected["value"].is_null(), "{name} write result is null");
                } else {
                    let error = outcome.expect_err("the captured write is rejected");
                    let errno = expected["error"]["errno"]
                        .as_u64()
                        .expect("rejection names errno");
                    assert!(
                        error.contains(format!("os error {errno}").as_str()),
                        "{name} write error {error:?} names os error {errno}"
                    );
                }
            } else {
                let outcome = read_worktree(&repository, path).await;
                if ok {
                    let actual: CapturedPath = outcome.expect("the captured read succeeds");
                    let expected_path: CapturedPath =
                        serde_json::from_value(expected["value"].clone())
                            .expect("the captured path parses");
                    assert_eq!(actual, expected_path, "{name} read {path}");
                } else {
                    let error = outcome.expect_err("the captured read is rejected");
                    let errno = expected["error"]["errno"]
                        .as_u64()
                        .expect("rejection names errno");
                    assert!(
                        error.contains(format!("os error {errno}").as_str()),
                        "{name} read error {error:?} names os error {errno}"
                    );
                }
            }
        }
        let expected_snapshot: ExpectedSnapshot =
            serde_json::from_value(case["ledger"].clone()).expect("the expected ledger parses");
        assert_eq!(
            normalized_snapshot(&ledger.snapshot()),
            expected_snapshot,
            "{name}"
        );
    }
}

/// A malformed stage listing without an object id captures the path as absent.
#[tokio::test(flavor = "multi_thread")]
async fn index_capture_treats_a_malformed_listing_as_absent() {
    let scratch = fresh_root("concurrent-worker-index-malformed-");
    let fixture_root = scratch.path();
    let repository = TestRepository {
        worktree: fixture_root.join("repo"),
        branch: String::from("main"),
        real_git: fixture_root.join("standin").join("realgit"),
        real_environment: BTreeMap::new(),
        wrapper_environment: BTreeMap::new(),
        editor_program: fixture_root.join("tools").join("editor"),
        scripted_editor_program: fixture_root.join("tools").join("scripted-editor"),
    };
    let process = RecordingProcess {
        head_output: String::new(),
        real_git_responses: vec![FakeResponse {
            args: vec![
                String::from("ls-files"),
                String::from("--stage"),
                String::from("-z"),
                String::from("--"),
                String::from("a.txt"),
            ],
            stdout: Some(String::from("garbage\n")),
            stdout_bytes: None,
            stderr: String::new(),
            exit_code: 0,
        }],
        start_behavior: FakeStart::Hold,
        invocations: Mutex::new(Vec::new()),
        kill_calls: Arc::new(AtomicUsize::new(0)),
    };
    let captured = read_index_entry(&process, &repository, "a.txt")
        .await
        .expect("a malformed listing captures the path without bytes");
    assert_eq!(
        captured,
        CapturedPath {
            path: String::from("a.txt"),
            bytes: None,
        }
    );
}
