//! Replays every committed TypeScript case of `fixtures/remote-verdict`
//! against the Rust port with inert injected backends.

use monochromatic_empty_home as _;

#[path = "remote_verdict_lifecycle_tests/binary_cases.rs"]
mod binary_cases;
#[path = "remote_verdict_lifecycle_tests/gate_beside_cases.rs"]
mod gate_beside_cases;
#[path = "remote_verdict_lifecycle_tests/gate_cases.rs"]
mod gate_cases;
#[path = "remote_verdict_lifecycle_tests/gate_fetch_cases.rs"]
mod gate_fetch_cases;
#[path = "remote_verdict_lifecycle_tests/program_bounds_cases.rs"]
mod program_bounds_cases;
#[path = "remote_verdict_lifecycle_tests/program_cases.rs"]
mod program_cases;
#[path = "remote_verdict_lifecycle_tests/program_stage_cases.rs"]
mod program_stage_cases;
#[path = "remote_verdict_lifecycle_tests/ready_built_program_cases.rs"]
mod ready_built_program_cases;
#[path = "remote_verdict_reference_cases/remote_verdict_constants_evidence_cases.rs"]
mod remote_verdict_constants_evidence_cases;
#[path = "remote_verdict_lifecycle_tests/remote_verdict_gate_fixtures.rs"]
mod remote_verdict_gate_fixtures;
#[path = "remote_verdict_reference_cases/remote_verdict_main_cases.rs"]
mod remote_verdict_main_cases;
#[path = "remote_verdict_reference_cases/remote_verdict_program_cases.rs"]
mod remote_verdict_program_cases;
#[path = "remote_verdict_reference_cases/remote_verdict_run_cases.rs"]
mod remote_verdict_run_cases;
#[path = "remote_verdict_reference_cases/remote_verdict_step_cases.rs"]
mod remote_verdict_step_cases;
mod remote_verdict_support;
#[path = "remote_verdict_reference_cases/remote_verdict_verdict_cases.rs"]
mod remote_verdict_verdict_cases;

use git_policy_cli_container_tests::remote_verdict_evidence::worktree_root;
use serde_json::Value;

#[test]
fn remote_verdict_corpus_replays_every_case_once() {
    let corpus: Value = remote_verdict_support::load_corpus();
    assert_eq!(corpus["schemaVersion"].as_u64(), Some(1));
    assert_eq!(
        corpus["captureCommit"].as_str(),
        Some("2d62fe86f14607f7458401a242d814985ab8f450")
    );
    assert_eq!(
        corpus["normalizedFields"]
            .as_array()
            .expect("normalization list")
            .len(),
        4
    );
    let cases: &Vec<Value> = corpus["cases"].as_array().expect("cases list");
    assert_eq!(cases.len(), 67);
    let mut replayed: usize = 0;
    for case in cases {
        let id: &str = case["id"].as_str().expect("case id");
        let group: &str = case["group"].as_str().expect("case group");
        let operation: &str = case["operation"].as_str().expect("case operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let handled_flags: [bool; 6] = [
            remote_verdict_constants_evidence_cases::replay(group, operation, input, expected),
            remote_verdict_verdict_cases::replay(group, operation, input, expected),
            remote_verdict_step_cases::replay(group, operation, input, expected),
            remote_verdict_program_cases::replay(group, operation, input, expected),
            remote_verdict_run_cases::replay(group, operation, input, expected),
            remote_verdict_main_cases::replay(group, operation, input, expected),
        ];
        let handled: usize = handled_flags
            .into_iter()
            .filter(|flag| return *flag)
            .count();
        assert_eq!(
            handled, 1,
            "case {id}: exactly one replay module must handle {operation}"
        );
        replayed += 1;
    }
    assert_eq!(replayed, cases.len());
}

#[test]
fn worktree_root_is_the_repository_root() {
    let root = worktree_root();
    let expected = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("crate sits three folders below the root")
        .to_path_buf();
    assert_eq!(root, expected);
}
