//! What:
//!  Tests for the pure data-shape,
//!  group-map,
//!  constant and guard cases of the
//!  split placement input corpus.
//! Why:
//!  Every captured pure case runs through the Rust equivalent and compares its
//!  exact expected envelope.
//!  The fixture is read through the ordered JSON tree so object member order
//!  reaches `groups_of_program_folders` exactly as the TypeScript capture saw.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const one of pureCases.cases) assert.deepEqual(run(one), one.expected);
//! ```

/// Import the ordered JSON tree.
use git_policy_cli_container_tests::crate_loop_json_order::OrderedJson;
/// Import the shared reader contracts under test.
use git_policy_cli_container_tests::split_placement_inputs::{
    CORE_RUST_FOLDER,
    FILE_RULE_ALLOW_LIST,
    FILE_USES_ENTRY,
    FOLDER_RULE_ALLOW_LIST,
    INDEX_FILE_NAMES,
    LINT_CONFIGURATION,
    PACKAGE_FOLDER,
    PACKAGE_NAME_PREFIX,
    PLACEMENT_DATA,
    PROGRAM_CRATE,
    PROGRAM_MANIFEST,
    PROGRAM_PACKAGE,
    ReadReading,
    ReadingThrown,
    RoundReading,
    SOURCE_FOLDER,
    TEST_FOLDERS_LIBRARY,
    UNBOUNDED_WAIT_LEDGER_FOLDER,
    UNREAD_LIFT,
    WAIT_GUARD,
    groups_of_program_folders,
    guarded,
    is_an_object,
    member_of,
    row_of,
};
/// Import JSON values and maps for comparison.
use serde_json::{
    Map,
    Value,
};

use super::split_placement_inputs_normalization::{
    compare_envelope,
    ordered_from_fixture,
    ordered_value_of,
    success_envelope,
};

// The captured pure case records in document order.
fn pure_cases() -> Vec<OrderedJson> {
    // The whole pure case document.
    let document: OrderedJson = ordered_from_fixture("pure-cases.json");
    let cases = match document.member("cases") {
        Some(found) => found,
        None => panic!("pure cases document holds cases"),
    };
    return cases.items().to_vec();
}

// The expected envelope of one captured pure case.
fn expected_envelope(case: &OrderedJson) -> Value {
    let expected = case.member("expected").expect("pure case holds expected");
    let envelope: Value = ordered_value_of(expected);
    assert_eq!(
        envelope.get("ok"),
        Some(&Value::Bool(true)),
        "pure case is a success"
    );
    return envelope;
}

// Read one unsigned integer field from an ordered JSON value.
fn usize_of(value: &OrderedJson) -> usize {
    return match value {
        OrderedJson::Number(number) => *number as usize,
        _ => panic!("field is an unsigned integer"),
    };
}

// Build the JSON object of every reading constant.
fn constants_value() -> Value {
    // The constants keyed by their TypeScript export names.
    let mut out: Map<String, Value> = Map::new();
    let entries: [(&str, &str); 16] = [
        ("PLACEMENT_DATA", PLACEMENT_DATA),
        ("PROGRAM_CRATE", PROGRAM_CRATE),
        ("UNREAD_LIFT", UNREAD_LIFT),
        ("TEST_FOLDERS_LIBRARY", TEST_FOLDERS_LIBRARY),
        ("CORE_RUST_FOLDER", CORE_RUST_FOLDER),
        ("PACKAGE_NAME_PREFIX", PACKAGE_NAME_PREFIX),
        ("PROGRAM_PACKAGE", PROGRAM_PACKAGE),
        ("PACKAGE_FOLDER", PACKAGE_FOLDER),
        ("PROGRAM_MANIFEST", PROGRAM_MANIFEST),
        ("FILE_RULE_ALLOW_LIST", FILE_RULE_ALLOW_LIST),
        ("FOLDER_RULE_ALLOW_LIST", FOLDER_RULE_ALLOW_LIST),
        ("FILE_USES_ENTRY", FILE_USES_ENTRY),
        ("UNBOUNDED_WAIT_LEDGER_FOLDER", UNBOUNDED_WAIT_LEDGER_FOLDER),
        ("WAIT_GUARD", WAIT_GUARD),
        ("LINT_CONFIGURATION", LINT_CONFIGURATION),
        ("SOURCE_FOLDER", SOURCE_FOLDER),
    ];
    for (name, value) in entries {
        let _ = out.insert(name.to_string(), Value::String(value.to_string()));
    }
    let _ = out.insert(
        "INDEX_FILE_NAMES".to_string(),
        Value::Array(
            INDEX_FILE_NAMES
                .iter()
                .map(|name| return Value::String((*name).to_string()))
                .collect(),
        ),
    );
    return Value::Object(out);
}

