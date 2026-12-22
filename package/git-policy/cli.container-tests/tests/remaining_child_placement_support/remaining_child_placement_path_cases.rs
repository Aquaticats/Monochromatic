//! What:
//!  Placement cases for a folder index child,
//!  a sidecar and a `#[path]` child over the captured fixture tree.
//! Why:
//!  The TypeScript cases assert the full row and rule each placement reading
//!  returns,
//!  which the earlier tree-only Rust controls did not cover.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-a-path-declared-child-module.unit.test.ts
//! ```

/// Import JSON values for captured expectations.
use serde_json::{
    Map,
    Value,
};
/// Import the placement reading entry point and records.
use git_policy_cli_container_tests::split_file_placement::{
    PlacementOfFile,
    PlacementRule,
    PlacementRow,
    PlacementsInput,
    placements_in,
};
/// Import the reading context type.
use git_policy_cli_container_tests::split_placement_inputs::ReadingContext;
/// Import the placement tree producer.
use git_policy_cli_container_tests::split_placement_tree::{
    PlacementDataWithTheFacts,
    files_of_each_folder_of,
    placement_data_of,
};
/// Import the module chain reader.
use git_policy_cli_container_tests::split_rust_source_paths::module_chain_of;
/// Import ordered sets for test target roots.
use std::collections::BTreeSet;

use super::fixture::{
    materialize_tree,
    read_fixture_json,
    string_list,
};

/// The path of the module a folder's index file declares.
const MODULE_OF_FOLDER_PATH: &str = "native/repair/a_module_of_the_folder.rs";
/// The path of the folder's own old index file.
const FOLDER_INDEX_PATH: &str = "native/repair/mod.rs";
/// The path of the sidecar that follows its subject.
const SIDECAR_PATH: &str = "native/repair/a_subject_of_a_sidecar_tests.rs";
/// The path of the `#[path]` child that keeps its own planning row.
const READER_PATH: &str = "native/repair/a_declaring_module_a_reader.rs";
/// The declaring file of the sidecar and the reader.
const DECLARING_FILE_PATH: &str = "native/repair/a_declaring_module.rs";

/// What:
///  Materialize the declared-child fixture and read its placement data.
/// Why:
///  Every case uses the same captured TypeScript tree and the same reading
///  entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { temporary, root } = materializeTree('declared_child_tree.json');
/// const data = await placementDataOf({ root });
/// ```
fn fixture_with_placement_data() -> (tempfile::TempDir, PlacementDataWithTheFacts) {
    let (temporary, root) = materialize_tree("declared_child_tree.json");
    let context = ReadingContext::new(root);
    let data = placement_data_of(&context).expect("the fixture placement data reads");
    return (temporary, data);
}

/// What:
///  One captured placement row as the JSON fixture records it.
/// Why:
///  A missing row is recorded as null and a present one carries its three
///  fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placed.row ?? null;
/// ```
fn row_value(row: &Option<PlacementRow>) -> Value {
    let found = match row {
        None => return Value::Null,
        Some(found) => found,
    };
    let mut fields: Map<String, Value> = Map::new();
    let _ = fields.insert(
        "crate".to_string(),
        Value::String(found.crate_name.clone()),
    );
    let _ = fields.insert(
        "folder".to_string(),
        Value::String(found.folder.clone()),
    );
    let _ = fields.insert(
        "file".to_string(),
        Value::String(found.file.clone()),
    );
    return Value::Object(fields);
}

/// What:
///  One captured placement rule as the JSON fixture records it.
/// Why:
///  A missing rule is recorded as null and a present one by its sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placed.rule ?? null;
/// ```
fn rule_value(rule: &Option<PlacementRule>) -> Value {
    return match rule {
        None => Value::Null,
        Some(found) => Value::String(found.text()),
    };
}

/// What:
///  Compare one placement answer with its captured TypeScript row and rule.
/// Why:
///  The captured values are the durable oracle for these cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(placed.row).toEqual(expected.row);
/// expect(placed.rule).toBe(expected.rule);
/// ```
fn assert_placement_matches(
    answer: &PlacementOfFile,
    expected: &Value,
    label: &str,
) {
    assert_eq!(
        row_value(&answer.row),
        expected["row"],
        "{label}: the placement row"
    );
    assert_eq!(
        rule_value(&answer.rule),
        expected["rule"],
        "{label}: the placement rule"
    );
}

