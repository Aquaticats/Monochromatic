//! What:
//!  Captured real-Git controls for the kept-evidence reads and settle wait.
//! Why:
//!  The TypeScript oracle pins reference listing,
//!  commit reads,
//!  pruning records,
//!  reachability,
//!  recovery and both settle-wait transitions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // git cases from fixtures/scenario-kept-evidence/git_cases.json
//! ```

use crate::concurrent_git_read_target::{
    WatchedRealGitRunner,
    checked_stdout,
};
use crate::concurrent_repository_real_git::git_arguments;
use crate::scenario_kept_evidence_constants::PRUNED_KEPT_REFERENCE_LOG_NAME;
use crate::scenario_kept_evidence_git_fixture::{
    TestRepository,
    git_cases_fixture,
    materialize_git_fixture_repository,
};
use crate::scenario_kept_evidence_reads::{
    branch_reachable_commits,
    read_kept_reference,
    read_pruned_kept_references,
    recovered_kept_references,
    side_refs,
};
use crate::git_not_a_repository_sentence::normalize_git_not_a_repository_sentence;
use crate::scenario_kept_evidence_settle::{
    KeptReferenceSettleTiming,
    settled_kept_references_with_timing,
};
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::time::Duration;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NamespaceInput {
    namespace: String,
}

