//! What:
//!  Direct vectors for the character,
//!  literal,
//!  use-tree,
//!  scan,
//!  declaration,
//!  manifest,
//!  location and module-tree readers.
//! Why:
//!  Every fixture branch is compared against the captured TypeScript result so a
//!  changed character decision or module lookup fails a named test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // direct the-crate-split-loops-* reader vectors
//! ```

use crate::support;

use git_policy_cli_container_tests::crate_loop_crate_manifest::{
    CrateRoot,
    crate_roots_of,
    library_name_of,
};
use git_policy_cli_container_tests::crate_loop_file_scan::scan_of;
use git_policy_cli_container_tests::crate_loop_module_declarations::{
    Declaration,
    declarations_of,
    is_test_gate,
    module_name_of,
};
use git_policy_cli_container_tests::crate_loop_module_file_location::{
    join_names,
    locate,
    under_source,
};
use git_policy_cli_container_tests::crate_loop_module_tree::{
    ModuleTree,
    module_tree_of,
};
use git_policy_cli_container_tests::crate_loop_source_characters::{
    after_blanks,
    after_block_comment,
    after_line_comment,
    chain_after,
    code_at,
    is_blank,
    is_name_code,
    name_at,
    starts_a_name,
    starts_a_separator,
};
use git_policy_cli_container_tests::crate_loop_source_literals::{
    after_literal,
    after_quote,
    after_quoted,
    after_raw_string,
};
use git_policy_cli_container_tests::crate_loop_use_declaration::use_tree_at;
use serde_json::{
    Map,
    Value,
};
use std::collections::BTreeSet;

// Build the `{ after }` or `{}` record the captured optional results use.
fn after_object(after: Option<usize>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    if let Some(value) = after {
        map.insert("after".to_string(), Value::from(value as u64));
    }
    return Value::Object(map);
}

// Build the `{ name }` or `{}` record the captured optional names use.
fn name_object(name: Option<String>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    if let Some(value) = name {
        map.insert("name".to_string(), Value::String(value));
    }
    return Value::Object(map);
}

#[test]
fn character_vectors_match_the_capture() {
    let inputs: Value = support::read_fixture_json("cases/pure-inputs.json");
    let expected: Value = support::read_fixture_json("cases/pure-results.json");
    let chars = &inputs["characters"];
    let results = &expected["characters"];
    for (at, item) in chars["code_at"]
        .as_array()
        .expect("code_at list")
        .iter()
        .enumerate()
    {
        let actual: Value = Value::from(code_at(
            &support::text_field(item, "text"),
            support::index_field(item, "at"),
        ) as u64);
        assert_eq!(actual, results["code_at"][at]["value"], "code_at {at}");
    }
    for (at, item) in chars["is_name_code"]
        .as_array()
        .expect("is_name_code list")
        .iter()
        .enumerate()
    {
        let expected_bool: bool = results["is_name_code"][at].as_bool().expect("bool");
        assert_eq!(
            is_name_code(item.as_u64().expect("number") as u32),
            expected_bool,
            "is_name_code {at}"
        );
    }
    for (at, item) in chars["starts_a_name"]
        .as_array()
        .expect("starts_a_name list")
        .iter()
        .enumerate()
    {
        let expected_bool: bool = results["starts_a_name"][at].as_bool().expect("bool");
        assert_eq!(
            starts_a_name(item.as_u64().expect("number") as u32),
            expected_bool,
            "starts_a_name {at}"
        );
    }
    for (at, item) in chars["is_blank"]
        .as_array()
        .expect("is_blank list")
        .iter()
        .enumerate()
    {
        let expected_bool: bool = results["is_blank"][at].as_bool().expect("bool");
        assert_eq!(
            is_blank(item.as_u64().expect("number") as u32),
            expected_bool,
            "is_blank {at}"
        );
    }
    for (at, item) in chars["after_line_comment"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: usize = after_line_comment(
            &support::text_field(item, "text"),
            support::index_field(item, "at"),
        );
        assert_eq!(
            actual as u64,
            results["after_line_comment"][at].as_u64().expect("number"),
            "line comment {at}"
        );
    }
    for (at, item) in chars["after_block_comment"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: usize = after_block_comment(
            &support::text_field(item, "text"),
            support::index_field(item, "at"),
        );
        assert_eq!(
            actual as u64,
            results["after_block_comment"][at].as_u64().expect("number"),
            "block comment {at}"
        );
    }
    for (at, item) in chars["after_blanks"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: usize = after_blanks(
            &support::text_field(item, "text"),
            support::index_field(item, "at"),
        );
        assert_eq!(
            actual as u64,
            results["after_blanks"][at].as_u64().expect("number"),
            "blanks {at}"
        );
    }
    for (at, item) in chars["name_at"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: Value = serde_json::to_value(name_at(
            &support::text_field(item, "text"),
            support::index_field(item, "at"),
        ))
        .expect("name serializes");
        assert_eq!(actual, results["name_at"][at], "name_at {at}");
    }
    for (at, item) in chars["starts_a_separator"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let expected_bool: bool = results["starts_a_separator"][at].as_bool().expect("bool");
        assert_eq!(
            starts_a_separator(
                &support::text_field(item, "text"),
                support::index_field(item, "at")
            ),
            expected_bool,
            "separator {at}"
        );
    }
    for (at, item) in chars["chain_after"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: Value = serde_json::to_value(chain_after(
            &support::text_field(item, "text"),
            support::index_field(item, "at"),
        ))
        .expect("chain serializes");
        assert_eq!(actual, results["chain_after"][at], "chain_after {at}");
    }
}

