//! What:
//!  The loops of one directed graph,
//!  the loop each node stands in,
//!  and the mutual pairs that use each other.
//! Why:
//!  A loop is a strongly connected set of two or more nodes,
//!  printed largest first,
//!  and a pair of folders that use each other is found from the graph's own
//!  edges rather than from every strongly connected set.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-graphs.ts
//! ```

/// Import the directed graph and its strongly connected sets.
use crate::crate_loop_graph_sets::{
    Graph,
    strongly_connected_sets_of,
};
/// Import ordered maps for deterministic lookup.
use std::collections::BTreeMap;

/// The loops of a graph,
/// largest first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// loopsOf({ graph });
/// ```
pub fn loops_of(graph: &Graph) -> Vec<Vec<String>> {
    let mut loops: Vec<Vec<String>> = strongly_connected_sets_of(graph)
        .into_iter()
        .filter(|set| return set.len() > 1)
        .collect();
    loops.sort_by(|one, other| {
        if one.len() != other.len() {
            return other.len().cmp(&one.len());
        }
        return one.join("\u{0000}").cmp(&other.join("\u{0000}"));
    });
    return loops;
}

/// Each loop member's own loop,
/// in first-seen loop order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LoopMembers = ReadonlyMap<string, readonly string[]>;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopMembers {
    /// Every loop member paired with its own loop,
    /// in loop order,
    /// so a record built from it keeps first-seen loop order.
    pub order: Vec<(String, Vec<String>)>,
    /// Lookup from a member name to the loop it stands in.
    pub by_node: BTreeMap<String, Vec<String>>,
}

/// What:
///  `impl LoopMembers` answers the loop one node stands in.
/// Why:
///  the folder-pair code asks by file name while the order list keeps the printed sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// loopOfFile.get(node);
/// ```
impl LoopMembers {
    /// The loop one node stands in,
    /// when it is in one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// loopOfFile.get(node);
    /// ```
    pub fn get(
        &self,
        node: &str,
    ) -> Option<&Vec<String>> {
        return self.by_node.get(node);
    }
}

/// Where each node stands among the loops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// loopMemberOf({ loops });
/// ```
pub fn loop_member_of(loops: &[Vec<String>]) -> LoopMembers {
    let mut order: Vec<(String, Vec<String>)> = Vec::new();
    let mut by_node: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for loop_members in loops {
        for node in loop_members {
            order.push((node.clone(), loop_members.clone()));
            let _ = by_node.insert(node.clone(), loop_members.clone());
        }
    }
    return LoopMembers {
        order,
        by_node,
    };
}

/// Every pair of nodes that use each other,
/// each pair once with its smaller node first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mutualPairsOf({ graph });
/// ```
pub fn mutual_pairs_of(graph: &Graph) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for one in &graph.nodes {
        let targets: Vec<String> = graph.edges_of(one);
        for other in targets {
            if *one >= other {
                continue;
            }
            let back: bool = match graph.edges.get(&other) {
                Some(neighbours) => neighbours.contains(one),
                None => false,
            };
            if back {
                pairs.push((one.clone(), other));
            }
        }
    }
    return pairs;
}
