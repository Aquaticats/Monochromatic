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

/// A page whose tenth is 100 dots,
/// with gaps of 8.
const PAGE: PageSize = PageSize {
    width: 992.0,
    height: 992.0,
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
        graph(0, 6, 1),
        graph(1, 4, 3),
        graph(2, 5, 2),
        graph(3, 6, 1),
    ]);
    let corners: Vec<(u32, u32, u32, u32)> = places
        .iter()
        .map(|placed| return (placed.left, placed.top, placed.width, placed.height))
        .collect();
    assert_eq!(
        corners,
        [(0, 0, 6, 3), (6, 0, 4, 3), (0, 3, 5, 2), (0, 5, 6, 1)]
    );
    assert!(place(&[]).is_empty());
}

/// Ten graphs of a tenth and their gaps fill a row exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the gaps come out of the shares', () => ...);
/// ```
#[test]
fn the_gaps_come_out_of_the_shares() {
    let graphs: Vec<Graph> = (0..10).map(|id| return graph(id, 1, 1)).collect();
    let places: Vec<Placed> = place(&graphs);
    let last: Area = PAGE.area(&places[9]);
    assert_eq!((last.x, last.width), (908.0, 92.0));
    assert_eq!(last.x + last.width, PAGE.gap + PAGE.width);
    let wide: Area = PAGE.area(&place(&[graph(0, 10, 10)])[0]);
    assert_eq!((wide.width, wide.height), (992.0, 992.0));
}

/// A size in dots snaps to the closest tenth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a size snaps to tenths', () => ...);
/// ```
#[test]
fn a_size_snaps_to_tenths() {
    assert_eq!(PAGE.tenths(92.0, 192.0), (1, 2));
    assert_eq!(PAGE.tenths(141.0, 143.0), (1, 2));
    assert_eq!(PAGE.tenths(-50.0, 5_000.0), (1, 10));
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
    let places: Vec<Placed> = place(&[graph(0, 5, 1), graph(1, 5, 1), graph(2, 5, 1)]);
    let before = |spot: Spot| -> Option<Option<i32>> {
        return landing(&places, PAGE, spot).map(|found| return found.before);
    };
    assert_eq!(before(at(20.0, 50.0)), Some(Some(0)));
    assert_eq!(before(at(490.0, 50.0)), Some(Some(1)));
    assert_eq!(before(at(990.0, 50.0)), Some(Some(2)));
    // Far to the right in the last row and far below it both mean the end.
    assert_eq!(before(at(990.0, 150.0)), Some(None));
    assert_eq!(before(at(990.0, 9_000.0)), Some(None));
    assert_eq!(landing(&[], PAGE, at(0.0, 0.0)), None);
    let mark: Area = landing(&places, PAGE, at(490.0, 50.0))
        .expect("a place")
        .mark;
    // The bar stands in the middle of the gap between 500 and 508.
    assert_eq!((mark.x, mark.width, mark.height), (502.0, 4.0, 92.0));
}
