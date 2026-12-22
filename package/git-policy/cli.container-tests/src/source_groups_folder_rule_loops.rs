//! What:
//!  The folders that sit in one loop of the uses a list tolerates,
//!  and the use lines inside each loop.
//! Why:
//!  A link joining folders of one strongly connected component would put the crate's links in a loop,
//!  so the answer refuses it and names the lines inside the loop.
//!  Captured from `native-folder-rule-tree.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { loopsOf, loopLinesOf } from './native-folder-rule-tree.ts';
//! ```

/// Import the use line record.
use crate::source_groups_folder_rule_line::UseLine;
/// Import orderings for UTF-16 name sorting.
use std::cmp::Ordering;
/// Import maps for folder positions.
use std::collections::BTreeMap;

/// Compare two names by UTF-16 code units,
/// as the TypeScript sort does.
fn compare_code_units(
    left: &str,
    right: &str,
) -> Ordering {
    return left.encode_utf16().cmp(right.encode_utf16());
}

/// Each node's number in the order its walk finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// finishingOrder(edges)
/// ```
fn finishing_order(edges: &[Vec<usize>]) -> Vec<usize> {
    // Whether each node's walk has started.
    let mut seen: Vec<bool> = edges.iter().map(|_| return false).collect();
    // Each node's number in finishing order.
    let mut finished: Vec<usize> = Vec::new();
    for start in 0..edges.len() {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        // The walk's own stack of nodes and whether they are expanded.
        let mut work: Vec<(usize, bool)> = vec![(start, false)];
        while let Some((node, expanded)) = work.pop() {
            if expanded {
                finished.push(node);
                continue;
            }
            work.push((node, true));
            for next in &edges[node] {
                if seen[*next] {
                    continue;
                }
                seen[*next] = true;
                work.push((*next, false));
            }
        }
    }
    return finished;
}

/// The loop mark for each folder that sits in one,
/// in the order the TypeScript Map inserts them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// loopsOf(uses)
/// ```
pub fn loops_of(uses: &[UseLine]) -> Vec<(String, usize)> {
    // Every folder the uses name, each once, in UTF-16 order.
    let mut names: Vec<String> = Vec::new();
    for use_line in uses {
        if !names.contains(&use_line.from) {
            names.push(use_line.from.clone());
        }
        if !names.contains(&use_line.to) {
            names.push(use_line.to.clone());
        }
    }
    names.sort_by(|left, right| return compare_code_units(left, right));
    // Each folder's number, which is its place in names.
    let mut position: BTreeMap<String, usize> = BTreeMap::new();
    for (index, name) in names.iter().enumerate() {
        let _ = position.insert(name.clone(), index);
    }
    // Each folder's uses and users as node numbers.
    let mut forward: Vec<Vec<usize>> = names.iter().map(|_| return Vec::new()).collect();
    let mut backward: Vec<Vec<usize>> = names.iter().map(|_| return Vec::new()).collect();
    for use_line in uses {
        let from = position.get(&use_line.from);
        let to = position.get(&use_line.to);
        if let (Some(from_index), Some(to_index)) = (from, to) {
            forward[*from_index].push(*to_index);
            backward[*to_index].push(*from_index);
        }
    }
    // The first pass's finishing order.
    let finished: Vec<usize> = finishing_order(&forward);
    // The loop marks in insertion order.
    let mut loop_of: Vec<(String, usize)> = Vec::new();
    // Whether each node was already counted into a component.
    let mut seen: Vec<bool> = names.iter().map(|_| return false).collect();
    for start in finished.iter().rev() {
        let mut members: Vec<usize> = Vec::new();
        let mut work: Vec<usize> = vec![*start];
        while let Some(node) = work.pop() {
            if seen[node] {
                continue;
            }
            seen[node] = true;
            members.push(node);
            for next in &backward[node] {
                if !seen[*next] {
                    work.push(*next);
                }
            }
        }
        let mark = match members.first() {
            Some(found) => *found,
            None => continue,
        };
        if members.len() < 2 {
            continue;
        }
        for member in members {
            if let Some(name) = names.get(member) {
                push_mark(&mut loop_of, name.clone(), mark);
            }
        }
    }
    return loop_of;
}

/// Insert one folder's loop mark,
/// keeping first insertion order.
fn push_mark(
    loop_of: &mut Vec<(String, usize)>,
    name: String,
    mark: usize,
) {
    for (key, value) in loop_of.iter_mut() {
        if *key == name {
            *value = mark;
            return;
        }
    }
    loop_of.push((name, mark));
}

/// Look up one folder's loop mark.
pub fn mark_of(
    loop_of: &[(String, usize)],
    folder: &str,
) -> Option<usize> {
    for (name, mark) in loop_of {
        if name == folder {
            return Some(*mark);
        }
    }
    return None;
}

/// The lines of the uses inside each loop,
/// keyed by the loop's mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// loopLinesOf({ uses, loopOf })
/// ```
pub fn loop_lines_of(
    uses: &[UseLine],
    loop_of: &[(String, usize)],
) -> Vec<(usize, Vec<usize>)> {
    // The lines inside each loop, in first-seen order.
    let mut lines: Vec<(usize, Vec<usize>)> = Vec::new();
    for use_line in uses {
        let from_loop = mark_of(loop_of, &use_line.from);
        let from_loop_mark = match from_loop {
            Some(found) => found,
            None => continue,
        };
        if mark_of(loop_of, &use_line.to) != Some(from_loop_mark) {
            continue;
        }
        let mut found = false;
        for (mark, held) in lines.iter_mut() {
            if *mark == from_loop_mark {
                held.push(use_line.line);
                found = true;
                break;
            }
        }
        if !found {
            lines.push((from_loop_mark, vec![use_line.line]));
        }
    }
    return lines;
}
