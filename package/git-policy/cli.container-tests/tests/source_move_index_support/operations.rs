//! What:
//!  Operation dispatch from one captured case input to the ported Rust answer.
//! Why:
//!  Every fixture case names its TypeScript operation and input shape,
//!  and one dispatch keeps the exact oracle comparison in a single place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // switch (operation) { case 'indexListOf': return fileList.indexListOf({ text }); ... }
//! ```

/// Import the JSON outcome helpers.
use super::{
    failure_outcome,
    success_outcome,
};
/// Import the file-list operations.
mod file_list_operations;
/// Import the index planning operations.
mod index_planning_operations;
/// Import the placement inputs reader.
pub(crate) mod input_records;
/// Import the re-export,
/// page and index planning operations.
mod reexport_and_page_operations;
/// Import the shelf and crate-root operations.
mod shelf_and_crate_root_operations;

/// Emit the success or failure JSON for one operation's result.
pub(crate) fn result_outcome<T: serde::Serialize>(
    result: Result<
        T,
        git_policy_cli_container_tests::source_move_index_types::SourceMoveIndexError,
    >,
    root: &std::path::Path,
) -> serde_json::Value {
    return match result {
        Ok(value) => {
            success_outcome(serde_json::to_value(value).expect("operation answer serializes"))
        }
        Err(error) => failure_outcome(error.name(), &error.message(), root),
    };
}

/// Run one captured case's operation and build its JSON outcome.
pub(crate) fn outcome_of(
    operation: &str,
    input: &serde_json::Value,
    dir: &std::path::Path,
) -> serde_json::Value {
    return match file_list_operations::run_file_list_operation(operation, input) {
        Some(outcome) => outcome,
        None => {
            match shelf_and_crate_root_operations::run_shelf_and_crate_root_operation(
                operation, input, dir,
            ) {
                Some(outcome) => outcome,
                None => {
                    match reexport_and_page_operations::run_reexport_and_page_operation(
                        operation, input, dir,
                    ) {
                        Some(outcome) => outcome,
                        None => index_planning_operations::run_index_planning_operation(
                            operation, input, dir,
                        ),
                    }
                }
            }
        }
    };
}
