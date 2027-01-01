//! What:
//!     The controls of `duplicating.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('duplicate', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './duplicating.ts';
/// ```
use super::*;
/// Graphs for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { graph, merged } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    graph,
    merged,
};

/// These graphs,
/// named from 0 on.
fn arranged(graphs: Vec<Graph>) -> Arrangement {
    let mut arrangement: Arrangement = Arrangement::default();
    for one in graphs {
        let id: i32 = arrangement.new_id();
        arrangement.graphs.push(Graph {
            id,
            ..one
        });
    }
    return arrangement;
}

/// The names of the graphs in their order,
/// and whether each is hidden.
fn names(arrangement: &Arrangement) -> Vec<(i32, bool)> {
    return arrangement
        .graphs
        .iter()
        .map(|one| return (one.id, one.is_hidden))
        .collect();
}

/// Each copy stands right behind its original and has everything that was set for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a copy stands behind its original', () => ...);
/// ```
#[test]
fn a_copy_stands_behind_its_original_with_everything_that_was_set() {
    let first: Graph = Graph {
        width: 7,
        height: 3,
        is_total: true,
        is_stacked: true,
        span: Some(60),
        ..merged(0, vec![graph(0, &["a"]), graph(1, &["b"])])
    };
    let mut arrangement: Arrangement = arranged(vec![first, graph(0, &["c"]), graph(0, &["d"])]);
    // Without readings, every name is taken as it is written.
    let nothing: KnownLines = KnownLines::default();
    assert_eq!(duplicate(&mut arrangement, &[2, 0], &nothing), [3, 4]);
    let order: Vec<i32> = names(&arrangement).iter().map(|one| return one.0).collect();
    assert_eq!(order, [0, 3, 1, 2, 4]);
    let copy: Graph = arrangement.graphs[1].clone();
    let mut names: Vec<&str> = vec![&copy.name];
    for part in &copy.merged {
        names.push(&part.name);
    }
    assert_eq!(names, ["merged/1", "a#2", "b#2"]);
    let mut with_the_same_names: Graph = Graph {
        id: 0,
        name: arrangement.graphs[0].name.clone(),
        ..copy.clone()
    };
    for (part, original) in with_the_same_names
        .merged
        .iter_mut()
        .zip(&arrangement.graphs[0].merged)
    {
        part.name = original.name.clone();
    }
    assert_eq!(with_the_same_names, arrangement.graphs[0]);
    assert!(duplicate(&mut arrangement, &[], &nothing).is_empty());
    assert_eq!(arrangement.graphs.len(), 5);
}

/// A copy is gone when it is put away,
/// and the last graph with its lines is only hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no line is lost and no copy piles up', () => ...);
/// ```
#[test]
fn no_line_is_lost_and_no_copy_piles_up() {
    let mut arrangement: Arrangement = arranged(vec![
        graph(0, &["a", "b"]),
        graph(0, &["c"]),
        // The order of the lines does not matter, and neither does how they came together.
        merged(0, vec![graph(0, &["b"]), graph(1, &["a"])]),
        graph(0, &["a"]),
    ]);
    let nothing: KnownLines = KnownLines::default();
    // A graph with some of the lines is no copy.
    assert!(spare(&arrangement, &[1, 3], &nothing).is_empty());
    assert_eq!(spare(&arrangement, &[0], &nothing), [0]);
    // Of two that go together, one stays.
    assert_eq!(spare(&arrangement, &[0, 2], &nothing), [0]);
    put_away(&mut arrangement, &[0, 1, 2], &nothing);
    assert_eq!(names(&arrangement), [(1, true), (2, true), (3, false)]);
    // A hidden graph with the same lines is enough.
    duplicate(&mut arrangement, &[1], &nothing);
    put_away(&mut arrangement, &[4], &nothing);
    assert_eq!(names(&arrangement), [(1, true), (2, true), (3, false)]);
}
