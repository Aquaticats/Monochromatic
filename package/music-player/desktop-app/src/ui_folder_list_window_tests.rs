//! Window tests of the folder list and its strip of letters:
//! its rows grow with the text,
//! every control is at least 48 by 48,
//! nothing stays on an upright or a lying fold's band,
//! the keyboard reaches its controls in the same order,
//! and a screen reader hears the same list at every width and text size.
//!
//! What:
//! each test builds the real window at a folded,
//! an ordinary unfolded and a wide width,
//! loads invented folders with long and Japanese names,
//! sets the system text scale and a made-up fold,
//! and reads the drawn boxes and accessibility of the folder list.
//! Why:
//! a row placed by typed coordinates stops growing with its text,
//! and a folder list that ignores a fold leaves letters and folder names on the hinge band.

use i_slint_backend_testing::ElementHandle;
use music_player::command::Update;
use music_player::fold::{
    Fold,
    FoldAnswer,
    FoldBounds,
    FoldOcclusion,
    FoldOrientation,
};
use slint::ComponentHandle;

use crate::AppWindow;
use crate::ui_test_support::{
    advance,
    focus_label,
    fresh_window_at,
    settle,
    tap,
};

/// The widths the folder list is checked at:
/// the folded cover,
/// an ordinary unfolded window and a wide unfolded one.
const WIDTHS: [f32; 3] = [443.0, 850.0, 1100.0];
/// Height of the window of these checks.
const WINDOW_HEIGHT: f32 = 900.0;
/// The system text scales checked.
const SCALES: [f32; 2] = [1.0, 2.0];
/// A text scale tall enough that a rail letter needs more than the 48 px touch target.
const TALL_SCALE: f32 = 3.0;
/// The smallest side a hit area may have.
const TARGET_SIZE: f32 = 48.0;
/// Height of the made-up lying fold,
/// in logical pixels.
const FOLD_HEIGHT: f32 = 40.0;

/// An invented folder library with many letters,
/// long names and Japanese names.
fn invented_folders() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for letter in ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L'] {
        names.push(format!("{letter}lder/01 Song.flac"));
    }
    names.push(
        "Cedar An invented folder name that takes two lines in the picker at the ordinary size/01 Song.flac"
            .to_owned(),
    );
    names.push("音楽/01 Song.flac".to_owned());
    names.push("Zed/01 Song.flac".to_owned());
    return names;
}

/// Gives the window the given names and makes the first folder current.
fn load_names(
    app: &AppWindow,
    names: &[String],
) {
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(app, &Update::Library(paths.into()));
    crate::ui_screen::apply_update(app, &Update::Queue(names.to_vec().into()));
    crate::ui_screen::apply_update(
        app,
        &Update::NowPlaying {
            index: Some(0),
            name: names[0].clone(),
            duration: 200.0,
        },
    );
    settle();
}

/// Gives the window the invented library and makes its first folder current.
fn load_folders(app: &AppWindow) {
    let names: Vec<String> = invented_folders();
    load_names(app, &names);
}

/// Builds the real window at `width` and `scale` with `names`,
/// opens the picker when folded,
/// and projects the list.
fn picker_with(
    width: f32,
    scale: f32,
    names: &[String],
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
    load_names(&app, names);
    if width < 600.0 {
        app.invoke_toggle_picker(false);
        advance(300);
    }
    crate::ui_text_scale::set_text_scale(&app, scale);
    crate::ui_screen::project(&app);
    settle();
    advance(300);
    return app;
}

/// Builds the real window at `width` and `scale` with the invented library.
fn picker_at(
    width: f32,
    scale: f32,
) -> AppWindow {
    let names: Vec<String> = invented_folders();
    return picker_with(width, scale, &names);
}

/// Gives an element's window position and size as `(x, y, width, height)`.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// Gives every visible element of the folder picker that has `id`.
fn visible_in_picker(
    app: &AppWindow,
    id: &str,
) -> Vec<ElementHandle> {
    let window_width: f32 = app.window().size().width as f32 / app.window().scale_factor();
    return ElementHandle::find_by_element_id(app, id)
        .filter(|element| {
            let (x, _y, width, height) = box_of(element);
            return width > 0.0
                && height > 0.0
                && x < window_width
                && element.computed_opacity() > 0.05;
        })
        .collect();
}

