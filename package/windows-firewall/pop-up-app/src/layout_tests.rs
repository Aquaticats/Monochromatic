//! What:
//!     Tests for choice list height capping and list window placement.
//! Why:
//!     The lists must sit above their buttons at ordinary scaling and stay on screen at high scaling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('layout', () => { ... });
//! ```

/// Import the action button names returned by the hit test.
/// What:
///     `crate::click_guard::ActionButton` names Allow and Block,
///     the two values the hit-test assertions compare against.
/// Why:
///     The hit test maps a physical pointer point to one of the two buttons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ActionButton } from './click_guard';
/// ```
use crate::click_guard::ActionButton;
/// Import the geometry helpers under test.
/// What:
///     `crate::layout` holds `list_height_logical`,
/// `list_position`,
/// `ListAnchor` and `PixelRect` from this crate.
/// Why:
///     Tests work with physical screen rectangles and logical list sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ListAnchor, PixelRect, list_height_logical, list_position } from './layout';
/// ```
use crate::layout::{
    ListAnchor,
    PixelRect,
    action_button_at,
    list_height_logical,
    list_position,
};

/// What:
///     `fn screen` builds the primary work area of a 1024 by 768 screen above a 48-pixel taskbar.
/// Why:
///     Several placement tests share one realistic screen rectangle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function screen(): PixelRect
/// ```
fn screen() -> PixelRect {
    // What: Return the physical work area below which the taskbar sits.
    // Why: The pop-up is placed relative to this rectangle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { left: 0, top: 0, right: 1024, bottom: 720 };
    // ```
    return PixelRect {
        left: 0,
        top: 0,
        right: 1024,
        bottom: 720,
    };
}

/// What:
///     Checks that an uncapped list takes one row height per item plus the border.
/// Why:
///     Both lists must show all their rows at ordinary scaling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('natural list height', () => { ... });
/// ```
#[test]
fn natural_list_height_fits_every_row() {
    // What: Check the scope list's three rows and the time list's eight rows.
    // Why: The border adds two logical pixels to each list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(listHeightLogical(3, 700)).toBe(146);
    // ```
    assert_eq!(list_height_logical(3, 700), 146);
    assert_eq!(list_height_logical(8, 700), 386);
}

/// What:
///     Checks that a short work area caps the list height while keeping one row.
/// Why:
///     At two hundred percent scaling on a short screen the list must scroll rather than run off screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('capped list height', () => { ... });
/// ```
#[test]
fn list_height_is_capped_for_short_screens() {
    // What: Ask for the eight-row list under three different maximum heights.
    // Why: Covers a moderate cap, an exactly-minimal cap and a too-small cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(listHeightLogical(8, 240)).toBe(240);
    // ```
    assert_eq!(list_height_logical(8, 240), 240);
    assert_eq!(list_height_logical(8, 50), 50);
    assert_eq!(list_height_logical(8, 10), 50);
}

/// What:
///     Checks that the list opens above its button when there is room.
/// Why:
///     The time list sits low on the screen and has the most room above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('prefers above', () => { ... });
/// ```
#[test]
fn list_prefers_the_place_above_its_button() {
    // What: Place a 386-pixel list above a button whose top is at 586.
    // Why: With a four-pixel gap the list top is 586 - 4 - 386 = 196.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anchor = { left: 712, top: 586, bottom: 634 };
    // ```
    let anchor = ListAnchor {
        left: 712,
        top: 586,
        bottom: 634,
    };
    // What: Ask for the list position on the shared screen rectangle.
    // Why: The result must be above the anchor with the gap applied.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(listPosition(anchor, 194, 386, screen(), 4, 12)).toEqual({ x: 712, y: 196 });
    // ```
    assert_eq!(list_position(anchor, 194, 386, screen(), 4, 12), (712, 196));
}

/// What:
///     Checks that the list opens below the button when the space above is too small for it.
/// Why:
///     A list near the top of the screen must still be fully visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('falls below', () => { ... });
/// ```
#[test]
fn list_falls_below_when_the_top_has_no_room() {
    // What: Place a 146-pixel list below an anchor near the top edge.
    // Why: Above would start at -58, which crosses the top margin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anchor = { left: 16, top: 60, bottom: 108 };
    // ```
    let anchor = ListAnchor {
        left: 16,
        top: 60,
        bottom: 108,
    };
    // What: Ask for the position and check the below fallback.
    // Why: The list top becomes 108 + 4 = 112.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(listPosition(anchor, 206, 146, screen(), 4, 12)).toEqual({ x: 16, y: 112 });
    // ```
    assert_eq!(list_position(anchor, 206, 146, screen(), 4, 12), (16, 112));
}

