//! Window tests of the deck's mode buttons and the line of states under the track title (D214,
//! D150):
//! the line and the controls grow with their text,
//! every button stays a 48 by 48 target,
//! nothing on them crosses a fold,
//! the keyboard reaches each control in the same order,
//! and a screen reader hears the same at every width and text size.

/// Imports the element handle that finds a control and reads its box.
use i_slint_backend_testing::ElementHandle;

/// Imports the window under test.
use crate::AppWindow;
/// Imports the window builder and timer helpers shared by window tests.
use crate::ui_test_support::{
    advance,
    focus_label,
    fresh_window_at,
    load_library,
    settle,
    tab_labels,
    tap,
};
/// Imports the text scale entry point.
use crate::ui_text_scale::set_text_scale;

/// Window widths the brief names:
/// the folded cover,
/// a wide unfolded window and the widest unfolded window.
const WIDTHS: [f32; 3] = [443.0, 850.0, 1100.0];
/// Tall enough that the deck stays in its place at 200 percent text instead of becoming the round button.
const WINDOW_HEIGHT: f32 = 1400.0;
/// The smallest side a hit area may have.
const TARGET_SIZE: f32 = 48.0;
/// Horizontal padding of the deck's content,
/// matching `TransportDeck`'s `pad-x`.
const DECK_PAD_X: f32 = 31.0;
/// A subtitle wider than the deck at 200 percent,
/// so the state line has to grow or give way.
const LONG_SUBTITLE: &str = "12 of 345 -∞ dBTP";
/// An upright fold's half width in logical pixels,
/// matching `Fold.crease-floor`.
const FOLD_CLEARANCE: f32 = 50.0;

/// Gives an element's window position and size as `(x, y, width, height)`.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// Builds the window at `width` and `scale` with a song playing,
/// no sound output and the long subtitle.
fn window_at(
    width: f32,
    scale: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
    load_library(&app);
    app.set_playback_mode(1);
    app.set_sound_output_missing(true);
    set_text_scale(&app, scale);
    settle();
    advance(200);
    app.set_deck_subtitle(LONG_SUBTITLE.into());
    settle();
    advance(200);
    return app;
}

/// Gives the visible transport deck of the window.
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

/// Gives the visible state line inside `deck`.
fn state_line(deck: &ElementHandle) -> ElementHandle {
    let mut found: Vec<ElementHandle> = deck
        .query_descendants()
        .match_inherits("StateLine")
        .find_all()
        .into_iter()
        .filter(|element| {
            let (_x, _y, width, height) = box_of(element);
            return width > 0.0 && height > 0.0;
        })
        .collect();
    assert_eq!(
        found.len(),
        1,
        "exactly one state line is shown, found {}",
        found.len()
    );
    return found.remove(0);
}

/// Gives every visible text box drawn inside `root`.
fn text_boxes(root: &ElementHandle) -> Vec<(f32, f32, f32, f32)> {
    return root
        .query_descendants()
        .match_inherits("Text")
        .find_all()
        .into_iter()
        .filter_map(|element| {
            if element.computed_opacity() <= 0.05 {
                return None;
            }
            let (x, y, width, height) = box_of(&element);
            if width <= 0.0 || height <= 0.0 {
                return None;
            }
            return Some((x, y, width, height));
        })
        .collect();
}

