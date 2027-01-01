//! What:
//!  Replay the committed campaign task argument corpus.
//! Why:
//!  The forwarding order,
//!  repeated patterns and exact single-argument values must match the captured arrays.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(buildTaskArguments(testCase.input), testCase.outcome.value);
//! ```

/// Import fixture loading and outcome comparison helpers.
use crate::support::{
    assert_json_equal,
    assert_outcome,
    json_object,
    json_string,
    json_string_list,
    load_fixture,
    string_array,
};
/// Import the constants recorded beside the cases.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::{
    BUILD_TIMEOUT_FLAG,
    CPUS_FLAG,
    EXAMINE_FLAG,
    MEMORY_FLAG,
    PASSES_FLAG,
    TIMEOUT_FLAG,
};
/// Import the typed tooling failure for the shared outcome helper.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;
/// Import the task argument builder and its typed input.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_task_arguments::{
    CampaignPasses,
    TaskArgumentsInput,
    build_task_arguments,
};
/// Import JSON values for fixture comparison.
use serde_json::Value;

/// What:
///  `replays_the_task_argument_fixture` checks every captured task argument array.
/// Why:
///  Patterns,
///  limits and passes must appear only when named and in the task's reading order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.cases) { ... }
/// ```
#[test]
fn replays_the_task_argument_fixture() {
    let fixture: Value = load_fixture("task_arguments.json");
    let constants: &Value = fixture.get("constants").expect("fixture holds constants");
    let actual_constants: Value = json_object(vec![
        ("timeoutFlag", json_string(TIMEOUT_FLAG)),
        ("buildTimeoutFlag", json_string(BUILD_TIMEOUT_FLAG)),
        ("examineFlag", json_string(EXAMINE_FLAG)),
        ("memoryFlag", json_string(MEMORY_FLAG)),
        ("cpusFlag", json_string(CPUS_FLAG)),
        ("passesFlag", json_string(PASSES_FLAG)),
    ]);
    assert_json_equal(&actual_constants, constants, "task_arguments constants");
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("task fixture holds cases");
    let mut executed: usize = 0;
    for test_case in cases {
        let name: &str = test_case
            .get("name")
            .and_then(Value::as_str)
            .expect("case has a name");
        let input: &Value = test_case.get("input").expect("case holds input");
        let expected: &Value = test_case.get("outcome").expect("case holds outcome");
        let scope_flag: &str = input
            .get("scopeFlag")
            .and_then(Value::as_str)
            .expect("input scopeFlag");
        let scope: &str = input
            .get("scope")
            .and_then(Value::as_str)
            .expect("input scope");
        let timeout_seconds: u64 = input
            .get("timeoutSeconds")
            .and_then(Value::as_u64)
            .expect("input timeoutSeconds");
        let build_timeout_seconds: Option<u64> =
            input.get("buildTimeoutSeconds").and_then(Value::as_u64);
        let mut examine: Vec<String> = Vec::<String>::new();
        if let Some(items) = input.get("examine").and_then(Value::as_array) {
            examine = string_array(&Value::Array(items.clone()), "task examine");
        }
        let memory: Option<&str> = input.get("memory").and_then(Value::as_str);
        let cpus: Option<&str> = input.get("cpus").and_then(Value::as_str);
        let passes: Option<CampaignPasses> = match input.get("passes").and_then(Value::as_u64) {
            Some(1) => Some(CampaignPasses::One),
            Some(2) => Some(CampaignPasses::Two),
            Some(other) => panic!("unexpected pass count {other}"),
            None => None,
        };
        let typed_input: TaskArgumentsInput<'_> = TaskArgumentsInput {
            scope_flag,
            scope,
            timeout_seconds,
            build_timeout_seconds,
            examine: examine.as_slice(),
            memory,
            cpus,
            passes,
        };
        let built: Vec<String> = build_task_arguments(&typed_input);
        let actual: Result<Value, CargoMutantsToolingError> = Ok(json_string_list(&built));
        assert_outcome(actual, expected, name);
        executed += 1;
    }
    assert!(executed > 0, "the task fixture must execute cases");
}