/// TypeScript case:
/// a file a `mod` line of the folder's index file declares still stands inside
/// the folder's module.
#[test]
fn a_folder_index_file_is_not_placed_by_a_row() {
    let captured: Value = read_fixture_json("captured.json");
    let (_temporary, data) = fixture_with_placement_data();
    let tree = data.tree.as_ref().expect("the fixture tree facts read");
    let expected_chain: Vec<String> =
        string_list(&captured["declaredChild"]["folderModuleChain"]);
    assert_eq!(
        module_chain_of(MODULE_OF_FOLDER_PATH, &tree.subjects),
        expected_chain,
        "the folder index module's chain"
    );
    let placements = placements_in(PlacementsInput {
        data: &data,
        tree: Some(tree),
    })
    .expect("the fixture placements read");
    let expected = &captured["declaredChild"]["folderIndexPlacement"];
    assert_eq!(
        expected["path"].as_str().expect("the captured path is text"),
        FOLDER_INDEX_PATH
    );
    let answer = placements
        .row_of(FOLDER_INDEX_PATH)
        .expect("the folder index placement reads");
    assert!(
        answer.row.is_none(),
        "the old folder index file is no row's own"
    );
    assert_placement_matches(&answer, expected, "folder index placement");
}

/// TypeScript case:
/// a sidecar still follows the subject whose `#[path]` line declares it.
#[test]
fn a_sidecar_is_placed_by_the_sidecar_rule_following_its_subject() {
    let captured: Value = read_fixture_json("captured.json");
    let (_temporary, data) = fixture_with_placement_data();
    let tree = data.tree.as_ref().expect("the fixture tree facts read");
    let files = files_of_each_folder_of(tree, &BTreeSet::new());
    let folder_files = files
        .own
        .get("native/repair")
        .expect("the fixture folder holds its files");
    let sidecar = folder_files
        .iter()
        .find(|file| return file.path == SIDECAR_PATH)
        .expect("the fixture folder holds the sidecar");
    assert!(sidecar.sidecar, "the sidecar is marked as a sidecar");
    assert_eq!(
        sidecar.declared_by,
        vec!["native/repair/a_subject_of_a_sidecar.rs".to_string()],
        "the sidecar follows its declaring subject"
    );
    let placements = placements_in(PlacementsInput {
        data: &data,
        tree: Some(tree),
    })
    .expect("the fixture placements read");
    let expected = &captured["declaredChild"]["sidecarPlacement"];
    assert_eq!(
        expected["path"].as_str().expect("the captured path is text"),
        SIDECAR_PATH
    );
    let answer = placements
        .row_of(SIDECAR_PATH)
        .expect("the sidecar placement reads");
    assert_eq!(
        answer.rule,
        Some(PlacementRule::SidecarFollowingSubject)
    );
    assert_placement_matches(&answer, expected, "sidecar placement");
}

/// TypeScript case:
/// a `#[path]` child is still placed by its own row,
/// in the library that row names.
#[test]
fn a_path_child_is_placed_by_the_planning_row_of_its_module() {
    let captured: Value = read_fixture_json("captured.json");
    let (_temporary, data) = fixture_with_placement_data();
    let tree = data.tree.as_ref().expect("the fixture tree facts read");
    let declaration = tree
        .subjects
        .get(READER_PATH)
        .expect("the `#[path]` child has its declaration");
    assert_eq!(
        declaration.declaring_file, DECLARING_FILE_PATH,
        "the `#[path]` child is declared by its declaring module"
    );
    assert_eq!(declaration.module.as_deref(), Some("a_reader"));
    let placements = placements_in(PlacementsInput {
        data: &data,
        tree: Some(tree),
    })
    .expect("the fixture placements read");
    let expected = &captured["declaredChild"]["readerPlacement"];
    assert_eq!(
        expected["path"].as_str().expect("the captured path is text"),
        READER_PATH
    );
    let answer = placements
        .row_of(READER_PATH)
        .expect("the `#[path]` child placement reads");
    assert_placement_matches(&answer, expected, "path child placement");
}
