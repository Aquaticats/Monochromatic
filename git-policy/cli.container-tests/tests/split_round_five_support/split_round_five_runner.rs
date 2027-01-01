//! What:
//!  One committed case replayed against round five of the crate split.
//! Why:
//!  Each case carries one operation and its normalized expected outcome,
//!  and the runner compares the Rust answer with it including rejection paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(runCase(caseName)).toEqual(expected);
//! ```

/// Import the materializer.
use super::split_round_five_fixture_tree::materialize_case;
/// Import normalization and envelope helpers.
use super::split_round_five_normalization::{
    error_envelope,
    success_envelope,
};
/// Import the shared reading context and source walk.
use git_policy_cli_container_tests::split_placement_inputs::{
    ReadingContext,
    read_crate_sources,
};
/// Import the round five public API.
use git_policy_cli_container_tests::split_round_five::RoundFiveError;
use git_policy_cli_container_tests::split_round_five::round_five;
/// Import JSON values for compared outcomes.
use serde_json::Value;
/// Import path types for materialized roots.
use std::path::Path;

// Run the round five operation over one materialized root and answer its envelope.
fn run_operation(
    root: &Path,
    root_text: &str,
) -> Value {
    // The reading context built around the injected fixture root.
    let context: ReadingContext = ReadingContext::new(root.to_path_buf());
    // The crate's own sources,
    // read before round five.
    let sources = match read_crate_sources(&context) {
        Ok(found) => found,
        Err(error) => return error_envelope(&RoundFiveError::from(error), root_text),
    };
    return match round_five(&context, &sources) {
        Ok(reading) => {
            let value: Value =
                serde_json::to_value(&reading).expect("round reading serializes as JSON");
            success_envelope(value, root_text)
        }
        Err(error) => error_envelope(&error, root_text),
    };
}

/// What:
///  Replay one committed fixture case and compare its normalized outcome.
/// Why:
///  Each captured case is the durable oracle for one behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it({ name: caseName, fn() { expect(rustAnswer()).toEqual(expected); } });
/// ```
pub fn run_case(case_name: &str) {
    let (temporary, root, case_json) = materialize_case(case_name);
    // The operation this case names.
    let operation: &str = case_json["operation"]
        .as_str()
        .expect("case operation is text");
    assert_eq!(
        operation, "roundFive",
        "unexpected operation for {case_name}"
    );
    // The disposable root text every outcome normalizes.
    let root_text: String = root.to_string_lossy().into_owned();
    // The Rust outcome in the captured envelope shape.
    let actual: Value = run_operation(root.as_path(), root_text.as_str());
    assert_eq!(
        actual,
        case_json["expected"],
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(&case_json["expected"]).expect("expected serializes"),
    );
    drop(temporary);
}
