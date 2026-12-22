//! Replay the captured coordination variable cases.
//!
//! What:
//!  Checks serialization,
//!  reading by image,
//!  filtering of invalid entries and the non-throwing JSON refusal line.
//! Why:
//!  Campaign units must read the same controls unit entry the launcher wrote.

use crate::planted_units_fixture_io::{
    fixture_cases,
    load_fixture,
    normalize_parse_detail,
    string_field,
};
use crate::planted_units_options_and_records::{
    planted_units_of_value,
    planted_units_value,
};
use git_policy_cli_mutation::planted_units_control_units::{
    PLANTED_UNITS_ENVIRONMENT_VARIABLE,
    planted_unit_for_into,
    planted_units_text,
};
use serde_json::{
    Map,
    Value,
};

#[test]
fn planted_units_control_units_fixture_matches_text_and_reading() {
    let fixture: Value = load_fixture("control-units");
    assert_eq!(
        fixture["constants"]["plantedUnitsEnvironmentVariable"],
        Value::String(PLANTED_UNITS_ENVIRONMENT_VARIABLE.to_string())
    );
    let cases = fixture_cases(&fixture);
    assert!(!cases.is_empty(), "control-units fixture holds cases");
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let operation: String = string_field(case, "operation");
        let input = &case["input"];
        match operation.as_str() {
            "planted-units-text" => {
                let entries = planted_units_of_value(&input["entries"]);
                let actual: String = planted_units_text(entries.as_slice());
                assert_eq!(
                    Value::String(actual),
                    case["expected"],
                    "case {name}: planted units text differs"
                );
            }
            "planted-unit-for" => {
                let image: String = string_field(input, "image");
                let text: String = string_field(input, "text");
                let mut stderr: Vec<u8> = Vec::new();
                let units = planted_unit_for_into(image.as_str(), text.as_str(), &mut stderr);
                let stderr_text: String =
                    String::from_utf8(stderr).expect("stderr capture is UTF-8");
                let mut actual: Map<String, Value> = Map::new();
                actual.insert("units".to_string(), planted_units_value(units.as_slice()));
                actual.insert(
                    "stderr".to_string(),
                    Value::String(normalize_parse_detail(stderr_text.as_str())),
                );
                assert_eq!(
                    Value::Object(actual),
                    case["expected"],
                    "case {name}: planted unit lookup differs"
                );
            }
            other => panic!("case {name}: unknown operation {other}"),
        }
    }
}
