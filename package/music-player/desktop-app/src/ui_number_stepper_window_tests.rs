//! Window tests of the shared `NumberStepper` component:
//! the number and its unit are centred in the cell with even side space,
//! for a text size and for a six-digit memory value with its MB unit,
//! and the step and button descriptions the caller gives reach assistive technology.
//! What:
//! the tests build the component alone on the testing backend and read its element boxes and accessible properties.
//! Why:
//! the memory setting (D144) reuses this component with a larger cell,
//! a six-digit number and its own step and button descriptions,
//! and the centring must hold for any caller's width.

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
use slint::ComponentHandle;

use crate::NumberStepperWindow;
use crate::Theme;
use crate::ui_render_support::{
    Frame,
    Rendered,
    box_of as rendered_box_of,
};
use crate::ui_test_support::{
    chord,
    init_platform,
    settle,
    tap,
};
// What:     `use` brings the shortcut helpers of the window tests.
// Why:      The keys pressed come from the binding table of the running map.
//
// In TS you'd write (pseudocode):
// ```ts
// import { press } from "./uiTestShortcuts";
// ```
use crate::ui_test_shortcuts::press;
// What:     `use` brings in the action names of the binding table.
// Why:      The test names what it does, and the table says which keys that is on each system.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ShortcutAction } from "./keymap";
// ```
use music_player::keymap::ShortcutAction;

/// What:
/// the width of the number cell the memory setting gives the stepper for six digits and `MB`.
/// Why:
/// `500000 MB` is the longest value the memory setting shows,
/// and the caller passes the cell width for it.
const MEMORY_CELL_WIDTH: f32 = 104.0;

/// What:
/// the width of the number cell the Text size page gives the stepper.
/// Why:
/// two digits with `px` must centre in the same 60 px cell the page uses.
const TEXT_SIZE_CELL_WIDTH: f32 = 60.0;

/// What:
/// the least room between the number with its unit and the outline of the cell.
/// Why:
/// large text fills the cell,
/// and without this room the digits touch the outline.
const NUMBER_SIDE_SPACE: f32 = 8.0;

/// What:
/// the memory number the test shows:
/// six digits,
/// as the memory setting will.
/// Why:
/// the pair must centre with six digits and the wider `MB` unit.
const SIX_DIGIT_MEGABYTES: i32 = 500_000;

/// What:
/// the step the memory setting reports to assistive technology,
/// one power of two in megabytes above the default.
/// Why:
/// the step is the caller's property,
/// not the fixed 1 the text sizes use.
const MEMORY_STEP: i32 = 128;

/// What:
/// `box_of` gives an element's window position and size as `(x, y, width, height)`.
/// Why:
/// the centring checks compare the space on each side of the number and unit pair.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `element_with_id` gives the one element with qualified id `id`.
/// Why:
/// every test reads a named part of the stepper.
fn element_with_id(
    stepper: &NumberStepperWindow,
    id: &str,
) -> ElementHandle {
    return ElementHandle::find_by_element_id(stepper, id)
        .next()
        .unwrap_or_else(|| panic!("the stepper has no element {id:?}"));
}

/// What:
/// `memory_stepper` builds the stepper the memory setting will use.
/// Why:
/// the component must hold six digits and `MB` inside the caller's width,
/// with the caller's step and spoken button descriptions.
fn memory_stepper() -> NumberStepperWindow {
    init_platform();
    let stepper =
        NumberStepperWindow::new().expect("the stepper window builds on the testing backend");
    stepper.set_label("Memory".into());
    stepper.set_unit("MB".into());
    stepper.set_spoken_unit("megabytes".into());
    stepper.set_value(SIX_DIGIT_MEGABYTES);
    stepper.set_minimum(1);
    stepper.set_maximum(SIX_DIGIT_MEGABYTES * 2);
    stepper.set_number_width(MEMORY_CELL_WIDTH);
    stepper.set_step(MEMORY_STEP);
    stepper.set_decrease_description("Smaller, to 262144 megabytes".into());
    stepper.set_increase_description("Larger, to 524288 megabytes".into());
    stepper
        .window()
        .set_size(slint::LogicalSize::new(200.0, 200.0));
    stepper
        .show()
        .expect("the stepper shows on the testing backend");
    settle();
    return stepper;
}