/// The state line grows with its text and stays inside the deck's horizontal padding at every width.
#[test]
fn the_state_line_grows_with_its_text_and_stays_inside_the_deck_padding() {
    for width in WIDTHS {
        let small = window_at(width, 1.0);
        let large = window_at(width, 2.0);
        let small_deck = shown_deck(&small);
        let large_deck = shown_deck(&large);
        let small_line = box_of(&state_line(&small_deck));
        let large_line = box_of(&state_line(&large_deck));
        assert!(
            large_line.3 > small_line.3 + 1.0,
            "at {width} px the state line is {} px high at 100 percent and {} px at 200 percent",
            small_line.3,
            large_line.3
        );
        let deck = box_of(&large_deck);
        let left_limit = deck.0 + DECK_PAD_X;
        let right_limit = deck.0 + deck.2 - DECK_PAD_X;
        assert!(
            large_line.0 >= left_limit - 0.5 && large_line.0 + large_line.2 <= right_limit + 0.5,
            "at {width} px and 200 percent the state line box {large_line:?} leaves the deck padding {left_limit}..{right_limit}"
        );
        let line_left = large_line.0;
        let line_right = large_line.0 + large_line.2;
        for (x, y, text_width, text_height) in text_boxes(&state_line(&large_deck)) {
            assert!(
                x >= left_limit - 0.5 && x + text_width <= right_limit + 0.5,
                "at {width} px and 200 percent a state text at x {x}..{} sits outside the deck padding {left_limit}..{right_limit}",
                x + text_width
            );
            assert!(
                y >= large_line.1 - 0.5 && y + text_height <= large_line.1 + large_line.3 + 0.5,
                "at {width} px and 200 percent a state text at y {y}..{} leaves the state line box {large_line:?}",
                y + text_height
            );
            assert!(
                x > line_left + 0.5 && x + text_width < line_right - 0.5,
                "at {width} px and 200 percent a state text at x {x}..{} touches the edge of its box {line_left}..{line_right}",
                x + text_width
            );
        }
    }
}

/// The state glyph and the mode check grow with the text they stand beside.
#[test]
fn the_state_glyph_and_the_mode_check_grow_with_the_text() {
    for width in WIDTHS {
        let small = window_at(width, 1.0);
        let large = window_at(width, 2.0);
        let small_line = state_line(&shown_deck(&small));
        let large_line = state_line(&shown_deck(&large));
        let glyph_size = |line: &ElementHandle| -> (f32, f32) {
            let paths: Vec<ElementHandle> = line
                .query_descendants()
                .match_inherits("Path")
                .find_all()
                .into_iter()
                .filter(|path| {
                    let (_x, _y, w, h) = box_of(path);
                    return w > 0.0 && h > 0.0;
                })
                .collect();
            assert_eq!(paths.len(), 1, "one state glyph");
            let (_x, _y, w, h) = box_of(&paths[0]);
            return (w, h);
        };
        let (small_w, small_h) = glyph_size(&small_line);
        let (large_w, large_h) = glyph_size(&large_line);
        assert!(
            large_w > small_w + 0.5 && large_h > small_h + 0.5,
            "at {width} px the state glyph is {small_w} by {small_h} at 100 percent and {large_w} by {large_h} at 200 percent"
        );
        let check_height = |app: &AppWindow| -> f32 {
            let deck = box_of(&shown_deck(app));
            let mut found: Vec<ElementHandle> =
                ElementHandle::find_by_element_id(app, "ModeSegment::check-mark")
                    .filter(|element| {
                        let (_x, y, _w, h) = box_of(element);
                        return h > 0.0 && y >= deck.1 - 1.0 && y <= deck.1 + deck.3 + 1.0;
                    })
                    .collect();
            assert!(
                !found.is_empty(),
                "a selected mode segment shows its check mark"
            );
            let (_x, _y, _w, h) = box_of(&found.remove(0));
            return h;
        };
        let small_check = check_height(&small);
        let large_check = check_height(&large);
        assert!(
            large_check > small_check + 0.5,
            "at {width} px the mode check is {small_check} px high at 100 percent and {large_check} px at 200 percent"
        );
        let small_segment = box_of(&shown_segment(&small, 0));
        let large_segment = box_of(&shown_segment(&large, 0));
        assert!(
            large_segment.3 > small_segment.3 + 0.5,
            "at {width} px a mode segment is {} px high at 100 percent and {} px at 200 percent",
            small_segment.3,
            large_segment.3
        );
    }
}

/// Gives the selected mode segment button of the shown deck at `mode`.
fn shown_segment(
    app: &AppWindow,
    mode: i32,
) -> ElementHandle {
    let deck = box_of(&shown_deck(app));
    let id = format!("TransportDeck::seg-{mode}");
    let all: Vec<(f32, f32, f32, f32)> = ElementHandle::find_by_element_id(app, id.as_str())
        .map(|element| return box_of(&element))
        .collect();
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_element_id(app, id.as_str())
        .filter(|element| {
            let (x, y, width, height) = box_of(element);
            return x >= -0.5
                && width > 0.0
                && height > 0.0
                && y >= deck.1 - 1.0
                && y <= deck.1 + deck.3 + 1.0;
        })
        .collect();
    assert_eq!(
        found.len(),
        1,
        "one shown segment {id}, found {}; deck {deck:?}, all {all:?}",
        found.len()
    );
    return found.remove(0);
}

