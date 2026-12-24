//! What:
//!  Directed graph construction and its strongly connected sets,
//!  marched by Tarjan's algorithm on an explicit work stack.
//! Why:
//!  A set of two or more nodes where every node reaches every other is a loop.
//!  The source walk runs over thousands of files,
//!  so the walk keeps a frame stack instead of recursing and a deep chain cannot end the reading.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-graph-sets.ts
//! ```

/// Import ordered maps for deterministic lookup and records.
use std::collections::{
    BTreeMap,
    BTreeSet,
    HashMap,
};

/// One directed edge from the writing node to the named node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Edge = { from: string; to: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    /// The node that writes the edge:
    /// the file or folder that holds the use.
    pub from: String,
    /// The node the edge names:
    /// the file or folder that is used.
    pub to: String,
}

/// The graph an edge list builds,
/// with every target node included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Graph = { nodes: readonly string[]; edges: ReadonlyMap<string, ReadonlySet<string>> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graph {
    /// Every node of the graph,
    /// in code-unit order.
    pub nodes: Vec<String>,
    /// Each node's outgoing neighbours in first-seen order;
    /// a node that writes no edge still holds an empty list.
    pub edges: BTreeMap<String, Vec<String>>,
    /// The node keys in the order the edge list first named them,
    /// so the JSON record keeps that order.
    pub edge_order: Vec<String>,
}

/// What:
///  `impl Graph` answers a node's outgoing neighbours from the graph's edge map.
/// Why:
///  the Tarjan walk and the mutual-pair scan both read edges through this one lookup,
///  which answers an empty list for a node that writes none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// graph.edges.get(node) ?? [];
/// ```
impl Graph {
    /// The outgoing neighbours of one node.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// graph.edges.get(node) ?? new Set();
    /// ```
    pub fn edges_of(
        &self,
        node: &str,
    ) -> Vec<String> {
        return match self.edges.get(node) {
            Some(targets) => targets.clone(),
            None => Vec::new(),
        };
    }
}

/// The graph a list of edges makes,
/// with every node named once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// graphOf({ edges });
/// ```
pub fn graph_of(edges: &[Edge]) -> Graph {
    let mut collected: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut edge_order: Vec<String> = Vec::new();
    for edge in edges {
        if !collected.contains_key(&edge.from) {
            edge_order.push(edge.from.clone());
            let _ = collected.insert(edge.from.clone(), Vec::new());
        }
        if let Some(out) = collected.get_mut(&edge.from)
            && !out.contains(&edge.to)
        {
            out.push(edge.to.clone());
        }
        if !collected.contains_key(&edge.to) {
            edge_order.push(edge.to.clone());
            let _ = collected.insert(edge.to.clone(), Vec::new());
        }
    }
    let mut nodes: Vec<String> = collected.keys().cloned().collect();
    nodes.sort();
    return Graph {
        nodes,
        edges: collected,
        edge_order,
    };
}

/// What:
///  `Frame` is one node's place in the iterative Tarjan walk:
///  the node,
///  its outgoing neighbours sorted,
///  and the index of the next edge to read.
/// Why:
///  keeping frames on a vector keeps the walk iterative,
///  so a deep chain of edges cannot overflow the call stack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Frame = { node: string; edges: string[]; at: number };
/// ```
struct Frame {
    /// The node whose outgoing edges this frame is reading.
    node: String,
    /// The node's outgoing neighbours,
    /// sorted so the walk order is fixed.
    edges: Vec<String>,
    /// The index of the next edge to read;
    /// equal to the edge count when every edge was read.
    at: usize,
}

/// What:
///  give one node its Tarjan index and low-link value,
///  push it on the walk's node stack and mark it on that stack,
///  and push its frame with its sorted outgoing edges.
/// Why:
///  every node the walk enters needs the same bookkeeping,
///  whether it is a root or reached from another node's edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// index.set(node, seen); low.set(node, seen++); stack.push(node); onStack.add(node); frames.push({ node, edges: graph.edgesOf(node).sort(), at: 0 });
/// ```
fn begin_node(
    node: &str,
    graph: &Graph,
    index: &mut HashMap<String, usize>,
    low: &mut HashMap<String, usize>,
    stack: &mut Vec<String>,
    on_stack: &mut BTreeSet<String>,
    frames: &mut Vec<Frame>,
    seen: &mut usize,
) {
    let _ = index.insert(node.to_string(), *seen);
    let _ = low.insert(node.to_string(), *seen);
    *seen += 1;
    stack.push(node.to_string());
    let _ = on_stack.insert(node.to_string());
    let mut sorted_edges: Vec<String> = graph.edges_of(node);
    sorted_edges.sort();
    frames.push(Frame {
        node: node.to_string(),
        edges: sorted_edges,
        at: 0,
    });
}

/// Every strongly connected set of a graph,
/// each set in code-unit order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stronglyConnectedSetsOf({ graph });
/// ```
pub fn strongly_connected_sets_of(graph: &Graph) -> Vec<Vec<String>> {
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut low: HashMap<String, usize> = HashMap::new();
    let mut on_stack: BTreeSet<String> = BTreeSet::new();
    let mut stack: Vec<String> = Vec::new();
    let mut sets: Vec<Vec<String>> = Vec::new();
    let mut seen: usize = 0;
    let mut frames: Vec<Frame> = Vec::new();
    for root in &graph.nodes {
        if index.contains_key(root) {
            continue;
        }
        frames.clear();
        begin_node(
            root,
            graph,
            &mut index,
            &mut low,
            &mut stack,
            &mut on_stack,
            &mut frames,
            &mut seen,
        );
        while !frames.is_empty() {
            let read_edge: bool = {
                let frame: &mut Frame = match frames.last_mut() {
                    Some(last) => last,
                    None => break,
                };
                if frame.at < frame.edges.len() {
                    let named: String = frame.edges[frame.at].clone();
                    frame.at += 1;
                    if !index.contains_key(&named) {
                        begin_node(
                            &named,
                            graph,
                            &mut index,
                            &mut low,
                            &mut stack,
                            &mut on_stack,
                            &mut frames,
                            &mut seen,
                        );
                    } else if on_stack.contains(&named) {
                        let current: usize = match low.get(&frame.node) {
                            Some(value) => *value,
                            None => 0,
                        };
                        let named_index: usize = match index.get(&named) {
                            Some(value) => *value,
                            None => 0,
                        };
                        let _ = low.insert(frame.node.clone(), current.min(named_index));
                    }
                    true
                } else {
                    false
                }
            };
            if read_edge {
                continue;
            }
            let frame: Frame = match frames.pop() {
                Some(finished) => finished,
                None => break,
            };
            let done: String = frame.node;
            let low_done: usize = match low.get(&done) {
                Some(value) => *value,
                None => 0,
            };
            let index_done: usize = match index.get(&done) {
                Some(value) => *value,
                None => 0,
            };
            if low_done == index_done {
                let mut set: Vec<String> = Vec::new();
                loop {
                    let member: String = match stack.pop() {
                        Some(taken) => taken,
                        None => break,
                    };
                    let _ = on_stack.remove(&member);
                    let is_done: bool = member == done;
                    set.push(member);
                    if is_done {
                        break;
                    }
                }
                set.sort();
                sets.push(set);
            }
            if let Some(caller) = frames.last() {
                let caller_low: usize = match low.get(&caller.node) {
                    Some(value) => *value,
                    None => 0,
                };
                let _ = low.insert(caller.node.clone(), caller_low.min(low_done));
            }
        }
    }
    return sets;
}
