//! What:
//!  Pure request dispatch for the split lifted path claims corpus.
//! Why:
//!  The path-shape and sentence cases call the pure public operations
//!  directly over captured request records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runPureRequest(request);
//! ```

/// Import JSON values.
use serde_json::Value;
/// Import the pure public operations and input record.
use git_policy_cli_container_tests::split_lifted_path_claims::{
    LiftPathClaimsError,
    UnplacedFilesSentenceInput,
    library_target_path_of,
    no_expected_files,
    unplaced_files_sentence_of,
};

use super::fixture_tree::string_list;
use super::normalization::object_of;
use super::request_values::{
    expected_of,
    row_of,
    stands_of,
};

/// What:
///  Dispatch one captured pure request.
/// Why:
///  Each pure case calls the same public operation the TypeScript capture
///  called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runPureRequest(request): unknown
/// ```
pub(super) fn run_pure_request(
    request: &Value
) -> Result<Value, LiftPathClaimsError> {
    let operation: &str = request["operation"]
        .as_str()
        .expect("pure operation is text");
    return match operation {
        "noExpectedFiles" => {
            let expected = no_expected_files();
            Ok(serde_json::to_value(expected).expect("expected files serialize"))
        }
        "libraryTargetPathOf" => {
            let row = row_of(&request["row"]);
            let key: &str = request["key"].as_str().expect("key is text");
            let level: &str = request["level"].as_str().expect("level is text");
            let stands = stands_of(&request["stands"]);
            let placed = library_target_path_of(&row, key, &stands, level);
            Ok(serde_json::to_value(placed).expect("placed path serializes"))
        }
        "unplacedFilesSentenceOf" => {
            let library: &str = request["library"]
                .as_str()
                .expect("library is text");
            let expected = expected_of(&request["expected"]);
            let paths_missing: Vec<String> =
                string_list(&request["pathsNoFileStandsAt"]);
            let shelf_readable: bool = request["shelfReadable"]
                .as_bool()
                .expect("shelfReadable is a boolean");
            let shelf_problem: Option<&str> = request["shelfProblem"].as_str();
            let sentence = unplaced_files_sentence_of(UnplacedFilesSentenceInput {
                library,
                expected: &expected,
                paths_no_file_stands_at: paths_missing.as_slice(),
                shelf_readable,
                shelf_problem,
            });
            let value = match sentence {
                Some(text) => object_of(vec![("sentence", Value::String(text))]),
                None => object_of(vec![]),
            };
            Ok(value)
        }
        _ => panic!("unknown pure operation {operation}"),
    };
}
