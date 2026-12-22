//! What:
//!  Replay the captured pass-one cases against the Rust pass-one module.
//! Why:
//!  The selected modules,
//!  test targets,
//!  filterset and rejection sentences must match the TypeScript source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(await passOneFor(testCase.input), testCase.expected);
//! ```

/// Import the shared fixture field readers and rejection comparison.
use crate::support::{
    assert_tooling_rejection,
    materialize_fixture_crate,
    strings,
    text,
};
/// Import the pass-one functions and constants under test.
use git_policy_cli_mutation::git_mutation_pass_one::{
    GitMutationPassOne,
    GitMutationPassOneError,
    GitMutationSelectTestsArguments,
    SLOW_TEST_TARGETS,
    pass_one_for,
};
/// Import the shared mutation tooling error type.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the parsed JSON value type.
use serde_json::Value;

/// Selector that checks the request and returns the captured command.
struct CheckingSelector<'text> {
    /// Command the pass-one function must hand to the selector.
    expected_command: &'text [String],
    /// Filterset the pass-one function must hand to the selector.
    expected_filterset: &'text str,
    /// Command the selector returns as the selected command.
    command_result: Vec<String>,
}

/// Check the selector's inputs and return the captured selected command.
impl GitMutationSelectTestsArguments for CheckingSelector<'_> {
    /// Check the command and filterset,
    /// then answer the captured selected command.
    fn select_tests_arguments(
        &self,
        command: &[String],
        filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        assert_eq!(
            command, self.expected_command,
            "the selector receives the original campaign command"
        );
        assert_eq!(
            filterset, self.expected_filterset,
            "the selector receives the computed filterset"
        );
        return Ok(self.command_result.clone());
    }
}

/// Selector that fails a rejected case if pass one calls it.
struct UncalledSelector;

/// Refuse to select tests for a case rejected before selection.
impl GitMutationSelectTestsArguments for UncalledSelector {
    /// Report that a rejected case reached the selector.
    fn select_tests_arguments(
        &self,
        _command: &[String],
        _filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        return Err(CargoMutantsToolingError::new("selector must not run"));
    }
}

/// Selector that reports a shared helper failure.
struct FailingSelector;

/// Return one tooling error from the shared selector.
impl GitMutationSelectTestsArguments for FailingSelector {
    /// Refuse the shared command extension.
    fn select_tests_arguments(
        &self,
        _command: &[String],
        _filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        return Err(CargoMutantsToolingError::new("shared selector refused"));
    }
}

/// Replay every captured pass-one case.
#[test]
fn git_mutation_pass_one_cases_match_the_typescript_capture() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../fixtures/git-mutation-options/pass-one.json"
    ))
    .expect("the pass-one fixture is JSON");
    let constants: &Value = fixture
        .get("constants")
        .expect("the pass-one fixture holds constants");
    assert_eq!(
        serde_json::to_value(SLOW_TEST_TARGETS).expect("slow targets serialize to JSON"),
        constants["slowTestTargets"],
        "slow test targets differ"
    );
    let crate_folder = materialize_fixture_crate();
    let crate_directory: String = crate_folder
        .path()
        .join("fixture-crate")
        .to_string_lossy()
        .into_owned();
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("the pass-one fixture holds cases");
    for test_case in cases {
        let id: &str = text(test_case, "id");
        let input: &Value = &test_case["input"];
        let scopes: Vec<String> = strings(&input["scopes"]);
        let command: Vec<String> = strings(&input["command"]);
        let expected: &Value = &test_case["expected"];
        if expected["ok"].as_bool() == Some(true) {
            let expected_value: &Value = &expected["value"];
            let expected_command: Vec<String> = strings(&expected_value["command"]);
            let selector: CheckingSelector<'_> = CheckingSelector {
                expected_command: command.as_slice(),
                expected_filterset: text(expected_value, "filterset"),
                command_result: expected_command,
            };
            let actual: GitMutationPassOne = pass_one_for(
                crate_directory.as_str(),
                scopes.as_slice(),
                command.as_slice(),
                &selector,
            )
            .expect("an accepted pass-one case succeeds");
            let actual_value: Value =
                serde_json::to_value(actual).expect("pass one serializes to JSON");
            assert_eq!(&actual_value, expected_value, "{id}: pass one differs");
        } else {
            let error: GitMutationPassOneError = pass_one_for(
                crate_directory.as_str(),
                scopes.as_slice(),
                command.as_slice(),
                &UncalledSelector,
            )
            .expect_err("a rejected pass-one case fails");
            assert_tooling_rejection(id, error.name(), error.to_string().as_str(), expected);
        }
    }
}

/// Check that the selector's own failure reaches the caller unchanged.
#[test]
fn git_mutation_pass_one_propagates_the_selector_error() {
    let crate_folder = materialize_fixture_crate();
    let crate_directory: String = crate_folder
        .path()
        .join("fixture-crate")
        .to_string_lossy()
        .into_owned();
    let scopes: Vec<String> = vec![String::from("src/alpha.rs")];
    let command: Vec<String> = vec![String::from("cargo"), String::from("mutants")];
    let error: GitMutationPassOneError = pass_one_for(
        crate_directory.as_str(),
        scopes.as_slice(),
        command.as_slice(),
        &FailingSelector,
    )
    .expect_err("the selector failure propagates");
    assert_eq!(error.name(), "CargoMutantsToolingError");
    assert_eq!(error.to_string(), "shared selector refused");
}
