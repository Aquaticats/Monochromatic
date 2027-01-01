//! What:
//!  Replay and unit controls for report start lines and wait hints.
//! Why:
//!  The launcher prints these lines and the captured corpus pins them byte for byte.

use monochromatic_empty_home as _;

#[path = "mutation_units_support/fixture_basics.rs"]
mod fixture_basics;
#[path = "mutation_units_support/number_reader.rs"]
mod number_reader;
#[path = "mutation_units_support/string_reader.rs"]
mod string_reader;

use fixture_basics::{
    load_fixture,
    text_field,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_report::{
    format_start_line,
    format_wait_hint,
};
use number_reader::unsigned_field;
use serde_json::Value;
use string_reader::string_list;

/// Every captured report row matches the Rust formatter.
#[test]
fn captured_report_cases_match_the_fixture() {
    // What: Load the committed report corpus.
    // Why: The captured rows are the durable oracle.
    let root: Value = load_fixture("report.json");
    // What: Read every case row.
    // Why: Each row names one function and one expected string.
    let cases = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("report fixture cases");
    for row in cases {
        let id: &str = text_field(row, "id");
        let function: &str = text_field(row, "function");
        let input: &Value = row.get("input").expect("report row input");
        let expected_value: &Value = row
            .get("expected")
            .and_then(|expected| return expected.get("value"))
            .expect("report row expected value");
        let actual: String = if function == "formatStartLine" {
            let status: i32 =
                i32::try_from(unsigned_field(input, "status")).expect("status fits in i32");
            format_start_line(
                text_field(input, "unit"),
                status,
                text_field(input, "stderr"),
            )
        } else if function == "formatWaitHint" {
            let units: Vec<String> = string_list(input.get("units").expect("wait hint units"));
            format_wait_hint(units.as_slice())
        } else {
            panic!("unknown report function {function}");
        };
        assert_eq!(
            actual.as_str(),
            expected_value
                .as_str()
                .expect("expected report value is text"),
            "{id}: report text differs"
        );
    }
}
