//! What:
//!  Placement-data reading,
//!  target shelves,
//!  decided rows and every placement
//!  order branch checked on one disposable tree.
//! Why:
//!  The captured readings exercise planning rows and old indexes,
//!  while decided rows,
//!  one-target folders and whole-folder targets only stand
//!  in a tree built with those rows,
//!  so this test names each outcome directly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // placementDataOf, placementsIn and placementRowOfOneFile vectors
//! ```

use crate::support;
use git_policy_cli_container_tests::crate_loop_placement_data::{
    placement_data_of,
    key_of_standing_path,
};
use git_policy_cli_container_tests::crate_loop_placement_rows::Placements;
use git_policy_cli_container_tests::crate_loop_reading::read_loops;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::Path;

// Build a disposable tree with decided rows and full target shelves.
fn placement_tree() -> (tempfile::TempDir, std::path::PathBuf) {
    let target: std::path::PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target exists");
    let temporary = tempfile::tempdir_in(&target).expect("disposable tree is created");
    let root: std::path::PathBuf = temporary.path().to_path_buf();
    let manifest: &str = "[package]\nname = \"x\"\n[lib]\nname = \"git_policy_cli\"\npath = \"src/native/lib.rs\"\n";
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/Cargo.toml",
        manifest,
    );
    let lib_text: &str = "pub mod base;\npub mod base_child;\npub mod placed;\npub mod one_folder;\n";
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/src/native/lib.rs",
        lib_text,
    );
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/src/native/base.rs",
        "pub fn item() {}\n",
    );
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/src/native/base_child.rs",
        "pub fn child() {}\n",
    );
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/src/native/placed/mod.rs",
        "pub mod base;\npub mod base_child;\n",
    );
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/src/native/placed/base.rs",
        "pub fn item() {}\n",
    );
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/src/native/placed/base_child.rs",
        "pub fn child() {}\n",
    );
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/src/native/one_folder/mod.rs",
        "pub mod one_file;\n",
    );
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/src/native/one_folder/one_file.rs",
        "pub fn one() {}\n",
    );
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/src/legacy/decided_file.rs",
        "pub fn decided() {}\n",
    );
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/src/shelf_x/one_target/whole_file.rs",
        "pub fn whole() {}\n",
    );
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/src/lib_spelled/inside/lifted_file.rs",
        "pub fn lifted() {}\n",
    );
    let mut placements: Map<String, Value> = Map::new();
    placements.insert(
        "base".to_string(),
        Value::Array(vec![
            Value::String("cli".to_string()),
            Value::String("base_folder".to_string()),
            Value::String("base".to_string()),
        ]),
    );
    placements.insert(
        "placed".to_string(),
        Value::Array(vec![
            Value::String("cli".to_string()),
            Value::String("base_folder".to_string()),
            Value::String("placed".to_string()),
        ]),
    );
    let mut folder_placement: Map<String, Value> = Map::new();
    let mut one_folder_rows: Vec<Value> = Vec::new();
    let mut one_folder_row: Map<String, Value> = Map::new();
    one_folder_row.insert(
        "target".to_string(),
        Value::String("cli/one_target".to_string()),
    );
    one_folder_row.insert("files".to_string(), Value::from(1));
    one_folder_rows.push(Value::Object(one_folder_row));
    folder_placement.insert(
        "native/one_folder".to_string(),
        Value::Array(one_folder_rows),
    );
    let mut after: Map<String, Value> = Map::new();
    after.insert("placements".to_string(), Value::Object(placements));
    after.insert(
        "folder_placement".to_string(),
        Value::Object(folder_placement),
    );
    let mut planning: Map<String, Value> = Map::new();
    planning.insert("after_the_reformat".to_string(), Value::Object(after));
    let mut plan_text: String =
        serde_json::to_string_pretty(&Value::Object(planning)).expect("plan serializes");
    plan_text.push('\n');
    support::write_fixture_file(
        &root,
        "doc/planning/cli-git-source-layout-groups.json",
        &plan_text,
    );
    let mut decided: Map<String, Value> = Map::new();
    let mut decided_row: Map<String, Value> = Map::new();
    decided_row.insert("crate".to_string(), Value::String("cli".to_string()));
    decided_row.insert(
        "folder".to_string(),
        Value::String("decided_folder".to_string()),
    );
    decided_row.insert(
        "file".to_string(),
        Value::String("decided_file".to_string()),
    );
    decided_row.insert("why".to_string(), Value::String("a test row".to_string()));
    decided.insert(
        "native/legacy/decided_file.rs".to_string(),
        Value::Object(decided_row),
    );
    let mut decided_text: String = serde_json::to_string_pretty(&Value::Object(decided))
        .expect("decided rows serialize");
    decided_text.push('\n');
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/layout-placement/decided/native__legacy.json",
        &decided_text,
    );
    let mut target_folders: Map<String, Value> = Map::new();
    let mut row: Map<String, Value> = Map::new();
    row.insert(
        "stands_under".to_string(),
        Value::String("shelf_x".to_string()),
    );
    target_folders.insert("cli/one_target".to_string(), Value::Object(row));
    let mut libraries: Map<String, Value> = Map::new();
    let mut library: Map<String, Value> = Map::new();
    library.insert(
        "spelled_as".to_string(),
        Value::String("lib_spelled".to_string()),
    );
    library.insert("stands".to_string(), Value::String("lifted".to_string()));
    libraries.insert("libcrate".to_string(), Value::Object(library));
    let mut group: Map<String, Value> = Map::new();
    group.insert("target_folders".to_string(), Value::Object(target_folders));
    group.insert("libraries".to_string(), Value::Object(libraries));
    let mut group_text: String =
        serde_json::to_string_pretty(&Value::Object(group)).expect("group serializes");
    group_text.push('\n');
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json",
        &group_text,
    );
    return (temporary, root);
}