/// What:
/// `text_size_stepper` builds the stepper with the Text size page's width and no caller button descriptions.
/// Why:
/// the page's two-digit value must centre in its 60 px cell,
/// and an empty description keeps the page's "Smaller Track titles" wording.
fn text_size_stepper() -> NumberStepperWindow {
    init_platform();
    let stepper =
        NumberStepperWindow::new().expect("the stepper window builds on the testing backend");
    stepper.set_label("Track titles".into());
    stepper.set_unit("sp".into());
    stepper.set_spoken_unit("sp".into());
    stepper.set_value(14);
    stepper.set_minimum(10);
    stepper.set_maximum(32);
    stepper.set_number_width(TEXT_SIZE_CELL_WIDTH);
    stepper
        .window()
        .set_size(slint::LogicalSize::new(200.0, 48.0));
    stepper
        .show()
        .expect("the stepper shows on the testing backend");
    settle();
    return stepper;
}

/// What:
/// `assert_pair_centred` checks the number and unit sit centred in the cell with even space on both sides.
/// Why:
/// the unit used to sit flush against the right edge;
/// the pair must hold even side space at rest and while typing.
fn assert_pair_centred(
    stepper: &NumberStepperWindow,
    value_id: &str,
) {
    let cell = box_of(&element_with_id(stepper, "NumberStepper::number-cell"));
    let value = box_of(&element_with_id(stepper, value_id));
    let unit = box_of(&element_with_id(stepper, "NumberStepper::unit-text"));
    let left_space = value.0 - cell.0;
    let right_space = cell.0 + cell.2 - (unit.0 + unit.2);
    assert!(
        left_space > 0.0 && right_space > 0.0,
        "the pair has space on both sides: left {left_space}, right {right_space}, value {value:?}, unit {unit:?}, cell {cell:?}"
    );
    assert!(
        (left_space - right_space).abs() < 0.6,
        "the pair is centred: left {left_space}, right {right_space}, value {value:?}, unit {unit:?}, cell {cell:?}"
    );
    assert!(
        value.0 + value.2 <= unit.0 + 0.01,
        "the number ends before the unit starts: value {value:?}, unit {unit:?}"
    );
    assert!(
        unit.0 + unit.2 <= cell.0 + cell.2 + 0.01,
        "the unit ends inside the cell: unit {unit:?}, cell {cell:?}"
    );
}

/// What:
/// `the_six_digit_memory_number_and_its_unit_centre_in_the_callers_width` checks `500000 MB` in the memory page's cell.
/// Why:
/// D144 will show whole megabytes and the caller gives the width;
/// this proves six digits with `MB` centre at rest and keep their place while typing.
#[test]
fn the_six_digit_memory_number_and_its_unit_centre_in_the_callers_width() {
    let stepper = memory_stepper();
    let cell = box_of(&element_with_id(&stepper, "NumberStepper::number-cell"));
    assert_eq!(
        cell.2, MEMORY_CELL_WIDTH,
        "the caller's width is the cell width"
    );
    assert_pair_centred(&stepper, "NumberStepper::value-text");

    let number = ElementHandle::find_by_accessible_label(&stepper, "Memory, 500000 megabytes")
        .next()
        .expect("the number is labelled with the setting and spoken value");
    number.invoke_accessible_default_action();
    settle();
    assert_pair_centred(&stepper, "NumberStepper::field");
}

/// What:
/// `the_text_size_number_and_unit_centre_in_the_page_cell` checks the 14 px value in its 60 px cell.
/// Why:
/// the page's two-digit values must centre the pair instead of pushing the unit to the right edge.
#[test]
fn the_text_size_number_and_unit_centre_in_the_page_cell() {
    let stepper = text_size_stepper();
    let cell = box_of(&element_with_id(&stepper, "NumberStepper::number-cell"));
    assert_eq!(
        cell.2, TEXT_SIZE_CELL_WIDTH,
        "the page's width is the cell width"
    );
    assert_pair_centred(&stepper, "NumberStepper::value-text");
}

/// What:
/// `channel_of` gives a theme role as `[red, green, blue]`.
/// Why:
/// the pixel test compares the drawn outline and fill with the roles the window reads.
fn channel_of(color: slint::Color) -> [u8; 3] {
    return [color.red(), color.green(), color.blue()];
}

