//! What:
//!  Nextest controls replaying the committed test-container workflow corpus.
//! Why:
//!  The TypeScript capture is the durable oracle for every accepted and rejected CLI path of test-native-container.ts,
//!  replayed through the real Rust binary with only local inert stand-ins.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await describe({ name: '', children: cases.map(replay) });
//! ```

use monochromatic_empty_home as _;

/// Import the SHA-256 helper for fixture digest verification.
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;

/// The recorded crates a replay declares in its made-up repository.
#[path = "recorded_wrapper_crates/mod.rs"]
mod recorded_wrapper_crates;

/// Import the workflow's protocol controls.
#[path = "test_container_workflow_support/test_container_workflow_controls.rs"]
mod test_container_workflow_controls;
/// Import fixture readers.
#[path = "test_container_workflow_support/test_container_workflow_fixtures.rs"]
mod test_container_workflow_fixtures;
/// Import the materialization helpers.
#[path = "test_container_workflow_support/test_container_workflow_materialize.rs"]
mod test_container_workflow_materialize;
/// Import the normalization helpers.
#[path = "test_container_workflow_support/test_container_workflow_normalize.rs"]
mod test_container_workflow_normalize;
/// Import the replay and expected-value builders.
#[path = "test_container_workflow_support/test_container_workflow_replay.rs"]
mod test_container_workflow_replay;

/// Import the helpers used by these tests.
use test_container_workflow_fixtures::{
    case_named,
    cases_with_prefix,
    fixture_directory,
    read_fixture_bytes,
    read_fixture_json,
};
use test_container_workflow_replay::{
    expected_case_value,
    replay_case,
};

/// Verify every committed corpus file matches its recorded digest and size.
#[test]
fn fixture_index_digests_match_committed_files() {
    let index: serde_json::Value = read_fixture_json("index.json");
    let fixtures: &Vec<serde_json::Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    assert!(!fixtures.is_empty(), "fixture index lists committed files");
    for entry in fixtures {
        let path: &str = entry["path"].as_str().expect("fixture path is a string");
        let expected_sha: &str = entry["sha256"].as_str().expect("digest is a string");
        let expected_bytes: u64 = entry["bytes"].as_u64().expect("size is a number");
        let bytes: Vec<u8> = read_fixture_bytes(path);
        assert_eq!(
            sha256_hex(bytes.as_slice()),
            expected_sha,
            "digest of {path}"
        );
        assert_eq!(bytes.len() as u64, expected_bytes, "size of {path}");
    }
    assert!(fixture_directory().is_dir(), "fixture directory exists");
}

/// Replay every committed case and compare its whole normalized result.
#[test]
fn captured_test_container_workflow_cases_match() {
    let corpus: serde_json::Value = read_fixture_json("cases.json");
    let cases: &Vec<serde_json::Value> = corpus["cases"].as_array().expect("cases array");
    assert!(!cases.is_empty(), "corpus holds cases");
    let mut replayed: usize = 0;
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name is a string");
        let actual: serde_json::Value = replay_case(case);
        let expected: serde_json::Value = expected_case_value(case);
        assert_eq!(
            actual, expected,
            "case {name} matches the captured TS result"
        );
        replayed += 1;
    }
    assert_eq!(replayed, cases.len(), "every case replayed");
}

/// Check the accepted cases write passed records and remove their contexts.
#[test]
fn accepted_cases_match_evidence_and_cleanup() {
    let corpus: serde_json::Value = read_fixture_json("cases.json");
    let accepted: Vec<&serde_json::Value> = cases_with_prefix(&corpus, "accepted-");
    assert!(!accepted.is_empty(), "corpus holds accepted cases");
    for case in accepted {
        let actual: serde_json::Value = replay_case(case);
        let expected: serde_json::Value = expected_case_value(case);
        assert_eq!(actual, expected, "accepted case matches");
        assert_eq!(
            actual["contextRemoved"],
            serde_json::Value::Bool(true),
            "accepted case removed its contexts"
        );
        assert!(
            actual["evidenceFiles"].get("manifest.json").is_some(),
            "accepted case wrote manifest.json"
        );
        assert!(
            actual["evidenceFiles"].get("passed.json").is_some(),
            "accepted case wrote passed.json"
        );
    }
}

/// Check option rejections start no stand-in command and print no stdout.
#[test]
fn rejected_option_cases_match_without_commands() {
    let corpus: serde_json::Value = read_fixture_json("cases.json");
    for name in [
        "rejected-unknown-option",
        "rejected-invalid-limit",
        "rejected-empty-filter",
    ] {
        let case: &serde_json::Value = case_named(&corpus, name);
        let actual: serde_json::Value = replay_case(case);
        let expected: serde_json::Value = expected_case_value(case);
        assert_eq!(actual, expected, "option rejection {name} matches");
        assert_eq!(
            actual["stdout"].as_str(),
            Some(""),
            "no stdout before refusal"
        );
        assert_eq!(
            actual["calls"].as_array().map(Vec::len),
            Some(0),
            "no command starts before refusal"
        );
    }
}

/// Check the partial-evidence rejection branches match their captured records.
#[test]
fn rejected_partial_evidence_cases_match() {
    let corpus: serde_json::Value = read_fixture_json("cases.json");
    for name in ["rejected-stale-sidecar-lock", "rejected-missing-toolchain"] {
        let case: &serde_json::Value = case_named(&corpus, name);
        let actual: serde_json::Value = replay_case(case);
        let expected: serde_json::Value = expected_case_value(case);
        assert_eq!(
            actual, expected,
            "partial evidence rejection {name} matches"
        );
    }
}

/// Check check-failure paths keep the manifest and write no passed record.
#[test]
fn rejected_check_cases_match_final_manifest_without_passed() {
    let corpus: serde_json::Value = read_fixture_json("cases.json");
    for name in ["rejected-suite-failure", "rejected-clippy-failure"] {
        let case: &serde_json::Value = case_named(&corpus, name);
        let actual: serde_json::Value = replay_case(case);
        let expected: serde_json::Value = expected_case_value(case);
        assert_eq!(actual, expected, "check rejection {name} matches");
        assert!(
            actual["evidenceFiles"].get("manifest.json").is_some(),
            "check rejection wrote manifest.json"
        );
        assert!(
            actual["evidenceFiles"].get("passed.json").is_none(),
            "check rejection wrote no passed.json"
        );
    }
}
