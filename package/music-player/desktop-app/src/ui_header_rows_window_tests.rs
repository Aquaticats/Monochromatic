//! Window tests of the player's header rows:
//! their growth with the system text size,
//! their 48 by 48 controls,
//! their clearance of an upright and a lying fold,
//! and the names a screen reader hears there.
//!
//! What:
//! each test builds the real window at a folded and an unfolded width,
//! sets a system text scale and a folder name,
//! and reads the boxes and accessibility of the header elements.
//! Why:
//! a header that is fixed at 56 px or placed by typed coordinates stops centring its controls at a larger text
//! size,
//! and a header whose row does not move off a lying fold leaves its text and controls on the band.

/// Imports the accessible role for the control checks.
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

/// Imports the window under test.
use crate::AppWindow;
/// Imports the window helpers.
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    load_library,
    settle,
};

/// The widths the header is checked at:
/// the folded cover,
/// an ordinary unfolded window,
/// and a wide unfolded one.
const WIDTHS: [f32; 3] = [443.0, 850.0, 1100.0];
/// The window height of the header checks.
const WINDOW_HEIGHT: f32 = 900.0;
/// The system text scales the header keeps its controls centred at.
const SCALES: [f32; 2] = [1.0, 2.0];
/// A text scale tall enough to make the header row taller than its 56 px minimum.
const TALL_SCALE: f32 = 3.0;
/// An invented folder name with room to be cut in either layout.
const FOLDER_TITLE: &str = "Aster Vale 1972 to 1982 Remastered Deluxe Edition";
/// The smallest side a hit area may have.
const TARGET_SIZE: f32 = 48.0;

/// What:
/// `window_at` builds the player at `width` with invented folders and text at `scale`.
/// Why:
/// the header reads its titles and sizes from the screen state and the shared text scale table.
fn window_at(
    width: f32,
    scale: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
    load_library(&app);
    app.set_folded_title(FOLDER_TITLE.into());
    app.set_folder_title(FOLDER_TITLE.into());
    app.set_library_name(FOLDER_TITLE.into());
    crate::ui_text_scale::set_text_scale(&app, scale);
    settle();
    advance(200);
    return app;
}

/// What:
/// `box_of` gives an element's window position and size as `(x, y, width, height)`.
/// Why:
/// the header checks compare the box with the fold band and with its header row.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `header_roots` lists the header components the window holds.
/// Why:
/// the folded cover has its top row and the unfolded layout its two pane headers,
/// and all of them share the action buttons.
fn header_roots(app: &AppWindow) -> Vec<ElementHandle> {
    return [
        "CoverTopRow",
        "UnfoldedFoldersHeader",
        "UnfoldedTrackHeader",
        "HeaderActions",
    ]
    .into_iter()
    .flat_map(|name| return ElementHandle::find_by_element_type_name(app, name))
    .filter(|element| {
        let (_x, _y, width, height) = box_of(element);
        return width > 0.0 && height > 0.0 && element.computed_opacity() > 0.05;
    })
    .collect();
}

/// What:
/// `header_text_and_controls` lists the boxes of every visible text and focus stop in the header rows.
/// Why:
/// a listener meets text and controls,
/// and neither may sit on a fold band.
fn header_text_and_controls(app: &AppWindow) -> Vec<(f32, f32, f32, f32)> {
    let mut boxes: Vec<(f32, f32, f32, f32)> = Vec::new();
    for root in header_roots(app) {
        for element in root
            .query_descendants()
            .match_inherits("Text")
            .find_all()
            .into_iter()
            .chain(
                root.query_descendants()
                    .match_inherits("FocusStop")
                    .find_all(),
            )
        {
            let (x, y, width, height) = box_of(&element);
            if width <= 0.0 || height <= 0.0 || element.computed_opacity() <= 0.05 {
                continue;
            }
            boxes.push((x, y, width, height));
        }
    }
    return boxes;
}

/// What:
/// `only_type` gives the one visible element of `name` in the window.
/// Why:
/// each layout has one active header row whose box the controls must lie in.
fn only_type(
    app: &AppWindow,
    name: &str,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_element_type_name(app, name)
        .filter(|element| return element.computed_opacity() > 0.05 && box_of(element).3 > 1.0)
        .collect();
    assert_eq!(found.len(), 1, "exactly one visible {name}");
    return found.remove(0);
}

/// What:
/// `active_header` gives the header row at `width`.
/// Why:
/// the folded cover has the cover row and the unfolded window has its track header on the right.
fn active_header(
    app: &AppWindow,
    width: f32,
) -> ElementHandle {
    if width < 600.0 {
        return only_type(app, "CoverTopRow");
    }
    return only_type(app, "UnfoldedTrackHeader");
}

/// What:
/// `lying_fold` makes a lying fold across the whole window at `centre_y`,
/// `height` logical pixels tall.
/// Why:
/// the window takes the same fold answer the system adapter writes.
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

/// What:
/// `upright_fold` makes an upright fold of `width` logical pixels centred at `centre_x`.
/// Why:
/// an upright fold moves the two-pane split and keeps pane text and controls clear of its crease.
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

