//! What:
//!  Replay and unit controls for the launcher main error boundary.
//! Why:
//!  Tooling refusals print only their message and exit one,
//!  while unexpected errors propagate unchanged with no report.

use monochromatic_empty_home as _;

#[path = "mutation_units_support/fixture_basics.rs"]
mod fixture_basics;
#[path = "mutation_units_support/number_reader.rs"]
mod number_reader;

use fixture_basics::{
    load_fixture,
    text_field,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_launcher_main::run_launcher_main;
use number_reader::unsigned_field;
use serde_json::Value;

/// Every captured launcher-main case matches the Rust boundary.
#[tokio::test]
async fn captured_launcher_main_cases_match_the_fixture() {
    // What: Load the committed launcher-main corpus.
    // Why: The three rows cover success,
    //  tooling refusal and unexpected propagation.
    let root: Value = load_fixture("launcher-main.json");
    // What: Read every case row.
    // Why: Each row names its input kind and expected report.
    let cases = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("launcher-main fixture cases");
    for row in cases {
        // What: Read the row identity and input kind.
        // Why: Different kinds build different main closures.
        let id: &str = text_field(row, "id");
        let input: &Value = row.get("input").expect("launcher row input");
        let kind: &str = text_field(input, "kind");
        let expected: &Value = row.get("expected").expect("launcher row expected");
        // What: Collect every text the report callback received.
        // Why: Success and tooling rows compare the reported list.
        let mut reported: Vec<String> = Vec::<String>::new();
        let mut report = |text: &str| {
            reported.push(String::from(text));
        };
        match kind {
            "success" => {
                let code: i32 =
                    i32::try_from(unsigned_field(input, "code")).expect("code fits in i32");
                let outcome: Result<i32, MutationUnitsError> = run_launcher_main(
                    async move {
                        return Ok(code);
                    },
                    &mut report,
                )
                .await;
                assert_eq!(
                    outcome.expect("success returns code"),
                    code,
                    "{id}: exit code differs"
                );
                assert_eq!(
                    reported,
                    expected["value"]["reported"]
                        .as_array()
                        .expect("reported array")
                        .iter()
                        .map(|item| return String::from(item.as_str().expect("reported text")))
                        .collect::<Vec<String>>(),
                    "{id}: reported differs"
                );
            }
            "tooling" => {
                let message: String = String::from(text_field(input, "message"));
                let outcome: Result<i32, MutationUnitsError> = run_launcher_main(
                    async move {
                        return Err(MutationUnitsError::tooling(message));
                    },
                    &mut report,
                )
                .await;
                let code: i32 = match outcome {
                    Ok(value) => value,
                    Err(error) => panic!("{id}: tooling refusal should return one: {error}"),
                };
                assert_eq!(
                    code,
                    i32::try_from(unsigned_field(&expected["value"], "code"))
                        .expect("code fits in i32"),
                    "{id}: exit code differs"
                );
                assert_eq!(
                    reported,
                    expected["value"]["reported"]
                        .as_array()
                        .expect("reported array")
                        .iter()
                        .map(|item| return String::from(item.as_str().expect("reported text")))
                        .collect::<Vec<String>>(),
                    "{id}: reported differs"
                );
            }
            "unexpected" => {
                let original: MutationUnitsError = MutationUnitsError::unexpected(
                    text_field(input, "name"),
                    text_field(input, "message"),
                );
                let used = original.clone();
                let outcome: Result<i32, MutationUnitsError> = run_launcher_main(
                    async move {
                        return Err(used);
                    },
                    &mut report,
                )
                .await;
                let returned: MutationUnitsError = match outcome {
                    Ok(code) => panic!("{id}: unexpected error returned code {code}"),
                    Err(error) => error,
                };
                assert_eq!(returned, original, "{id}: unexpected error changed");
                assert_eq!(
                    returned.name(),
                    text_field(&expected["error"], "name"),
                    "{id}: error name differs"
                );
                assert_eq!(
                    returned.message(),
                    text_field(&expected["error"], "message"),
                    "{id}: error message differs"
                );
                assert!(
                    reported.is_empty(),
                    "{id}: unexpected error reports nothing"
                );
            }
            other => panic!("unknown launcher-main input kind {other}"),
        }
    }
}