#[test]
fn key_of_standing_path_prefixes_only_a_relative_path() {
    assert_eq!(
        key_of_standing_path("legacy/file.rs", "native"),
        "native/legacy/file.rs"
    );
    assert_eq!(
        key_of_standing_path("native/legacy/file.rs", "native"),
        "native/legacy/file.rs"
    );
    assert_eq!(key_of_standing_path("legacy/file.rs", ""), "legacy/file.rs");
}

#[test]
fn placement_rows_cover_decided_one_target_split_and_whole_folder_rules() {
    let (_temporary, root) = placement_tree();
    let data = placement_data_of(&root).expect("placement data reads");
    assert!(data.stands.is_some());
    assert!(data.decided.contains_key("native/legacy/decided_file.rs"));
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let source_root: std::path::PathBuf =
        root.join("package/git-policy/cli/src");
    for path in [
        "native/lib.rs",
        "native/base.rs",
        "native/base_child.rs",
        "native/placed/mod.rs",
        "native/placed/base.rs",
        "native/placed/base_child.rs",
        "native/one_folder/mod.rs",
        "native/one_folder/one_file.rs",
        "legacy/decided_file.rs",
        "shelf_x/one_target/whole_file.rs",
        "lib_spelled/inside/lifted_file.rs",
    ] {
        let text: String =
            std::fs::read_to_string(source_root.join(path)).expect("source reads");
        let _ = texts.insert(path.to_string(), text);
    }
    let files: Vec<String> = texts.keys().cloned().collect();
    let manifest: String =
        std::fs::read_to_string(root.join("package/git-policy/cli/Cargo.toml"))
            .expect("manifest reads");
    let placements = Placements::new(data, &files, &texts, &manifest);
    let split_row = placements
        .row_of("native/placed/base_child.rs")
        .expect("split rule places the child");
    assert_eq!(split_row.crate_name, "cli");
    assert_eq!(split_row.folder, "base_folder");
    let decided_placement = placements
        .row_of("legacy/decided_file.rs")
        .expect("decided row places the file");
    assert_eq!(decided_placement.folder, "decided_folder");
    let one_target_placement = placements
        .row_of("native/one_folder/one_file.rs")
        .expect("one target places the file");
    assert_eq!(one_target_placement.folder, "one_target");
    let old_index_placement = placements
        .row_of("native/one_folder/mod.rs")
        .expect("old index takes its folder's one target");
    assert_eq!(old_index_placement.folder, "one_target");
    let whole_row = placements
        .row_of("shelf_x/one_target/whole_file.rs")
        .expect("whole folder target places the file");
    assert_eq!(whole_row.crate_name, "cli");
    assert_eq!(whole_row.folder, "one_target");
}

#[test]
fn placement_data_rejects_a_malformed_row_and_missing_section() {
    let target: std::path::PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target exists");
    let temporary = tempfile::tempdir_in(&target).expect("scratch exists");
    let root: std::path::PathBuf = temporary.path().to_path_buf();
    let bad: &str =
        "{\"after_the_reformat\":{\"placements\":{\"x\":[1,2,3]},\"folder_placement\":{}}}\n";
    support::write_fixture_file(
        &root,
        "doc/planning/cli-git-source-layout-groups.json",
        bad,
    );
    let malformed_row_error = placement_data_of(&root).expect_err("malformed row is refused");
    assert!(malformed_row_error.contains("is not [crate, folder, file]"));
    support::write_fixture_file(
        &root,
        "doc/planning/cli-git-source-layout-groups.json",
        "{}\n",
    );
    let missing_section_error = placement_data_of(&root).expect_err("missing section is refused");
    assert!(missing_section_error.contains("after_the_reformat"));
}

#[test]
fn reading_reports_missing_manifest_and_bad_group_json() {
    let target: std::path::PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target exists");
    let empty = tempfile::tempdir_in(&target).expect("scratch exists");
    let read_error = read_loops(empty.path()).expect_err("missing source tree is refused");
    assert!(!read_error.is_empty());
    let (_temporary, root) = support::write_tree("one-folder", None);
    support::write_fixture_file(
        &root,
        "package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json",
        "{ not json\n",
    );
    let bad_group_error = read_loops(&root).expect_err("bad group JSON is refused");
    assert!(bad_group_error.contains("not valid JSON"));
    let (_good_temporary, good_root) = support::write_tree("one-folder", None);
    let reading = read_loops(&good_root).expect("one-folder fixture reads");
    assert!(!reading.any_loop);
}
