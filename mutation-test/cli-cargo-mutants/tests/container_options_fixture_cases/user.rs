//! What:
//!  Replay the committed container user namespace corpus.
//! Why:
//!  Numeric,
//!  empty,
//!  whitespace and named image users must produce the captured keep-id arguments.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(keepIdArguments(testCase.input), testCase.outcome.value);
//! ```

/// Import fixture loading and outcome comparison helpers.
use crate::support::{
    assert_outcome,
    json_string_list,
    load_fixture,
};
/// Import the typed tooling failure for the shared outcome helper.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;
/// Import the keep-id argument builder.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_user::keep_id_arguments;
/// Import JSON values for fixture comparison.
use serde_json::Value;

/// What:
///  `replays_the_container_user_fixture` checks every captured keep-id input.
/// Why:
///  The TypeScript test's four cases and the extra whitespace and separator cases become one oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of userFixture.cases) { ... }
/// ```
#[test]
fn replays_the_container_user_fixture() {
    let fixture: Value = load_fixture("user.json");
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("user fixture holds cases");
    let mut executed: usize = 0;
    for test_case in cases {
        let name: &str = test_case
            .get("name")
            .and_then(Value::as_str)
            .expect("case has a name");
        let input: &str = test_case
            .get("input")
            .and_then(Value::as_str)
            .expect("case input is text");
        let expected: &Value = test_case.get("outcome").expect("case has an outcome");
        let built: Vec<String> = keep_id_arguments(input);
        let actual: Result<Value, CargoMutantsToolingError> = Ok(json_string_list(&built));
        assert_outcome(actual, expected, name);
        executed += 1;
    }
    assert!(executed > 0, "the user fixture must execute cases");
}
