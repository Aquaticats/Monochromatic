//! What:
//!  The fewest files whose move to the other folder of a pair ends that pair.
//! Why:
//!  A file that moves keeps its uses of files it leaves behind,
//!  so the cut weighs every use among the pair's files,
//!  not only the two directions between the folders.
//!  The cut is a least-cost flow whose unusable use costs more than every file
//!  together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-folders-cut.ts
//! ```

/// Import the directed edge record the cut is given.
use crate::crate_loop_graph_sets::Edge;
/// Import ordered maps and sets for deterministic walks.
use std::collections::{BTreeMap, BTreeSet};

/// The result of cutting one orientation of a pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { moved: readonly string[]; found: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct CutResult {
    // The files whose move ends the orientation's direction.
    pub moved: Vec<String>,
    // Whether a cut of that size was found.
    pub found: bool,
}

// The capacity a use carries, larger than every file of a pair together.
fn unusable_weight(files: usize) -> usize {
    return files + 1;
}

// Add one edge to the residual graph's capacities and adjacency.
fn add_edge(
    capacity: &mut BTreeMap<usize, BTreeMap<usize, usize>>,
    reached: &mut BTreeMap<usize, Vec<usize>>,
    from: usize,
    to: usize,
    weight: usize,
) {
    let source_map = capacity.entry(from).or_default();
    let _ = source_map.insert(to, source_map.get(&to).copied().unwrap_or(0) + weight);
    let _ = capacity.entry(to).or_default();
    let from_edges = reached.entry(from).or_default();
    if !from_edges.contains(&to) {
        from_edges.push(to);
    }
    let to_edges = reached.entry(to).or_default();
    if !to_edges.contains(&from) {
        to_edges.push(from);
    }
}

// The capacity left on one residual edge.
fn capacity_of(
    capacity: &BTreeMap<usize, BTreeMap<usize, usize>>,
    from: usize,
    to: usize,
) -> usize {
    return match capacity.get(&from) {
        Some(edges) => edges.get(&to).copied().unwrap_or(0),
        None => 0,
    };
}

// Walk one shortest augmenting path from source to sink, if one exists.
fn find_path(
    capacity: &BTreeMap<usize, BTreeMap<usize, usize>>,
    reached: &BTreeMap<usize, Vec<usize>>,
    source: usize,
    sink: usize,
) -> Option<Vec<usize>> {
    let mut came_from: BTreeMap<usize, usize> = BTreeMap::new();
    let mut queue: Vec<usize> = vec![source];
    let _ = came_from.insert(source, source);
    let mut at: usize = 0;
    while (at < queue.len()) && !came_from.contains_key(&sink) {
        let place: usize = queue[at];
        at += 1;
        let nexts: Vec<usize> = match reached.get(&place) {
            Some(edges) => edges.clone(),
            None => Vec::new(),
        };
        for next in nexts {
            if came_from.contains_key(&next) {
                continue;
            }
            if capacity_of(capacity, place, next) == 0 {
                continue;
            }
            let _ = came_from.insert(next, place);
            queue.push(next);
        }
    }
    if !came_from.contains_key(&sink) {
        return None;
    }
    let mut path: Vec<usize> = vec![sink];
    loop {
        let place: usize = match path.last() {
            Some(last) => *last,
            None => break,
        };
        if place == source {
            break;
        }
        let previous: usize = match came_from.get(&place) {
            Some(found) => *found,
            None => break,
        };
        path.push(previous);
    }
    return Some(path);
}

/// The fewest files whose move ends one orientation of a pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fewestFilesToMove({ first, second, uses });
/// ```
pub fn fewest_files_to_move(
    first: &[String],
    second: &[String],
    uses: &[Edge],
) -> CutResult {
    let mut files: Vec<String> = first.to_vec();
    files.extend(second.to_vec());
    files.sort();
    let mut number_of: BTreeMap<String, usize> = BTreeMap::new();
    for (at, file) in files.iter().enumerate() {
        let _ = number_of.insert(file.clone(), at);
    }
    let source: usize = files.len();
    let sink: usize = files.len() + 1;
    let mut capacity: BTreeMap<usize, BTreeMap<usize, usize>> = BTreeMap::new();
    let mut reached: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let unusable: usize = unusable_weight(files.len());
    for file in first {
        if let Some(number) = number_of.get(file) {
            add_edge(&mut capacity, &mut reached, source, *number, 1);
        }
    }
    for file in second {
        if let Some(number) = number_of.get(file) {
            add_edge(&mut capacity, &mut reached, *number, sink, 1);
        }
    }
    for use_item in uses {
        let from: Option<&usize> = number_of.get(&use_item.from);
        let to: Option<&usize> = number_of.get(&use_item.to);
        let from_number: usize = match from {
            Some(value) => *value,
            None => continue,
        };
        let to_number: usize = match to {
            Some(value) => *value,
            None => continue,
        };
        if from_number == to_number {
            continue;
        }
        add_edge(&mut capacity, &mut reached, to_number, from_number, unusable);
    }
    let mut flow: usize = 0;
    loop {
        let path: Vec<usize> = match find_path(&capacity, &reached, source, sink) {
            Some(found) => found,
            None => break,
        };
        for at in (1..path.len()).rev() {
            let from: usize = path[at];
            let to: usize = path[at - 1];
            let forward: usize = capacity_of(&capacity, from, to);
            let _ = capacity.entry(from).or_default().insert(
                to,
                forward.saturating_sub(1),
            );
            let back: usize = capacity_of(&capacity, to, from);
            let _ = capacity.entry(to).or_default().insert(from, back + 1);
        }
        flow += 1;
        if flow > files.len() {
            break;
        }
    }
    let mut reaches: BTreeSet<usize> = BTreeSet::new();
    let _ = reaches.insert(source);
    let mut walk: Vec<usize> = vec![source];
    let mut at: usize = 0;
    while at < walk.len() {
        let place: usize = walk[at];
        at += 1;
        let nexts: Vec<usize> = match reached.get(&place) {
            Some(edges) => edges.clone(),
            None => Vec::new(),
        };
        for next in nexts {
            if reaches.contains(&next) {
                continue;
            }
            if capacity_of(&capacity, place, next) == 0 {
                continue;
            }
            let _ = reaches.insert(next);
            walk.push(next);
        }
    }
    let moved: Vec<String> = files
        .iter()
        .filter(|file| {
            let number: usize = match number_of.get(*file) {
                Some(value) => *value,
                None => return false,
            };
            if first.contains(*file) {
                return !reaches.contains(&number);
            }
            return reaches.contains(&number);
        })
        .cloned()
        .collect();
    let mut on_first_side: BTreeMap<String, bool> = BTreeMap::new();
    for file in first {
        let _ = on_first_side.insert(file.clone(), !moved.contains(file));
    }
    for file in second {
        let _ = on_first_side.insert(file.clone(), moved.contains(file));
    }
    for use_item in uses {
        let to_side: Option<&bool> = on_first_side.get(&use_item.to);
        let from_side: Option<&bool> = on_first_side.get(&use_item.from);
        if (to_side == Some(&true)) && (from_side == Some(&false)) {
            return CutResult {
                moved: Vec::new(),
                found: false,
            };
        }
    }
    return CutResult { moved, found: true };
}
