//! What:
//!  Replays the forwarded scenario list,
//!  strace arguments and sample environment fixtures.
//! Why:
//!  exact names,
//!  arguments,
//!  option order and environment keys pin the captured behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of gitFixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Shared fixture reading and normalization.
use crate::measure_git_support::{
    JsonValue,
    case_id,
    cases_with_operation,
    expected_value,
    field,
    from_json,
    load_fixture,
    maybe_field,
    string_value,
};
/// The Git environment and strace builders under replay.
use git_policy_cli_bench::measure_git_git::{
    environment,
    strace_arguments_with,
};
/// The scenario table shape under replay.
use git_policy_cli_bench::measure_git_scenarios::{
    ForwardedScenario,
    forwarded_scenarios,
};
/// File-system paths for pure environment inputs.
use std::path::Path;

/// The committed scenarios document.
const SCENARIOS_FIXTURE: &str = include_str!("../../fixtures/service-measurement/scenarios.json");
/// The committed Git document.
const GIT_FIXTURE: &str = include_str!("../../fixtures/service-measurement/git.json");

/// Every captured forwarded scenario matches the rebuilt list.
#[test]
fn forwarded_scenarios_match_captured_list() {
    let fixture: JsonValue = load_fixture(SCENARIOS_FIXTURE);
    for case in cases_with_operation(&fixture, "forwarded") {
        // What: Deserialize the captured scenario array into the typed table record.
        // Why:  field names and argument order are compared directly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected: ForwardedScenario[] = case.expected.value;
        // ```
        let expected: Vec<ForwardedScenario> = from_json(expected_value(case));
        assert_eq!(forwarded_scenarios(), expected, "{}", case_id(case));
    }
}

/// Every captured strace argument array matches the rebuilt options and order.
#[test]
fn strace_arguments_match_captured_cases() {
    let fixture: JsonValue = load_fixture(GIT_FIXTURE);
    for case in cases_with_operation(&fixture, "straceArguments") {
        // What: Read the output path and optional trace call list from the case input.
        // Why:  the builder copies both into the argument array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // straceArgumentsWith(input.output, input.traceCalls);
        // ```
        let input: &JsonValue = field(case, "input");
        let output: String = string_value(field(input, "output")).to_string();
        let trace_calls: Option<String> = match field(input, "traceCalls") {
            JsonValue::Null => None,
            value => Some(string_value(value).to_string()),
        };
        let expected: Vec<String> = from_json(expected_value(case));
        assert_eq!(
            strace_arguments_with(output.as_str(), trace_calls.as_deref()),
            expected,
            "{}",
            case_id(case)
        );
    }
}

/// Every captured environment object matches the rebuilt map including key order.
#[test]
fn environment_matches_captured_cases() {
    let fixture: JsonValue = load_fixture(GIT_FIXTURE);
    for case in cases_with_operation(&fixture, "environment") {
        // What: Read the root, wrapper flag and optional runtime from the case input.
        // Why:  those three inputs build the complete environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // environment({ root: input.root, wrapped: input.wrapped, runtime: input.runtime });
        // ```
        let input: &JsonValue = field(case, "input");
        let root: String = string_value(field(input, "root")).to_string();
        let wrapped: bool = match field(input, "wrapped") {
            JsonValue::Bool(value) => *value,
            _ => panic!("wrapped input is a boolean"),
        };
        let runtime: Option<String> = match maybe_field(input, "runtime") {
            None | Some(JsonValue::Null) => None,
            Some(value) => Some(string_value(value).to_string()),
        };
        let actual = environment(
            Path::new(root.as_str()),
            wrapped,
            runtime.as_deref().map(Path::new),
        );
        let actual_text: String = serde_json::to_string(&actual).expect("environment serializes");
        let expected_text: String =
            serde_json::to_string(expected_value(case)).expect("fixture value serializes");
        assert_eq!(actual_text, expected_text, "{}", case_id(case));
    }
}
