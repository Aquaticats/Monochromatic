//! Replay the captured cleanup cases against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of cleanupCases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

use crate::remote_branch_fixture_support as support;

use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of,
    kind_of,
    kind_word,
};
use git_policy_cli_container_tests::remote_branch_cleanup::{
    CleanupState,
    MachineNames,
    list_prefix_of,
    machine_cleanup_of,
};
use git_policy_cli_container_tests::remote_branch_commands::BranchEnvironment;
use serde_json::Value;
use support::remote_branch_scripted_commands::ScriptedCommands;
use support::{
    fixture_cases,
    normalize_value,
    object_of,
    scratch_root,
    value_of_strings,
};

fn backend_of_word(
    word: &str
) -> git_policy_cli_container_tests::guest_options_backend::GuestBackend {
    return guest_backend_of(kind_of(word).expect("known backend kind"));
}

#[test]
fn cleanup_cases_match_the_captured_corpus() {
    for case in fixture_cases() {
        let id: &str = case["id"].as_str().expect("id");
        if case["group"].as_str() != Some("cleanup") {
            continue;
        }
        let operation: &str = case["operation"].as_str().expect("operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let temp = scratch_root("cleanup-case");
        let root_text: String = temp.path().to_string_lossy().into_owned();
        let backend = backend_of_word(input["backendKind"].as_str().expect("backendKind"));
        let commands = ScriptedCommands::new().with_mvm_answers(&input["mvmAnswers"]);
        let env: BranchEnvironment = BranchEnvironment::empty();
        match operation {
            "listPrefixOf" => {
                let listed = list_prefix_of(
                    &commands,
                    input["prefix"].as_str().expect("prefix"),
                    root_text.as_str(),
                    &env,
                    &backend,
                );
                let actual: Value = object_of(vec![
                    (
                        "listed",
                        object_of(vec![
                            ("status", Value::from(listed.status)),
                            ("output", Value::String(listed.output)),
                            ("names", value_of_strings(listed.names.as_slice())),
                        ]),
                    ),
                    ("calls", Value::Array(commands.mvm_calls.borrow().clone())),
                ]);
                assert_eq!(normalize_value(&actual, temp.path()), *expected, "{id}");
            }
            "machineCleanupOf" => {
                let letters: &str = input["letters"].as_str().expect("letters");
                let test_letters: &str = input["testLetters"].as_str().expect("testLetters");
                let printed: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
                let print = |line: String| {
                    printed.borrow_mut().push(line);
                };
                let mut state = CleanupState {
                    proved: true,
                };
                let cleanup_commands = commands.with_task_answers(&Value::Array(vec![
                    object_of(vec![("status", Value::from(0))]),
                    object_of(vec![("status", Value::from(0))]),
                ]));
                let machines = MachineNames {
                    r1: format!("{letters}-r1"),
                    r2: format!("{test_letters}-r2"),
                };
                let result = machine_cleanup_of(
                    &cleanup_commands,
                    temp.path().join("worktree").to_string_lossy().as_ref(),
                    root_text.as_str(),
                    &machines,
                    letters,
                    test_letters,
                    &env,
                    &backend,
                    &print,
                    &mut state,
                );
                assert!(result.is_ok(), "{id}: cleanup must succeed");
                let requests: Vec<Value> = cleanup_commands
                    .task_requests
                    .borrow()
                    .iter()
                    .map(|asked| {
                        return object_of(vec![
                            ("action", Value::String(asked.action.clone())),
                            ("slot", Value::String(asked.slot.word().to_owned())),
                            (
                                "backendKind",
                                Value::String(kind_word(asked.backend.kind).to_owned()),
                            ),
                        ]);
                    })
                    .collect();
                let actual: Value = object_of(vec![
                    (
                        "state",
                        object_of(vec![("proved", Value::Bool(state.proved))]),
                    ),
                    ("printed", value_of_strings(printed.borrow().as_slice())),
                    ("requests", Value::Array(requests)),
                    (
                        "calls",
                        Value::Array(cleanup_commands.mvm_calls.borrow().clone()),
                    ),
                ]);
                assert_eq!(normalize_value(&actual, temp.path()), *expected, "{id}");
            }
            other => panic!("unknown cleanup operation {other} in {id}"),
        }
    }
}