#[derive(Deserialize)]
struct ReferenceInput {
    name: String,
    object: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecoveredInput {
    before_the_branch_moved: bool,
    service_log: String,
}

#[derive(Deserialize)]
struct EmptyInput {}

/// Delete kept references 7 and 8 from the fixture repository.
async fn remove_default_kept_refs(repository: &TestRepository) {
    let worktree = repository.worktree.clone();
    for reference in ["refs/cli-git/kept/7", "refs/cli-git/kept/8"] {
        let _output: String = repository
            .git_checked(&["update-ref", "-d", reference], worktree.as_path())
            .await;
    }
    return;
}

/// Write one pruned kept-reference log into the fixture's common directory.
fn write_pruned_log(
    repository: &TestRepository,
    text: &str,
) {
    let path = repository
        .common_dir
        .join(PRUNED_KEPT_REFERENCE_LOG_NAME);
    fs::write(path.as_path(), text.as_bytes()).expect("the fixture pruning log is written");
}

/// Apply the per-case repository mutation captured by the test setup.
async fn prepare_case(
    repository: &TestRepository,
    name: &str,
) {
    match name {
        "present-log" => {
            write_pruned_log(
                repository,
                "{\"reference\":\"refs/cli-git/kept/7\",\"commit\":\"1111\",\"why\":\"reached-a-branch\"}\n",
            );
        }
        "malformed-log" => {
            write_pruned_log(repository, "{\"reference\":\"refs/cli-git/kept/7\"}\n");
        }
        "invalid-json-log" => {
            write_pruned_log(repository, "not json\n");
        }
        "settled-kept-pruned-log" => {
            remove_default_kept_refs(repository).await;
            write_pruned_log(
                repository,
                "{\"reference\":\"refs/cli-git/kept/7\",\"commit\":\"1111\",\"why\":\"reached-a-branch\"}\n{\"reference\":\"refs/cli-git/kept/8\",\"commit\":\"2222\",\"why\":\"too-old\"}\n",
            );
        }
        "settled-kept-removed-during-wait" | "settled-kept-timeout" => {
            remove_default_kept_refs(repository).await;
            let worktree = repository.worktree.clone();
            let victim_oid = repository.commit_oid("victim").to_owned();
            let _set_output: String = repository
                .git_checked(
                    &["update-ref", "refs/cli-git/kept/9", victim_oid.as_str()],
                    worktree.as_path(),
                )
                .await;
            let log_text: String = format!(
                "{{\"reference\":\"refs/cli-git/kept/9\",\"commit\":\"{victim_oid}\",\"why\":\"reached-a-branch\"}}\n"
            );
            write_pruned_log(repository, log_text.as_str());
        }
        _ => {}
    }
}

/// Sort token-normalized reachable arrays before comparison.
fn sort_reachable_arrays(value: &mut Value) {
    match value {
        Value::Array(items) => {
            items.sort_by(|left, right| return left.as_str().cmp(&right.as_str()));
        }
        Value::Object(fields) => {
            for (key, item) in fields {
                if key.as_str() == "reachable" {
                    sort_reachable_arrays(item);
                }
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// Normalize one case value and apply the fixture's sorted reachable order.
fn normalized_case_value(
    repository: &TestRepository,
    operation: &str,
    value: &Value,
) -> Value {
    let mut normalized: Value = repository.normalize_value(value);
    if operation == "branchReachableCommits" {
        sort_reachable_arrays(&mut normalized);
    } else if operation == "settledKeptReferences"
        && let Value::Object(fields) = &mut normalized
        && let Some(reachable) = fields.get_mut("reachable")
    {
        sort_reachable_arrays(reachable);
    }
    return normalized;
}

/// Compare one accepted or rejected Git case result with the fixture.
fn assert_git_result<ValueType: Serialize + std::fmt::Debug>(
    repository: &TestRepository,
    operation: &str,
    name: &str,
    actual: Result<ValueType, String>,
    expected: &Value,
) {
    if let Some(expected_ok) = expected.get("ok") {
        let value: ValueType = match actual {
            Ok(ok) => ok,
            Err(error) => panic!("{name}: expected success but got rejection {error}"),
        };
        let raw: Value = serde_json::to_value(value).expect("the read result serializes as JSON");
        let normalized: Value = normalized_case_value(repository, operation, &raw);
        assert_eq!(&normalized, expected_ok, "{name}");
        return;
    }
    let expected_error: &str = expected
        .get("error")
        .and_then(Value::as_str)
        .expect("a rejected Git case carries error text");
    let error: String = match actual {
        Ok(value) => panic!("{name}: expected rejection but got {value:?}"),
        Err(message) => message,
    };
    let normalized: String = repository.normalize_text(error.as_str());
    if expected_error == "invalid JSON" {
        assert!(
            normalized.starts_with("invalid JSON"),
            "{name}: unexpected JSON rejection {normalized}"
        );
        return;
    }
    assert_eq!(
        normalize_git_not_a_repository_sentence(normalized.as_str()),
        normalize_git_not_a_repository_sentence(expected_error),
        "{name}"
    );
}

/// Run every captured Git read case against its own materialized fixture repository.
#[tokio::test]
async fn git_cases_match_captured_fixture() {
    let document: Value = git_cases_fixture();
    let cases: &Vec<Value> = document["cases"]
        .as_array()
        .expect("git cases are an array");
    assert!(!cases.is_empty(), "the fixture holds git cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case has a name");
        let operation: &str = case["operation"].as_str().expect("case has an operation");
        let expected: &Value = &case["expected"];
        let repository: TestRepository = materialize_git_fixture_repository().await;
        prepare_case(&repository, name).await;
        let input: Value = repository.resolve_value_tokens(&case["input"]);
        let mut live_repository = repository.repository.clone();
        if name == "not-a-repository" {
            live_repository.worktree = repository.not_repo.clone();
        }
        if name == "missing-git-start" || name == "missing-git-read" {
            live_repository.real_git = repository.missing_git.clone();
        }
        match operation {
            "sideRefs" => {
                let parsed: NamespaceInput =
                    serde_json::from_value(input).expect("sideRefs input parses");
                let result = side_refs(
                    &WatchedRealGitRunner,
                    &live_repository,
                    parsed.namespace.as_str(),
                )
                .await;
                assert_git_result(&repository, operation, name, result, expected);
            }
            "readKeptReference" => {
                let parsed: ReferenceInput =
                    serde_json::from_value(input).expect("readKeptReference input parses");
                let result = read_kept_reference(
                    &WatchedRealGitRunner,
                    &live_repository,
                    parsed.name.as_str(),
                    parsed.object.as_str(),
                )
                .await;
                assert_git_result(&repository, operation, name, result, expected);
            }
            "readPrunedKeptReferences" => {
                let _parsed: EmptyInput =
                    serde_json::from_value(input).expect("readPrunedKeptReferences input parses");
                let result = read_pruned_kept_references(&live_repository);
                assert_git_result(&repository, operation, name, result, expected);
            }
            "branchReachableCommits" => {
                let _parsed: EmptyInput =
                    serde_json::from_value(input).expect("branchReachableCommits input parses");
                let result = branch_reachable_commits(&WatchedRealGitRunner, &live_repository).await;
                assert_git_result(&repository, operation, name, result, expected);
            }
            "recoveredKeptReferences" => {
                let parsed: RecoveredInput =
                    serde_json::from_value(input).expect("recoveredKeptReferences input parses");
                let result = recovered_kept_references(
                    &WatchedRealGitRunner,
                    &live_repository,
                    parsed.before_the_branch_moved,
                    parsed.service_log.as_str(),
                )
                .await;
                assert_git_result(&repository, operation, name, result, expected);
            }
            "settledKeptReferences" => {
                let _parsed: EmptyInput =
                    serde_json::from_value(input).expect("settledKeptReferences input parses");
                let timing: KeptReferenceSettleTiming = match name {
                    "settled-kept-removed-during-wait" => {
                        KeptReferenceSettleTiming::new(
                            Duration::from_millis(1),
                            Duration::from_millis(500),
                        )
                    }
                    "settled-kept-timeout" => {
                        KeptReferenceSettleTiming::new(
                            Duration::from_millis(1),
                            Duration::from_millis(5),
                        )
                    }
                    _ => KeptReferenceSettleTiming::new(
                        Duration::from_millis(1),
                        Duration::from_millis(100),
                    ),
                };
                let delete_handle = if name == "settled-kept-removed-during-wait" {
                    let target = repository.git_target();
                    let delete_arguments: Vec<String> = git_arguments(&[
                        "update-ref",
                        "-d",
                        "refs/cli-git/kept/9",
                    ]);
                    Some(tokio::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(30)).await;
                        let cwd = target.worktree.clone();
                        let _output: String = checked_stdout(
                            &WatchedRealGitRunner,
                            &target,
                            delete_arguments.as_slice(),
                            cwd.as_path(),
                        )
                        .await
                        .expect("the fixture removes the reached kept reference");
                    }))
                } else {
                    None
                };
                let result = settled_kept_references_with_timing(
                    &WatchedRealGitRunner,
                    &live_repository,
                    timing,
                )
                .await;
                if let Some(handle) = delete_handle {
                    handle.await.expect("the fixture deletion task finishes");
                }
                assert_git_result(&repository, operation, name, result, expected);
            }
            other => panic!("unknown git operation {other} in {name}"),
        }
    }
}
