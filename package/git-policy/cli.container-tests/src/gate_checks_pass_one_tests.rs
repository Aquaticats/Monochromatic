//! Sidecar controls for the captured pass-one cases.

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_test_scope::TestScope;

use crate::gate_checks_fixture_support::{
    read_fixture,
    read_fixture_json,
    scratch_case,
    string_list,
};
use crate::gate_checks_pass_one::{
    PassOne,
    PassOneInput,
    SLOW_TEST_TARGETS,
    TestSelectionArguments,
    pass_one_for,
};

/// The test-selection behavior the shared TypeScript helper has.
///
/// What:
///  `FixtureSelection` inserts the `--cargo-test-arg` filterset and no-tests options
///  before the first bare `--` or at the end;
///  it stands in for the missing Rust binding of the shared mutation helper.
/// Why:
///  pass-one captures the extended command and the adapter boundary is exercised here.
struct FixtureSelection;

impl TestSelectionArguments for FixtureSelection {
    fn select_tests_arguments(
        &self,
        command: &[String],
        filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        if filterset.trim().is_empty() {
            return Err(CargoMutantsToolingError::new(
                "A test selection needs a nextest filterset expression, but it is empty.",
            ));
        }
        let dash_position: usize = match command.iter().position(|word| return word == "--") {
            Some(index) => index,
            None => command.len(),
        };
        let mut selected: Vec<String> = Vec::new();
        for word in &command[..dash_position] {
            selected.push(word.clone());
        }
        selected.push(format!("--cargo-test-arg=--filterset={filterset}"));
        selected.push(String::from("--cargo-test-arg=--no-tests=pass"));
        for word in &command[dash_position..] {
            selected.push(word.clone());
        }
        return Ok(selected);
    }
}

/// Materialize the synthetic crate from the committed fixture inputs.
fn materialize_crate(
    fixture: &Value,
    crate_directory: &std::path::Path,
) {
    let crate_inputs = fixture["crateInputs"]
        .as_object()
        .expect("crateInputs is an object");
    for (relative_target, source_value) in crate_inputs {
        let source_name: &str = source_value
            .as_str()
            .expect("fixture source path is a string");
        let target_path: PathBuf = crate_directory.join(relative_target);
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent).expect("crate fixture parent is made");
        }
        fs::write(target_path, read_fixture(source_name)).expect("crate fixture file is written");
    }
}

/// Compare one scanned scope with its fixture record.
fn assert_scope_matches(
    actual: &TestScope,
    expected: &Value,
    case_name: &str,
) {
    assert_eq!(
        actual.library_modules,
        string_list(&expected["libraryModules"]),
        "{case_name}: libraryModules"
    );
    assert_eq!(
        actual.library_module_count as u64,
        expected["libraryModuleCount"]
            .as_u64()
            .expect("libraryModuleCount"),
        "{case_name}: libraryModuleCount"
    );
    assert_eq!(
        actual.test_targets,
        string_list(&expected["testTargets"]),
        "{case_name}: testTargets"
    );
    assert_eq!(
        actual.mutated_modules,
        string_list(&expected["mutatedModules"]),
        "{case_name}: mutatedModules"
    );
}

#[test]
fn slow_test_targets_match_the_fixture_constant() {
    let fixture: Value = read_fixture_json("pass-one.json");
    let expected: Vec<String> = string_list(&fixture["constants"]["slowTestTargets"]);
    let actual: Vec<String> = SLOW_TEST_TARGETS
        .iter()
        .map(|word| return (*word).to_string())
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn pass_one_cases_match_the_fixture() {
    let fixture: Value = read_fixture_json("pass-one.json");
    let scratch = scratch_case("pass-one-crate");
    materialize_crate(&fixture, scratch.path());
    let crate_text: String = scratch.path().to_string_lossy().into_owned();
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let scopes: Vec<String> = string_list(&input["scopes"]);
        let command: Vec<String> = string_list(&input["command"]);
        let pass_input = PassOneInput {
            crate_directory: crate_text.as_str(),
            scopes: scopes.as_slice(),
            command: command.as_slice(),
        };
        let outcome = pass_one_for(&pass_input, &FixtureSelection);
        let expected: &Value = &case["outcome"];
        let expected_ok: bool = expected["ok"].as_bool().expect("outcome ok");
        match outcome {
            Ok(answer) => {
                assert!(expected_ok, "{name}: expected refusal");
                let expected_value: &Value = &expected["value"];
                let actual_answer: PassOne = answer;
                assert_eq!(
                    actual_answer.command,
                    string_list(&expected_value["command"]),
                    "{name}: command"
                );
                assert_eq!(
                    actual_answer.filterset,
                    expected_value["filterset"]
                        .as_str()
                        .expect("filterset is a string"),
                    "{name}: filterset"
                );
                assert_scope_matches(&actual_answer.scope, &expected_value["scope"], name);
            }
            Err(error) => {
                assert!(!expected_ok, "{name}: expected success");
                assert_eq!(
                    error.name(),
                    expected["error"]["name"].as_str().expect("error name"),
                    "{name}: error name"
                );
                assert_eq!(
                    error.message(),
                    expected["error"]["message"]
                        .as_str()
                        .expect("error message"),
                    "{name}: error message"
                );
            }
        }
    }
}
