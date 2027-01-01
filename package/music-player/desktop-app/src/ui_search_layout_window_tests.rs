//! Window tests of the Search page placed by layouts (D214):
//! that its result rows and status block grow with the system text size,
//! that every button is at least 48 by 48 px,
//! that a lying fold moves the header,
//! the status text and the crossed result row off its band,
//! that an upright fold keeps the page's text and controls clear of its band,
//! that the scrollbar appears only when the results do not fit,
//! that the keyboard reaches each control in the same order,
//! and that a screen reader hears the same page at every width and text size.

use i_slint_backend_testing::{
    AccessibleLiveness,
    AccessibleRole,
    ElementHandle,
};
use music_player::fold::{
    Fold,
    FoldAnswer,
    FoldBounds,
    FoldOcclusion,
    FoldOrientation,
};
use music_player::keymap::ShortcutAction;
use slint::{
    ComponentHandle,
    ModelRc,
    VecModel,
};

use crate::AppWindow;
use crate::ui_render_support::box_of;
use crate::ui_test_shortcuts::press;
use crate::ui_test_support::{
    advance,
    chord,
    focus_label,
    fresh_window_at,
    load_library,
    settle,
    tab_labels,
};

/// The smallest side a hit area may have.
const TARGET_SIZE: f32 = 48.0;
/// Height of the test window,
/// tall enough that the whole status block and several result rows fit.
const WINDOW_HEIGHT: f32 = 900.0;
/// Height of the Search header at the ordinary text size.
const HEADER_HEIGHT: f32 = 72.0;

/// Gives one result row with an invented one-line name and parent folder.
fn row_of(index: i32) -> crate::SearchRow {
    return crate::SearchRow {
        kind: 1,
        title_first: ModelRc::new(VecModel::from(vec![crate::SearchSegment {
            text: format!("Lantern {index}").into(),
            emphasized: false,
        }])),
        title_second: ModelRc::new(VecModel::from(Vec::new())),
        title_cut: false,
        title_full: format!("Lantern {index}").into(),
        parent_first: ModelRc::new(VecModel::from(vec![crate::SearchSegment {
            text: "Aster Vale".into(),
            emphasized: false,
        }])),
        parent_second: ModelRc::new(VecModel::from(Vec::new())),
        parent_cut: false,
        parent_full: "Aster Vale".into(),
        has_parent: true,
        current: false,
        playing: false,
        spoken: format!("Lantern {index}, Track, Aster Vale").into(),
        index,
    };
}

/// Gives the window `count` invented result rows.
fn set_rows(
    app: &AppWindow,
    count: i32,
) {
    let rows: Vec<crate::SearchRow> = (0..count).map(row_of).collect();
    app.set_search_rows(ModelRc::new(VecModel::from(rows)));
    settle();
    advance(100);
}

/// Opens Search on a freshly built window at `width` with a library and the given text scale.
fn search_at(
    width: f32,
    height: f32,
    scale: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, height);
    load_library(&app);
    press(&app, ShortcutAction::Search);
    settle();
    advance(200);
    crate::ui_text_scale::set_text_scale(&app, scale);
    settle();
    advance(200);
    assert_eq!(app.get_route(), 1, "the Search chord opened Search");
    return app;
}

/// Gives the mounted Search page element.
fn search_page(app: &AppWindow) -> ElementHandle {
    return ElementHandle::find_by_element_type_name(app, "SearchPage")
        .next()
        .expect("the Search page");
}

/// Gives every visible drawn text box of the Search page as `(x, y, width, height)` in window pixels.
fn text_boxes(app: &AppWindow) -> Vec<(f32, f32, f32, f32)> {
    return search_page(app)
        .query_descendants()
        .match_inherits("Text")
        .find_all()
        .into_iter()
        .filter_map(|element| {
            let position = element.absolute_position();
            let size = element.size();
            if size.width <= 0.0 || size.height <= 0.0 || element.computed_opacity() <= 0.05 {
                return None;
            }
            return Some((position.x, position.y, size.width, size.height));
        })
        .collect();
}

/// Gives the visible drawn box of each element with `id` in the window.
fn boxes_with_id(
    app: &AppWindow,
    id: &str,
) -> Vec<(f32, f32, f32, f32)> {
    return ElementHandle::find_by_element_id(app, id)
        .map(|element| return box_of(&element))
        .filter(|(_x, _y, width, height)| return *width > 0.0 && *height > 0.0)
        .collect();
}

/// Gives the visible scrollbars the window draws.
fn visible_scrollbars(app: &AppWindow) -> Vec<(f32, f32, f32, f32)> {
    return ElementHandle::find_by_element_type_name(app, "Scrollbar")
        .map(|bar| return box_of(&bar))
        .filter(|(_x, _y, width, height)| return *width > 0.0 && *height > 0.0)
        .collect();
}

