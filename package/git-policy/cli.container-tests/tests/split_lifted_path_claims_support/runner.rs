//! What:
//!  Case dispatch and comparison for the split lifted path claims corpus.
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
/// Import this group's error type.
use git_policy_cli_container_tests::split_lifted_path_claims::LiftPathClaimsError;

use super::fixture_tree::materialize_case;
use super::normalization::{
    compare_envelope,
    error_envelope,
    success_envelope,
};
use super::pure_requests::run_pure_request;
use super::tree_requests::run_tree_request;

// Dispatch one request to its tree or pure operation.
fn run_request(
    request: &Value,
    root: &std::path::Path,
) -> Result<Value, LiftPathClaimsError> {
    let operation: &str = request["operation"]
        .as_str()
        .expect("operation is text");
    return match operation {
        "liftedLibraryReadingsOf"
        | "expectedFilesOf"
        | "pathsThePlacingGivesALibrary"
        | "pathsNoFileStandsAtOf" => run_tree_request(request, root),
        "noExpectedFiles" | "libraryTargetPathOf" | "unplacedFilesSentenceOf" => {
            run_pure_request(request)
        }
        _ => panic!("unknown operation {operation}"),
    };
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
    let (_temporary, root, case) = materialize_case(case_name);
    let root_text: String = root.to_string_lossy().into_owned();
    let request: &Value = &case["request"];
    let actual: Value = match run_request(request, root.as_path()) {
        Ok(value) => success_envelope(value, root_text.as_str()),
        Err(error) => error_envelope(&error, root_text.as_str()),
    };
    let expected: &Value = &case["expected"];
    compare_envelope(actual, expected, case_name);
}
