//! Operation dispatch for the committed source move model fixture cases.

use super::OutcomeError;
use super::source_move_model_corpus_path_operations::run_move_paths;
use super::source_move_model_corpus_pure_operations::run_pure;
use super::source_move_model_corpus_reader_operations::run_reader;
use serde_json::Value;
use std::path::Path;

/// Run one captured operation and return its wire value.
pub fn run_operation(
    operation: &str,
    request: &Value,
    temp: &Path,
) -> Result<Value, OutcomeError> {
    return match operation {
        "constants"
        | "path-of-each-move"
        | "link-target-after-the-move"
        | "folder-maps-of"
        | "nested-folder-rewrites-of"
        | "files-of-target-folder"
        | "target-folder-block-helpers"
        | "files-a-folder-keeps"
        | "sidecars-that-follow"
        | "staying-placement"
        | "test-only-names-of"
        | "reported-indexes"
        | "line-of"
        | "word-of"
        | "shape" => run_pure(operation, request),
        "the-paths-of-a-move" => run_move_paths(request, temp),
        "read-target-blocks"
        | "files-standing-beside"
        | "read-group"
        | "read-layout"
        | "refuse-rows-that-place-nothing"
        | "read-placement"
        | "read-placement-with"
        | "read-files-leaving"
        | "files-leaving-with" => run_reader(operation, request, temp),
        other => panic!("unknown operation {other}"),
    };
}
