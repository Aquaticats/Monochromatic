//! What:
//!  Captured-fixture controls for JSONL event extraction and exit consistency.
//! Why:
//!  The fixture covers accepted events,
//!  ignored trust warnings,
//!  malformed candidate lines,
//!  sequence gaps and every exit-contract violation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // jsonl-event.unit.test.ts cases plus rejected malformed inputs
//! ```

use crate::concurrent_report_jsonl_events::{
    ExitConsistencyCheck,
    check_exit_consistency,
    extract_policy_events,
};
use crate::concurrent_report_model::EventExtraction;
use serde_json::Value;

/// What:
///  Read the JSONL event fixture document.
/// Why:
///  One committed file holds extraction and exit-contract cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(await readFile('jsonl_event_cases.json', 'utf8'));
/// ```
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/commit-report/jsonl_event_cases.json"
    ))
    .expect("the JSONL event reference fixture is JSON");
}

/// What:
///  Replace the parser-specific cause in a malformed-line issue with the fixture's documented placeholder.
/// Why:
///  The parentheses content is implementation-specific;
///  the prefix,
///  separator and original line remain compared exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// issue.replace(/^malformed JSONL line \(.*\): /s, 'malformed JSONL line (<JSON.parse error>): ')
/// ```
fn normalize_parser_cause(issue: &str) -> String {
    let prefix: &str = "malformed JSONL line (";
    let Some(rest) = issue.strip_prefix(prefix) else {
        return String::from(issue);
    };
    let Some(separator) = rest.find("): ") else {
        return String::from(issue);
    };
    let cause: &str = &rest[..separator];
    assert!(!cause.is_empty(), "the malformed line names a parser cause");
    let line: &str = &rest[separator + 3..];
    return format!("malformed JSONL line (<JSON.parse error>): {line}");
}

/// What:
///  Read expected output extraction from one fixture value.
/// Why:
///  Events and issues are compared as typed records in their stored order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = expected as EventExtraction;
/// ```
fn extraction_output(value: &Value) -> EventExtraction {
    return serde_json::from_value(value.clone()).expect("the expected extraction parses");
}

/// What:
///  Read one fixture string list.
/// Why:
///  Exit-contract outputs are arrays of issue strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = output as string[];
/// ```
fn string_lines(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("the output is an array");
    let mut lines: Vec<String> = Vec::new();
    for item in items {
        lines.push(
            item.as_str()
                .expect("a contract breach is text")
                .to_string(),
        );
    }
    return lines;
}

/// What:
///  Compare every captured extractPolicyEvents case.
/// Why:
///  Accepted events keep emission order and issues keep decoding then sequence gap order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(extractPolicyEvents(input)).toEqual(expected);
/// ```
#[test]
fn extract_policy_events_matches_captured_cases() {
    let root: Value = fixture();
    let cases: &Vec<Value> = root["extractPolicyEvents"]
        .as_array()
        .expect("extractPolicyEvents cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"]
            .as_str()
            .expect("the extraction case has a name");
        let input: &str = test_case["input"]
            .as_str()
            .expect("the extraction input is text");
        let expected: EventExtraction = extraction_output(&test_case["output"]);
        let actual: EventExtraction = extract_policy_events(input);
        assert_eq!(actual.events, expected.events, "{name}");
        let mut normalized: Vec<String> = Vec::new();
        for issue in &actual.issues {
            normalized.push(normalize_parser_cause(issue));
        }
        assert_eq!(normalized, expected.issues, "{name}");
    }
}

/// What:
///  Compare every captured checkExitConsistency case.
/// Why:
///  Every contract rule and its order of printed messages must match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(checkExitConsistency(input)).toEqual(expected);
/// ```
#[test]
fn check_exit_consistency_matches_captured_cases() {
    let root: Value = fixture();
    let cases: &Vec<Value> = root["checkExitConsistency"]
        .as_array()
        .expect("checkExitConsistency cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"]
            .as_str()
            .expect("the exit contract case has a name");
        let input: ExitConsistencyCheck = serde_json::from_value(test_case["input"].clone())
            .expect("the exit contract input parses");
        let expected: Vec<String> = string_lines(&test_case["output"]);
        assert_eq!(check_exit_consistency(&input), expected, "{name}");
    }
}

/// What:
///  Check that malformed JSON candidate lines are reported rather than accepted.
/// Why:
///  A parser failure must not become an event or disappear silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(extractPolicyEvents('{not json').events).toHaveLength(0);
/// ```
#[test]
fn malformed_json_line_is_rejected() {
    let extraction = extract_policy_events("{not json\n");
    assert!(extraction.events.is_empty(), "no event is decoded");
    assert_eq!(
        extraction.issues.len(),
        1,
        "one malformed-line issue is reported"
    );
    assert!(
        extraction.issues[0].starts_with("malformed JSONL line ("),
        "the issue names the parser failure"
    );
    assert!(
        extraction.issues[0].ends_with("): {not json"),
        "the issue keeps the original line"
    );
}

/// What:
///  Check that an invalid exit-consistency fixture status is rejected by serde.
/// Why:
///  Rejected model inputs must fail parsing instead of becoming a verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseInvalidEvent()).toThrow();
/// ```
#[test]
fn invalid_event_record_is_rejected() {
    let invalid: Value = serde_json::from_str("{\"sequence\":\"zero\",\"type\":\"finding\"}")
        .expect("the rejected input is JSON");
    let parsed = serde_json::from_value::<crate::concurrent_report_model::PolicyEvent>(invalid);
    assert!(parsed.is_err(), "a non-numeric sequence is rejected");
}