/// What:
///     Checks horizontal clamping against both screen edges.
/// Why:
///     A choice near the right edge must not push its list off screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('horizontal clamping', () => { ... });
/// ```
#[test]
fn list_is_clamped_inside_the_side_margins() {
    // What: Place a wide list anchored near the right edge.
    // Why: The right margin forces the list left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rightAnchor = { left: 900, top: 500, bottom: 548 };
    // ```
    let right_anchor = ListAnchor {
        left: 900,
        top: 500,
        bottom: 548,
    };
    // What: Ask for the clamped position.
    // Why: x becomes 1024 - 12 - 206 = 806.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(listPosition(rightAnchor, 206, 146, screen(), 4, 12).x).toBe(806);
    // ```
    assert_eq!(
        list_position(right_anchor, 206, 146, screen(), 4, 12).0,
        806
    );
    // What: Place a list anchored left of the left margin.
    // Why: The left margin pushes it right.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leftAnchor = { left: -50, top: 500, bottom: 548 };
    // ```
    let left_anchor = ListAnchor {
        left: -50,
        top: 500,
        bottom: 548,
    };
    // What: Ask for the clamped position.
    // Why: x becomes the left margin of 12.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(listPosition(leftAnchor, 206, 146, screen(), 4, 12).x).toBe(12);
    // ```
    assert_eq!(list_position(left_anchor, 206, 146, screen(), 4, 12).0, 12);
}

/// What:
///     Checks the last-resort vertical clamp when neither above nor below fits.
/// Why:
///     At high scaling the time list is taller than the free space on either side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('vertical clamp', () => { ... });
/// ```
#[test]
fn list_is_clamped_vertically_when_both_sides_are_short() {
    // What: Place a 700-pixel list in the middle of a 720-pixel work area.
    // Why: Neither above nor below fits, so it clamps to the top margin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anchor = { left: 100, top: 400, bottom: 448 };
    // ```
    let anchor = ListAnchor {
        left: 100,
        top: 400,
        bottom: 448,
    };
    // What: Ask for the position and check the clamped top.
    // Why: The bottom clamp gives 720 - 12 - 700 = 8, then the top margin raises
    //      it to 12.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(listPosition(anchor, 194, 700, screen(), 4, 12).1).toBe(12);
    // ```
    assert_eq!(list_position(anchor, 194, 700, screen(), 4, 12).1, 12);
}

/// What:
///     Checks the rectangle width and height helpers used by placement.
/// Why:
///     A swap of edges would misplace the window without failing elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('rect size', () => { ... });
/// ```
#[test]
fn rectangle_reports_width_and_height() {
    // What: Compute width and height of the shared work area.
    // Why: The screen is 1024 pixels wide and 720 pixels tall.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(screen().width()).toBe(1024);
    // ```
    let work = screen();
    assert_eq!(work.width(), 1024);
    assert_eq!(work.height(), 720);
}

/// What:
///     Checks that a physical pointer point maps to the action button under it at 100 and 150 percent scaling.
/// Why:
///     Pointer reconciliation must find the same two buttons the markup paints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('action button hit test', () => { ... });
/// ```
#[test]
fn action_button_hit_test_follows_the_painted_buttons() {
    // What: Build the main window rectangle measured in the trial at 100 percent.
    // Why: The action buttons sit inside this physical rectangle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const main = { left: 572, top: 420, right: 1012, bottom: 708 };
    // ```
    let main = PixelRect {
        left: 572,
        top: 420,
        right: 1012,
        bottom: 708,
    };
    // What: Check points inside each button, between them and above them.
    // Why: The hit test must follow the 16..146 and 154..316 logical spans at row 224.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(actionButtonAt(610, 660, main)).toBe('allow');
    // ```
    assert_eq!(action_button_at(610, 660, main), Some(ActionButton::Allow));
    assert_eq!(action_button_at(760, 660, main), Some(ActionButton::Block));
    assert_eq!(action_button_at(720, 660, main), None);
    assert_eq!(action_button_at(610, 640, main), None);
    // What: Build a 150 percent scaled main window rectangle.
    // Why: Scaling must divide physical offsets before comparing logical button bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scaled = { left: 100, top: 50, right: 760, bottom: 482 };
    // ```
    let scaled = PixelRect {
        left: 100,
        top: 50,
        right: 760,
        bottom: 482,
    };
    // What: Check scaled points inside Allow and Block and just above the row.
    // Why: The hit test must work at 150 percent scaling too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(actionButtonAt(150, 396, scaled)).toBe('allow');
    // ```
    assert_eq!(
        action_button_at(150, 396, scaled),
        Some(ActionButton::Allow)
    );
    assert_eq!(
        action_button_at(341, 396, scaled),
        Some(ActionButton::Block)
    );
    assert_eq!(action_button_at(150, 385, scaled), None);
}
