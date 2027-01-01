//! What:
//!  Replay the committed systemd-run argument corpus.
//! Why:
//!  The unit bounds,
//!  expansion switch,
//!  environment entries and untouched body must match the captured arrays.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(buildSystemdRunArguments(testCase.input), testCase.outcome.value);
//! ```

/// Import fixture loading and outcome comparison helpers.
use crate::support::{
    assert_json_equal,
    assert_outcome,
    json_object,
    json_string,
    json_string_list,
    json_u64,
    load_fixture,
    string_array,
};
/// Import the constants recorded beside the cases.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::{
    MAXIMUM_UNIT_IO_WEIGHT,
    SHELL_PROGRAM,
    SYSTEMD_RUN_PROGRAM,
    UNIT_IO_WEIGHT,
};
/// Import the typed tooling failure for the shared outcome helper.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;
/// Import the systemd-run argument builder and its typed input.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_systemd_run::{
    SystemdRunArgumentsInput,
    build_systemd_run_arguments,
};
/// Import JSON values for fixture comparison.
use serde_json::Value;

/// What:
///  `replays_the_systemd_run_fixture` checks every captured unit argument array.
/// Why:
///  Dollar forms and multi-line bodies must stay whole arguments with expansion off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.cases) { ... }
/// ```
#[test]
fn replays_the_systemd_run_fixture() {
    let fixture: Value = load_fixture("systemd_run.json");
    let constants: &Value = fixture.get("constants").expect("fixture holds constants");
    let actual_constants: Value = json_object(vec![
        ("systemdRunProgram", json_string(SYSTEMD_RUN_PROGRAM)),
        ("shellProgram", json_string(SHELL_PROGRAM)),
        ("unitIoWeight", json_u64(UNIT_IO_WEIGHT)),
        ("maximumUnitIoWeight", json_u64(MAXIMUM_UNIT_IO_WEIGHT)),
    ]);
    assert_json_equal(&actual_constants, constants, "systemd_run constants");
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("systemd fixture holds cases");
    let mut executed: usize = 0;
    for test_case in cases {
        let name: &str = test_case
            .get("name")
            .and_then(Value::as_str)
            .expect("case has a name");
        let input: &Value = test_case.get("input").expect("case holds input");
        let expected: &Value = test_case.get("outcome").expect("case holds outcome");
        let unit: &str = input
            .get("unit")
            .and_then(Value::as_str)
            .expect("input unit");
        let memory_max: &str = input
            .get("memoryMax")
            .and_then(Value::as_str)
            .expect("input memoryMax");
        let cpu_quota: &str = input
            .get("cpuQuota")
            .and_then(Value::as_str)
            .expect("input cpuQuota");
        let tasks_max: u64 = input
            .get("tasksMax")
            .and_then(Value::as_u64)
            .expect("input tasksMax");
        let working_directory: &str = input
            .get("workingDirectory")
            .and_then(Value::as_str)
            .expect("input workingDirectory");
        let environment: Vec<String> = string_array(
            input.get("environment").expect("input environment"),
            "systemd environment",
        );
        let body: &str = input
            .get("body")
            .and_then(Value::as_str)
            .expect("input body");
        let typed_input: SystemdRunArgumentsInput<'_> = SystemdRunArgumentsInput {
            unit,
            memory_max,
            cpu_quota,
            tasks_max,
            working_directory,
            environment: environment.as_slice(),
            body,
        };
        let built: Vec<String> = build_systemd_run_arguments(&typed_input);
        let actual: Result<Value, CargoMutantsToolingError> = Ok(json_string_list(&built));
        assert_outcome(actual, expected, name);
        executed += 1;
    }
    assert!(executed > 0, "the systemd fixture must execute cases");
}
