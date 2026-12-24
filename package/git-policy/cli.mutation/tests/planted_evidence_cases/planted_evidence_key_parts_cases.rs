//! Replay the captured campaign key-parts cases.
//!
//! What:
//!  Checks accepted key parts,
//!  normalized memory units and rejected memory sizes.
//! Why:
//!  A resume under changed conditions must use another evidence directory.

use crate::planted_evidence_support::{
    assert_json_matches,
    controls_key_of_value,
    fixture_cases,
    limits_of,
    load_fixture,
    string_field,
    tooling_error_value,
};
use git_policy_cli_mutation::planted_evidence_key_parts::campaign_key_parts;
use serde_json::{
    Map,
    Value,
};

/// Build the fixture JSON shape of key parts.
///
/// What:
///  Converts the string list into a JSON array.
/// Why:
///  Captured key parts are an ordered string array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readonly string[]
/// ```
fn parts_value(parts: &[String]) -> Value {
    let mut items: Vec<Value> = Vec::new();
    for part in parts.iter() {
        items.push(Value::String(part.clone()));
    }
    return Value::Array(items);
}

#[test]
fn key_parts_fixture_matches_accepted_and_rejected_conditions() {
    let fixture: Value = load_fixture("key-parts");
    let cases: &Vec<Value> = fixture_cases(&fixture);
    assert!(!cases.is_empty(), "key-parts fixture holds cases");
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let input: &Value = &case["input"];
        let controls = controls_key_of_value(&input["controls"]);
        let harness: String = string_field(input, "harness");
        let limits = limits_of(&input["limits"]);
        let actual: Value = match campaign_key_parts(&controls, harness.as_str(), &limits) {
            Ok(parts) => parts_value(parts.as_slice()),
            Err(error) => {
                let mut object: Map<String, Value> = Map::new();
                object.insert("error".to_string(), tooling_error_value(&error));
                Value::Object(object)
            }
        };
        let root: &std::path::Path = std::path::Path::new("");
        assert_json_matches(name.as_str(), root, &actual, &case["expected"]);
    }
}
