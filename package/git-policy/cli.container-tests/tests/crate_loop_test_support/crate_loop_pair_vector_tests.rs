//! What:
//!  Folder-pair cut and mutual-pair record vectors.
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
use git_policy_cli_container_tests::crate_loop_folder_pairs::{
    fewest_files_that_end_the_pair,
    pairs_of,
    uses_after_the_move,
};
use git_policy_cli_container_tests::crate_loop_folders_cut::fewest_files_to_move;
use git_policy_cli_container_tests::crate_loop_graph_sets::{Edge, Graph, graph_of};
use git_policy_cli_container_tests::crate_loop_graphs::loop_member_of;
use git_policy_cli_container_tests::crate_loop_use_shapes::Use;
use serde_json::Value;
use std::collections::BTreeMap;

#[test]
fn folder_pair_cut_and_pair_vectors_match_the_capture() {
    let inputs: Value = support::read_fixture_json("cases/pure-inputs.json");
    let expected: Value = support::read_fixture_json("cases/pure-results.json");
    for (at, item) in inputs["folder_pairs"]["uses_after_the_move"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let actual = uses_after_the_move(
            &support::uses_of_value(&item["uses"]),
            &support::strings_of(&item["first"]),
            &support::strings_of(&item["second"]),
            &support::strings_of(&item["moved"]),
        );
        let actual_value: Value = serde_json::to_value(actual).expect("counts serialize");
        assert_eq!(
            actual_value,
            expected["folder_pairs"]["uses_after_the_move"][at],
            "uses_after_the_move {at}"
        );
    }
    for (at, item) in inputs["folder_pairs"]["fewest_pairs"]
        .as_array()
        .expect("list")
        .iter()
        .enumerate()
    {
        let pair_uses: Vec<Use> = item["uses"]
            .as_array()
            .expect("pair uses")
            .iter()
            .map(|edge| {
                return Use {
                    from: support::text_field(edge, "from"),
                    written: String::new(),
                    item: String::new(),
                    to: support::text_field(edge, "to"),
                };
            })
            .collect();
        let actual: Vec<String> = fewest_files_that_end_the_pair(
            &support::strings_of(&item["first"]),
            &support::strings_of(&item["second"]),
            &pair_uses,
        );
        let actual_value: Value = serde_json::to_value(actual).expect("moved serializes");
        assert_eq!(
            actual_value,
            expected["folder_pairs"]["fewest_files_that_end"][at],
            "fewest pair {at}"
        );
    }
    for (at, item) in inputs["folder_pairs"]["cuts"]
        .as_array()
        .expect("cuts")
        .iter()
        .enumerate()
    {
        let cut_uses: Vec<Use> = item["uses"]
            .as_array()
            .expect("cut uses")
            .iter()
            .map(|edge| {
                return Use {
                    from: support::text_field(edge, "from"),
                    written: String::new(),
                    item: String::new(),
                    to: support::text_field(edge, "to"),
                };
            })
            .collect();
        let actual: Value = serde_json::to_value(fewest_files_that_end_the_pair(
            &support::strings_of(&item["first"]),
            &support::strings_of(&item["second"]),
            &cut_uses,
        ))
        .expect("cut serializes");
        assert_eq!(
            actual,
            expected["folder_pairs"]["cuts_raw"][at]["result"],
            "cut {at}"
        );
    }
    for (at, item) in inputs["fewest_direct"]
        .as_array()
        .expect("fewest_direct")
        .iter()
        .enumerate()
    {
        let first: Vec<String> = support::strings_of(&item["first"]);
        let second: Vec<String> = support::strings_of(&item["second"]);
        let edges: Vec<Edge> = item["uses"]
            .as_array()
            .expect("edges")
            .iter()
            .map(|edge| {
                return Edge {
                    from: support::text_field(edge, "from"),
                    to: support::text_field(edge, "to"),
                };
            })
            .collect();
        let actual: Value = serde_json::to_value(fewest_files_to_move(&first, &second, &edges))
            .expect("direct cut serializes");
        assert_eq!(
            actual,
            expected["fewest_direct"][at],
            "direct cut {at}"
        );
    }
    let pairs_expected: &Vec<Value> = expected["folder_pairs"]["pairs_of"]
        .as_array()
        .expect("pairs");
    let first_uses: Vec<Use> = vec![
        Use {
            from: "a/one.rs".to_string(),
            written: "crate::b::three".to_string(),
            item: "three".to_string(),
            to: "b/three.rs".to_string(),
        },
        Use {
            from: "b/three.rs".to_string(),
            written: "crate::a::two".to_string(),
            item: "two".to_string(),
            to: "a/two.rs".to_string(),
        },
    ];
    let mut map_one: BTreeMap<String, String> = BTreeMap::new();
    let _ = map_one.insert("a/one.rs".to_string(), "cli/a".to_string());
    let _ = map_one.insert("a/two.rs".to_string(), "cli/a".to_string());
    let _ = map_one.insert("b/three.rs".to_string(), "cli/b".to_string());
    let graph: Graph = graph_of(&[
        Edge {
            from: "cli/a".to_string(),
            to: "cli/b".to_string(),
        },
        Edge {
            from: "cli/b".to_string(),
            to: "cli/a".to_string(),
        },
    ]);
    let row_pairs: Vec<_> = pairs_of(
        &graph,
        &first_uses,
        &support::strings_of(&Value::Array(vec![
            Value::String("a/one.rs".to_string()),
            Value::String("a/two.rs".to_string()),
            Value::String("b/three.rs".to_string()),
        ])),
        &map_one,
        &loop_member_of(&[]),
    );
    assert_eq!(
        serde_json::to_value(&row_pairs).expect("pairs serialize"),
        pairs_expected[0],
        "row pair"
    );
    let loop_uses: Vec<Use> = vec![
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
    ];
    let mut map_two: BTreeMap<String, String> = BTreeMap::new();
    let _ = map_two.insert("a/one.rs".to_string(), "cli/a".to_string());
    let _ = map_two.insert("b/two.rs".to_string(), "cli/b".to_string());
    let release: Vec<String> = vec!["a/one.rs".to_string(), "b/two.rs".to_string()];
    let loop_members = loop_member_of(&[vec![
        "a/one.rs".to_string(),
        "b/two.rs".to_string(),
    ]]);
    let loop_pair: Vec<_> = pairs_of(&graph, &loop_uses, &release, &map_two, &loop_members);
    assert_eq!(
        serde_json::to_value(&loop_pair).expect("pairs serialize"),
        pairs_expected[1],
        "loop pair"
    );
    let code_pair: Vec<_> = pairs_of(
        &graph,
        &loop_uses,
        &release,
        &map_two,
        &loop_member_of(&[]),
    );
    assert_eq!(
        serde_json::to_value(&code_pair).expect("pairs serialize"),
        pairs_expected[2],
        "whole-folder pair"
    );
}
