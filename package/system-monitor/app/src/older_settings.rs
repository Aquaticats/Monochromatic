//! What:
//!     Opens layouts that test build 3 of 2026-12-25 saved.
//! Why:
//!     That build replaced the two lines of a thread by a third one,
//!     `thread/1/in-use`,
//!     when threads were merged.
//!     Lines are never replaced now,
//!     and the same picture is the total of the two.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const withTotalsAsTheyAreNow = (graph: Graph): Graph => ...;
//! ```

/// One graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FIRST_HEIGHT, FIRST_WIDTH, type Graph } from './arrangement.ts';
/// ```
use crate::arrangement::{
    FIRST_HEIGHT,
    FIRST_WIDTH,
    Graph,
};

/// How the keys of those lines end.
const OLD_SUM: &str = "/in-use";

/// The keys of the two lines behind an old sum,
/// or `None` for any other line.
fn lines_behind(key: &str) -> Option<Vec<String>> {
    // `strip_suffix` cuts an ending off and gives `None` when the text ends otherwise.
    let owner: &str = key.strip_suffix(OLD_SUM)?;
    return Some(vec![format!("{owner}/user"), format!("{owner}/system")]);
}

/// What:
///     The keys that stand for this one now:
///     two for an old sum,
///     and the key itself for any other line.
/// Why:
///     The remarks beside a graph in the file stay with it
///     when its old sums are written as the lines behind them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keysNow = (key: string): string[] => ...;
/// ```
pub fn keys_now(key: &str) -> Vec<String> {
    if let Some(lines) = lines_behind(key) {
        return lines;
    }
    return vec![key.to_string()];
}

/// What:
///     A graph that shows the same as before,
///     with each old sum as the total of a merged graph.
///     A graph without such sums stays what it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withTotalsAsTheyAreNow = (graph: Graph): Graph => ...;
/// ```
pub fn with_totals_as_they_are_now(graph: Graph) -> Graph {
    let mut parts: Vec<Graph> = Vec::new();
    let mut has_old_sums: bool = false;
    // `zip` with an endless count numbers the parts, as reading a file does.
    for (id, key) in (0..).zip(&graph.lines) {
        let is_old_sum: bool = lines_behind(key).is_some();
        has_old_sums |= is_old_sum;
        parts.push(Graph {
            id,
            is_total: is_old_sum,
            is_stacked: is_old_sum,
            lines: keys_now(key),
            merged: Vec::new(),
            width: FIRST_WIDTH,
            height: FIRST_HEIGHT,
            is_hidden: false,
            span: None,
        });
    }
    if !has_old_sums {
        return graph;
    }
    if let [only] = &mut parts[..] {
        return Graph {
            lines: std::mem::take(&mut only.lines),
            is_total: true,
            ..graph
        };
    }
    return Graph {
        lines: Vec::new(),
        merged: parts,
        ..graph
    };
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "older_settings_tests.rs"]
mod tests;
