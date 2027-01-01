//! Window tests of the transport deck's heading (D150,
//! D207,
//! D214):
//! the heading grows with its text and its state glyph,
//! its two press areas are each at least 48 by 48,
//! a lying and an upright fold keep its texts and targets clear,
//! the deck's controls keep their keyboard order,
//! and a screen reader hears the same heading at every width and text size.
//!
//! What:
//! each test builds `DeckGeometryWindow` or the real `AppWindow` on the testing backend,
//! sets invented names and a system text scale,
//! and reads element boxes,
//! accessibility and the keyboard focus order.
//! Why:
//! a heading that is fixed at a small target or a typed height,
//! or that leaves a fold to cut its words,
//! is a state a listener meets in the running window.

/// Imports the accessible role for the target and spoken-content checks.
use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
/// Imports the fold answer the window reads.
use music_player::fold::{
    Fold,
    FoldAnswer,
    FoldBounds,
    FoldOcclusion,
    FoldOrientation,
};
/// Imports the component handle that gives windows their `set_` methods and globals.
use slint::ComponentHandle;

/// Imports the window under test.
use crate::AppWindow;
/// Imports the deck fixture window under test.
use crate::DeckGeometryWindow;
/// Imports the window helpers.
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    load_library,
    settle,
    tab_labels,
};

/// The widths the heading is checked at:
/// the folded cover,
/// an ordinary unfolded window,
/// and a wide unfolded one.
const WIDTHS: [f32; 3] = [443.0, 850.0, 1100.0];
/// The window height of the heading checks.
const WINDOW_HEIGHT: f32 = 900.0;
/// The system text scales the heading keeps its controls centred at.
const SCALES: [f32; 2] = [1.0, 2.0];
/// The smallest side a hit area may have.
const TARGET_SIZE: f32 = 48.0;
/// Invented folder name used by the heading checks.
const FOLDER: &str = "Aster Vale";
/// Invented track title used by the heading checks.
const TITLE: &str = "Moonrise";
/// An invented single-letter folder name whose ink is narrower than the 48 px target.
const ONE_LETTER_FOLDER: &str = "Q";
/// An invented single-letter track title whose ink is narrower than the 48 px target.
const ONE_LETTER_TITLE: &str = "W";

/// What:
/// `deck_at` builds the deck fixture window at `width` and `scale`,
/// showing `folder` and `title`.
/// Why:
/// the heading measurements need the deck's own layout without the rest of the player window.
fn deck_at(
    width: f32,
    scale: f32,
    folder: &str,
    title: &str,
    output_missing: bool,
    folder_missing: bool,
) -> DeckGeometryWindow {
    crate::ui_test_support::init_platform();
    let deck = DeckGeometryWindow::new().expect("the deck window builds on the testing backend");
    crate::ui_deck_labels::wire_deck_labels(deck.global::<crate::DeckLabels>());
    deck.window()
        .set_size(slint::LogicalSize::new(width, WINDOW_HEIGHT));
    deck.global::<crate::Theme>().set_scheme_override(1);
    deck.set_playing_folder(folder.into());
    deck.set_playing_title(title.into());
    deck.set_output_missing(output_missing);
    deck.set_folder_missing(folder_missing);
    crate::ui_text_scale::set_text_scale_on(&deck, scale);
    deck.show()
        .expect("the deck window shows on the testing backend");
    settle();
    advance(200);
    return deck;
}

/// What:
/// `box_of` gives an element's position and size in the window as `(x, y, width, height)`.
/// Why:
/// the heading tests compare boxes with each other and with a fold band.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `visible_of_id` gives the one visible element with the qualified id `id`.
/// Why:
/// a hidden duplicate layout cell must not make the count or the box wrong.
fn visible_of_id(
    app: &impl ComponentHandle,
    id: &str,
) -> Vec<(f32, f32, f32, f32)> {
    return ElementHandle::find_by_element_id(app, id)
        .filter(|element| return element.computed_opacity() > 0.05)
        .map(|element| return box_of(&element))
        .filter(|(_x, _y, width, height)| return *width > 0.0 && *height > 0.0)
        .collect();
}

