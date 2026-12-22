//! What:
//!  Direct path resolution and defining-file vectors.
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
use git_policy_cli_container_tests::crate_loop_crate_manifest::CrateRoot;
use git_policy_cli_container_tests::crate_loop_defining_file::{
    DefiningResult,
    defining_files_of,
};
use git_policy_cli_container_tests::crate_loop_file_scan::{
    OneFileScan,
    scan_of,
};
use git_policy_cli_container_tests::crate_loop_module_tree::{
    ModuleTree,
    module_tree_of,
};
use git_policy_cli_container_tests::crate_loop_path_resolution::{
    Reached,
    ResolutionContext,
    reached_by_path,
};
use git_policy_cli_container_tests::crate_loop_uses::uses_of_path;
use serde_json::Value;
use std::collections::BTreeMap;

// Rebuild the edge tree and scans the direct resolution vectors were captured with.
fn edge_context_data() -> (ModuleTree, BTreeMap<String, OneFileScan>, Vec<String>) {
    let tree_json: Value = support::read_fixture_json("trees/edge.json");
    let sources: &Vec<Value> = tree_json["sources"]
        .as_array()
        .expect("edge sources");
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let mut files: Vec<String> = Vec::new();
    for source in sources {
        let path: String = support::text_field(source, "path");
        let text: String = support::text_field(source, "text");
        let _ = texts.insert(path.clone(), text);
        files.push(path);
    }
    let roots: Vec<CrateRoot> = vec![CrateRoot {
        path: "native/lib.rs".to_string(),
        test_only: false,
    }];
    let tree: ModuleTree = module_tree_of(&roots, &files, &|file: &str| {
        return texts.get(file).cloned().unwrap_or_default();
    });
    let crate_names: Vec<String> = vec!["git_policy_cli".to_string()];
    let mut scans: BTreeMap<String, OneFileScan> = BTreeMap::new();
    for file in &files {
        if tree.position_of(file).is_none() {
            continue;
        }
        let text: String = texts.get(file).cloned().unwrap_or_default();
        let _ = scans.insert(file.clone(), scan_of(&text, &crate_names));
    }
    return (tree, scans, crate_names);
}

#[test]
fn direct_resolution_and_defining_file_vectors_match_the_capture() {
    let expected: Value = support::read_fixture_json("cases/direct-resolution.json");
    let (tree, scans, crate_names) = edge_context_data();
    let context = ResolutionContext {
        tree: &tree,
        scans: &scans,
        crate_names: &crate_names,
    };
    for (at, item) in expected["reached"]
        .as_array()
        .expect("reached list")
        .iter()
        .enumerate()
    {
        let input: &Value = &item["input"];
        let segments: Vec<String> = support::strings_of(&input["segments"]);
        let actual = reached_by_path(&segments, &support::text_field(input, "here"), &context);
        let actual_value: Value = serde_json::to_value(actual).expect("reached serializes");
        assert_eq!(actual_value, item["outcome"]["value"], "reached {at}");
    }
    let empty_tree = ModuleTree {
        file_of_chain: BTreeMap::new(),
        file_of_chain_order: Vec::new(),
        position_of_file: BTreeMap::new(),
        position_order: Vec::new(),
        unreached: Vec::new(),
    };
    let empty_scans: BTreeMap<String, OneFileScan> = BTreeMap::new();
    let empty_names: Vec<String> = Vec::new();
    let empty_context = ResolutionContext {
        tree: &empty_tree,
        scans: &empty_scans,
        crate_names: &empty_names,
    };
    let no_module_input: &Value = &expected["reached_no_module"]["input"];
    let no_module = reached_by_path(
        &support::strings_of(&no_module_input["segments"]),
        &support::text_field(no_module_input, "here"),
        &empty_context,
    );
    assert_eq!(
        serde_json::to_value(no_module).expect("reached serializes"),
        expected["reached_no_module"]["outcome"]["value"],
        "no module"
    );
    for (at, item) in expected["uses_of_path"]
        .as_array()
        .expect("uses_of_path list")
        .iter()
        .enumerate()
    {
        let input: &Value = &item["input"];
        let path_value: &Value = &input["path"];
        let path = git_policy_cli_container_tests::crate_loop_file_scan::PathWritten {
            written: support::text_field(path_value, "written"),
            segments: support::strings_of(&path_value["segments"]),
            glob: path_value["glob"].as_bool().expect("bool"),
        };
        let actual = uses_of_path(&path, &support::text_field(input, "here"), &context);
        let actual_value: Value = serde_json::to_value(actual).expect("result serializes");
        assert_eq!(
            actual_value,
            item["outcome"]["value"],
            "uses_of_path {at}"
        );
    }
    for (at, item) in expected["defining_files"]
        .as_array()
        .expect("defining list")
        .iter()
        .enumerate()
    {
        let reached_value: &Value = &item["reached"];
        let reached = match reached_value["kind"].as_str().expect("kind") {
            "module" => Reached::Module {
                file: support::text_field(reached_value, "file"),
                item: support::text_field(reached_value, "item"),
            },
            "item" => Reached::Item {
                file: support::text_field(reached_value, "file"),
                item: support::text_field(reached_value, "item"),
            },
            "outside" => Reached::Outside,
            "no module" => Reached::NoModule,
            _ => Reached::Nothing,
        };
        let actual: DefiningResult = defining_files_of(&reached, &context);
        let actual_value: Value = serde_json::to_value(actual).expect("result serializes");
        assert_eq!(
            actual_value,
            item["outcome"],
            "defining_files {at}"
        );
    }
}