/// Every mode button and transport button is at least 48 by 48 at every width and text size.
#[test]
fn every_mode_button_and_transport_button_is_at_least_48_by_48() {
    for width in WIDTHS {
        for scale in [1.0_f32, 2.0_f32] {
            let app = window_at(width, scale);
            let deck_box = box_of(&shown_deck(&app));
            for mode in 0..4 {
                let segment = box_of(&shown_segment(&app, mode));
                assert!(
                    segment.2 >= TARGET_SIZE && segment.3 >= TARGET_SIZE,
                    "at {width} px and {scale} scale mode segment {mode} is {} by {} px",
                    segment.2,
                    segment.3
                );
            }
            let found: Vec<ElementHandle> =
                ElementHandle::find_by_element_id(&app, "TransportButton::button-touch")
                    .filter(|element| {
                        let (_x, y, w, h) = box_of(element);
                        return w > 0.0
                            && h > 0.0
                            && y >= deck_box.1 - 1.0
                            && y <= deck_box.1 + deck_box.3 + 1.0;
                    })
                    .collect();
            assert_eq!(
                found.len(),
                3,
                "at {width} px and {scale} scale three play buttons show, found {}",
                found.len()
            );
            for (index, element) in found.iter().enumerate() {
                let (_x, _y, w, h) = box_of(element);
                assert!(
                    w >= TARGET_SIZE && h >= TARGET_SIZE,
                    "at {width} px and {scale} scale play button {index} is {w} by {h} px"
                );
            }
        }
    }
}

/// A made-up upright fold beside the wide deck keeps the state line and the mode labels clear of it.
#[test]
fn nothing_on_the_state_line_or_mode_buttons_crosses_an_upright_fold() {
    for width in [850.0_f32, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            load_library(&app);
            app.set_playback_mode(1);
            app.set_sound_output_missing(true);
            let centre = width * 0.43;
            let split_x = centre.round();
            let fold = music_player::fold::FoldAnswer::Fold(music_player::fold::Fold {
                bounds: music_player::fold::FoldBounds {
                    left: centre - FOLD_CLEARANCE,
                    top: 0.0,
                    right: centre + FOLD_CLEARANCE,
                    bottom: WINDOW_HEIGHT,
                },
                orientation: music_player::fold::FoldOrientation::Upright,
                separating: true,
                occlusion: music_player::fold::FoldOcclusion::Hides,
            });
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            set_text_scale(&app, scale);
            settle();
            advance(200);
            app.set_deck_subtitle(LONG_SUBTITLE.into());
            settle();
            advance(200);
            let deck = shown_deck(&app);
            let limit = split_x - FOLD_CLEARANCE;
            let deck_box = box_of(&deck);
            let line = state_line(&deck);
            for (x, y, text_width, text_height) in text_boxes(&line) {
                assert!(
                    x >= deck_box.0 && x + text_width <= limit + 0.5,
                    "at {width} px and {scale} scale a state text at x {x}..{} y {y}..{} crosses the fold clear limit {limit}",
                    x + text_width,
                    y + text_height
                );
            }
            for mode in 0..4 {
                let label = shown_segment(&app, mode)
                    .query_descendants()
                    .match_inherits("Text")
                    .find_all();
                for element in label {
                    let (x, y, text_width, text_height) = box_of(&element);
                    if text_width <= 0.0 || text_height <= 0.0 || element.computed_opacity() <= 0.05
                    {
                        continue;
                    }
                    assert!(
                        x >= deck_box.0 && x + text_width <= limit + 0.5,
                        "at {width} px and {scale} scale a mode label at x {x}..{} y {y}..{} crosses the fold clear limit {limit}",
                        x + text_width,
                        y + text_height
                    );
                }
            }
        }
    }
}