/// What:
/// `heading_box` gives the visible box of the one `DeckHeading` component in the window.
/// Why:
/// its height is what grows with the text and what a fold moves.
fn heading_box(app: &impl ComponentHandle) -> (f32, f32, f32, f32) {
    let mut boxes: Vec<(f32, f32, f32, f32)> =
        ElementHandle::find_by_element_type_name(app, "DeckHeading")
            .filter(|element| return element.computed_opacity() > 0.05)
            .map(|element| return box_of(&element))
            .filter(|(_x, _y, width, height)| return *width > 0.0 && *height > 0.0)
            .collect();
    assert_eq!(
        boxes.len(),
        1,
        "exactly one visible DeckHeading, found {boxes:?}"
    );
    return boxes.remove(0);
}

/// What:
/// `one_id` gives the single visible box with qualified id `id`.
/// Why:
/// a heading reads one title,
/// one subtitle and one target at a time.
fn one_id(
    app: &impl ComponentHandle,
    id: &str,
) -> (f32, f32, f32, f32) {
    let mut boxes = visible_of_id(app, id);
    assert_eq!(boxes.len(), 1, "exactly one visible {id}, found {boxes:?}");
    return boxes.remove(0);
}

/// The heading grows with its text and its state glyph,
/// and the state line stays inside the heading.
#[test]
fn the_deck_heading_grows_with_its_text_and_state_glyph_at_each_width() {
    for width in WIDTHS {
        let small = deck_at(width, 1.0, FOLDER, TITLE, false, false);
        let large = deck_at(width, 2.0, FOLDER, TITLE, false, false);
        let small_heading = heading_box(&small);
        let large_heading = heading_box(&large);
        assert!(
            large_heading.3 > small_heading.3 + 0.5,
            "at {width} px the heading is {small_heading:?} at 100 percent and {large_heading:?} at 200 percent"
        );
        let small_title = one_id(&small, "DeckHeading::title-text");
        let large_title = one_id(&large, "DeckHeading::title-text");
        assert!(
            large_title.3 > small_title.3 + 0.5,
            "at {width} px the title line grows from {small_title:?} to {large_title:?}"
        );
        let small_subtitle = one_id(&small, "DeckHeading::subtitle-text");
        let large_subtitle = one_id(&large, "DeckHeading::subtitle-text");
        assert!(
            large_subtitle.3 > small_subtitle.3 + 0.5,
            "at {width} px the subtitle line grows from {small_subtitle:?} to {large_subtitle:?}"
        );

        let small_state = deck_at(width, 1.0, FOLDER, TITLE, true, false);
        let large_state = deck_at(width, 2.0, FOLDER, TITLE, true, false);
        let small_glyph = one_id(&small_state, "StateLine::state-glyph");
        let large_glyph = one_id(&large_state, "StateLine::state-glyph");
        assert!(
            large_glyph.2 > small_glyph.2 + 0.5 && large_glyph.3 > small_glyph.3 + 0.5,
            "at {width} px the state glyph grows from {small_glyph:?} to {large_glyph:?}"
        );
        let small_words = one_id(&small_state, "StateLine::state-words");
        let large_words = one_id(&large_state, "StateLine::state-words");
        assert!(
            large_words.3 > small_words.3 + 0.5,
            "at {width} px the state words grow from {small_words:?} to {large_words:?}"
        );
        let large_heading_state = heading_box(&large_state);
        for (x, y, word_width, word_height) in visible_of_id(&large_state, "StateLine::state-words")
        {
            assert!(
                x >= large_heading_state.0 - 0.5
                    && x + word_width <= large_heading_state.0 + large_heading_state.2 + 0.5,
                "at {width} px and 200 percent text the state words at x {x}..{} (y {y}..{}) stay inside the heading at {large_heading_state:?}",
                x + word_width,
                y + word_height
            );
        }
    }
}

/// Both heading press areas are at least 48 by 48 for names narrower than that at every width and text size.
#[test]
fn every_deck_heading_button_is_at_least_48_by_48_at_each_width_and_text_size() {
    for width in WIDTHS {
        for scale in SCALES {
            let deck = deck_at(
                width,
                scale,
                ONE_LETTER_FOLDER,
                ONE_LETTER_TITLE,
                false,
                false,
            );
            for id in ["DeckHeading::folder-touch", "DeckHeading::title-touch"] {
                let (x, y, target_width, target_height) = one_id(&deck, id);
                assert!(
                    target_width >= TARGET_SIZE && target_height >= TARGET_SIZE,
                    "at {width} px and {scale} scale {id} at ({x}, {y}) is {target_width} by {target_height} px"
                );
            }
            let folder_button =
                ElementHandle::find_by_element_id(&deck, "DeckHeading::folder-touch")
                    .next()
                    .expect("the folder press area");
            assert_eq!(
                folder_button.accessible_role(),
                Some(AccessibleRole::Button)
            );
            assert_eq!(
                folder_button.accessible_label().as_deref(),
                Some("Show folder of playing track")
            );
            let title_button = ElementHandle::find_by_element_id(&deck, "DeckHeading::title-touch")
                .next()
                .expect("the title press area");
            assert_eq!(title_button.accessible_role(), Some(AccessibleRole::Button));
            assert_eq!(
                title_button.accessible_label().as_deref(),
                Some("Show playing track")
            );
        }
    }
}

