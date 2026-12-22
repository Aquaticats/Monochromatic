//! What:
//!  Operation dispatch for the split sidecar positions cases.
//! Why:
//!  Every case materializes its committed tree and compares the round-seven
//!  reading,
//!  the sidecar leftover reading and the target folder set against the
//!  captured TypeScript outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! assert.deepEqual(runOperations(root, operations), expected);
//! ```

/// Import the public sidecar operations and shared types.
use git_policy_cli_container_tests::split_sidecar_positions::{
    CrateSources as InputSources,
    ReadingContext,
    WhereEachTargetFolderStands,
    leftover_target_folders_of,
    read_crate_sources,
    round_seven,
};
/// Import the placement data reader.
use git_policy_cli_container_tests::split_placement_tree::placement_data_of;
/// Import JSON values and maps for the resulting object.
use serde_json::{
    Map,
    Value,
};
/// Import paths for materialized roots.
use std::path::Path;

use super::split_sidecar_positions_envelopes::{
    error_envelope,
    input_error_path,
    success_envelope,
    tree_error_path,
};
use super::split_sidecar_positions_fixture_tree::materialize_case;
use super::split_sidecar_positions_leftovers_operation::leftovers_envelope;

// Run the round-seven reading for one materialized tree.
fn round_seven_envelope(
    root: &Path,
    root_text: &str,
) -> Value {
    let context = ReadingContext::new(root.to_path_buf());
    let sources: InputSources = match read_crate_sources(&context) {
        Ok(found) => found,
        Err(error) => {
            return error_envelope(
                error.name(),
                error.message().as_str(),
                error.code(),
                input_error_path(&error),
                root_text,
            );
        }
    };
    return match round_seven(&context, &sources) {
        Ok(reading) => {
            let value: Value =
                serde_json::to_value(&reading).expect("round reading serializes");
            success_envelope(&value, root_text)
        }
        Err(error) => error_envelope(
            error.name(),
            error.message().as_str(),
            None,
            None,
            root_text,
        ),
    };
}

// Run the leftover target folder set and envelope its answer.
fn target_folders_envelope(
    root: &Path,
    root_text: &str,
) -> Value {
    let context = ReadingContext::new(root.to_path_buf());
    let data = match placement_data_of(&context) {
        Ok(found) => found,
        Err(error) => {
            return error_envelope(
                error.name(),
                error.message().as_str(),
                error.code(),
                tree_error_path(&error),
                root_text,
            );
        }
    };
    let stands: &WhereEachTargetFolderStands = match data.stands.as_ref() {
        Some(found) => found,
        None => {
            return error_envelope(
                "Error",
                "the fixture tree has no target folder standings",
                None,
                None,
                root_text,
            );
        }
    };
    let folders: std::collections::BTreeSet<String> =
        leftover_target_folders_of(&data, stands);
    let value: Value = serde_json::to_value(&folders).expect("folder set serializes");
    return success_envelope(&value, root_text);
}

// Run one operation over a materialized root and answer its envelope.
fn operation_envelope(
    operation: &str,
    root: &Path,
    root_text: &str,
) -> Value {
    return match operation {
        "roundSeven" => round_seven_envelope(root, root_text),
        "leftovers" => leftovers_envelope(root, root_text),
        "targetFolders" => target_folders_envelope(root, root_text),
        other => panic!("unknown fixture operation {other}"),
    };
}

/// Replay one committed case and compare every operation's envelope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runOperations(root, one.operations)).toEqual(one.expected);
/// ```
pub fn run_case(case_name: &str) {
    let (temporary, root, case_json) = materialize_case(case_name);
    let root_text: String = root.to_string_lossy().into_owned();
    let operations = case_json["operations"]
        .as_array()
        .expect("case operations are an array");
    let mut actual_members: Map<String, Value> = Map::new();
    for operation in operations {
        let name: &str = operation.as_str().expect("operation name is text");
        let envelope: Value = operation_envelope(name, root.as_path(), root_text.as_str());
        let _ = actual_members.insert(name.to_string(), envelope);
    }
    let actual: Value = Value::Object(actual_members);
    let expected: &Value = &case_json["expected"];
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
    drop(temporary);
}
