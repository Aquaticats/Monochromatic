//! What:
//!  Replay and unit controls for scope option parsers and coverage summaries.
//! Why:
//!  The captured corpus pins every shard and regex acceptance,
//!  every rejection sentence and the coverage summary shape.

#[path = "mutation_units_support/fixture_basics.rs"]
mod fixture_basics;
#[path = "mutation_units_support/string_reader.rs"]
mod string_reader;
#[path = "mutation_units_support/tooling_assert.rs"]
mod tooling_assert;

use fixture_basics::{
    load_fixture,
    text_field,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_scope_options::{
    coverage_summary,
    coverage_summary_js_value,
    take_mutant_regex,
    take_shard,
};
use serde_json::Value;
use string_reader::string_list;
use tooling_assert::assert_tooling;

/// Every captured scope option case matches the Rust parser or summary.
#[test]
fn captured_scope_option_cases_match_the_fixture() {
    // What: Load the committed scope-tools corpus.
    // Why: Parser and summary rows are the durable oracle.
    let root: Value = load_fixture("scope-tools.json");
    // What: Read every case row.
    // Why: Only the pure option functions belong to this test.
    let cases = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("scope fixture cases");
    for row in cases {
        // What: Read the row identity and function name.
        // Why: Rows for the coverage proof are tested beside their file evidence.
        let id: &str = text_field(row, "id");
        let function: &str = text_field(row, "function");
        let input: &Value = row.get("input").expect("scope row input");
        let expected: &Value = row
            .get("expected")
            .expect("scope row expected");
        match function {
            "takeShard" => {
                let options: Vec<String> = string_list(
                    input.get("options").expect("shard options"),
                );
                let outcome = take_shard(options.as_slice());
                match outcome {
                    Ok(selection) => {
                        let actual: Value = serde_json::to_value(&selection)
                            .expect("shard selection serializes");
                        assert_eq!(actual, expected["value"], "{id}: shard differs");
                    }
                    Err(error) => {
                        assert_tooling(&error, expected, id);
                    }
                }
            }
            "takeMutantRegex" => {
                let options: Vec<String> = string_list(
                    input
                        .get("options")
                        .expect("regex options"),
                );
                let outcome = take_mutant_regex(options.as_slice());
                match outcome {
                    Ok(selection) => {
                        let actual: Value = serde_json::to_value(&selection)
                            .expect("regex selection serializes");
                        assert_eq!(actual, expected["value"], "{id}: regex differs");
                    }
                    Err(error) => {
                        assert_tooling(&error, expected, id);
                    }
                }
            }
            "coverageSummary" => {
                let all: Vec<String> = string_list(
                    input.get("all").expect("summary all list"),
                );
                let listing_values = input
                    .get("listings")
                    .and_then(Value::as_array)
                    .expect("summary listings array");
                let mut listings: Vec<(String, Vec<String>)> =
                    Vec::<(String, Vec<String>)>::new();
                for listing in listing_values {
                    let pair = listing.as_array().expect("listing pair");
                    listings.push((
                        String::from(
                            pair[0].as_str().expect("listing option text"),
                        ),
                        string_list(&pair[1]),
                    ));
                }
                let summary = coverage_summary(all.as_slice(), listings.as_slice());
                let rendered: String =
                    stringify_compact(&coverage_summary_js_value(&summary));
                let actual: Value = serde_json::from_str(rendered.as_str())
                    .expect("summary JSON parses");
                assert_eq!(actual, expected["value"], "{id}: summary differs");
            }
            _ => {}
        }
    }
}