/// A lying fold across the heading moves its words and its press areas below the band at every width and text size.
#[test]
fn a_lying_fold_moves_the_deck_heading_off_its_band_at_each_width_and_text_size() {
    for width in WIDTHS {
        for scale in SCALES {
            for (output_missing, folder_missing) in [(false, false), (true, false), (false, true)] {
                let deck = deck_at(width, scale, FOLDER, TITLE, output_missing, folder_missing);
                let title = one_id(&deck, "DeckHeading::title-text");
                let band_top = title.1 - 8.0;
                let band_bottom = title.1 + title.3 + 8.0;
                deck.set_band_top(band_top);
                deck.set_band_bottom(band_bottom);
                settle();
                advance(200);
                let moved_title = one_id(&deck, "DeckHeading::title-text");
                assert!(
                    moved_title.1 >= band_bottom - 0.5,
                    "at {width} px and {scale} scale the title at {moved_title:?} does not move below the band {band_top}..{band_bottom}"
                );
                let mut boxes: Vec<(f32, f32, f32, f32)> =
                    visible_of_id(&deck, "DeckHeading::title-text");
                boxes.extend(visible_of_id(&deck, "DeckHeading::folder-text"));
                boxes.extend(visible_of_id(&deck, "DeckHeading::sep-text"));
                boxes.extend(visible_of_id(&deck, "DeckHeading::subtitle-text"));
                boxes.extend(visible_of_id(&deck, "StateLine::state-words"));
                boxes.extend(visible_of_id(&deck, "StateLine::state-glyph"));
                boxes.extend(visible_of_id(&deck, "DeckHeading::folder-touch"));
                boxes.extend(visible_of_id(&deck, "DeckHeading::title-touch"));
                assert!(!boxes.is_empty(), "the heading draws a box at {width} px");
                for (x, top, box_width, box_height) in boxes {
                    let bottom = top + box_height;
                    let touches = bottom > band_top + 0.5 && top < band_bottom - 0.5;
                    assert!(
                        !touches,
                        "at {width} px and {scale} scale a heading box at x {x}, y {top}..{bottom} (width {box_width}) sits on the lying fold band {band_top}..{band_bottom}"
                    );
                }
            }
        }
    }
}

/// Makes an upright fold of `width` logical pixels centred at `centre_x`,
/// running the whole window height.
fn upright_fold(
    centre_x: f32,
    width: f32,
    height: f32,
) -> FoldAnswer {
    return FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: centre_x - width / 2.0,
            top: 0.0,
            right: centre_x + width / 2.0,
            bottom: height,
        },
        orientation: FoldOrientation::Upright,
        separating: true,
        occlusion: FoldOcclusion::Hides,
    });
}

/// Loads a queue with one invented track and reports it as playing,
/// so the real window shows the heading.
fn load_one_track(
    app: &AppWindow,
    folder: &str,
    title: &str,
) {
    use music_player::command::Update;
    let path = std::path::PathBuf::from("/nonexistent-library")
        .join(folder)
        .join(format!("{title}.flac"));
    let name = format!("{folder}/{title}.flac");
    crate::ui_screen::apply_update(app, &Update::Library(vec![path].into()));
    crate::ui_screen::apply_update(app, &Update::Queue(vec![name.clone()].into()));
    crate::ui_screen::apply_update(
        app,
        &Update::NowPlaying {
            index: Some(0),
            name,
            duration: 200.0,
        },
    );
    crate::ui_screen::apply_update(app, &Update::Position(66.0));
    settle();
}

