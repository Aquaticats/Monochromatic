//! Window tests of the transport deck's play buttons and the row that shares them with the mode buttons
//! (D214):
//! the controls row grows with its text and every button stays a least 48 by 48 target,
//! no two controls overlap,
//! a lying fold moves the controls whole below its band and an upright fold keeps them clear of its crease,
//! a real click asks for previous,
//! play or pause and next,
//! the keyboard reaches each control in the same order,
//! and a screen reader hears the same buttons at every width and text size.

/// Imports the accessible role for the screen-reader checks.
use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
/// Imports the fold answer the real window reads.
use music_player::fold::{
    Fold,
    FoldAnswer,
    FoldBounds,
    FoldOcclusion,
    FoldOrientation,
};
/// Imports the pointer type a click carries.
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
/// Imports the component handle and the logical position a click carries.
use slint::{
    ComponentHandle,
    LogicalPosition,
};

/// Imports the real player window under test.
use crate::AppWindow;
/// Imports the deck fixture window under test.
use crate::DeckGeometryWindow;
/// Imports the window builder and timer helpers shared by window tests.
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    load_library,
    settle,
    tab_labels,
};

/// Window widths the brief names:
/// the folded cover,
/// a wide unfolded window and the widest unfolded window.
const WIDTHS: [f32; 3] = [443.0, 850.0, 1100.0];
/// Height of the deck fixture window,
/// tall enough for the deck at 200 percent text.
const FIXTURE_HEIGHT: f32 = 900.0;
/// Height of the real window,
/// tall enough that the deck stays in its place at 200 percent text instead of
/// becoming the round button.
const WINDOW_HEIGHT: f32 = 1400.0;
/// System text scales the brief names:
/// the ordinary size and twice it.
const SCALES: [f32; 2] = [1.0, 2.0];
/// The smallest side a hit area may have.
const TARGET_SIZE: f32 = 48.0;
/// Edge of the drawn transport glyphs on the 24 by 24 grid,
/// matching `TransportDeck`'s `icon-size`.
const GLYPH_SIZE: f32 = 24.0;
/// An upright fold's half width in logical pixels,
/// matching `Fold.crease-floor`.
const FOLD_CLEARANCE: f32 = 50.0;
/// How far below the controls row's top the test's lying fold band starts,
/// so the band cuts the controls.
const BAND_INSET: f32 = 6.0;
/// Height of the test's lying fold band,
/// small enough that the shifted controls stay inside the window.
const BAND_HEIGHT: f32 = 16.0;
/// Invented folder name shown in the deck fixture.
const FOLDER: &str = "Aster Vale";
/// Invented track title shown in the deck fixture.
const TITLE: &str = "Moonrise";

/// What:
/// `deck_at` builds the deck fixture at `width` and `scale` with an invented folder and title.
/// Why:
/// the play buttons,
/// the mode buttons and the controls row need the deck's own layout without the rest of
/// the player window.
fn deck_at(
    width: f32,
    scale: f32,
) -> DeckGeometryWindow {
    crate::ui_test_support::init_platform();
    let deck = DeckGeometryWindow::new().expect("the deck window builds on the testing backend");
    crate::ui_deck_labels::wire_deck_labels(deck.global::<crate::DeckLabels>());
    deck.window()
        .set_size(slint::LogicalSize::new(width, FIXTURE_HEIGHT));
    deck.global::<crate::Theme>().set_scheme_override(1);
    deck.set_mode(1);
    deck.set_playing_folder(FOLDER.into());
    deck.set_playing_title(TITLE.into());
    deck.set_shuffle_folder_label("Camellia".into());
    crate::ui_text_scale::set_text_scale_on(&deck, scale);
    deck.show()
        .expect("the deck window shows on the testing backend");
    settle();
    advance(200);
    return deck;
}

/// What:
/// `box_of` gives an element's window position and size as `(x, y, width, height)`.
/// Why:
/// the controls tests compare boxes with each other and with a fold band.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `visible_boxes_of_id` gives every visible box with the qualified id `id`,
/// in tree order.
/// Why:
/// a hidden duplicate layout cell must not make a count or a box wrong.
fn visible_boxes_of_id(
    app: &impl ComponentHandle,
    id: &str,
) -> Vec<(f32, f32, f32, f32)> {
    return ElementHandle::find_by_element_id(app, id)
        .map(|element| return box_of(&element))
        .filter(|(_x, _y, width, height)| return *width > 0.0 && *height > 0.0)
        .collect();
}

