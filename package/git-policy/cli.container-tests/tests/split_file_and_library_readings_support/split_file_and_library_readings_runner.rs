//! What:
//!  Case dispatch and comparison for the split file and library readings
//!  corpus.
//! Why:
//!  Every captured case runs against a fresh disposable tree and compares one
//!  normalized outcome with its committed oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! checkCase(caseName);
//! ```

/// Import JSON values for expected outcomes.
use serde_json::Value;
/// Import the shared reading context and source walk.
use git_policy_cli_container_tests::split_placement_inputs::{
    ReadingContext,
    read_crate_sources,
};
/// Import the public round facade.
use git_policy_cli_container_tests::split_file_and_library_readings::{
    SplitFileAndLibraryReadingsError,
    round_eleven,
    round_nine,
    round_ten,
    round_three,
};

use super::fixture_tree::materialize_case;
use super::normalization::{
    compare_envelope,
    error_envelope,
    success_envelope,
};

// Dispatch one request to its round operation.
fn run_request(
    request: &Value,
    root: &std::path::Path,
) -> Result<Value, SplitFileAndLibraryReadingsError> {
    // The operation name the case asks for.
    let operation: &str = request["operation"]
        .as_str()
        .expect("operation is text");
    let reading = match operation {
        "roundThree" => round_three(root)?,
        "roundNine" => round_nine(root)?,
        "roundTen" | "roundEleven" => {
            // The reading context around the materialized root.
            let context = ReadingContext::new(root.to_path_buf());
            // The program crate's sources, read once for these rounds.
            let sources = read_crate_sources(&context)?;
            if operation == "roundTen" {
                round_ten(root, &sources)?
            } else {
                round_eleven(root, &sources)?
            }
        }
        _ => panic!("unknown operation {operation}"),
    };
    return Ok(serde_json::to_value(reading).expect("round reading serializes"));
}

/// What:
///  Run one captured case and compare its normalized outcome.
/// Why:
///  Every committed case is a durable oracle for the Rust port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkCase(caseName: string): void
/// ```
pub fn check_case(case_name: &str) {
    // The disposable tree and captured case record.
    let (_temporary, root, case) = materialize_case(case_name);
    // The disposable root as text for normalization.
    let root_text: String = root.to_string_lossy().into_owned();
    // The request the case asks to run.
    let request: &Value = &case["request"];
    // The normalized actual outcome.
    let actual: Value = match run_request(request, root.as_path()) {
        Ok(value) => success_envelope(value, root_text.as_str()),
        Err(error) => error_envelope(&error, root_text.as_str()),
    };
    // The captured expected outcome.
    let expected: &Value = &case["expected"];
    compare_envelope(actual, expected, case_name);
}
