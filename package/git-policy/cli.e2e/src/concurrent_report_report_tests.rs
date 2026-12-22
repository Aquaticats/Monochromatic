//! What:
//!  Captured-fixture controls for the scenario report formatter.
//! Why:
//!  The committed report cases are the TypeScript oracle for every formatting
//!  branch and summary verdict.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // report.unit.test.ts and trace-replay.unit.test.ts report cases
//! ```

use super::*;
use crate::concurrent_report_model::ScenarioResult;
use serde_json::Value;

/// What:
///  Read the report fixture document.
/// Why:
///  One committed file holds all formatter,
///  summary and verdict cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(await readFile('report_cases.json', 'utf8'));
/// ```
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/commit-report/report_cases.json"
    ))
    .expect("the report reference fixture is JSON");
}

/// What:
///  Decode one fixture scenario result into the typed model.
/// Why:
///  The formatter consumes `ScenarioResult` rather than raw JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = input as ScenarioResult;
/// ```
fn scenario_result(value: &Value) -> ScenarioResult {
    return serde_json::from_value(value.clone()).expect("a scenario result fixture row parses");
}

/// What:
///  Read one fixture string list.
/// Why:
///  Report outputs and summary lines are arrays of strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = output as string[];
/// ```
fn string_lines(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("the output is an array");
    let mut lines: Vec<String> = Vec::new();
    for item in items {
        lines.push(item.as_str().expect("a report line is text").to_string());
    }
    return lines;
}

/// What:
///  Compare every captured formatResult case.
/// Why:
///  Status padding,
///  workload prefixes,
///  notes,
///  violations and detail limits
///  must match the TypeScript lines exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(formatResult(result)).toEqual(expected);
/// ```
#[test]
fn format_result_matches_captured_cases() {
    let root: Value = fixture();
    let cases: &Vec<Value> = root["formatResult"]
        .as_array()
        .expect("formatResult cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"]
            .as_str()
            .expect("the formatResult case has a name");
        let input: ScenarioResult = scenario_result(&test_case["input"]);
        let expected: Vec<String> = string_lines(&test_case["output"]);
        assert_eq!(format_result(&input), expected, "{name}");
    }
}

/// What:
///  Compare every captured summarize case.
/// Why:
///  Counts,
///  total line and sorted group-status keys must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(summarize(results)).toEqual(expected);
/// ```
#[test]
fn summarize_matches_captured_cases() {
    let root: Value = fixture();
    let cases: &Vec<Value> = root["summarize"]
        .as_array()
        .expect("summarize cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"]
            .as_str()
            .expect("the summarize case has a name");
        let inputs: &Vec<Value> = test_case["input"]
            .as_array()
            .expect("summarize input is a list");
        let mut results: Vec<ScenarioResult> = Vec::new();
        for input in inputs {
            results.push(scenario_result(input));
        }
        let expected: Vec<String> = string_lines(&test_case["output"]);
        assert_eq!(summarize(results.as_slice()), expected, "{name}");
    }
}

/// What:
///  Compare every captured runPassed case.
/// Why:
///  Only pass and skip results may let the suite report success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runPassed(results)).toBe(expected);
/// ```
#[test]
fn run_passed_matches_captured_cases() {
    let root: Value = fixture();
    let cases: &Vec<Value> = root["runPassed"]
        .as_array()
        .expect("runPassed cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"]
            .as_str()
            .expect("the runPassed case has a name");
        let inputs: &Vec<Value> = test_case["input"]
            .as_array()
            .expect("runPassed input is a list");
        let mut results: Vec<ScenarioResult> = Vec::new();
        for input in inputs {
            results.push(scenario_result(input));
        }
        let expected: bool = test_case["output"]
            .as_bool()
            .expect("runPassed output is a boolean");
        assert_eq!(run_passed(results.as_slice()), expected, "{name}");
    }
}

/// What:
///  Check that an unknown scenario status is rejected by the typed model.
/// Why:
///  Rejected inputs must not silently become a report status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => parseUnknownStatus()).toThrow();
/// ```
#[test]
fn unknown_status_is_rejected() {
    let invalid: Value = serde_json::from_str(
        "{\"name\":\"x\",\"group\":\"baseline\",\"gitVersion\":\"1\",\"status\":\"mystery\",\"violations\":[],\"durationMs\":0,\"attempts\":[]}",
    )
    .expect("the rejected input is JSON");
    let parsed = serde_json::from_value::<ScenarioResult>(invalid);
    assert!(parsed.is_err(), "an unknown status is not accepted");
}