/// A made-up lying fold across the whole window width at `centre_y`,
/// `height` logical pixels tall.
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

/// A made-up upright fold of `width` logical pixels centred at `centre_x`,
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

/// Asserts that no visible text box of the page touches the lying band.
fn assert_no_text_on_band(
    label: &str,
    boxes: &[(f32, f32, f32, f32)],
    band: (f32, f32),
) {
    for (x, y, width, height) in boxes {
        let bottom = *y + *height;
        let touches = bottom > band.0 + 0.5 && *y < band.1 - 0.5;
        assert!(
            !touches,
            "{label}: a text box at x {x}, y {y}..{bottom} (width {width}) sits on the lying fold band {band:?}"
        );
    }
}

/// Search shows a scrollbar only while its results do not fit,
/// as the song list does.
#[test]
fn the_search_page_shows_a_scrollbar_only_when_results_do_not_fit() {
    let app = search_at(443.0, WINDOW_HEIGHT, 1.0);
    set_rows(&app, 1);
    let one = visible_scrollbars(&app);
    assert!(
        one.is_empty(),
        "one result fits without scrolling, so no scrollbar is drawn: {one:?}"
    );
    set_rows(&app, 30);
    let many = visible_scrollbars(&app);
    assert_eq!(
        many.len(),
        1,
        "thirty results scroll, so one scrollbar is drawn: {many:?}"
    );
}

/// A lying fold over the header moves its text and controls below the band at every width and text size.
#[test]
fn a_lying_fold_moves_the_search_header_off_its_band_at_every_width_and_text_size() {
    for width in [443.0_f32, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = search_at(width, WINDOW_HEIGHT, scale);
            set_rows(&app, 1);
            let centre = HEADER_HEIGHT * 0.5;
            let fold = lying_fold(centre, 40.0, width);
            let band = music_player::fold::lying_band(&fold, width, WINDOW_HEIGHT)
                .expect("the lying fold crosses the window");
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let label = format!("at {width} px and {scale} scale");
            assert_no_text_on_band(&label, &text_boxes(&app), band);
            for id in [
                "SearchPage::back-touch",
                "SearchPage::field-area",
                "SearchPage::clear-touch",
            ] {
                for (x, y, box_width, height) in boxes_with_id(&app, id) {
                    let bottom = y + height;
                    let touches = bottom > band.0 + 0.5 && y < band.1 - 0.5;
                    assert!(
                        !touches,
                        "{label}: {id} at x {x}, y {y}..{bottom} (width {box_width}) sits on the lying fold band {band:?}"
                    );
                }
            }
            assert!(
                text_boxes(&app)
                    .iter()
                    .any(|(_x, y, _width, _height)| return *y >= band.1 - 0.5),
                "{label}: the header's text moved below the band {band:?}"
            );
        }
    }
}

/// A lying fold over the status block moves its headline and support line below the band at every width and text size.
#[test]
fn a_lying_fold_moves_the_search_status_text_off_its_band_at_every_width_and_text_size() {
    for width in [443.0_f32, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = search_at(width, WINDOW_HEIGHT, scale);
            app.set_search_status_title("No results for zzzz".into());
            app.set_search_status_detail("Try another word".into());
            settle();
            advance(200);
            let title = boxes_with_id(&app, "SearchPage::status-title-text")
                .into_iter()
                .next()
                .expect("the status headline is drawn");
            let centre = title.1 + title.3 / 2.0;
            let fold = lying_fold(centre, 40.0, width);
            let band = music_player::fold::lying_band(&fold, width, WINDOW_HEIGHT)
                .expect("the lying fold crosses the window");
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let label = format!("at {width} px and {scale} scale");
            assert_no_text_on_band(&label, &text_boxes(&app), band);
            assert!(
                text_boxes(&app)
                    .iter()
                    .any(|(_x, y, _width, _height)| return *y >= band.1 - 0.5),
                "{label}: the status text moved below the band {band:?}"
            );
        }
    }
}

/// A lying fold over a result row moves that row's text and every row after it off the band at every width and
/// text size,
/// and keeps them clear of it.
#[test]
fn a_lying_fold_moves_the_crossed_result_and_the_rows_after_it_off_its_band_at_every_width_and_text_size()
 {
    for width in [443.0_f32, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = search_at(width, WINDOW_HEIGHT, scale);
            set_rows(&app, 6);
            let rows = boxes_with_id(&app, "SearchPage::row-touch");
            assert!(rows.len() >= 4, "several result rows are drawn: {rows:?}");
            let crossed = rows[2];
            let centre = crossed.1 + crossed.3 / 2.0;
            let fold = lying_fold(centre, 40.0, width);
            let band = music_player::fold::lying_band(&fold, width, WINDOW_HEIGHT)
                .expect("the lying fold crosses the window");
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let label = format!("at {width} px and {scale} scale");
            assert_no_text_on_band(&label, &text_boxes(&app), band);
            assert!(
                text_boxes(&app)
                    .iter()
                    .any(|(_x, y, _width, _height)| return *y >= band.1 - 0.5),
                "{label}: the crossed result moved below the band {band:?}"
            );
        }
    }
}