/// What:
/// `one_box_of_id` gives the single visible box with the qualified id `id`.
/// Why:
/// the deck fixture draws one controls row and one of each mode segment.
fn one_box_of_id(
    app: &impl ComponentHandle,
    id: &str,
) -> (f32, f32, f32, f32) {
    let mut found = visible_boxes_of_id(app, id);
    assert_eq!(
        found.len(),
        1,
        "exactly one visible element is {id}, found {found:?}"
    );
    return found.remove(0);
}

/// What:
/// `controls_box` gives the box of the deck's controls row.
/// Why:
/// its height grows with the text and a lying fold moves the row whole.
fn controls_box(app: &impl ComponentHandle) -> (f32, f32, f32, f32) {
    return one_box_of_id(app, "TransportDeck::controls");
}

/// What:
/// `button_boxes` gives the three transport buttons' touch targets,
/// in reading order.
/// Why:
/// the buttons are found by their component's own id and ordered by their place on the row.
fn button_boxes(app: &impl ComponentHandle) -> Vec<(f32, f32, f32, f32)> {
    let mut boxes = visible_boxes_of_id(app, "TransportButton::button-touch");
    boxes.sort_by(|left, right| return left.0.total_cmp(&right.0));
    return boxes;
}

/// What:
/// `glyph_boxes` gives the three transport glyphs' boxes.
/// Why:
/// the glyphs keep their size at every system text size.
fn glyph_boxes(app: &impl ComponentHandle) -> Vec<(f32, f32, f32, f32)> {
    let mut boxes = visible_boxes_of_id(app, "TransportButton::glyph");
    boxes.sort_by(|left, right| return left.0.total_cmp(&right.0));
    return boxes;
}

/// What:
/// `segment_boxes` gives the four mode segments' boxes in mode order.
/// Why:
/// the play buttons must never overlap them at any width or text size.
fn segment_boxes(app: &impl ComponentHandle) -> Vec<(f32, f32, f32, f32)> {
    let mut boxes: Vec<(f32, f32, f32, f32)> = Vec::new();
    for index in 0..4 {
        let id = format!("TransportDeck::seg-{index}");
        boxes.push(one_box_of_id(app, id.as_str()));
    }
    return boxes;
}

/// What:
/// `boxes_overlap` is true when two boxes overlap by more than half a pixel in both directions.
/// Why:
/// touch targets that merely touch on an edge are neighbours,
/// while overlapping targets would take each
/// other's presses.
fn boxes_overlap(
    first: (f32, f32, f32, f32),
    second: (f32, f32, f32, f32),
) -> bool {
    let overlap_x = (first.0 + first.2).min(second.0 + second.2) - first.0.max(second.0);
    let overlap_y = (first.1 + first.3).min(second.1 + second.3) - first.1.max(second.1);
    return overlap_x > 0.5 && overlap_y > 0.5;
}

/// What:
/// `shown_deck` gives the visible transport deck of the real window.
/// Why:
/// the real window has a folded deck,
/// an unfolded side deck and a card deck,
/// and only one shows.
fn shown_deck(app: &AppWindow) -> ElementHandle {
    let mut found: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(app, "TransportDeck")
            .filter(|element| {
                let (x, y, width, height) = box_of(element);
                return x >= -0.5 && width > 0.0 && height > 0.0 && y > 300.0;
            })
            .collect();
    assert_eq!(
        found.len(),
        1,
        "exactly one transport deck is shown, found {}",
        found.len()
    );
    return found.remove(0);
}

/// What:
/// `boxes_inside` filters boxes to those lying inside `deck_box`.
/// Why:
/// the window holds hidden decks whose buttons must not be counted.
fn boxes_inside(
    boxes: Vec<(f32, f32, f32, f32)>,
    deck_box: (f32, f32, f32, f32),
) -> Vec<(f32, f32, f32, f32)> {
    return boxes
        .into_iter()
        .filter(|(x, y, width, height)| {
            return *x >= deck_box.0 - 0.5
                && *y >= deck_box.1 - 0.5
                && *x + *width <= deck_box.0 + deck_box.2 + 0.5
                && *y + *height <= deck_box.1 + deck_box.3 + 0.5;
        })
        .collect();
}

/// What:
/// `click_at` dispatches a real left click at a window point and lets it settle.
/// Why:
/// what a person meets is the click the pointer delivers,
/// not a callback invoked by a test.
fn click_at(
    app: &AppWindow,
    x: f32,
    y: f32,
) {
    let centre = LogicalPosition::new(x, y);
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: centre,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position: centre,
        button: PointerEventButton::Left,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position: centre,
        button: PointerEventButton::Left,
    });
    settle();
    advance(160);
}