#[test]
fn literal_vectors_match_the_capture() {
    let inputs: Value = support::read_fixture_json("cases/pure-inputs.json");
    let expected: Value = support::read_fixture_json("cases/pure-results.json");
    let literals = &inputs["literals"];
    let results = &expected["literals"];
    for (at, item) in literals["after_quoted"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: usize = after_quoted(
            &support::text_field(item, "text"),
            support::index_field(item, "at"),
        );
        assert_eq!(
            actual as u64,
            results["after_quoted"][at].as_u64().expect("number"),
            "after_quoted {at}"
        );
    }
    for (at, item) in literals["after_raw_string"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: Option<usize> = after_raw_string(
            &support::text_field(item, "text"),
            support::index_field(item, "at"),
        );
        assert_eq!(
            after_object(actual),
            results["after_raw_string"][at],
            "after_raw_string {at}"
        );
    }
    for (at, item) in literals["after_quote"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: usize = after_quote(
            &support::text_field(item, "text"),
            support::index_field(item, "at"),
        );
        assert_eq!(
            actual as u64,
            results["after_quote"][at].as_u64().expect("number"),
            "after_quote {at}"
        );
    }
    for (at, item) in literals["after_literal"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: Option<usize> = after_literal(
            &support::text_field(item, "text"),
            support::index_field(item, "at"),
        );
        assert_eq!(
            after_object(actual),
            results["after_literal"][at],
            "after_literal {at}"
        );
    }
}

#[test]
fn use_tree_and_scan_vectors_match_the_capture() {
    let inputs: Value = support::read_fixture_json("cases/pure-inputs.json");
    let expected: Value = support::read_fixture_json("cases/pure-results.json");
    for (at, item) in inputs["use_tree"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let prefix: Vec<String> = item["prefix"]
            .as_array()
            .expect("prefix list")
            .iter()
            .map(|word| return word.as_str().expect("text").to_string())
            .collect();
        let actual = use_tree_at(
            &support::text_field(item, "text"),
            support::index_field(item, "at"),
            &prefix,
            support::index_field(item, "depth"),
        );
        let actual_value: Value = serde_json::to_value(actual).expect("tree serializes");
        assert_eq!(actual_value, expected["use_tree"][at], "use_tree {at}");
    }
    for (at, item) in inputs["scan_of"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let crate_names: Vec<String> = item["crateNames"]
            .as_array()
            .expect("crate names list")
            .iter()
            .map(|word| return word.as_str().expect("text").to_string())
            .collect();
        let actual = scan_of(&support::text_field(item, "text"), &crate_names);
        let actual_value: Value = serde_json::to_value(actual).expect("scan serializes");
        assert_eq!(actual_value, expected["scan_of"][at], "scan_of {at}");
    }
}

