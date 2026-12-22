//! What:
//!  Graph,
//!  cyclic-component,
//!  loop and mutual-pair vectors.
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
use git_policy_cli_container_tests::crate_loop_graph_sets::{
    Graph,
    graph_of,
    strongly_connected_sets_of,
};
use git_policy_cli_container_tests::crate_loop_graphs::{
    LoopMembers,
    loop_member_of,
    loops_of,
    mutual_pairs_of,
};
use serde_json::{Map, Value};

#[test]
fn graph_and_cyclic_component_vectors_match_the_capture() {
    let inputs: Value = support::read_fixture_json("cases/pure-inputs.json");
    let expected: Value = support::read_fixture_json("cases/pure-results.json");
    for (at, item) in inputs["graph"]["scc_edges"]
        .as_array()
        .expect("edge cases")
        .iter()
        .enumerate()
    {
        let graph: Graph = graph_of(&support::edges_of(item));
        let mut actual: Map<String, Value> = match support::graph_value(&graph) {
            Value::Object(map) => map,
            _ => Map::new(),
        };
        let sets: Vec<Value> = strongly_connected_sets_of(&graph)
            .into_iter()
            .map(|set| {
                return Value::Array(
                    set.into_iter()
                        .map(Value::String)
                        .collect(),
                );
            })
            .collect();
        let loops: Vec<Value> = loops_of(&graph)
            .into_iter()
            .map(|set| {
                return Value::Array(
                    set.into_iter()
                        .map(Value::String)
                        .collect(),
                );
            })
            .collect();
        actual.insert("sets".to_string(), Value::Array(sets));
        actual.insert("loops".to_string(), Value::Array(loops));
        actual.insert(
            "mutual".to_string(),
            support::pairs_value(&mutual_pairs_of(&graph)),
        );
        assert_eq!(
            Value::Object(actual),
            expected["graph"]["scc_sets"][at],
            "scc case {at}"
        );
    }
    let loops: Vec<Vec<String>> = vec![
        vec!["a".to_string(), "b".to_string()],
        vec![
            "c".to_string(),
            "d".to_string(),
            "e".to_string(),
        ],
    ];
    let members: LoopMembers = loop_member_of(&loops);
    let entries: Vec<Value> = members
        .order
        .iter()
        .map(|(node, loop_members)| {
            return Value::Array(vec![
                Value::String(node.clone()),
                Value::Array(
                    loop_members
                        .iter()
                        .map(|name| return Value::String(name.clone()))
                        .collect(),
                ),
            ]);
        })
        .collect();
    let expected_member: &Value = &expected["graph"]["loop_member"];
    assert_eq!(
        entries.len() as u64,
        expected_member[0].as_u64().expect("size")
    );
    assert_eq!(
        Value::Array(entries),
        expected_member[1],
        "loop membership"
    );
    for (at, item) in inputs["graph"]["mutual"]
        .as_array()
        .expect("mutual cases")
        .iter()
        .enumerate()
    {
        let graph: Graph = graph_of(&support::edges_of(item));
        assert_eq!(
            support::pairs_value(&mutual_pairs_of(&graph)),
            expected["graph"]["mutual_pairs"][at],
            "mutual case {at}"
        );
    }
}
