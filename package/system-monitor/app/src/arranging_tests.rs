//! What:
//!     The controls of `arranging.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('resize', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './arranging.ts';
/// ```
use super::*;
/// A page for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { change, orderOf, pageOf } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    change,
    order_of,
    page_of,
};
/// The page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Page } from './page.ts';
/// ```
use crate::page::Page;

/// The arrangement of a page with five graphs.
fn five() -> Arrangement {
    return page_of(5).arrangement().clone();
}

/// The names of the graphs in their order.
fn names(arrangement: &Arrangement) -> Vec<i32> {
    return arrangement
        .graphs
        .iter()
        .map(|graph| return graph.id)
        .collect();
}

/// Every change reaches the graphs it names,
/// and no others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a change reaches the graphs it names', () => ...);
/// ```
#[test]
fn a_change_reaches_the_graphs_it_names() {
    let mut arrangement: Arrangement = five();
    resize(&mut arrangement, &[1, 3], Some(4), None);
    hide(&mut arrangement, &[1], true);
    set_span(&mut arrangement, &[3], Some(60));
    stack(&mut arrangement, &[3], true);
    let facts: Vec<(u8, u8, bool, Option<u32>, bool)> = arrangement
        .graphs
        .iter()
        .map(|graph| {
            return (
                graph.width,
                graph.height,
                graph.is_hidden,
                graph.span,
                graph.is_stacked,
            );
        })
        .collect();
    let first: (u8, u8, bool, Option<u32>, bool) = (2, 1, false, None, false);
    assert_eq!(
        facts,
        [
            first,
            (4, 1, true, None, false),
            first,
            (4, 1, false, Some(60), true),
            first
        ]
    );
}

/// A graph is never smaller than a twelfth of the page and never larger than all of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a size stays on the page', () => ...);
/// ```
#[test]
fn a_size_stays_on_the_page() {
    let mut arrangement: Arrangement = five();
    resize(&mut arrangement, &[0], Some(0), Some(200));
    assert_eq!(
        (arrangement.graphs[0].width, arrangement.graphs[0].height),
        (1, WHOLE_PAGE)
    );
}

/// Several graphs move together and keep their order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('graphs move in front of another one', () => ...);
/// ```
#[test]
fn graphs_move_in_front_of_another_one() {
    for (ids, before, order) in [
        (vec![3, 1], Some(0), [1, 3, 0, 2, 4]),
        (vec![0, 1], None, [2, 3, 4, 0, 1]),
        // In front of itself means in front of the next one that stays.
        (vec![1, 2], Some(1), [0, 1, 2, 3, 4]),
        (vec![0], Some(2), [1, 0, 2, 3, 4]),
        (vec![4], Some(4), [0, 1, 2, 3, 4]),
    ] {
        let mut arrangement: Arrangement = five();
        move_to(&mut arrangement, &ids, before);
        assert_eq!(names(&arrangement), order, "{ids:?} before {before:?}");
    }
}

/// A hidden graph leaves no hole on the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a hidden graph leaves no hole', () => ...);
/// ```
#[test]
fn a_hidden_graph_leaves_no_hole() {
    let mut page: Page = page_of(3);
    change(&mut page, |arrangement| hide(arrangement, &[1], true));
    assert_eq!(order_of(&page), [0, 2]);
    assert_eq!(page.places()[1].left, 2);
}