#[test]
fn module_declaration_manifest_and_location_vectors_match_the_capture() {
    let inputs: Value = support::read_fixture_json("cases/pure-inputs.json");
    let expected: Value = support::read_fixture_json("cases/pure-results.json");
    for (at, item) in inputs["test_gates"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let predicate: String = item.as_str().expect("text").to_string();
        assert_eq!(
            is_test_gate(&predicate),
            expected["test_gates"][at].as_bool().expect("bool"),
            "test gate {at}"
        );
    }
    for (at, item) in inputs["module_names"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let declaration: String = item.as_str().expect("text").to_string();
        assert_eq!(
            name_object(module_name_of(&declaration)),
            expected["module_names"][at],
            "module name {at}"
        );
    }
    for (at, item) in inputs["declarations"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let text: String = item.as_str().expect("text").to_string();
        let actual_value: Value =
            serde_json::to_value(declarations_of(&text)).expect("declarations serialize");
        assert_eq!(
            actual_value, expected["declarations"][at],
            "declarations {at}"
        );
    }
    for (at, item) in inputs["manifests"]["crate_roots"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let text: String = item.as_str().expect("text").to_string();
        let actual_value: Value =
            serde_json::to_value(crate_roots_of(&text)).expect("roots serialize");
        assert_eq!(
            actual_value, expected["manifests"]["crate_roots"][at],
            "crate roots {at}"
        );
    }
    for (at, item) in inputs["manifests"]["library_names"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let text: String = item.as_str().expect("text").to_string();
        assert_eq!(
            name_object(library_name_of(&text)),
            expected["manifests"]["library_names"][at],
            "library name {at}"
        );
    }
    for (at, item) in inputs["join_names"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: String = join_names(
            &support::text_field(item, "folder"),
            &support::text_field(item, "part"),
        );
        assert_eq!(
            actual,
            expected["join_names"][at].as_str().expect("text"),
            "join_names {at}"
        );
    }
    for (at, item) in inputs["under_source"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: String = under_source(
            &support::text_field(item, "sourceFolder"),
            &support::text_field(item, "file"),
        );
        assert_eq!(
            actual,
            expected["under_source"][at].as_str().expect("text"),
            "under_source {at}"
        );
    }
    let files: BTreeSet<String> = inputs["locate"]["files"]
        .as_array()
        .expect("files list")
        .iter()
        .map(|item| return item.as_str().expect("text").to_string())
        .collect();
    for (at, item) in inputs["locate"]["cases"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let declaration_value: &Value = &item["declaration"];
        let declaration = Declaration {
            name: support::text_field(declaration_value, "name"),
            test_only: declaration_value["testOnly"].as_bool().expect("bool"),
            path_attribute: declaration_value
                .get("pathAttribute")
                .and_then(|field| return field.as_str())
                .map(|text| return text.to_string()),
        };
        let actual = locate(
            &declaration,
            &support::text_field(item, "file"),
            item["ownsFolder"].as_bool().expect("bool"),
            &files,
        );
        let actual_value: Value = serde_json::to_value(actual).expect("location serializes");
        assert_eq!(
            actual_value, expected["locate"][at]["outcome"],
            "locate {at}"
        );
    }
}

// Build the captured module-tree record from the Rust tree.
fn module_tree_value(tree: &ModuleTree) -> Value {
    let mut chain_items: Vec<Value> = Vec::new();
    for key in &tree.file_of_chain_order {
        if let Some(file) = tree.file_of_chain.get(key) {
            chain_items.push(Value::Array(vec![
                Value::String(key.clone()),
                Value::String(file.clone()),
            ]));
        }
    }
    let mut position_items: Vec<Value> = Vec::new();
    for key in &tree.position_order {
        if let Some(position) = tree.position_of_file.get(key) {
            let chain: Vec<Value> = position
                .chain
                .iter()
                .map(|segment| return Value::String(segment.clone()))
                .collect();
            let mut record: Map<String, Value> = Map::new();
            record.insert("chain".to_string(), Value::Array(chain));
            record.insert("testOnly".to_string(), Value::Bool(position.test_only));
            position_items.push(Value::Array(vec![
                Value::String(key.clone()),
                Value::Object(record),
            ]));
        }
    }
    let unreached: Vec<Value> = tree
        .unreached
        .iter()
        .map(|file| return Value::String(file.clone()))
        .collect();
    let mut map: Map<String, Value> = Map::new();
    map.insert("fileOfChain".to_string(), Value::Array(chain_items));
    map.insert("positionOfFile".to_string(), Value::Array(position_items));
    map.insert("unreached".to_string(), Value::Array(unreached));
    return Value::Object(map);
}

#[test]
fn module_tree_vector_matches_the_capture() {
    let inputs: Value = support::read_fixture_json("cases/pure-inputs.json");
    let expected: Value = support::read_fixture_json("cases/pure-results.json");
    let spec = &inputs["module_tree"];
    let roots: Vec<CrateRoot> = spec["roots"]
        .as_array()
        .expect("roots list")
        .iter()
        .map(|item| {
            return CrateRoot {
                path: support::text_field(item, "path"),
                test_only: item["testOnly"].as_bool().expect("bool"),
            };
        })
        .collect();
    let files: Vec<String> = spec["files"]
        .as_array()
        .expect("files list")
        .iter()
        .map(|item| return item.as_str().expect("text").to_string())
        .collect();
    let texts: &Value = &spec["texts"];
    let tree: ModuleTree = module_tree_of(&roots, &files, &|file: &str| {
        return texts[file]
            .as_str()
            .expect("fixture text is set")
            .to_string();
    });
    assert_eq!(module_tree_value(&tree), expected["module_tree"]);
}