/// An upright fold beside the wide Search page keeps its text and controls clear of the fold's band at both text
/// sizes.
#[test]
fn an_upright_fold_keeps_the_wide_search_page_clear_of_its_band() {
    for width in [850.0_f32, 1100.0] {
        let centre = width * 0.43;
        let fold = upright_fold(centre, 100.0, WINDOW_HEIGHT);
        let split_x = centre.round();
        let clearance = 50.0;
        for scale in [1.0_f32, 2.0_f32] {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            load_library(&app);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            press(&app, ShortcutAction::Search);
            settle();
            advance(200);
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            set_rows(&app, 2);
            let label = format!("at {width} px and {scale} scale");
            assert_no_text_left_of_fold(&label, &text_boxes(&app), split_x + clearance);
            for id in ["SearchPage::back-touch", "SearchPage::field-area"] {
                for (x, _y, _width, _height) in boxes_with_id(&app, id) {
                    assert!(
                        x >= split_x + clearance - 0.5,
                        "{label}: {id} starts at x {x}, left of the fold clearance {}",
                        split_x + clearance
                    );
                }
            }
            app.set_search_rows(ModelRc::new(VecModel::from(Vec::new())));
            app.set_search_status_title("No results for zzzz".into());
            app.set_search_status_detail("Try another word".into());
            settle();
            advance(200);
            assert_no_text_left_of_fold(&label, &text_boxes(&app), split_x + clearance);
        }
    }
}

/// Asserts that no visible text box starts left of `edge`.
fn assert_no_text_left_of_fold(
    label: &str,
    boxes: &[(f32, f32, f32, f32)],
    edge: f32,
) {
    for (x, y, width, height) in boxes {
        assert!(
            *x >= edge - 0.5,
            "{label}: a text box at x {x}, y {y}..{} (width {width}, height {height}) starts left of the fold clearance {edge}",
            y + height
        );
    }
}

/// The result rows and the status text grow with the system text size at every width,
/// and no row's text touches the
/// edge of its row.
#[test]
fn the_search_rows_and_status_grow_with_the_text_at_every_width() {
    for width in [443.0_f32, 850.0, 1100.0] {
        let small = search_at(width, WINDOW_HEIGHT, 1.0);
        set_rows(&small, 2);
        let small_row = boxes_with_id(&small, "SearchPage::row-touch")[0];
        let large = search_at(width, WINDOW_HEIGHT, 2.0);
        set_rows(&large, 2);
        let large_row = boxes_with_id(&large, "SearchPage::row-touch")[0];
        assert!(
            large_row.3 > small_row.3 + 1.0,
            "at {width} px a result row is {} px at 100 percent and {} px at 200 percent",
            small_row.3,
            large_row.3
        );
        for (x, y, box_width, height) in [
            &boxes_with_id(&large, "SearchPage::title-text")[0],
            &boxes_with_id(&large, "SearchPage::parent-text")[0],
        ] {
            assert!(
                *y > large_row.1 + 0.5 && *y + *height < large_row.1 + large_row.3 - 0.5,
                "at {width} px and 200 percent a row text at x {x}, y {y}..{} (width {box_width}) touches its row box {large_row:?}",
                y + height
            );
        }
        small.set_search_rows(ModelRc::new(VecModel::from(Vec::new())));
        large.set_search_rows(ModelRc::new(VecModel::from(Vec::new())));
        small.set_search_status_title("No results for zzzz".into());
        small.set_search_status_detail("Try another word".into());
        large.set_search_status_title("No results for zzzz".into());
        large.set_search_status_detail("Try another word".into());
        settle();
        advance(200);
        let small_title = boxes_with_id(&small, "SearchPage::status-title-text")[0];
        let large_title = boxes_with_id(&large, "SearchPage::status-title-text")[0];
        assert!(
            large_title.3 > small_title.3 + 1.0,
            "at {width} px the status headline is {} px at 100 percent and {} px at 200 percent",
            small_title.3,
            large_title.3
        );
    }
}

