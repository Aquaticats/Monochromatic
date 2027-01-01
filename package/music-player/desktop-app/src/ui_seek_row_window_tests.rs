//! Window tests of the transport deck's seek row (D214):
//! the row is a component of its own that layouts place,
//! its clocks and controls grow with their text,
//! every target stays at least 48 by 48,
//! its text and controls cross no fold,
//! the clocks never move the bar while the seconds run,
//! the keyboard reaches each control in the same order,
//! and a screen reader hears the same at every width and text size.

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
use music_player::command::Update;
use slint::ComponentHandle;

use crate::AppWindow;
use crate::ui_screen::apply_update;
use crate::ui_test_support::{
    advance,
    focus_label,
    fresh_window_at,
    load_library,
    settle,
    tap,
};
use crate::ui_text_scale::set_text_scale;

/// The widths the brief names:
/// the folded cover,
/// a wide unfolded window and the widest unfolded window.
const WIDTHS: [f32; 3] = [443.0, 850.0, 1100.0];
/// Tall enough that the deck stays in its place at 200 percent text instead of becoming the round button.
const WINDOW_HEIGHT: f32 = 1400.0;
/// The smallest side a hit area may have (C1).
const TARGET_SIZE: f32 = 48.0;
/// An upright fold's half width in logical pixels,
/// matching `Fold.crease-floor`.
const FOLD_CLEARANCE: f32 = 50.0;
/// The gap the deck puts between each clock and the bar.
const CONTROL_GAP: f32 = 8.0;