/// What:
/// `assert_pixel_is` checks one drawn pixel equals `wanted`.
/// Why:
/// a failure names the place and both colors.
fn assert_pixel_is(
    frame: &Frame,
    x: usize,
    y: usize,
    wanted: [u8; 3],
    what: &str,
) {
    let drawn = frame.at(x, y);
    assert_eq!(drawn, wanted, "{what} at ({x}, {y}) is {drawn:?}");
}

/// What:
/// `the_number_cell_outlines_at_rest_and_changes_while_typing_in_both_schemes` checks the cell's rest and typing looks.
/// Why:
/// a number that can be typed must read as an input at rest in light and dark,
/// and while typing it must differ from rest by more than the focus ring;
/// focus alone still draws only the D117 ring.
#[test]
fn the_number_cell_outlines_at_rest_and_changes_while_typing_in_both_schemes() {
    let rendered = Rendered::new(443, 900);
    press(&rendered.app, ShortcutAction::Settings);
    rendered.wait(300);
    tap(&rendered.app, "End");
    // End lands on Licenses; Up reaches the Permissions row, the Memory row, then the Text size row.
    tap(&rendered.app, "Up");
    tap(&rendered.app, "Up");
    tap(&rendered.app, "Up");
    tap(&rendered.app, "Enter");
    rendered.wait(400);
    assert_eq!(
        rendered.app.get_route(),
        5,
        "Enter opened the Text size page"
    );
    // Tab moves the ring to the plus button, so the cell is at rest with no ring around it.
    tap(&rendered.app, "Tab");
    rendered.wait(50);
    let cell = ElementHandle::find_by_element_id(&rendered.app, "NumberStepper::number-cell")
        .next()
        .expect("the first number cell");
    let (left, top, width, height) = rendered_box_of(&cell);
    let border_x = left.round() as usize;
    let border_y = (top + (height / 2.0)).round() as usize;
    let mid_x = (left + (width / 2.0)).round() as usize;
    let inside_y = top.round() as usize + 4;
    for dark in [false, true] {
        rendered.set_dark(dark);
        rendered.wait(50);
        let theme = rendered.app.global::<Theme>();
        let outline = channel_of(theme.get_outline());
        let canvas = channel_of(theme.get_canvas());
        let primary = channel_of(theme.get_primary());
        let surface_high = channel_of(theme.get_surface_high());
        let rest = rendered.frame();
        assert_pixel_is(
            &rest,
            border_x,
            border_y,
            outline,
            "the rest outline in the unselected-control role",
        );
        assert_pixel_is(
            &rest,
            mid_x,
            inside_y,
            canvas,
            "the rest cell fill over the canvas",
        );

        chord(&rendered.app, &["Shift"], "Tab");
        rendered.wait(150);
        let typing = rendered.frame();
        assert_pixel_is(
            &typing,
            border_x,
            border_y,
            primary,
            "the typing accent outline",
        );
        assert_pixel_is(
            &typing,
            mid_x,
            inside_y,
            surface_high,
            "the typing cell fill",
        );
        tap(&rendered.app, "Escape");
        tap(&rendered.app, "Tab");
        rendered.wait(50);
    }
}