/// Every button of the Search page is at least 48 by 48 px at both text sizes and every width.
#[test]
fn every_search_button_is_at_least_48_by_48() {
    for width in [443.0_f32, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = search_at(width, WINDOW_HEIGHT, scale);
            set_rows(&app, 2);
            app.set_search_query("lan".into());
            settle();
            advance(100);
            for id in [
                "SearchPage::back-touch",
                "SearchPage::back-stop",
                "SearchPage::clear-touch",
                "SearchPage::clear-stop",
                "SearchPage::row-touch",
            ] {
                for element in ElementHandle::find_by_element_id(&app, id) {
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

/// The keyboard reaches each Search control in the same order at every width and text size:
/// the field keeps the
/// keyboard on open,
/// Tab reaches Back,
/// Clear and the field again in one order.
#[test]
fn the_keyboard_reaches_each_search_control_in_the_same_order() {
    let mut expected: Option<Vec<String>> = None;
    for width in [443.0_f32, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = search_at(width, WINDOW_HEIGHT, scale);
            app.set_search_query("abc".into());
            settle();
            advance(100);
            assert_eq!(
                focus_label(&app),
                "search-field",
                "at {width} px and {scale} scale Search opens with the field focused"
            );
            let labels = tab_labels(&app, 6);
            for label in &labels {
                assert!(
                    ["search-back", "search-field", "search-clear"].contains(&label.as_str()),
                    "at {width} px and {scale} scale Tab stays on the Search page, got {label}"
                );
            }
            assert!(
                labels.contains(&"search-back".to_owned())
                    && labels.contains(&"search-clear".to_owned())
                    && labels.contains(&"search-field".to_owned()),
                "at {width} px and {scale} scale every Search control is reached: {labels:?}"
            );
            match &expected {
                None => expected = Some(labels),
                Some(first) => assert_eq!(
                    &labels, first,
                    "at {width} px and {scale} scale the keyboard order changed"
                ),
            }
            chord(&app, &["Shift"], "Tab");
            settle();
            advance(160);
            assert!(
                ["search-back", "search-field", "search-clear"]
                    .contains(&focus_label(&app).as_str()),
                "at {width} px and {scale} scale Shift+Tab stays on the Search page"
            );
        }
    }
}

/// One thing a screen reader is told about the Search page.
#[derive(Debug, PartialEq)]
struct Said {
    role: Option<AccessibleRole>,
    label: Option<String>,
    value: Option<String>,
    description: Option<String>,
    live: Option<AccessibleLiveness>,
}

/// Gives what a screen reader is told about the Search page,
/// sorted so the comparison ignores ordering.
fn said_by_a_screen_reader(app: &AppWindow) -> Vec<Said> {
    let mut said: Vec<Said> = search_page(app)
        .query_descendants()
        .find_all()
        .into_iter()
        .filter_map(|element| {
            let item = Said {
                role: element.accessible_role(),
                label: element
                    .accessible_label()
                    .map(|text| return text.to_string()),
                value: element
                    .accessible_value()
                    .map(|text| return text.to_string()),
                description: element
                    .accessible_description()
                    .map(|text| return text.to_string()),
                live: element.accessible_live_region(),
            };
            if item.role.is_none()
                && item.label.is_none()
                && item.value.is_none()
                && item.description.is_none()
                && item.live.is_none()
            {
                return None;
            }
            return Some(item);
        })
        .collect();
    said.sort_by(|left, right| {
        return format!("{left:?}").cmp(&format!("{right:?}"));
    });
    return said;
}

/// A screen reader hears the same page at every width and text size:
/// Back and Clear,
/// the query field with its value,
/// and each result row with its name,
/// kind and parent folder.
#[test]
fn a_screen_reader_hears_the_same_search_page_at_every_width_and_text_size() {
    let mut expected: Option<Vec<Said>> = None;
    for width in [443.0_f32, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = search_at(width, WINDOW_HEIGHT, scale);
            set_rows(&app, 2);
            app.set_search_query("lan".into());
            settle();
            advance(100);
            let said = said_by_a_screen_reader(&app);
            let field = ElementHandle::find_by_element_id(&app, "SearchPage::field-area")
                .next()
                .expect("the query field's accessible element");
            assert_eq!(
                field.accessible_role(),
                Some(AccessibleRole::TextInput),
                "at {width} px and {scale} scale"
            );
            assert_eq!(
                field.accessible_label().as_deref(),
                Some("Search music"),
                "at {width} px and {scale} scale"
            );
            assert_eq!(
                field.accessible_value().as_deref(),
                Some("lan"),
                "at {width} px and {scale} scale"
            );
            let labels: Vec<String> = said
                .iter()
                .filter_map(|item| return item.label.clone())
                .collect();
            for wanted in [
                "Back",
                "Clear",
                "Lantern 0, Track, Aster Vale",
                "Lantern 1, Track, Aster Vale",
            ] {
                assert!(
                    labels.iter().any(|label| return label == wanted),
                    "at {width} px and {scale} scale a screen reader hears {wanted}: {said:?}"
                );
            }
            match &expected {
                None => expected = Some(said),
                Some(first) => assert_eq!(
                    &said, first,
                    "at {width} px and {scale} scale a screen reader hears something else"
                ),
            }
        }
    }
}