/// The controls row grows with its text,
/// every play button is at least 48 by 48,
/// and the glyphs keep
/// their size.
#[test]
fn the_controls_row_grows_with_its_text_and_every_play_button_stays_48_by_48() {
    for width in WIDTHS {
        let small = deck_at(width, 1.0);
        let large = deck_at(width, 2.0);
        let small_controls = controls_box(&small);
        let large_controls = controls_box(&large);
        assert!(
            large_controls.3 > small_controls.3 + 0.5,
            "at {width} px the controls row is {} px high at 100 percent and {} px at 200 percent",
            small_controls.3,
            large_controls.3
        );
        let small_buttons = button_boxes(&small);
        let large_buttons = button_boxes(&large);
        assert_eq!(
            small_buttons.len(),
            3,
            "at {width} px three play buttons draw at 100 percent, found {small_buttons:?}"
        );
        assert_eq!(
            large_buttons.len(),
            3,
            "at {width} px three play buttons draw at 200 percent, found {large_buttons:?}"
        );
        for (scale, buttons) in [(1.0_f32, &small_buttons), (2.0_f32, &large_buttons)] {
            for (index, (x, y, target_width, target_height)) in buttons.iter().enumerate() {
                assert!(
                    *target_width >= TARGET_SIZE && *target_height >= TARGET_SIZE,
                    "at {width} px and {scale} scale play button {index} at ({x}, {y}) is {target_width} by {target_height} px"
                );
            }
        }
        let small_glyphs = glyph_boxes(&small);
        let large_glyphs = glyph_boxes(&large);
        assert_eq!(
            small_glyphs.len(),
            3,
            "at {width} px three transport glyphs draw at 100 percent, found {small_glyphs:?}"
        );
        assert_eq!(
            large_glyphs.len(),
            3,
            "at {width} px three transport glyphs draw at 200 percent, found {large_glyphs:?}"
        );
        for (index, (small_glyph, large_glyph)) in
            small_glyphs.iter().zip(large_glyphs.iter()).enumerate()
        {
            assert!(
                (small_glyph.2 - GLYPH_SIZE).abs() <= 0.5
                    && (small_glyph.3 - GLYPH_SIZE).abs() <= 0.5,
                "at {width} px glyph {index} is {} by {} px at 100 percent, not the 24 by 24 grid size",
                small_glyph.2,
                small_glyph.3
            );
            assert!(
                (large_glyph.2 - small_glyph.2).abs() <= 0.5
                    && (large_glyph.3 - small_glyph.3).abs() <= 0.5,
                "at {width} px glyph {index} grows from {} by {} px at 100 percent to {} by {} px at 200 percent",
                small_glyph.2,
                small_glyph.3,
                large_glyph.2,
                large_glyph.3
            );
        }
    }
}

/// No play button overlaps another play button or a mode button at any width and text size.
#[test]
fn no_play_button_overlaps_another_control() {
    for width in WIDTHS {
        for scale in SCALES {
            let deck = deck_at(width, scale);
            let controls = controls_box(&deck);
            let buttons = button_boxes(&deck);
            assert_eq!(
                buttons.len(),
                3,
                "at {width} px and {scale} scale three play buttons draw, found {buttons:?}"
            );
            let segments = segment_boxes(&deck);
            let mut all: Vec<(f32, f32, f32, f32)> = buttons.clone();
            all.extend(segments.iter().copied());
            for (index, (x, y, width_found, height_found)) in all.iter().enumerate() {
                assert!(
                    *width_found >= TARGET_SIZE && *height_found >= TARGET_SIZE,
                    "at {width} px and {scale} scale control {index} at ({x}, {y}) is {width_found} by {height_found} px"
                );
                assert!(
                    *y >= controls.1 - 0.5 && *y + *height_found <= controls.1 + controls.3 + 0.5,
                    "at {width} px and {scale} scale control {index} at y {y}..{} leaves the controls row {}..{}",
                    *y + *height_found,
                    controls.1,
                    controls.1 + controls.3
                );
            }
            for first in 0..all.len() {
                for second in first + 1..all.len() {
                    // Mode segments share one 1 px hairline by design (D135, D136); only the play buttons may not
                    // overlap another control.
                    if first >= buttons.len() && second >= buttons.len() {
                        continue;
                    }
                    assert!(
                        !boxes_overlap(all[first], all[second]),
                        "at {width} px and {scale} scale controls {first} at {:?} and {second} at {:?} overlap",
                        all[first],
                        all[second]
                    );
                }
            }
        }
    }
}