/// A lying fold across the header rows moves all their text and controls off its band at each width and text size.
#[test]
fn a_lying_fold_moves_the_header_rows_off_its_band_at_each_width_and_text_size() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = window_at(width, scale);
            let fold = lying_fold(30.0, 40.0, width);
            let band = music_player::fold::lying_band(&fold, width, WINDOW_HEIGHT)
                .expect("the lying fold crosses the window");
            assert!(
                !header_text_and_controls(&app).is_empty(),
                "the header draws text and controls at {width} px and {scale} scale"
            );
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let after = header_text_and_controls(&app);
            for (x, top, text_width, text_height) in &after {
                let bottom = top + text_height;
                let touches = bottom > band.0 + 0.5 && *top < band.1 - 0.5;
                assert!(
                    !touches,
                    "at {width} px and {scale} scale a header box at x {x}, y {top}..{bottom} (width {text_width}) sits on the lying fold band {band:?}"
                );
            }
            assert!(
                after
                    .iter()
                    .any(|(_x, top, _width, _height)| return *top >= band.1 - 0.5),
                "at {width} px and {scale} scale the header rows moved below the lying band {band:?}"
            );
        }
    }
}

/// An upright fold keeps every header text and control clear of its crease at each width and text size.
#[test]
fn an_upright_fold_keeps_the_header_text_and_controls_clear_at_each_width_and_text_size() {
    for width in WIDTHS {
        let centre = width / 2.0;
        let fold = upright_fold(centre, 100.0, WINDOW_HEIGHT);
        let split_x = centre.round();
        let clearance = 50.0;
        for scale in SCALES {
            let app = window_at(width, scale);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let left_limit = split_x - clearance;
            let right_limit = split_x + clearance;
            for (x, y, box_width, box_height) in header_text_and_controls(&app) {
                if width < 600.0 {
                    continue;
                }
                let left_pane = x < split_x;
                if left_pane {
                    assert!(
                        x + box_width <= left_limit + 0.5,
                        "at {width} px and {scale} scale a left header box at y {y}..{} ends at {} past the crease limit {left_limit}",
                        y + box_height,
                        x + box_width
                    );
                } else {
                    assert!(
                        x >= right_limit - 0.5,
                        "at {width} px and {scale} scale a right header box at y {y}..{} starts at {x} before the crease limit {right_limit}",
                        y + box_height
                    );
                }
            }
        }
    }
}

/// The header rows grow with their text,
/// keep each control at least 48 by 48,
/// and centre the actions in the row.
#[test]
fn the_header_rows_grow_with_their_text_and_centre_their_actions() {
    for width in [850.0, 1100.0] {
        let short = window_at(width, 1.0);
        let short_height = box_of(&active_header(&short, width)).3;
        let doubled = window_at(width, 2.0);
        let doubled_height = box_of(&active_header(&doubled, width)).3;
        assert!(
            doubled_height > short_height + 0.5,
            "at {width} px the header grows from {short_height} px to {doubled_height} px at 2 scale"
        );
    }
    for width in WIDTHS {
        let short = window_at(width, 1.0);
        let short_height = box_of(&active_header(&short, width)).3;

        let tall = window_at(width, TALL_SCALE);
        let header = active_header(&tall, width);
        let (header_x, header_y, _header_width, header_height) = box_of(&header);
        assert!(
            header_height > short_height + 0.5,
            "at {width} px the header grows from {short_height} px to {header_height} px at {TALL_SCALE} scale"
        );
        let actions = ElementHandle::find_by_element_type_name(&tall, "HeaderActions")
            .next()
            .expect("the header actions are drawn");
        let stops: Vec<ElementHandle> = actions
            .query_descendants()
            .match_inherits("FocusStop")
            .find_all();
        assert_eq!(stops.len(), 2, "search and settings are the action stops");
        for stop in stops {
            let (x, y, stop_width, stop_height) = box_of(&stop);
            assert!(
                stop_width >= TARGET_SIZE && stop_height >= TARGET_SIZE,
                "the {} target is {stop_width} by {stop_height}",
                stop.id().unwrap_or_default()
            );
            assert!(
                x >= header_x - 0.5 && x + stop_width <= header_x + box_of(&header).2 + 0.5,
                "the {} target lies within the header width",
                stop.id().unwrap_or_default()
            );
            let stop_center = y + stop_height / 2.0;
            let header_center = header_y + header_height / 2.0;
            assert!(
                (stop_center - header_center).abs() <= 0.75,
                "at {width} px and {TALL_SCALE} scale the {} target centre {stop_center} sits off the header centre {header_center}",
                stop.id().unwrap_or_default()
            );
        }
    }
}

/// Every header button is at least 48 by 48 at each width and text size,
/// and a screen reader hears the same names there.
#[test]
fn every_header_button_is_48_by_48_and_named_at_each_width_and_text_size() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = window_at(width, scale);
            let mut names: Vec<String> = Vec::new();
            let roots = header_roots(&app);
            for root in &roots {
                for stop in root
                    .query_descendants()
                    .match_inherits("FocusStop")
                    .find_all()
                {
                    let (_x, _y, stop_width, stop_height) = box_of(&stop);
                    assert!(
                        stop_width >= TARGET_SIZE && stop_height >= TARGET_SIZE,
                        "at {width} px and {scale} scale the {} target is {stop_width} by {stop_height}",
                        stop.id().unwrap_or_default()
                    );
                    if stop.accessible_role() == Some(AccessibleRole::Button)
                        && let Some(label) = stop.accessible_label()
                    {
                        names.push(label.to_string());
                    }
                }
            }
            names.sort();
            names.dedup();
            let mut expected: Vec<&str> = vec!["Open folder", "Search music", "Settings"];
            if width < 600.0 {
                expected.push("Folder: Aster Vale 1972 to 1982 Remastered Deluxe Edition");
            }
            expected.sort();
            assert_eq!(names, expected, "at {width} px and {scale} scale");
        }
    }
}
