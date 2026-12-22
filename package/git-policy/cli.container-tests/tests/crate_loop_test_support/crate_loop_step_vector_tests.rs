//! What:
//!  Direct reading-step vectors.
//! Why:
//!  The captured TypeScript vectors pin every branch of this part of the crate-loop
//!  reading,
//!  so a changed graph,
//!  folder,
//!  pair or resolution answer fails a named test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // direct the-crate-split-loops-* vectors
//! ```

use crate::support;
use git_policy_cli_container_tests::crate_loop_graph_sets::Graph;
use git_policy_cli_container_tests::crate_loop_reading_shapes::{FileLoop, FolderLoop};
use git_policy_cli_container_tests::crate_loop_reading_steps::{
    PlacementRow,
    count_uses,
    file_loops_of,
    folder_graph_of,
    folder_loops_of,
    group_loops_of,
    read_folders,
};
use git_policy_cli_container_tests::crate_loop_use_shapes::Use;
use serde_json::{Map, Value};
use std::collections::BTreeSet;

#[test]
fn direct_step_vectors_match_the_capture() {
    let expected: Value = support::read_fixture_json("cases/direct-steps.json");
    let release_files: Vec<String> = vec![
        "a/one.rs".to_string(),
        "a/two.rs".to_string(),
        "b/two.rs".to_string(),
        "only/helper.rs".to_string(),
    ];
    let folders = read_folders(&release_files, &|file: &str| {
        return match file {
            "a/one.rs" => Some(PlacementRow {
                crate_name: "cli".to_string(),
                folder: "alpha".to_string(),
                file: "one".to_string(),
            }),
            "a/two.rs" => Some(PlacementRow {
                crate_name: "cli".to_string(),
                folder: "alpha".to_string(),
                file: "two".to_string(),
            }),
            "b/two.rs" => Some(PlacementRow {
                crate_name: "cli".to_string(),
                folder: "beta".to_string(),
                file: "two".to_string(),
            }),
            "only/helper.rs" => Some(PlacementRow {
                crate_name: "cli".to_string(),
                folder: "alpha".to_string(),
                file: "helper".to_string(),
            }),
            _ => None,
        };
    });
    let folder_entries: Vec<Value> = folders
        .folder_of_file
        .iter()
        .map(|(key, value)| {
            return Value::Array(vec![
                Value::String(key.clone()),
                Value::String(value.clone()),
            ]);
        })
        .collect();
    let mut read_folders_value: Map<String, Value> = Map::new();
    read_folders_value.insert(
        "folderOfFile".to_string(),
        Value::Array(folder_entries),
    );
    read_folders_value.insert(
        "unplaced".to_string(),
        Value::Array(
            folders
                .unplaced
                .iter()
                .map(|file| return Value::String(file.clone()))
                .collect(),
        ),
    );
    assert_eq!(
        Value::Object(read_folders_value),
        expected["read_folders"],
        "read_folders"
    );
    let uses: Vec<Use> = vec![
        Use {
            from: "a/one.rs".to_string(),
            written: "crate::b::two".to_string(),
            item: "two".to_string(),
            to: "b/two.rs".to_string(),
        },
        Use {
            from: "a/one.rs".to_string(),
            written: "crate::a::two".to_string(),
            item: "two".to_string(),
            to: "a/two.rs".to_string(),
        },
        Use {
            from: "b/two.rs".to_string(),
            written: "crate::a::one".to_string(),
            item: "one".to_string(),
            to: "a/one.rs".to_string(),
        },
        Use {
            from: "a/one.rs".to_string(),
            written: "crate::only::helper".to_string(),
            item: "helper".to_string(),
            to: "only/helper.rs".to_string(),
        },
        Use {
            from: "a/one.rs".to_string(),
            written: "crate::unplaced::item".to_string(),
            item: "item".to_string(),
            to: "unplaced/item.rs".to_string(),
        },
    ];
    let release: BTreeSet<String> = [
        "a/one.rs".to_string(),
        "a/two.rs".to_string(),
        "b/two.rs".to_string(),
    ]
    .into_iter()
    .collect();
    let counted = count_uses(&uses, &release, &folders.folder_of_file);
    assert_eq!(
        serde_json::to_value(&counted).expect("counts serialize"),
        expected["count_uses"],
        "count_uses"
    );
    let file_loops: Vec<FileLoop> = file_loops_of(&counted.placed_uses);
    assert_eq!(
        serde_json::to_value(&file_loops).expect("file loops serialize"),
        expected["file_loops"],
        "file_loops"
    );
    let folder_graph: Graph = folder_graph_of(&counted.placed_uses, &folders.folder_of_file);
    assert_eq!(
        support::graph_value(&folder_graph),
        expected["folder_graph"],
        "folder_graph"
    );
    let folder_loops: Vec<FolderLoop> = folder_loops_of(&folder_graph);
    assert_eq!(
        serde_json::to_value(&folder_loops).expect("folder loops serialize"),
        expected["folder_loops"],
        "folder_loops"
    );
    let groups: Vec<(String, String)> = vec![
        ("cli/alpha".to_string(), "g1".to_string()),
        ("cli/beta".to_string(), "g2".to_string()),
    ];
    let group_loops = group_loops_of(&counted.placed_uses, &folders.folder_of_file, &groups);
    assert_eq!(
        serde_json::to_value(&group_loops).expect("group loops serialize"),
        expected["group_loops"],
        "group_loops"
    );
    let absent = group_loops_of(&counted.placed_uses, &folders.folder_of_file, &[]);
    assert_eq!(
        serde_json::to_value(&absent).expect("group loops serialize"),
        expected["group_loops_absent_groups"],
        "group_loops_absent_groups"
    );
}
