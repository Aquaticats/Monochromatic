//! What:
//!     The controls of `placing.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('place', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './placing.ts';
/// ```
use super::*;

/// A graph with a size and nothing else that matters here.
fn graph(
    id: i32,
    width: u8,
    height: u8,
) -> Graph {
    return Graph {
        id,
        name: id.to_string(),
        lines: Vec::new(),
        merged: Vec::new(),
        is_total: false,
        is_stacked: false,
        width,
        height,
        is_hidden: false,
        span: None,
    };
}

/// A page whose twelfth is 100 dots,
/// with gaps of 8.
const PAGE: PageSize = PageSize {
    width: WHOLE_PAGE as f32 * 100.0 - 8.0,
    height: WHOLE_PAGE as f32 * 100.0 - 8.0,
    gap: 8.0,
};

/// A place on the page.
fn at(
    x: f32,
    y: f32,
) -> Spot {
    return Spot {
        x,
        y,
    };
}

/// A graph that does not fit in a row starts the next one,
/// and all of a row are as high as its highest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('rows wrap and are as high as their highest', () => ...);
/// ```
#[test]
fn rows_wrap_and_are_as_high_as_their_highest() {
    let places: Vec<Placed> = place(&[
        graph(0, 7, 1),
        graph(1, 5, 3),
        graph(2, 6, 2),
        graph(3, 7, 1),
    ]);
    let corners: Vec<(u32, u32, u32, u32)> = places
        .iter()
        .map(|placed| return (placed.left, placed.top, placed.width, placed.height))
        .collect();
    assert_eq!(
        corners,
        [(0, 0, 7, 3), (7, 0, 5, 3), (0, 3, 6, 2), (0, 5, 7, 1)]
    );
    assert!(place(&[]).is_empty());
}

/// Twelve graphs of a twelfth and their gaps fill a row exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the gaps come out of the shares', () => ...);
/// ```
#[test]
fn the_gaps_come_out_of_the_shares() {
    let graphs: Vec<Graph> = (0..i32::from(WHOLE_PAGE))
        .map(|id| return graph(id, 1, 1))
        .collect();
    let places: Vec<Placed> = place(&graphs);
    let last: Area = PAGE.area(&places[places.len() - 1]);
    assert_eq!(last.width, 92.0);
    assert_eq!(last.x + last.width, PAGE.gap + PAGE.width);
    let wide: Area = PAGE.area(&place(&[graph(0, WHOLE_PAGE, WHOLE_PAGE)])[0]);
    assert_eq!((wide.width, wide.height), (PAGE.width, PAGE.height));
}

/// A size in dots snaps to the closest twelfth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a size snaps to twelfths', () => ...);
/// ```
#[test]
fn a_size_snaps_to_twelfths() {
    assert_eq!(PAGE.twelfths(92.0, 192.0), (1, 2));
    assert_eq!(PAGE.twelfths(141.0, 143.0), (1, 2));
    assert_eq!(PAGE.twelfths(-50.0, 5_000.0), (1, WHOLE_PAGE));
}

/// Rectangles know what is inside them and what they touch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a rectangle knows what it holds', () => ...);
/// ```
#[test]
fn a_rectangle_knows_what_it_holds() {
    let area: Area = Area::between(at(30.0, 40.0), at(10.0, 20.0));
    assert_eq!(
        (area.x, area.y, area.width, area.height),
        (10.0, 20.0, 20.0, 20.0)
    );
    assert!(area.holds(at(10.0, 20.0)) && !area.holds(at(30.0, 20.0)));
    assert!(area.touches(&Area::between(at(29.0, 39.0), at(50.0, 50.0))));
    assert!(!area.touches(&Area::between(at(30.0, 40.0), at(50.0, 50.0))));
}

/// Graphs land in front of the one under the pointer or behind it,
/// whichever side is closer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('graphs land beside the one under the pointer', () => ...);
/// ```
#[test]
fn graphs_land_beside_the_one_under_the_pointer() {
    let places: Vec<Placed> = place(&[graph(0, 6, 1), graph(1, 6, 1), graph(2, 6, 1)]);
    let before = |spot: Spot| -> Option<Option<i32>> {
        return landing(&places, PAGE, spot).map(|found| return found.before);
    };
    assert_eq!(before(at(20.0, 50.0)), Some(Some(0)));
    assert_eq!(before(at(590.0, 50.0)), Some(Some(1)));
    assert_eq!(before(at(1_190.0, 50.0)), Some(Some(2)));
    // Far to the right in the last row and far below it both mean the end.
    assert_eq!(before(at(1_190.0, 150.0)), Some(None));
    assert_eq!(before(at(1_190.0, 9_000.0)), Some(None));
    assert_eq!(landing(&[], PAGE, at(0.0, 0.0)), None);
    let mark: Area = landing(&places, PAGE, at(590.0, 50.0))
        .expect("a place")
        .mark;
    // The bar stands in the middle of the gap between 600 and 608.
    assert_eq!((mark.x, mark.width, mark.height), (602.0, 4.0, 92.0));
}