/// A lying fold across the controls moves the whole row below its band at every width and text size.
#[test]
fn a_lying_fold_moves_the_controls_whole_below_its_band() {
    for width in WIDTHS {
        for scale in SCALES {
            let deck = deck_at(width, scale);
            let before_controls = controls_box(&deck);
            let before_buttons = button_boxes(&deck);
            let before_segments = segment_boxes(&deck);
            let band_top = before_controls.1 + BAND_INSET;
            let band_bottom = band_top + BAND_HEIGHT;
            deck.set_band_top(band_top);
            deck.set_band_bottom(band_bottom);
            settle();
            advance(200);
            let after_controls = controls_box(&deck);
            assert!(
                after_controls.1 >= band_bottom - 0.5,
                "at {width} px and {scale} scale the controls row at {:?} does not move below the band {band_top}..{band_bottom}",
                after_controls
            );
            let moved = after_controls.1 - before_controls.1;
            assert!(
                moved > 0.5,
                "at {width} px and {scale} scale the controls row moved {moved} px"
            );
            let after_buttons = button_boxes(&deck);
            let after_segments = segment_boxes(&deck);
            assert_eq!(
                after_buttons.len(),
                3,
                "at {width} px and {scale} scale three play buttons draw after the fold, found {after_buttons:?}"
            );
            for (before, after) in before_buttons.iter().zip(after_buttons.iter()) {
                assert!(
                    (after.0 - before.0).abs() <= 0.5 && (after.1 - before.1 - moved).abs() <= 0.5,
                    "at {width} px and {scale} scale a play button moved from {before:?} to {after:?}, not the row's {moved} px down"
                );
            }
            for (before, after) in before_segments.iter().zip(after_segments.iter()) {
                assert!(
                    (after.0 - before.0).abs() <= 0.5 && (after.1 - before.1 - moved).abs() <= 0.5,
                    "at {width} px and {scale} scale a mode button moved from {before:?} to {after:?}, not the row's {moved} px down"
                );
            }
            for (x, y, found_width, found_height) in
                after_buttons.iter().chain(after_segments.iter())
            {
                let bottom = y + found_height;
                let touches = bottom > band_top + 0.5 && *y < band_bottom - 0.5;
                assert!(
                    !touches,
                    "at {width} px and {scale} scale a control at x {x}, y {y}..{bottom} (width {found_width}) sits on the lying fold band {band_top}..{band_bottom}"
                );
            }
        }
    }
}

/// Makes a made-up upright fold of `width` logical pixels at the window's centre.
fn upright_fold(width: f32) -> FoldAnswer {
    let centre = width / 2.0;
    return FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: centre - FOLD_CLEARANCE,
            top: 0.0,
            right: centre + FOLD_CLEARANCE,
            bottom: WINDOW_HEIGHT,
        },
        orientation: FoldOrientation::Upright,
        separating: true,
        occlusion: FoldOcclusion::Hides,
    });
}

/// An upright fold keeps the play buttons clear of its crease at both text sizes.
#[test]
fn an_upright_fold_keeps_the_play_buttons_clear_of_its_crease() {
    for width in [850.0_f32, 1100.0] {
        let split_x = (width / 2.0).round();
        let fold = upright_fold(width);
        for scale in SCALES {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            load_library(&app);
            crate::ui_text_scale::set_text_scale(&app, scale);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let deck = shown_deck(&app);
            let deck_box = box_of(&deck);
            let limit = split_x - FOLD_CLEARANCE;
            let buttons = boxes_inside(
                visible_boxes_of_id(&app, "TransportButton::button-touch"),
                deck_box,
            );
            assert_eq!(
                buttons.len(),
                3,
                "at {width} px and {scale} scale three play buttons draw in the deck, found {buttons:?}"
            );
            for (x, y, found_width, found_height) in buttons {
                assert!(
                    x >= deck_box.0 - 0.5 && x + found_width <= limit + 0.5,
                    "at {width} px and {scale} scale a play button at x {x}..{} y {y}..{} crosses the fold clear limit {limit}",
                    x + found_width,
                    y + found_height
                );
            }
        }
    }
}

/// The keyboard reaches the deck's controls in the same order at every width and text size.
#[test]
fn the_keyboard_reaches_the_play_buttons_in_the_same_order() {
    let wanted = ["seek", "previous", "play", "next", "mode-group"];
    for width in WIDTHS {
        for scale in SCALES {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            load_library(&app);
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            let labels = tab_labels(&app, 24);
            let positions: Vec<Option<usize>> = wanted
                .iter()
                .map(|name| return labels.iter().position(|label| return label == name))
                .collect();
            for (index, position) in positions.iter().enumerate() {
                assert!(
                    position.is_some(),
                    "at {width} px and {scale} scale the keyboard never reached {}; labels {labels:?}",
                    wanted[index]
                );
            }
            let found: Vec<usize> = positions
                .into_iter()
                .map(|position| return position.expect("found"))
                .collect();
            assert!(
                found.windows(2).all(|pair| return pair[0] < pair[1]),
                "at {width} px and {scale} scale the deck controls are reached in another order: {found:?} in {labels:?}"
            );
        }
    }
}