/// The keyboard reaches the deck's controls in the same order at every width and text size.
#[test]
fn the_keyboard_reaches_each_deck_control_in_the_same_order() {
    let wanted = ["seek", "previous", "play", "next", "mode-group"];
    for width in WIDTHS {
        for scale in [1.0_f32, 2.0_f32] {
            let app = window_at(width, scale);
            let _ = focus_label(&app);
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
                .map(|p| return p.expect("found"))
                .collect();
            assert!(
                found.windows(2).all(|pair| return pair[0] < pair[1]),
                "at {width} px and {scale} scale the deck controls are reached in another order: {found:?} in {labels:?}"
            );
        }
    }
}

/// A screen reader hears the same state line and mode buttons at every width and text size.
#[test]
fn a_screen_reader_hears_the_same_state_line_and_mode_buttons() {
    let mut heard: Option<Vec<String>> = None;
    for width in WIDTHS {
        for scale in [1.0_f32, 2.0_f32] {
            let app = window_at(width, scale);
            let deck = shown_deck(&app);
            let mut names: Vec<String> = Vec::new();
            let line = state_line(&deck);
            for element in line.query_descendants().match_inherits("Text").find_all() {
                if element.computed_opacity() <= 0.05 {
                    continue;
                }
                if let Some(label) = element.accessible_label() {
                    names.push(format!("text:{label}"));
                }
            }
            let deck_box = box_of(&deck);
            for element in ElementHandle::find_by_element_id(&app, "ModeSegment::segment-touch") {
                let (x, y, segment_width, segment_height) = box_of(&element);
                if x < -0.5
                    || segment_width <= 0.0
                    || segment_height <= 0.0
                    || y < deck_box.1 - 1.0
                    || y > deck_box.1 + deck_box.3 + 1.0
                {
                    continue;
                }
                let role = match element.accessible_role() {
                    Some(i_slint_backend_testing::AccessibleRole::RadioButton) => "radio-button",
                    other => {
                        assert!(
                            other.is_none(),
                            "a mode segment has the radio-button role, not {other:?}"
                        );
                        continue;
                    }
                };
                let label = element.accessible_label().unwrap_or_default().to_string();
                names.push(format!("{role}:{label}"));
            }
            names.sort();
            names.dedup();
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
    assert!(
        heard_everywhere
            .iter()
            .any(|name| return name.contains("No sound output")),
        "the state line's words are heard: {heard_everywhere:?}"
    );
    for expected in [
        "radio-button:Repeat track",
        "radio-button:Play in order",
        "radio-button:Shuffle all folders",
    ] {
        assert!(
            heard_everywhere.iter().any(|name| return name == expected),
            "a screen reader hears {expected}: {heard_everywhere:?}"
        );
    }
}

/// The check of a mode selection is drawn beside the label,
/// and the mode-group still takes the keyboard.
#[test]
fn the_mode_group_selects_another_mode_from_the_keyboard() {
    for width in WIDTHS {
        let (app, host) = fresh_window_at(width, WINDOW_HEIGHT);
        load_library(&app);
        set_text_scale(&app, 2.0);
        settle();
        advance(200);
        for _ in 0..24 {
            if focus_label(&app) == "mode-group" {
                break;
            }
            tap(&app, "Tab");
        }
        assert_eq!(focus_label(&app), "mode-group", "at {width} px");
        let before = host.sent_texts().len();
        tap(&app, "Right");
        settle();
        let sent_after_right = host.sent_texts();
        assert!(
            sent_after_right
                .iter()
                .skip(before)
                .any(|text| return text.starts_with("mode ")),
            "at {width} px Right asks for the next mode, sent {sent_after_right:?}"
        );
        assert_eq!(focus_label(&app), "mode-group", "at {width} px after Right");
        let after_right = sent_after_right.len();
        tap(&app, "Left");
        settle();
        let sent_after_left = host.sent_texts();
        assert!(
            sent_after_left
                .iter()
                .skip(after_right)
                .any(|text| return text.starts_with("mode ")),
            "at {width} px Left asks for the previous mode, sent {sent_after_left:?}"
        );
    }
}