/// What:
/// `the_stepper_grows_with_its_text_and_each_button_stays_at_least_48_by_48` checks growth and target size over text
/// scales.
/// Why:
/// the buttons used to be a typed 48 px high while the cell grew with its line,
/// so the targets no longer grew with the row as D214 asks.
#[test]
fn the_stepper_grows_with_its_text_and_each_button_stays_at_least_48_by_48() {
    let stepper = memory_stepper();
    crate::ui_text_scale::set_text_scale_on(&stepper, 1.0);
    settle();
    let cell_at_one = box_of(&element_with_id(&stepper, "NumberStepper::number-cell"));
    let button_boxes = || -> Vec<(f32, f32, f32, f32)> {
        return ElementHandle::find_by_element_id(&stepper, "NumberStepButton::stop")
            .map(|button| return box_of(&button))
            .collect();
    };
    let buttons_at_one = button_boxes();
    assert_eq!(
        buttons_at_one.len(),
        2,
        "the stepper has two button targets"
    );
    for (_x, _y, width, height) in &buttons_at_one {
        assert!(
            *width >= 48.0 && *height >= 48.0,
            "a button at 100 percent is {width} by {height}"
        );
    }
    assert_eq!(cell_at_one.3, 48.0, "the cell is 48 px tall at 100 percent");

    crate::ui_text_scale::set_text_scale_on(&stepper, 2.0);
    settle();
    let cell_at_two = box_of(&element_with_id(&stepper, "NumberStepper::number-cell"));
    assert!(
        cell_at_two.2 > cell_at_one.2 + 1.0,
        "the six-digit number and MB outgrow the caller's cell at 200 percent: {cell_at_one:?} then {cell_at_two:?}"
    );
    let number_at_two = box_of(&element_with_id(&stepper, "NumberStepper::value-text"));
    let unit_at_two = box_of(&element_with_id(&stepper, "NumberStepper::unit-text"));
    let room_before = number_at_two.0 - cell_at_two.0;
    let room_after = cell_at_two.0 + cell_at_two.2 - (unit_at_two.0 + unit_at_two.2);
    assert!(
        room_before >= NUMBER_SIDE_SPACE - 0.01 && room_after >= NUMBER_SIDE_SPACE - 0.01,
        "the number and its unit keep clear of the outline at 200 percent: {room_before} before, {room_after} after"
    );
    for (_x, _y, width, height) in &button_boxes() {
        assert!(
            *width >= 48.0 && *height >= 48.0,
            "a button at 200 percent is {width} by {height}"
        );
    }

    crate::ui_text_scale::set_text_scale_on(&stepper, 3.0);
    settle();
    let cell_at_three = box_of(&element_with_id(&stepper, "NumberStepper::number-cell"));
    assert!(
        cell_at_three.3 > 48.0 + 1.0,
        "the cell grows taller with a line taller than 48 px at 300 percent: {cell_at_three:?}"
    );
    for (_x, _y, width, height) in &button_boxes() {
        assert!(
            *width >= 48.0 && *height >= 48.0,
            "a button at 300 percent is {width} by {height}"
        );
        assert!(
            *height >= cell_at_three.3 - 0.5,
            "each button target grows to the cell's height: button {height}, cell {}",
            cell_at_three.3
        );
    }
}

/// What:
/// `the_caller_sets_the_step_and_each_buttons_spoken_description` checks the accessible properties the memory setting
/// asks for.
/// Why:
/// D144 asks for the number's step and a spoken description of each button such as "Larger,
/// to 128 megabytes".
#[test]
fn the_caller_sets_the_step_and_each_buttons_spoken_description() {
    let stepper = memory_stepper();
    let number = ElementHandle::find_by_accessible_label(&stepper, "Memory, 500000 megabytes")
        .next()
        .expect("the number is labelled with the setting and spoken value");
    assert_eq!(number.accessible_role(), Some(AccessibleRole::Spinbox));
    assert_eq!(
        number.accessible_value_step(),
        Some(MEMORY_STEP as f32),
        "the caller's step reaches assistive technology"
    );
    let smaller = ElementHandle::find_by_accessible_label(&stepper, "Smaller, to 262144 megabytes")
        .next()
        .expect("the minus button carries the caller's description");
    assert_eq!(smaller.accessible_role(), Some(AccessibleRole::Button));
    let larger = ElementHandle::find_by_accessible_label(&stepper, "Larger, to 524288 megabytes")
        .next()
        .expect("the plus button carries the caller's description");
    assert_eq!(larger.accessible_role(), Some(AccessibleRole::Button));
}

/// What:
/// `an_empty_description_keeps_the_default_button_wording` checks the fallback the Text size page relies on.
/// Why:
/// the page passes no button descriptions and a screen reader must still hear "Smaller Track titles" and "Larger Track titles".
#[test]
fn an_empty_description_keeps_the_default_button_wording() {
    let stepper = text_size_stepper();
    let number = ElementHandle::find_by_accessible_label(&stepper, "Track titles, 14 sp")
        .next()
        .expect("the number is labelled with the setting and spoken value");
    assert_eq!(
        number.accessible_value_step(),
        Some(1.0),
        "the default step stays one"
    );
    assert!(
        ElementHandle::find_by_accessible_label(&stepper, "Smaller Track titles")
            .next()
            .is_some()
    );
    assert!(
        ElementHandle::find_by_accessible_label(&stepper, "Larger Track titles")
            .next()
            .is_some()
    );
}