/// Gives the visible box of every text and control of the folder picker.
fn list_text_and_controls(app: &AppWindow) -> Vec<(f32, f32, f32, f32)> {
    let window_width: f32 = app.window().size().width as f32 / app.window().scale_factor();
    let mut boxes: Vec<(f32, f32, f32, f32)> = Vec::new();
    for element in ElementHandle::find_by_element_id(app, "FolderPickerPane::names-flick")
        .chain(ElementHandle::find_by_element_id(
            app,
            "FolderPickerPane::rail",
        ))
        .filter(|element| {
            let (x, _y, width, height) = box_of(element);
            return width > 0.0
                && height > 0.0
                && x < window_width
                && element.computed_opacity() > 0.05;
        })
    {
        let mut parts: Vec<ElementHandle> = Vec::new();
        parts.extend(
            element
                .query_descendants()
                .match_inherits("Text")
                .find_all(),
        );
        parts.extend(
            element
                .query_descendants()
                .match_inherits("TouchArea")
                .find_all(),
        );
        for part in parts {
            let (x, y, width, height) = box_of(&part);
            if width <= 0.0 || height <= 0.0 || part.computed_opacity() <= 0.05 {
                continue;
            }
            boxes.push((x, y, width, height));
        }
    }
    return boxes;
}

/// Gives the accessible words a visible element carries.
fn spoken_words(element: &ElementHandle) -> Option<String> {
    let label: String = element.accessible_label()?.to_string();
    if label.is_empty() {
        return None;
    }
    return Some(label);
}

/// A made-up lying fold across the whole window width at `centre_y`.
fn lying_fold(
    centre_y: f32,
    height: f32,
    width: f32,
) -> FoldAnswer {
    return FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: 0.0,
            top: centre_y - height / 2.0,
            right: width,
            bottom: centre_y + height / 2.0,
        },
        orientation: FoldOrientation::Lying,
        separating: true,
        occlusion: FoldOcclusion::Hides,
    });
}

/// A made-up upright fold of `width` logical pixels centred at `centre_x`.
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

/// A lying fold across the folder list moves its folder names and rail letters off the band at every width and text
/// size.
#[test]
fn a_lying_fold_moves_the_folder_list_off_its_band_at_every_width_and_text_size() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = picker_at(width, scale);
            let name_touches: Vec<ElementHandle> =
                visible_in_picker(&app, "FolderPickerPane::name-touch");
            let first_row: (f32, f32, f32, f32) = name_touches
                .iter()
                .map(box_of)
                .find(|(_x, y, _width, height)| return *y > 60.0 && *height > 0.0)
                .expect("a folder name is drawn below the header");
            let centre: f32 = first_row.1 + first_row.3 / 2.0;
            let fold = lying_fold(centre, FOLD_HEIGHT, width);
            let band = music_player::fold::lying_band(&fold, width, WINDOW_HEIGHT)
                .expect("the lying fold crosses the window");
            assert!(
                !list_text_and_controls(&app).is_empty(),
                "the folder list draws text and controls at {width} px and {scale} scale"
            );
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let after = list_text_and_controls(&app);
            for (x, y, box_width, box_height) in &after {
                let top = *y;
                let bottom = *y + *box_height;
                let touches = bottom > band.0 + 0.5 && top < band.1 - 0.5;
                assert!(
                    !touches,
                    "at {width} px and {scale} scale a folder list box at x {x}, y {top}..{bottom} (width {box_width}, height {box_height}) sits on the lying fold band {band:?}"
                );
            }
            assert!(
                after
                    .iter()
                    .any(|(_x, y, _width, _height)| return *y >= band.1 - 0.5),
                "at {width} px and {scale} scale the folder list moved below the lying band {band:?}"
            );
        }
    }
}

/// An upright fold beside the wide folder list keeps its folder names and rail letters clear of the crease at every
/// text size.
#[test]
fn an_upright_fold_keeps_the_wide_folder_list_clear_of_its_band_at_each_text_size() {
    for width in [850.0_f32, 1100.0_f32] {
        let centre = width * 0.43;
        let fold = upright_fold(centre, 100.0, WINDOW_HEIGHT);
        let split_x = centre.round();
        let clearance = 50.0;
        for scale in SCALES {
            let app = picker_at(width, scale);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let left_limit = split_x - clearance;
            for (x, y, box_width, box_height) in list_text_and_controls(&app) {
                assert!(
                    x + box_width <= left_limit + 0.5,
                    "at {width} px and {scale} scale a folder list box at y {y}..{} ends at {} past the crease limit {left_limit}",
                    y + box_height,
                    x + box_width
                );
            }
        }
    }
}