/// The sideways clearance the deck already keeps from an upright fold keeps the heading clear at both text sizes.
#[test]
fn an_upright_fold_keeps_the_deck_heading_clear_of_its_crease_at_each_width_and_text_size() {
    for width in [850.0, 1100.0] {
        let centre = width / 2.0;
        let fold = upright_fold(centre, 100.0, WINDOW_HEIGHT);
        let split_x = centre.round();
        let clearance = 50.0;
        for scale in SCALES {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            load_one_track(&app, FOLDER, TITLE);
            crate::ui_text_scale::set_text_scale(&app, scale);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let mut boxes = visible_of_id(&app, "DeckHeading::title-text");
            boxes.extend(visible_of_id(&app, "DeckHeading::folder-text"));
            boxes.extend(visible_of_id(&app, "DeckHeading::sep-text"));
            boxes.extend(visible_of_id(&app, "DeckHeading::subtitle-text"));
            assert!(!boxes.is_empty(), "the heading is drawn at {width} px");
            for (x, y, box_width, box_height) in boxes {
                assert!(
                    x + box_width <= split_x - clearance + 0.5,
                    "at {width} px and {scale} scale a heading box at y {y}..{} ends at {}, past the crease limit {}",
                    y + box_height,
                    x + box_width,
                    split_x - clearance
                );
            }
        }
    }
}

/// The deck's controls keep their keyboard order at every width and text size after the heading became a component.
#[test]
fn the_keyboard_reaches_the_deck_controls_in_the_same_order() {
    for width in WIDTHS {
        for scale in SCALES {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            load_library(&app);
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            let labels = tab_labels(&app, 14);
            let start = labels
                .iter()
                .position(|label| return label == "seek")
                .unwrap_or_else(|| panic!("the deck's seek target is reached at {width} px and {scale} scale: {labels:?}"));
            assert_eq!(
                &labels[start..start + 5],
                ["seek", "previous", "play", "next", "mode-group"],
                "at {width} px and {scale} scale"
            );
        }
    }
}

/// What:
/// `accessible_of` lists the role,
/// label and description of each accessible element under `root` that has a label.
/// Why:
/// what a screen reader reads is the accessible tree,
/// not the drawn text.
fn accessible_of(root: &ElementHandle) -> Vec<(AccessibleRole, String, String)> {
    let mut found: Vec<(AccessibleRole, String, String)> = Vec::new();
    for element in root.query_descendants().find_all() {
        if element.computed_opacity() <= 0.05 {
            continue;
        }
        let Some(label) = element.accessible_label() else {
            continue;
        };
        if label.is_empty() {
            continue;
        }
        let role = element.accessible_role().unwrap_or(AccessibleRole::None);
        let description = element
            .accessible_description()
            .unwrap_or_default()
            .to_string();
        found.push((role, label.to_string(), description));
    }
    return found;
}

/// A screen reader hears the same folder,
/// title,
/// line and state at every width and text size.
#[test]
fn a_screen_reader_hears_the_same_heading_at_each_width_and_text_size() {
    for width in WIDTHS {
        for scale in SCALES {
            for (output_missing, folder_missing, words, glyph) in [
                (false, false, "", ""),
                (true, false, "No sound output", "No sound output"),
                (false, true, "Folder not there", "Folder not there"),
            ] {
                let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
                load_one_track(&app, FOLDER, TITLE);
                app.set_sound_output_missing(output_missing);
                app.set_folder_missing(folder_missing);
                crate::ui_text_scale::set_text_scale(&app, scale);
                settle();
                advance(200);
                let heading = ElementHandle::find_by_element_type_name(&app, "DeckHeading")
                    .find(|element| {
                        return element.computed_opacity() > 0.05
                            && box_of(element).2 > 0.0
                            && box_of(element).3 > 0.0;
                    })
                    .expect("the visible heading");
                let subtitle = app.get_deck_subtitle().to_string();
                let spoken = accessible_of(&heading);
                let mut folders: Vec<(AccessibleRole, String, String)> = spoken
                    .iter()
                    .filter(|(role, label, _description)| {
                        return *role == AccessibleRole::Button
                            && label == "Show folder of playing track";
                    })
                    .cloned()
                    .collect();
                assert_eq!(
                    folders,
                    vec![(
                        AccessibleRole::Button,
                        "Show folder of playing track".to_owned(),
                        FOLDER.to_owned()
                    )],
                    "at {width} px and {scale} scale"
                );
                folders.clear();
                let titles: Vec<(AccessibleRole, String, String)> = spoken
                    .iter()
                    .filter(|(role, label, _description)| {
                        return *role == AccessibleRole::Button && label == "Show playing track";
                    })
                    .cloned()
                    .collect();
                assert_eq!(
                    titles,
                    vec![(
                        AccessibleRole::Button,
                        "Show playing track".to_owned(),
                        TITLE.to_owned()
                    )],
                    "at {width} px and {scale} scale"
                );
                let texts: Vec<String> = spoken
                    .iter()
                    .filter(|(role, _label, _description)| {
                        return *role != AccessibleRole::Button;
                    })
                    .map(|(_role, label, _description)| return label.clone())
                    .collect();
                if words.is_empty() {
                    assert_eq!(
                        texts,
                        vec![subtitle.clone()],
                        "at {width} px and {scale} scale the normal line is spoken once"
                    );
                } else {
                    assert_eq!(
                        texts.len(),
                        2,
                        "at {width} px and {scale} scale the state line speaks its place and state: {texts:?}"
                    );
                    assert!(
                        texts.iter().any(|text| return text == words),
                        "at {width} px and {scale} scale the state words {words:?} are spoken: {texts:?} (glyph {glyph:?})"
                    );
                    assert!(
                        texts.iter().any(|text| return text.contains(&subtitle)),
                        "at {width} px and {scale} scale the track's place is spoken: {texts:?}"
                    );
                }
            }
        }
    }
}