/// Gives an element's window position and size as `(x, y, width, height)`.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// Builds the window at `width` and `scale` with a library and its playing song.
fn window_at(
    width: f32,
    scale: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
    load_library(&app);
    set_text_scale(&app, scale);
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
                return x >= -0.5 && width > 0.0 && height > 0.0 && y > 200.0;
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

/// Gives the visible seek row inside `deck`.
fn seek_row(deck: &ElementHandle) -> ElementHandle {
    let deck_box = box_of(deck);
    let mut found: Vec<ElementHandle> = deck
        .query_descendants()
        .match_inherits("SeekRow")
        .find_all()
        .into_iter()
        .filter(|element| {
            let (x, y, width, height) = box_of(element);
            return width > 0.0
                && height > 0.0
                && x >= deck_box.0 - 1.0
                && y >= deck_box.1 - 1.0
                && x + width <= deck_box.0 + deck_box.2 + 1.0
                && y + height <= deck_box.1 + deck_box.3 + 1.0;
        })
        .collect();
    assert_eq!(
        found.len(),
        1,
        "exactly one seek row is shown inside the deck, found {}",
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

/// Gives the only element with the qualified id `id`.
fn only(
    app: &AppWindow,
    id: &str,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_element_id(app, id).collect();
    assert_eq!(found.len(), 1, "exactly one {id}, found {}", found.len());
    return found.remove(0);
}

/// The seek row is a component of its own that the deck layout places,
/// with fixed clocks and the bar taking the room
/// between them,
/// and its clock cells and target grow with the system text size.
#[test]
fn the_seek_row_is_its_own_component_placed_by_a_layout_and_grows_with_its_text() {
    for width in WIDTHS {
        let small = window_at(width, 1.0);
        let large = window_at(width, 2.0);
        for (app, scale) in [(&small, 1.0_f32), (&large, 2.0_f32)] {
            let deck = shown_deck(app);
            let deck_box = box_of(&deck);
            let row = seek_row(&deck);
            let row_box = box_of(&row);
            assert!(
                row_box.0 >= deck_box.0 + 31.0 - 0.5
                    && row_box.0 + row_box.2 <= deck_box.0 + deck_box.2 - 31.0 + 0.5,
                "at {width} px and {scale} scale the seek row {row_box:?} leaves the deck padding {deck_box:?}"
            );
            let elapsed = box_of(&only(app, "SeekRow::elapsed-cell"));
            let bar = box_of(&only(app, "SeekRow::seek-touch"));
            let total = box_of(&only(app, "SeekRow::total-cell"));
            assert!(
                (bar.0 - (elapsed.0 + elapsed.2) - CONTROL_GAP).abs() < 0.5,
                "at {width} px and {scale} scale the gap before the bar is {} px instead of {CONTROL_GAP}",
                bar.0 - (elapsed.0 + elapsed.2)
            );
            assert!(
                (total.0 - (bar.0 + bar.2) - CONTROL_GAP).abs() < 0.5,
                "at {width} px and {scale} scale the gap after the bar is {} px instead of {CONTROL_GAP}",
                total.0 - (bar.0 + bar.2)
            );
            assert!(
                bar.2 > 0.0 && bar.3 >= TARGET_SIZE,
                "at {width} px and {scale} scale the bar is {} by {} px",
                bar.2,
                bar.3
            );
        }
        let small_total = box_of(&only(&small, "SeekRow::total-cell"));
        let large_total = box_of(&only(&large, "SeekRow::total-cell"));
        assert!(
            large_total.2 > small_total.2 + 1.0,
            "at {width} px the clock cell is {} px wide at 100 percent and {} px at 200 percent",
            small_total.2,
            large_total.2
        );
        let small_text = text_boxes(&seek_row(&shown_deck(&small)));
        let large_text = text_boxes(&seek_row(&shown_deck(&large)));
        let small_height = small_text
            .iter()
            .map(|(_x, _y, _w, height)| return *height)
            .fold(0.0_f32, f32::max);
        let large_height = large_text
            .iter()
            .map(|(_x, _y, _w, height)| return *height)
            .fold(0.0_f32, f32::max);
        assert!(
            large_height > small_height + 1.0,
            "at {width} px the clock text is {small_height} px high at 100 percent and {large_height} px at 200 percent"
        );
    }
}

/// The seek row grows taller than the 48 px target at a text size whose clock line needs more room.
#[test]
fn the_seek_row_grows_taller_when_its_clock_line_needs_more_room() {
    let small = window_at(443.0, 1.0);
    let huge = window_at(443.0, 4.0);
    let small_row = box_of(&seek_row(&shown_deck(&small)));
    let huge_row = box_of(&seek_row(&shown_deck(&huge)));
    assert!(
        huge_row.3 > small_row.3 + 1.0,
        "the seek row is {} px high at 100 percent and {} px at 400 percent",
        small_row.3,
        huge_row.3
    );
}

/// The clocks keep their widths over a whole minute and across 9:59 to 10:00,
/// so the bar never jitters while the
/// seconds run.
#[test]
fn the_clocks_keep_their_width_over_a_minute_and_across_9_59_to_10_00() {
    let (app, _host) = fresh_window_at(850.0, WINDOW_HEIGHT);
    load_library(&app);
    settle();
    apply_update(
        &app,
        &Update::NowPlaying {
            index: Some(1),
            name: "Abba/02 Fernando.mp3".to_owned(),
            duration: 700.0,
        },
    );
    settle();
    let bar_before = box_of(&only(&app, "SeekRow::seek-touch"));
    let elapsed_before = box_of(&only(&app, "SeekRow::elapsed-cell"));
    let total_before = box_of(&only(&app, "SeekRow::total-cell"));
    for second in 540..=660_u32 {
        apply_update(&app, &Update::Position(f64::from(second)));
        settle();
        assert_eq!(
            box_of(&only(&app, "SeekRow::seek-touch")),
            bar_before,
            "the bar moved at {second} seconds"
        );
        assert_eq!(
            box_of(&only(&app, "SeekRow::elapsed-cell")),
            elapsed_before,
            "the elapsed clock cell moved at {second} seconds"
        );
        assert_eq!(
            box_of(&only(&app, "SeekRow::total-cell")),
            total_before,
            "the total clock cell moved at {second} seconds"
        );
    }
    apply_update(&app, &Update::Position(599.0));
    settle();
    let at_9_59 = box_of(&only(&app, "SeekRow::seek-touch"));
    apply_update(&app, &Update::Position(600.0));
    settle();
    let at_10_00 = box_of(&only(&app, "SeekRow::seek-touch"));
    assert_eq!(at_9_59, at_10_00, "the bar moved from 9:59 to 10:00");
}

/// At 200 percent text in the 443 px window the clocks leave the bar wide enough to aim at,
/// even for a song whose
/// clock needs two minute places.
#[test]
fn the_bar_stays_wide_enough_to_aim_at_200_percent_in_the_narrow_window() {
    let app = window_at(443.0, 2.0);
    for (label, duration) in [("3:20", 200.0_f64), ("100:00", 6000.0)] {
        apply_update(
            &app,
            &Update::NowPlaying {
                index: Some(1),
                name: "Abba/02 Fernando.mp3".to_owned(),
                duration,
            },
        );
        settle();
        let bar = box_of(&only(&app, "SeekRow::seek-touch"));
        println!(
            "seek bar width at 443 px and 200 percent for {label}: {} px",
            bar.2
        );
        assert!(
            bar.2 >= TARGET_SIZE,
            "at 443 px and 200 percent for {label} the bar is {} px wide",
            bar.2
        );
        let elapsed = box_of(&only(&app, "SeekRow::elapsed-text"));
        let total = box_of(&only(&app, "SeekRow::total-text"));
        assert!(
            elapsed.0 + elapsed.2 <= bar.0 + 0.5 && total.0 >= bar.0 + bar.2 - 0.5,
            "for {label} the clocks at {elapsed:?} and {total:?} overlap the bar {bar:?}"
        );
    }
}

/// Every seek target is at least 48 by 48 px at both text sizes and every width.
#[test]
fn every_seek_target_is_at_least_48_by_48() {
    for width in WIDTHS {
        for scale in [1.0_f32, 2.0_f32] {
            let app = window_at(width, scale);
            let deck = shown_deck(&app);
            let row = seek_row(&deck);
            let row_box = box_of(&row);
            assert!(
                row_box.3 >= TARGET_SIZE,
                "at {width} px and {scale} scale the seek row is {} px high",
                row_box.3
            );
            for id in ["SeekRow::seek-touch", "SeekRow::seek-stop"] {
                let element = only(&app, id);
                let size = element.size();
                assert!(
                    size.width >= TARGET_SIZE && size.height >= TARGET_SIZE,
                    "at {width} px and {scale} scale {id} is {} by {} px",
                    size.width,
                    size.height
                );
            }
        }
    }
}

/// A made-up upright fold beside the wide deck keeps the seek row's clocks and bar clear of it.
#[test]
fn nothing_in_the_seek_row_crosses_an_upright_fold() {
    for width in [850.0_f32, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            load_library(&app);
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
            let deck = shown_deck(&app);
            let deck_box = box_of(&deck);
            let row = seek_row(&deck);
            let limit = split_x - FOLD_CLEARANCE;
            for (x, y, text_width, text_height) in text_boxes(&row) {
                assert!(
                    x >= deck_box.0 - 0.5 && x + text_width <= limit + 0.5,
                    "at {width} px and {scale} scale a seek text at x {x}..{} y {y}..{} crosses the fold clear limit {limit}",
                    x + text_width,
                    y + text_height
                );
            }
            for id in ["SeekRow::seek-touch", "SeekRow::seek-stop"] {
                let (x, y, target_width, target_height) = box_of(&only(&app, id));
                assert!(
                    x >= deck_box.0 - 0.5 && x + target_width <= limit + 0.5,
                    "at {width} px and {scale} scale {id} at x {x}..{} y {y}..{} crosses the fold clear limit {limit}",
                    x + target_width,
                    y + target_height
                );
            }
        }
    }
}

/// The keyboard reaches the deck's controls in the same order at every width and text size,
/// and the seek bar keeps
/// its own keys.
#[test]
fn the_keyboard_reaches_the_seek_row_in_the_same_order_at_every_width_and_text_size() {
    let folded = [
        "folder-trigger",
        "open-pill",
        "track-list",
        "seek",
        "previous",
        "play",
        "next",
        "mode-group",
        "search",
        "settings",
    ];
    let unfolded = [
        "open-pill",
        "folder-list",
        "track-list",
        "seek",
        "previous",
        "play",
        "next",
        "mode-group",
        "search",
        "settings",
    ];
    for width in WIDTHS {
        for scale in [1.0_f32, 2.0_f32] {
            let (app, host) = fresh_window_at(width, WINDOW_HEIGHT);
            load_library(&app);
            set_text_scale(&app, scale);
            settle();
            advance(200);
            let expected = if width < 600.0 { &folded } else { &unfolded };
            let mut labels: Vec<String> = Vec::new();
            for _ in 0..expected.len() {
                tap(&app, "Tab");
                labels.push(focus_label(&app));
            }
            assert_eq!(
                labels, expected,
                "at {width} px and {scale} scale the controls are reached in another order"
            );
            while focus_label(&app) != "seek" {
                tap(&app, "Tab");
            }
            host.clear();
            tap(&app, "Left");
            tap(&app, "Right");
            tap(&app, "Home");
            tap(&app, "End");
            assert_eq!(
                host.sent_texts(),
                ["seek 95", "seek 105", "seek 0", "seek 200"],
                "at {width} px and {scale} scale the seek bar's own keys changed"
            );
        }
    }
}

/// A screen reader hears the same seek bar and clocks at every width and text size.
#[test]
fn a_screen_reader_hears_the_same_seek_row_at_every_width_and_text_size() {
    for width in WIDTHS {
        for scale in [1.0_f32, 2.0_f32] {
            let app = window_at(width, scale);
            let stop = only(&app, "SeekRow::seek-stop");
            assert_eq!(
                stop.accessible_role(),
                Some(AccessibleRole::Slider),
                "at {width} px and {scale} scale"
            );
            assert_eq!(stop.accessible_label().as_deref(), Some("Track position"));
            assert_eq!(stop.accessible_value().as_deref(), Some("1:40 of 3:20"));
            assert_eq!(stop.accessible_value_minimum(), Some(0.0));
            assert_eq!(stop.accessible_value_maximum(), Some(200.0));
            let expected_description = if cfg!(target_os = "linux") {
                "1:40 of 3:20"
            } else {
                ""
            };
            assert_eq!(
                stop.accessible_description().as_deref().unwrap_or_default(),
                expected_description,
                "at {width} px and {scale} scale the slider's description changed"
            );
            for id in ["SeekRow::elapsed-text", "SeekRow::total-text"] {
                let clock = only(&app, id);
                assert_eq!(
                    clock.accessible_role(),
                    Some(AccessibleRole::None),
                    "at {width} px and {scale} scale {id} adds accessible text"
                );
                assert_eq!(clock.accessible_label(), None);
            }
        }
    }
}
