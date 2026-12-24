//! What:
//!  Folder id,
//!  group parsing and uses-between vectors.
//! Why:
//!  The captured TypeScript vectors pin every branch of this part of the crate-loop reading,
//!  so a changed graph,
//!  folder,
//!  pair or resolution answer fails a named test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // direct the-crate-split-loops-* vectors
//! ```

use crate::support;
use git_policy_cli_container_tests::crate_loop_folders::{
    crate_of_folder,
    folder_id_of,
    group_of,
    groups_in,
    uses_between,
};
use git_policy_cli_container_tests::crate_loop_use_shapes::Use;
use serde_json::{
    Map,
    Value,
};
use std::collections::BTreeMap;

#[test]
fn folder_and_group_vectors_match_the_capture() {
    let inputs: Value = support::read_fixture_json("cases/pure-inputs.json");
    let expected: Value = support::read_fixture_json("cases/pure-results.json");
    for (at, item) in inputs["folders"]["folder_ids"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: String = folder_id_of(
            &support::text_field(item, "crate"),
            &support::text_field(item, "folder"),
        );
        assert_eq!(
            actual,
            expected["folders"]["folder_ids"][at]
                .as_str()
                .expect("text"),
            "folder id {at}"
        );
    }
    for (at, item) in inputs["folders"]["crate_names"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual: String = crate_of_folder(item.as_str().expect("text"));
        assert_eq!(
            actual,
            expected["folders"]["crate_names"][at]
                .as_str()
                .expect("text"),
            "crate name {at}"
        );
    }
    for (at, item) in inputs["folders"]["groups_in"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let written = support::ordered_of(item);
        let actual: Vec<Value> = groups_in(&written)
            .into_iter()
            .map(|(key, value)| {
                return Value::Array(vec![Value::String(key), Value::String(value)]);
            })
            .collect();
        assert_eq!(
            Value::Array(actual),
            expected["folders"]["groups_in"][at],
            "groups_in {at}"
        );
    }
    for (at, item) in inputs["folders"]["group_of"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let mut groups: Vec<(String, String)> = Vec::new();
        for (key, value) in item["groups"].as_object().expect("groups object") {
            groups.push((key.clone(), value.as_str().expect("group text").to_string()));
        }
        let mut record: Map<String, Value> = Map::new();
        if let Some(found) = group_of(&groups, &support::text_field(item, "folder")) {
            record.insert("group".to_string(), Value::String(found));
        }
        assert_eq!(
            Value::Object(record),
            expected["folders"]["group_of"][at],
            "group_of {at}"
        );
    }
    let mut folder_of_file: BTreeMap<String, String> = BTreeMap::new();
    let _ = folder_of_file.insert("a/one.rs".to_string(), "cli/a".to_string());
    let _ = folder_of_file.insert("a/two.rs".to_string(), "cli/a".to_string());
    let _ = folder_of_file.insert("b/two.rs".to_string(), "cli/b".to_string());
    let pair: (String, String) = ("cli/a".to_string(), "cli/b".to_string());
    let uses: Vec<Use> = vec![
        Use {
            from: "a/one.rs".to_string(),
            written: "crate::b::two".to_string(),
            item: "two".to_string(),
            to: "b/two.rs".to_string(),
        },
        Use {
            from: "b/two.rs".to_string(),
            written: "crate::a::one".to_string(),
            item: "one".to_string(),
            to: "a/one.rs".to_string(),
        },
        Use {
            from: "a/two.rs".to_string(),
            written: "crate::a::one".to_string(),
            item: "one".to_string(),
            to: "a/one.rs".to_string(),
        },
    ];
    let both = uses_between(&uses, &folder_of_file, &pair);
    let mut actual_between: Map<String, Value> = Map::new();
    actual_between.insert(
        "firstToSecond".to_string(),
        serde_json::to_value(&both.0).expect("first direction serializes"),
    );
    actual_between.insert(
        "secondToFirst".to_string(),
        serde_json::to_value(&both.1).expect("second direction serializes"),
    );
    assert_eq!(
        Value::Object(actual_between),
        expected["folders"]["uses_between"][0],
        "uses_between"
    );
}