/// The state line leaves its dot out when it breaks into two lines and centers both lines on the same axis.
#[test]
fn the_state_line_leaves_its_dot_out_when_it_breaks_and_centers_both_lines() {
    let (app, _host) = fresh_window_at(443.0, 1400.0);
    load_library(&app);
    app.set_playback_mode(1);
    app.set_sound_output_missing(true);
    crate::ui_text_scale::set_text_scale(&app, 2.0);
    settle();
    advance(200);
    let long_subtitle = "12 of 345 -∞ dBTP";
    app.set_deck_subtitle(long_subtitle.into());
    settle();
    advance(200);
    let line = ElementHandle::find_by_element_type_name(&app, "StateLine")
        .find(|element| {
            return element.computed_opacity() > 0.05
                && box_of(element).2 > 0.0
                && box_of(element).3 > 0.0;
        })
        .expect("the visible state line");
    let line_box = box_of(&line);
    let line_center = line_box.0 + line_box.2 / 2.0;
    let mut place: Option<(String, (f32, f32, f32, f32))> = None;
    let mut words: Option<(String, (f32, f32, f32, f32))> = None;
    for text in line.query_descendants().match_inherits("Text").find_all() {
        if text.computed_opacity() <= 0.05 {
            continue;
        }
        let box_found = box_of(&text);
        if box_found.2 <= 0.0 || box_found.3 <= 0.0 {
            continue;
        }
        let label = text.accessible_label().unwrap_or_default().to_string();
        if label.contains("12 of 345") {
            place = Some((label, box_found));
        }
        if label.contains("No sound output") {
            words = Some((label, box_found));
        }
    }
    let (place_label, place_box) = place.expect("the state line draws its place");
    let (words_label, words_box) = words.expect("the state line draws its words");
    assert_eq!(
        place_label,
        format!("{long_subtitle}  ·"),
        "a screen reader keeps hearing the place and its dot"
    );
    assert_eq!(words_label, "No sound output");
    let whole = ElementHandle::find_by_element_id(&app, "StateLine::m-place")
        .next()
        .expect("the whole-line place measure");
    assert!(
        place_box.2 < box_of(&whole).2 - 0.5,
        "the drawn place without its dot is narrower than the same place with it: {place_box:?} against {:?}",
        box_of(&whole)
    );
    let place_center = place_box.0 + place_box.2 / 2.0;
    let words_center = words_box.0 + words_box.2 / 2.0;
    assert!(
        (place_center - line_center).abs() <= 1.0,
        "the place line centers on the line axis {line_center}, not {place_center}: {place_box:?} in {line_box:?}"
    );
    assert!(
        words_box.1 > place_box.1 + place_box.3 - 1.0,
        "the state words take a second line below the place: {place_box:?} and {words_box:?}"
    );
    let glyph = ElementHandle::find_by_element_id(&app, "StateLine::state-glyph")
        .next()
        .expect("the state glyph");
    let glyph_box = box_of(&glyph);
    let state_center = (glyph_box.0 + words_box.0 + words_box.2) / 2.0;
    assert!(
        (state_center - line_center).abs() <= 1.0,
        "the state's glyph and words center on the line axis {line_center}, not {state_center}: {glyph_box:?} and {words_box:?} in {line_box:?}"
    );
}