/// The folder name rows and rail cells grow with their text.
#[test]
fn the_folder_name_rows_and_rail_cells_grow_with_the_text() {
    for width in [443.0_f32, 850.0_f32] {
        let small = picker_at(width, 1.0);
        let large = picker_at(width, 2.0);
        let small_row: f32 = visible_in_picker(&small, "FolderPickerPane::name-touch")
            .iter()
            .map(box_of)
            .map(|(_x, _y, _w, height)| return height)
            .fold(0.0_f32, f32::max);
        let large_row: f32 = visible_in_picker(&large, "FolderPickerPane::name-touch")
            .iter()
            .map(box_of)
            .map(|(_x, _y, _w, height)| return height)
            .fold(0.0_f32, f32::max);
        assert!(
            large_row > small_row + 1.0,
            "at {width} px the tallest folder name row is {small_row} px at 100 percent and {large_row} px at 200 percent"
        );
        let tall = picker_at(width, TALL_SCALE);
        let small_cell: f32 = visible_in_picker(&small, "FolderPickerPane::cell-touch")
            .iter()
            .map(box_of)
            .map(|(_x, _y, _w, height)| return height)
            .fold(0.0_f32, f32::max);
        let tall_cell: f32 = visible_in_picker(&tall, "FolderPickerPane::cell-touch")
            .iter()
            .map(box_of)
            .map(|(_x, _y, _w, height)| return height)
            .fold(0.0_f32, f32::max);
        assert!(
            tall_cell > small_cell + 1.0,
            "at {width} px a rail cell is {small_cell} px at 100 percent and {tall_cell} px at 300 percent"
        );
    }
}

/// Every button of the folder list is at least 48 by 48 px at every width and text size.
#[test]
fn every_button_of_the_folder_list_is_at_least_48_by_48() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = picker_at(width, scale);
            for id in [
                "FolderPickerPane::cell-touch",
                "FolderPickerPane::name-touch",
            ] {
                let found = visible_in_picker(&app, id);
                assert!(
                    !found.is_empty(),
                    "the folder list has {id} at {width} px and {scale} scale"
                );
                for element in found {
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
}

/// The keyboard reaches the folder list's controls in the same order at both text sizes.
#[test]
fn the_keyboard_reaches_each_control_in_the_same_order() {
    for width in WIDTHS {
        let labels_at = |scale: f32| -> Vec<String> {
            let app = picker_at(width, scale);
            let mut labels: Vec<String> = Vec::new();
            for _ in 0..14 {
                tap(&app, "Tab");
                settle();
                advance(160);
                labels.push(focus_label(&app));
            }
            return labels;
        };
        let small: Vec<String> = labels_at(1.0);
        let large: Vec<String> = labels_at(2.0);
        assert_eq!(
            small, large,
            "at {width} px the Tab order changed with the text size"
        );
        assert!(
            small.iter().any(|label| return label == "folder-list"),
            "at {width} px Tab reaches the folder list: {small:?}"
        );
    }
}

/// A screen reader hears the same folder list at both text sizes,
/// with its rail letters,
/// folder names and current
/// folder description.
#[test]
fn a_screen_reader_hears_the_same_at_every_width_and_text_size() {
    let names: Vec<String> = ["Alder", "Birch", "Cedar", "Zed"]
        .into_iter()
        .map(|folder| return format!("{folder}/01 Song.flac"))
        .collect();
    for width in WIDTHS {
        let words_at = |scale: f32| -> Vec<String> {
            let app = picker_with(width, scale, &names);
            let mut words: Vec<String> = Vec::new();
            for element in ElementHandle::find_by_element_id(&app, "FolderPickerPane::name-touch")
                .chain(ElementHandle::find_by_element_id(
                    &app,
                    "FolderPickerPane::cell-touch",
                ))
                .chain(ElementHandle::find_by_element_id(
                    &app,
                    "FolderPickerPane::list-stop",
                ))
                .filter(|element| {
                    let (x, _y, box_width, box_height) = box_of(element);
                    return box_width > 0.0
                        && box_height > 0.0
                        && x < width
                        && element.computed_opacity() > 0.05;
                })
            {
                if let Some(label) = spoken_words(&element) {
                    words.push(label);
                }
            }
            words.sort();
            words.dedup();
            return words;
        };
        let small: Vec<String> = words_at(1.0);
        let large: Vec<String> = words_at(2.0);
        assert_eq!(
            small, large,
            "at {width} px the spoken folder list changed with the text size"
        );
        assert!(
            small.contains(&"Folders".to_owned()),
            "at {width} px the list is named Folders: {small:?}"
        );
        assert!(
            small.contains(&"Alder".to_owned()),
            "at {width} px the folder names are spoken: {small:?}"
        );
        let app = picker_with(width, 1.0, &names);
        let current: Vec<String> =
            ElementHandle::find_by_element_id(&app, "FolderPickerPane::name-touch")
                .filter_map(|element| return element.accessible_description())
                .map(|description| return description.to_string())
                .collect();
        assert!(
            current
                .iter()
                .any(|description| return description == "Current folder"),
            "at {width} px the current folder is described: {current:?}"
        );
    }
}