/// A screen reader hears the same three play buttons at every width and text size.
#[test]
fn a_screen_reader_hears_the_same_play_buttons() {
    let mut heard: Option<Vec<(AccessibleRole, String, String)>> = None;
    for width in WIDTHS {
        for scale in SCALES {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            load_library(&app);
            app.set_playback_mode(1);
            app.set_sound_output_missing(true);
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            let deck = shown_deck(&app);
            let deck_box = box_of(&deck);
            let mut names: Vec<(AccessibleRole, String, String)> = Vec::new();
            for element in ElementHandle::find_by_element_id(&app, "TransportButton::button-stop") {
                let (x, y, element_width, element_height) = box_of(&element);
                if x < deck_box.0 - 0.5
                    || y < deck_box.1 - 0.5
                    || element_width <= 0.0
                    || element_height <= 0.0
                    || x + element_width > deck_box.0 + deck_box.2 + 0.5
                    || y + element_height > deck_box.1 + deck_box.3 + 0.5
                {
                    continue;
                }
                let role = element.accessible_role().unwrap_or(AccessibleRole::None);
                let label = element.accessible_label().unwrap_or_default().to_string();
                let description = element
                    .accessible_description()
                    .unwrap_or_default()
                    .to_string();
                names.push((role, label, description));
            }
            names.sort_by(|left, right| return (&left.1, &left.2).cmp(&(&right.1, &right.2)));
            assert_eq!(
                names.len(),
                3,
                "at {width} px and {scale} scale a screen reader hears three play buttons: {names:?}"
            );
            match &heard {
                None => heard = Some(names),
                Some(expected) => assert_eq!(
                    &names, expected,
                    "at {width} px and {scale} scale a screen reader hears another set"
                ),
            }
        }
    }
    let heard_everywhere = heard.expect("the first width gave what a screen reader hears");
    let expected: Vec<(AccessibleRole, String, String)> = vec![
        (
            AccessibleRole::Button,
            "Next track".to_owned(),
            "No sound output".to_owned(),
        ),
        (
            AccessibleRole::Button,
            "Play".to_owned(),
            "No sound output".to_owned(),
        ),
        (
            AccessibleRole::Button,
            "Previous track".to_owned(),
            "No sound output".to_owned(),
        ),
    ];
    let mut expected = expected;
    expected.sort_by(|left, right| return (&left.1, &left.2).cmp(&(&right.1, &right.2)));
    assert_eq!(
        heard_everywhere, expected,
        "the play buttons speak their names and the missing sound output"
    );
}

/// A real click on each play button asks for previous,
/// play or pause and next.
#[test]
fn a_real_click_asks_for_previous_play_and_next() {
    use std::cell::Cell;
    use std::rc::Rc;

    let (app, _host) = fresh_window_at(443.0, WINDOW_HEIGHT);
    load_library(&app);
    settle();
    let deck = shown_deck(&app);
    let deck_box = box_of(&deck);
    let buttons = boxes_inside(button_boxes(&app), deck_box);
    assert_eq!(
        buttons.len(),
        3,
        "three play buttons draw in the shown deck, found {buttons:?}"
    );
    let previous_presses: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let play_presses: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let next_presses: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let report_previous = Rc::clone(&previous_presses);
    app.on_prev(move || return report_previous.set(report_previous.get() + 1));
    let report_play = Rc::clone(&play_presses);
    app.on_toggle_play(move || return report_play.set(report_play.get() + 1));
    let report_next = Rc::clone(&next_presses);
    app.on_next(move || return report_next.set(report_next.get() + 1));
    for (index, (x, y, found_width, found_height)) in buttons.iter().enumerate() {
        click_at(&app, x + found_width / 2.0, y + found_height / 2.0);
        let count = match index {
            0 => previous_presses.get(),
            1 => play_presses.get(),
            _ => next_presses.get(),
        };
        assert_eq!(
            count, 1,
            "a click on play button {index} at ({x}, {y}) of {found_width} by {found_height} px asks its action once"
        );
    }
    assert_eq!(
        (
            previous_presses.get(),
            play_presses.get(),
            next_presses.get()
        ),
        (1, 1, 1),
        "each play button asked its own action once"
    );
}
