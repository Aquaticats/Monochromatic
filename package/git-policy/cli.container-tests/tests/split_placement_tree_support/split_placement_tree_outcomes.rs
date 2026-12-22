//! What:
//!  Operation dispatch and comparison for the split placement tree corpus.
//! Why:
//!  Pure tree and folder cases call the two tree readers,
//!  while tree cases materialize their fixture and call `placement_data_of`,
//!  comparing each result with the captured TypeScript outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! assert.deepEqual(runCase(one), one.expected);
//! ```

/// Import the destination row record.
use git_policy_cli_container_tests::crate_loop_reading_steps::PlacementRow as SplitRow;
/// Import the reading context.
use git_policy_cli_container_tests::split_placement_inputs_reading::ReadingContext;
/// Import the placement tree operations.
use git_policy_cli_container_tests::split_placement_tree::{
    files_of_each_folder_of,
    placement_data_of,
    placement_tree_of,
};
/// Import the walked source record.
use git_policy_cli_container_tests::split_rust_source_paths_sources::CrateSources;
/// Import JSON values for case inputs and outcomes.
use serde_json::Value;
/// Import ordered maps and sets.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import paths for synthetic source roots.
use std::path::PathBuf;

use super::split_placement_tree_fixture_tree::materialize_tree;
use super::split_placement_tree_normalization::{
    compare_envelope,
    error_envelope,
    success_envelope,
};
use super::split_placement_tree_placement_values::{
    data_value,
    files_value,
    tree_value,
};

// Build one source walk record from a pure case's source entries.
fn crate_sources_for(input: &Value) -> CrateSources {
    // The input's source entries.
    let entries = input["sources"]
        .as_array()
        .expect("pure case sources are a list");
    let mut paths: Vec<String> = Vec::new();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for entry in entries {
        let path: String = entry["path"]
            .as_str()
            .expect("source path is text")
            .to_string();
        let text: String = entry["text"]
            .as_str()
            .expect("source text is text")
            .to_string();
        paths.push(path.clone());
        let _ = texts.insert(path, text);
    }
    return CrateSources {
        files: paths.clone(),
        sources: paths,
        texts,
    };
}

/// What:
///  Run one pure tree or folder-files case and return its normalized envelope.
/// Why:
///  Pure cases compare the tree facts or folder file lists against the oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runPureCase(case);
/// ```
pub(super) fn run_pure_case(case: &Value) -> Value {
    let request = &case["request"];
    let operation: &str = request["operation"]
        .as_str()
        .expect("pure operation is text");
    let input = &request["input"];
    let sources: CrateSources = crate_sources_for(input);
    let source_root: PathBuf = PathBuf::from(
        input["sourceRoot"]
            .as_str()
            .expect("source root is text"),
    );
    let tree = placement_tree_of(&sources, source_root.as_path());
    let value: Value = match operation {
        "placementTreeOf" => tree_value(&tree),
        "filesOfEachFolderOf" => {
            // The test target roots the manifest names.
            let mut test_targets: BTreeSet<String> = BTreeSet::new();
            if let Some(items) = input["testTargets"].as_array() {
                for item in items {
                    if let Some(text) = item.as_str() {
                        let _ = test_targets.insert(text.to_string());
                    }
                }
            }
            let files = files_of_each_folder_of(&tree, &test_targets);
            files_value(&files)
        }
        _ => panic!("unknown pure operation {operation}"),
    };
    return success_envelope(value, "");
}

// Read the standing rows one tree case asks to compare.
fn standing_rows_of(request: &Value) -> Vec<SplitRow> {
    let mut rows: Vec<SplitRow> = Vec::new();
    let items = match request["standingRows"].as_array() {
        Some(found) => found,
        None => return rows,
    };
    for item in items {
        rows.push(SplitRow {
            crate_name: item["crate"]
                .as_str()
                .expect("standing crate is text")
                .to_string(),
            folder: item["folder"]
                .as_str()
                .expect("standing folder is text")
                .to_string(),
            file: item["file"]
                .as_str()
                .expect("standing file is text")
                .to_string(),
        });
    }
    return rows;
}

/// What:
///  Materialize one tree case and compare its placement data outcome.
/// Why:
///  Every tree case runs against a disposable copy of its committed base and
///  overlay,
///  never the host checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkTreeCase(caseName);
/// ```
pub(super) fn check_tree_case(case_name: &str) {
    let (_temporary, root, case) = materialize_tree(case_name);
    // The root path text normalized in the outcome.
    let root_text: String = root.to_string_lossy().into_owned();
    // The reading context handed to the placement data reader.
    let context: ReadingContext = ReadingContext::new(root.clone());
    let standing_rows: Vec<SplitRow> = standing_rows_of(&case["request"]);
    let actual: Value = match placement_data_of(&context) {
        Ok(data) => success_envelope(
            data_value(&data, standing_rows.as_slice()),
            root_text.as_str(),
        ),
        Err(error) => error_envelope(&error, root_text.as_str()),
    };
    let expected: &Value = &case["expected"];
    compare_envelope(actual, expected, case_name);
}