// Run one pure case through the Rust equivalent.
fn run_pure_case(case: &OrderedJson) -> Value {
    let name: &str = case
        .member("name")
        .and_then(OrderedJson::as_str)
        .expect("case name is a string");
    let operation: &str = case
        .member("operation")
        .and_then(OrderedJson::as_str)
        .expect("case operation is a string");
    let input: &OrderedJson = case.member("input").expect("case holds input");
    match operation {
        "isAnObject" => {
            let value: Value = Value::Bool(is_an_object(input));
            return success_envelope(value, "");
        }
        "memberOf" => {
            let holder: &OrderedJson = member_of(input, "holder").expect("holder is present");
            let member_name: &str = input
                .member("name")
                .and_then(OrderedJson::as_str)
                .expect("member name is text");
            // The answer object with an optional member field.
            let mut answer: Map<String, Value> = Map::new();
            if let Some(member) = member_of(holder, member_name) {
                let _ = answer.insert("member".to_string(), ordered_value_of(member));
            }
            return success_envelope(Value::Object(answer), "");
        }
        "rowOf" => {
            // The answer object with an optional row field.
            let mut answer: Map<String, Value> = Map::new();
            if let Some(placed) = row_of(input) {
                let _ = answer.insert(
                    "row".to_string(),
                    serde_json::to_value(&placed).expect("placement row serializes"),
                );
            }
            return success_envelope(Value::Object(answer), "");
        }
        "groupsOfProgramFolders" => {
            let data: &OrderedJson = member_of(input, "data").expect("data is present");
            // The TypeScript Map converted to ordered pairs.
            let mut pairs: Vec<Value> = Vec::new();
            for (key, value) in groups_of_program_folders(data) {
                pairs.push(Value::Array(vec![Value::String(key), Value::String(value)]));
            }
            return success_envelope(Value::Array(pairs), "");
        }
        "constants" => {
            return success_envelope(constants_value(), "");
        }
        "guarded" => {
            let number: usize = usize_of(input.member("number").expect("guarded number exists"));
            let round: String = input
                .member("round")
                .and_then(OrderedJson::as_str)
                .expect("guarded round is text")
                .to_string();
            let read: &OrderedJson = input.member("read").expect("guarded read exists");
            let kind: &str = read
                .member("kind")
                .and_then(OrderedJson::as_str)
                .expect("guarded read kind is text");
            let reading: Result<RoundReading, ReadingThrown> = match kind {
                "value" => {
                    let encoded: Value =
                        ordered_value_of(read.member("reading").expect("guarded reading exists"));
                    let parsed: RoundReading =
                        serde_json::from_value(encoded).expect("guarded reading parses");
                    Ok(parsed)
                }
                "throwsError" => Err(ReadingThrown::Error),
                "throwsValue" => Err(ReadingThrown::NonError),
                _ => panic!("unknown guarded read kind {kind} for {name}"),
            };
            let result: RoundReading = guarded(number, round.as_str(), || return reading);
            let value: Value = serde_json::to_value(&result).expect("guarded reading serializes");
            return success_envelope(value, "");
        }
        _ => panic!("unknown pure operation {operation} for {name}"),
    }
}

// Run every case of one operation and compare each expected envelope.
fn check_operation(operation: &str) {
    // Cases that named this operation.
    let mut seen: usize = 0;
    for case in pure_cases() {
        if case.member("operation").and_then(OrderedJson::as_str) != Some(operation) {
            continue;
        }
        let name: &str = case
            .member("name")
            .and_then(OrderedJson::as_str)
            .expect("case name is a string");
        let actual: Value = run_pure_case(&case);
        let expected: Value = expected_envelope(&case);
        compare_envelope(actual, &expected, name);
        seen += 1;
    }
    assert!(seen > 0, "cases for {operation} are present");
}

#[test]
fn is_an_object_cases_match_the_capture() {
    check_operation("isAnObject");
}

#[test]
fn member_of_cases_match_the_capture() {
    check_operation("memberOf");
}

#[test]
fn row_of_cases_match_the_capture() {
    check_operation("rowOf");
}

#[test]
fn groups_of_program_folders_cases_match_the_capture() {
    check_operation("groupsOfProgramFolders");
}

#[test]
fn reading_constants_match_the_capture() {
    check_operation("constants");
}

#[test]
fn guarded_cases_match_the_capture() {
    // The fixture also names the ReadReading fields so the type is exercised.
    let sample: ReadReading = ReadReading {
        count: 0,
        noun: "entries".to_string(),
    };
    assert_eq!(sample.count, 0);
    check_operation("guarded");
}
