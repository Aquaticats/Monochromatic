//! What:
//!     The controls of `what_the_pointer_does.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('press', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './what_the_pointer_does.ts';
/// ```
use super::*;
/// Pages for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IN_A_ROW, orderOf, pageOf } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    IN_A_ROW,
    order_of,
    page_of,
};

/// No key held down.
const NONE: Held = Held {
    shift: false,
    control: false,
    alt: false,
};

/// Shift held down.
const SHIFT: Held = Held {
    shift: true,
    control: false,
    alt: false,
};

/// Control held down.
const CONTROL: Held = Held {
    shift: false,
    control: true,
    alt: false,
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

/// What:
///     The middle of a graph of a page with graphs of the first size.
///     `IN_A_ROW` of them stand in a row,
///     200 dots apart,
///     and rows are 100 dots apart.
fn middle(number: u32) -> Spot {
    return at(
        104.0 + (number % IN_A_ROW) as f32 * 200.0,
        54.0 + (number / IN_A_ROW) as f32 * 100.0,
    );
}

/// The mark in the lower left corner of a graph in the first row.
fn mark(number: u32) -> Spot {
    return at(16.0 + number as f32 * 200.0, 90.0);
}

/// Presses and lets go at one place.
fn click(
    page: &mut Page,
    spot: Spot,
    held: Held,
) {
    page.press(Button::Left, spot, held);
    page.release(spot);
}

/// Presses,
/// moves and lets go.
fn drag(
    page: &mut Page,
    from: Spot,
    to: Spot,
    held: Held,
) {
    page.press(Button::Left, from, held);
    page.drag(to, held);
    page.release(to);
}

/// Each part of a graph is found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('each part of a graph is found', () => ...);
/// ```
#[test]
fn each_part_of_a_graph_is_found() {
    let page: Page = page_of(2);
    assert_eq!(page.under(at(100.0, 50.0)), Under::Graph(0));
    assert_eq!(page.under(at(12.0, 95.0)), Under::Mark(0));
    assert_eq!(page.under(at(195.0, 95.0)), Under::Corner(0));
    assert_eq!(page.under(at(100.0, 95.0)), Under::Graph(0));
    assert_eq!(page.under(at(204.0, 50.0)), Under::Gap);
    assert_eq!(Under::Gap.graph(), None);
}

/// Whoever only looks at graphs selects none by clicking them.
/// Shift+click still reaches from the one that was clicked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a click on a page without a selection selects nothing', () => ...);
/// ```
#[test]
fn a_click_on_a_page_without_a_selection_selects_nothing() {
    let mut page: Page = page_of(5);
    click(&mut page, middle(1), NONE);
    click(&mut page, middle(2), NONE);
    assert!(page.selected().is_empty());
    assert_eq!(page.current(), Some(2));
    click(&mut page, middle(4), SHIFT);
    assert_eq!(page.selected(), [2, 3, 4]);
    // Now there is a selection, so a click chooses.
    click(&mut page, middle(0), NONE);
    assert_eq!(page.selected(), [0]);
    // Without one it is as at first.
    click(&mut page, at(204.0, 50.0), NONE);
    click(&mut page, middle(1), NONE);
    assert!(page.selected().is_empty());
}

/// Beside a selection a plain click selects one graph,
/// Control adds and takes away,
/// and Shift reaches from the last one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('clicks select as in dolphin', () => ...);
/// ```
#[test]
fn clicks_select_as_in_dolphin() {
    let mut page: Page = page_of(8);
    click(&mut page, mark(1), NONE);
    assert_eq!(page.selected(), [1]);
    click(&mut page, middle(3), CONTROL);
    assert_eq!(page.selected(), [1, 3]);
    click(&mut page, middle(1), CONTROL);
    assert_eq!(page.selected(), [3]);
    // The range starts at the graph clicked last, also when that click took it out.
    click(&mut page, middle(4), SHIFT);
    assert_eq!(page.selected(), [1, 2, 3, 4]);
    // The start stays, so the range can shrink again.
    click(&mut page, middle(2), SHIFT);
    assert_eq!(page.selected(), [1, 2, 3]);
    click(&mut page, middle(5), NONE);
    assert_eq!(page.selected(), [5]);
}

/// A click on one of several selected graphs leaves only that one,
/// but not before the button goes up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a click on a selected graph waits for the button', () => ...);
/// ```
#[test]
fn a_click_on_a_selected_graph_waits_for_the_button() {
    let mut page: Page = page_of(5);
    page.select_all();
    page.press(Button::Left, middle(2), NONE);
    assert_eq!(page.selected().len(), 5);
    page.release(middle(2));
    assert_eq!(page.selected(), [2]);
}

/// The mark adds and takes away without a key,
/// and letting go elsewhere takes that back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the mark adds and takes away', () => ...);
/// ```
#[test]
fn the_mark_adds_and_takes_away() {
    let mut page: Page = page_of(3);
    click(&mut page, mark(0), NONE);
    click(&mut page, mark(2), NONE);
    assert_eq!(page.selected(), [0, 2]);
    click(&mut page, mark(0), NONE);
    assert_eq!(page.selected(), [2]);
    page.press(Button::Left, mark(1), NONE);
    page.release(at(16.0, 20.0));
    assert_eq!(page.selected(), [2]);
}

/// The right button never takes away.
/// On a graph that is not selected it selects only that one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the right button selects for the menu', () => ...);
/// ```
#[test]
fn the_right_button_selects_for_the_menu() {
    let mut page: Page = page_of(5);
    page.press(Button::Right, middle(0), NONE);
    assert_eq!(page.selected(), [0]);
    click(&mut page, middle(1), CONTROL);
    page.press(Button::Right, middle(1), NONE);
    assert_eq!(page.selected(), [0, 1]);
    page.press(Button::Right, middle(3), CONTROL);
    assert_eq!(page.selected(), [0, 1, 3]);
    page.press(Button::Right, middle(3), CONTROL);
    assert_eq!(page.selected(), [0, 1, 3]);
    page.press(Button::Right, middle(4), NONE);
    assert_eq!(page.selected(), [4]);
    assert_eq!(page.doing(), &Doing::Nothing);
    page.press(Button::Right, at(204.0, 50.0), NONE);
    assert!(page.selected().is_empty());
    assert_eq!(page.doing(), &Doing::Nothing);
}

/// While selecting is turned on,
/// a plain click counts as one with Control,
/// and a click between graphs keeps the selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('selecting makes every click add or take away', () => ...);
/// ```
#[test]
fn selecting_makes_every_click_add_or_take_away() {
    let mut page: Page = page_of(5);
    page.switch_selecting();
    click(&mut page, middle(0), NONE);
    click(&mut page, middle(1), NONE);
    click(&mut page, middle(0), NONE);
    click(&mut page, at(204.0, 50.0), NONE);
    assert_eq!(page.selected(), [1]);
}

/// A box selects what it touches.
/// Shift keeps the graphs from before,
/// and Control switches them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a box selects what it touches', () => ...);
/// ```
#[test]
fn a_box_selects_what_it_touches() {
    let mut page: Page = page_of(2 * IN_A_ROW);
    let below: i32 = IN_A_ROW as i32;
    click(&mut page, mark(0), NONE);
    // From the gap behind the first graph into the second row.
    let from: Spot = at(204.0, 50.0);
    drag(&mut page, from, at(420.0, 130.0), NONE);
    assert_eq!(page.selected(), [1, 2, 1 + below, 2 + below]);
    assert_eq!(page.current(), Some(2 + below));
    click(&mut page, middle(0), NONE);
    drag(&mut page, from, at(420.0, 60.0), SHIFT);
    assert_eq!(page.selected(), [0, 1, 2]);
    drag(&mut page, from, at(300.0, 60.0), CONTROL);
    assert_eq!(page.selected(), [0, 2]);
    assert_eq!(page.drawn_box(), None);
}

/// A box that shrinks lets go of what it no longer touches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a box that shrinks lets go', () => ...);
/// ```
#[test]
fn a_box_that_shrinks_lets_go() {
    let mut page: Page = page_of(5);
    page.press(Button::Left, at(204.0, 50.0), NONE);
    page.drag(at(700.0, 60.0), NONE);
    assert_eq!(page.selected(), [1, 2, 3]);
    page.drag(at(300.0, 60.0), NONE);
    assert_eq!(page.selected(), [1]);
    let drawn: Area = page.drawn_box().expect("a box is being drawn");
    assert_eq!((drawn.x, drawn.width), (204.0, 96.0));
    assert!(page.give_up());
    assert!(page.selected().is_empty());
}

/// A graph moves only after the pointer went far enough,
/// and all selected ones go with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('selected graphs move together', () => ...);
/// ```
#[test]
fn selected_graphs_move_together() {
    let mut page: Page = page_of(5);
    drag(&mut page, middle(0), at(108.0, 58.0), NONE);
    assert_eq!(order_of(&page), [0, 1, 2, 3, 4]);
    click(&mut page, mark(0), NONE);
    click(&mut page, middle(1), CONTROL);
    page.press(Button::Left, middle(1), NONE);
    page.drag(at(590.0, 50.0), NONE);
    let mark: Area = page.landing().expect("a place to land").mark;
    assert_eq!(mark.x, 602.0);
    page.release(at(590.0, 50.0));
    assert_eq!(order_of(&page), [2, 0, 1, 3, 4]);
    // They stay selected, so a person sees where they went.
    assert_eq!(page.selected(), [0, 1]);
    page.undo();
    assert_eq!(order_of(&page), [0, 1, 2, 3, 4]);
}

/// A graph can be dragged without selecting it first.
/// It counts as selected while it moves,
/// and stays so only when there was a selection before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('dragging leaves a page without a selection without one', () => ...);
/// ```
#[test]
fn dragging_leaves_a_page_without_a_selection_without_one() {
    let mut page: Page = page_of(5);
    page.press(Button::Left, middle(4), NONE);
    page.drag(at(10.0, 50.0), NONE);
    assert_eq!(page.selected(), [4]);
    page.drag(at(12.0, 50.0), NONE);
    page.release(at(12.0, 50.0));
    assert_eq!(order_of(&page), [4, 0, 1, 2, 3]);
    assert!(page.selected().is_empty());
    click(&mut page, mark(0), NONE);
    drag(&mut page, middle(4), at(10.0, 50.0), NONE);
    assert_eq!(order_of(&page), [3, 4, 0, 1, 2]);
    assert_eq!(page.selected(), [3]);
}

/// A graph taken out with Control and then dragged moves all the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a graph taken out can still be dragged', () => ...);
/// ```
#[test]
fn a_graph_taken_out_can_still_be_dragged() {
    let mut page: Page = page_of(5);
    click(&mut page, mark(0), NONE);
    drag(&mut page, middle(0), at(990.0, 50.0), CONTROL);
    assert_eq!(order_of(&page), [1, 2, 3, 4, 0]);
}

/// The corner resizes all selected graphs in twelfths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the corner resizes all selected graphs', () => ...);
/// ```
#[test]
fn the_corner_resizes_all_selected_graphs() {
    let mut page: Page = page_of(3);
    click(&mut page, mark(0), NONE);
    click(&mut page, middle(1), CONTROL);
    let corner: Spot = at(195.0, 95.0);
    page.press(Button::Left, corner, NONE);
    page.drag(at(410.0, 290.0), NONE);
    let outline: Area = page.new_outline().expect("an outline");
    assert_eq!(
        (outline.x, outline.y, outline.width, outline.height),
        (8.0, 8.0, 392.0, 292.0)
    );
    page.release(at(410.0, 290.0));
    let sizes: Vec<(u8, u8)> = page
        .arrangement()
        .graphs
        .iter()
        .map(|graph| return (graph.width, graph.height))
        .collect();
    assert_eq!(sizes, [(4, 3), (4, 3), (2, 1)]);
}

/// A click on the corner without moving changes no size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a click on the corner changes nothing', () => ...);
/// ```
#[test]
fn a_click_on_the_corner_changes_nothing() {
    let mut page: Page = page_of(3);
    click(&mut page, at(195.0, 95.0), NONE);
    assert!(!page.can_undo());
    assert!(page.selected().is_empty());
    assert_eq!(page.new_outline(), None);
}

/// The corner resizes a graph that is not selected,
/// and leaves it so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the corner needs no selection', () => ...);
/// ```
#[test]
fn the_corner_needs_no_selection() {
    let mut page: Page = page_of(3);
    drag(&mut page, at(195.0, 95.0), at(410.0, 290.0), NONE);
    let graph = page.arrangement().graph(0).expect("the first graph");
    assert_eq!((graph.width, graph.height), (4, 3));
    assert!(page.selected().is_empty());
}

/// Escape ends a drag and leaves everything where it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a drag can be given up', () => ...);
/// ```
#[test]
fn a_drag_can_be_given_up() {
    let mut page: Page = page_of(3);
    assert!(!page.give_up());
    page.press(Button::Left, middle(0), NONE);
    page.drag(at(590.0, 50.0), NONE);
    assert!(page.give_up());
    assert!(page.selected().is_empty());
    page.release(at(590.0, 50.0));
    assert_eq!(order_of(&page), [0, 1, 2]);
    assert!(!page.can_undo());
}
