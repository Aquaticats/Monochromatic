//! Window tests of the template editor placed by layouts (D214):
//! its rows and controls grow with the system text size,
//! every button is at least 48 by 48,
//! no text or control crosses a lying or upright fold (E2,
//! E3),
//! the keyboard reaches each control in the same order,
//! and a screen reader hears the same page at every width and text scale.
//!
//! What:
//! each test builds the real window on the testing backend,
//! opens Track rows in the template editor,
//! sets the system text scale through the shared `Sp` table,
//! and reads the drawn element boxes or sends real key events.
//! Why:
//! the template editor used typed places and heights,
//! so a larger system text size could not grow its rows,
//! and a lying fold had no row hop at all.

use crate::AppWindow;
use crate::ui_settings::open_settings;
use crate::ui_test_support::{
    advance,
    focus_label,
    fresh_window_at,
    load_library,
    settle,
    tap,
};
use i_slint_backend_testing::ElementHandle;
use music_player::fold::{
    Fold,
    FoldAnswer,
    FoldBounds,
    FoldOcclusion,
    FoldOrientation,
};

/// Widths of the three layouts of the page:
/// the narrow editor page and the two wide Settings panes.
const WIDTHS: [f32; 3] = [443.0, 850.0, 1100.0];
/// Tall enough for the whole template editor page at the largest scale checked here.
const WINDOW_HEIGHT: f32 = 1800.0;
/// The smallest side a hit area may have.
const TARGET_SIZE: f32 = 48.0;
/// The two system text sizes the pages are shown at.
const SCALES: [f32; 2] = [1.0, 2.0];
/// A larger text size at which the Reset button no longer fits a fixed 48 px height.
const RESET_GROWTH_SCALE: f32 = 3.0;
/// Slack in px for two edges that must meet or stay inside a bound.
const SLACK: f32 = 0.5;
/// A row can place its first text one whole pixel below its own text block top by layout rounding.
const LAYOUT_ROUNDING_PX: f32 = 1.0;

/// Gives the only element with the qualified id `id`.
fn only(
    app: &AppWindow,
    id: &str,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_element_id(app, id).collect();
    assert_eq!(found.len(), 1, "exactly one {id}, found {}", found.len());
    return found.remove(0);
}

/// Gives the first element with the qualified id `id`.
fn first(
    app: &AppWindow,
    id: &str,
) -> ElementHandle {
    return ElementHandle::find_by_element_id(app, id)
        .next()
        .unwrap_or_else(|| panic!("an element with id {id}"));
}

/// Gives the one mounted template editor page.
fn only_page(app: &AppWindow) -> ElementHandle {
    return ElementHandle::find_by_element_type_name(app, "TemplateEditor")
        .next()
        .expect("the TemplateEditor page is mounted");
}

/// Gives an element's window position and size as `(x, y, width, height)`.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// Opens Track rows in the template editor at `width`,
/// `height` and system text scale `scale`.
fn editor_at(
    width: f32,
    height: f32,
    scale: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, height);
    load_library(&app);
    crate::ui_text_scale::set_text_scale(&app, scale);
    settle();
    open_settings(&app);
    settle();
    // The narrow form opens Track rows as a page of its own; the wide form already shows the first row's editor
    // beside the Settings list.
    if width < 600.0 {
        app.invoke_settings_open_template(0);
    }
    settle();
    advance(200);
    return app;
}

/// In the wide form the template editor's section headings and page title share one start edge at both text sizes.
#[test]
fn the_wide_template_editor_starts_on_the_heading_edge() {
    for scale in SCALES {
        let app = editor_at(WIDTHS[2], WINDOW_HEIGHT, scale);
        let page = only_page(&app);
        let headings: Vec<ElementHandle> = page
            .query_descendants()
            .match_inherits("HeadingText")
            .find_all()
            .into_iter()
            .collect();
        let title = headings
            .iter()
            .find(|element| return element.accessible_label().is_some() && box_of(element).1 < 64.0)
            .expect("the page title");
        let title_x = box_of(title).0;
        for label in ["Preview", "Fields"] {
            let heading = headings
                .iter()
                .find(|element| return element.accessible_label().as_deref() == Some(label))
                .unwrap_or_else(|| panic!("the {label} heading"));
            let x = box_of(heading).0;
            assert!(
                (x - title_x).abs() <= 0.5,
                "at {scale} scale the {label} heading starts at {x}, not at the title edge {title_x}"
            );
        }
    }
}

/// Gives every visible text of the template editor as `(x, y, width, height)` in window pixels.
fn page_text_boxes(app: &AppWindow) -> Vec<(f32, f32, f32, f32)> {
    let page = only_page(app);
    return page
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

/// Asserts the lying fold moves the template editor's rows whole below its band at every width and text size.
#[test]
fn a_lying_fold_moves_the_template_editor_rows_off_its_band_at_every_width_and_text_size() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = editor_at(width, WINDOW_HEIGHT, scale);
            let header = ElementHandle::find_by_element_type_name(&app, "SettingsPageHeader")
                .next()
                .expect("the page header exists");
            let header_bottom = box_of(&header).1 + box_of(&header).3;
            let before = page_text_boxes(&app);
            let target = before
                .iter()
                .find(|(_x, y, _w, _h)| return *y >= header_bottom)
                .copied()
                .expect("a body text of the editor is drawn");
            let fold = lying_fold(target.1 + target.3 / 2.0, 40.0, width);
            let band = music_player::fold::lying_band(&fold, width, WINDOW_HEIGHT)
                .expect("the lying fold crosses the window");
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let after = page_text_boxes(&app);
            for (x, y, text_width, text_height) in &after {
                let top = *y;
                let bottom = *y + *text_height;
                let touches = bottom > band.0 + SLACK && top < band.1 - SLACK;
                assert!(
                    !touches,
                    "at {width} px and {scale} scale a text box at x {x}, y {top}..{bottom} (width {text_width}) sits on the lying fold band {band:?}"
                );
            }
            assert!(
                after
                    .iter()
                    .any(|(_x, y, _width, _height)| return *y >= band.1 - SLACK),
                "at {width} px and {scale} scale the crossed row moved below the band {band:?}"
            );
        }
    }
}

/// Asserts the lying fold moves the template field whole off its band at every width and text size.
#[test]
fn a_lying_fold_moves_the_template_field_off_its_band_at_every_width_and_text_size() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = editor_at(width, WINDOW_HEIGHT, scale);
            let field = only(&app, "TemplateEditor::field-input");
            let field_box = only(&app, "TemplateEditor::field-box");
            let before = box_of(&field);
            let fold = lying_fold(before.1 + before.3 / 2.0, 40.0, width);
            let band = music_player::fold::lying_band(&fold, width, WINDOW_HEIGHT)
                .expect("the lying fold crosses the window");
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            for (label, bounds) in [
                ("the template field", box_of(&field)),
                ("the template field outline", box_of(&field_box)),
            ] {
                let top = bounds.1;
                let bottom = bounds.1 + bounds.3;
                let touches = bottom > band.0 + SLACK && top < band.1 - SLACK;
                assert!(
                    !touches,
                    "at {width} px and {scale} scale {label} at y {top}..{bottom} sits on the lying fold band {band:?}"
                );
            }
            for (x, y, text_width, text_height) in page_text_boxes(&app) {
                let top = y;
                let bottom = y + text_height;
                let touches = bottom > band.0 + SLACK && top < band.1 - SLACK;
                assert!(
                    !touches,
                    "at {width} px and {scale} scale a text box at x {x}, y {top}..{bottom} (width {text_width}) sits on the lying fold band {band:?}"
                );
            }
        }
    }
}

/// Gives true when `boxes` holds a box within `SLACK` of `wanted` on every edge.
fn has_box_near(
    boxes: &[(f32, f32, f32, f32)],
    wanted: (f32, f32, f32, f32),
) -> bool {
    return boxes.iter().any(|found| {
        return (found.0 - wanted.0).abs() <= SLACK
            && (found.1 - wanted.1).abs() <= SLACK
            && (found.2 - wanted.2).abs() <= SLACK
            && (found.3 - wanted.3).abs() <= SLACK;
    });
}

/// Gives the box of the `index`th element with id `id`,
/// in tree order.
fn nth_box(
    app: &AppWindow,
    id: &str,
    index: usize,
) -> (f32, f32, f32, f32) {
    let found: Vec<ElementHandle> = ElementHandle::find_by_element_id(app, id).collect();
    assert!(
        index < found.len(),
        "element {id} has index {index} among {} found",
        found.len()
    );
    return box_of(&found[index]);
}

/// Uses preview rows whose second title and field rows whose fourth row wrap,
/// so the fold tests cover a wrapping row.
fn use_wrapping_rows(app: &AppWindow) {
    use crate::{
        EditorFieldRow,
        EditorPreviewRow,
    };
    let previews: Vec<EditorPreviewRow> = vec![
        EditorPreviewRow {
            title: "Waterloo".into(),
            supporting: "3:20 −1.0 dBTP".into(),
        },
        EditorPreviewRow {
            title: "A second preview title long enough to wrap onto another line inside its row at every width and text size".into(),
            supporting: "4:00 −1.2 dBTP".into(),
        },
    ];
    app.set_editor_preview_rows(crate::ui_screen::model_of(previews));
    let long_label = "A field name long enough to wrap onto another line inside its row";
    let long_value = "A value long enough to wrap onto another line beside the insert call";
    let long_insert = "mi(a_field_name_that_wraps_onto_another_line)";
    let fields: Vec<EditorFieldRow> = (0..7)
        .map(|index| {
            return if index == 3 {
                EditorFieldRow {
                    label: long_label.into(),
                    insert: long_insert.into(),
                    value: long_value.into(),
                }
            } else {
                EditorFieldRow {
                    label: format!("Field {index}").into(),
                    insert: format!("mi(field_{index})").into(),
                    value: format!("Value {index}").into(),
                }
            };
        })
        .collect();
    app.set_editor_fields(crate::ui_screen::model_of(fields));
    settle();
    advance(200);
}

/// One row the lying fold cuts in the template editor,
/// its element and index,
/// and what the row is called in a
/// failure message.
struct FoldRow {
    element_id: &'static str,
    index: usize,
    label: &'static str,
}

/// Asserts a lying fold moves neither a row above the cut nor rows below it by another distance:
/// every row before the
/// cut stays where it was to the pixel,
/// the cut row's text rests on the band's bottom edge and the rows after it keep
/// their distances.
fn assert_lying_fold_moves_only_the_cut_row_and_those_after_it(
    app: &AppWindow,
    width: f32,
    scale: f32,
    row: &FoldRow,
) {
    let target = nth_box(app, row.element_id, row.index);
    let before = page_text_boxes(app);
    let fold = lying_fold(target.1 + target.3 / 2.0, 40.0, width);
    let band = music_player::fold::lying_band(&fold, width, WINDOW_HEIGHT)
        .expect("the lying fold crosses the window");
    let cut_text_top = target.1;
    crate::ui_fold::apply_answer(app, &fold);
    settle();
    advance(200);
    let after = page_text_boxes(app);
    let cut_after = nth_box(app, row.element_id, row.index);
    let delta = cut_after.1 - target.1;
    assert!(
        cut_after.1 >= band.1 - SLACK && cut_after.1 <= band.1 + SLACK + LAYOUT_ROUNDING_PX,
        "at {width} px and {scale} scale the {} cut row's text starts at {}, not on or just below the band bottom {}",
        row.label,
        cut_after.1,
        band.1
    );
    for (x, y, text_width, text_height) in &after {
        let top = *y;
        let bottom = *y + *text_height;
        let touches = bottom > band.0 + SLACK && top < band.1 - SLACK;
        assert!(
            !touches,
            "at {width} px and {scale} scale a text box at x {x}, y {top}..{bottom} (width {text_width}) sits on the lying fold band {band:?} with the {} cut",
            row.label
        );
    }
    for (x, y, text_width, text_height) in &before {
        let box_before = (*x, *y, *text_width, *text_height);
        if *y < cut_text_top - SLACK {
            assert!(
                has_box_near(&after, box_before),
                "at {width} px and {scale} scale a row before the {} cut moved: text at x {x}, y {y}..{} (width {text_width}) was not at the same place after the fold",
                row.label,
                y + text_height
            );
        } else {
            let moved = (*x, *y + delta, *text_width, *text_height);
            assert!(
                has_box_near(&after, moved),
                "at {width} px and {scale} scale a row at or after the {} cut did not move by the strip {delta}: text at x {x}, y {y}..{} (width {text_width}) was not at y {} after the fold",
                row.label,
                y + text_height,
                y + delta
            );
        }
    }
}

/// A lying fold at a preview row,
/// the template field,
/// a middle field row and the last field row moves only the cut row
/// and those after it at every width and text size,
/// with a row that wraps.
#[test]
fn a_lying_fold_moves_only_the_cut_row_and_those_after_it_in_the_template_editor() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = editor_at(width, WINDOW_HEIGHT, scale);
            use_wrapping_rows(&app);
            let field_rows =
                ElementHandle::find_by_element_id(&app, "TemplateEditor::field-fold-row").count();
            assert!(field_rows >= 7, "the seven field rows are drawn");
            for row in [
                FoldRow {
                    element_id: "TemplateEditor::title-text",
                    index: 1,
                    label: "second preview row",
                },
                FoldRow {
                    element_id: "TemplateEditor::field-fold",
                    index: 0,
                    label: "template field",
                },
                FoldRow {
                    element_id: "TemplateEditor::headline",
                    index: field_rows / 2,
                    label: "middle field row",
                },
                FoldRow {
                    element_id: "TemplateEditor::headline",
                    index: field_rows - 1,
                    label: "last field row",
                },
            ] {
                assert_lying_fold_moves_only_the_cut_row_and_those_after_it(
                    &app, width, scale, &row,
                );
                crate::ui_fold::apply_answer(&app, &music_player::fold::FoldAnswer::NoFoldKnown);
                settle();
                advance(200);
            }
        }
    }
}

/// A made-up upright fold beside the wide editor keeps its texts and field clear of the fold at both text sizes.
#[test]
fn an_upright_fold_keeps_the_wide_template_editor_clear_of_its_band() {
    const FOLD_HEIGHT: f32 = 1000.0;
    for width in [850.0, 1100.0] {
        let centre = width * 0.43;
        let fold = upright_fold(centre, 160.0, FOLD_HEIGHT);
        let split_x = centre.round();
        let clearance = 80.0;
        for scale in SCALES {
            let (app, _host) = fresh_window_at(width, FOLD_HEIGHT);
            load_library(&app);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            open_settings(&app);
            settle();
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            let template = "$mi(no_such_field)$";
            let end = i32::try_from(template.len()).unwrap_or(0);
            app.invoke_editor_text_edited(template.into(), end, end);
            settle();
            advance(200);
            let page = only_page(&app);
            assert_eq!(
                page.absolute_position().x,
                split_x,
                "at {width} px and {scale} scale the page starts at the fold"
            );
            for (x, y, text_width, text_height) in page_text_boxes(&app) {
                assert!(
                    x >= split_x + clearance - SLACK,
                    "at {width} px and {scale} scale a text box at x {x}, y {y}..{} (width {text_width}, height {text_height}) starts left of the fold clearance {}",
                    y + text_height,
                    split_x + clearance
                );
            }
            let field_box = box_of(&only(&app, "TemplateEditor::field-box"));
            assert!(
                field_box.0 >= split_x + clearance - SLACK,
                "at {width} px and {scale} scale the template field outline starts at {}, left of the fold clearance {}",
                field_box.0,
                split_x + clearance
            );
        }
    }
}

/// Every button of the template editor is at least 48 by 48 px at both text sizes and every width.
#[test]
fn every_button_of_the_template_editor_is_at_least_48_by_48() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = editor_at(width, WINDOW_HEIGHT, scale);
            app.set_editor_can_reset(true);
            settle();
            advance(100);
            let mut ids: Vec<&str> = vec![
                "TemplateEditor::reset-touch",
                "TemplateEditor::reset-stop",
                "TemplateEditor::field-touch",
                "TemplateEditor::field-stop",
            ];
            if width < 600.0 {
                ids.push("SettingsPageHeader::back-touch");
                ids.push("SettingsPageHeader::back-stop");
            }
            for id in ids {
                let found: Vec<ElementHandle> =
                    ElementHandle::find_by_element_id(&app, id).collect();
                assert!(
                    !found.is_empty(),
                    "at {width} px and {scale} scale {id} is present"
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

/// The header,
/// each field row and the Reset button grow with the system text size at every width.
#[test]
fn rows_and_controls_of_the_template_editor_grow_with_the_text() {
    for width in WIDTHS {
        let small = editor_at(width, WINDOW_HEIGHT, SCALES[0]);
        let large = editor_at(width, WINDOW_HEIGHT, SCALES[1]);
        let small_row = box_of(&first(&small, "TemplateEditor::field-touch"));
        let large_row = box_of(&first(&large, "TemplateEditor::field-touch"));
        assert!(
            large_row.3 > small_row.3 + 1.0,
            "at {width} px the first field row is {} px at 100 percent and {} px at 200 percent",
            small_row.3,
            large_row.3
        );
        let small_field = box_of(&only(&small, "TemplateEditor::field-box"));
        let large_field = box_of(&only(&large, "TemplateEditor::field-box"));
        assert!(
            large_field.3 > small_field.3 + 1.0,
            "at {width} px the template field is {} px at 100 percent and {} px at 200 percent",
            small_field.3,
            large_field.3
        );

        let small_reset = editor_at(width, WINDOW_HEIGHT, SCALES[0]);
        small_reset.set_editor_can_reset(true);
        settle();
        advance(100);
        let small_header = box_of(
            &ElementHandle::find_by_element_type_name(&small_reset, "SettingsPageHeader")
                .next()
                .expect("the page header exists"),
        );
        let small_reset_height = box_of(&only(&small_reset, "TemplateEditor::reset-touch")).3;
        let large_reset = editor_at(width, WINDOW_HEIGHT, RESET_GROWTH_SCALE);
        large_reset.set_editor_can_reset(true);
        settle();
        advance(100);
        let large_header = box_of(
            &ElementHandle::find_by_element_type_name(&large_reset, "SettingsPageHeader")
                .next()
                .expect("the page header exists"),
        );
        let large_reset_height = box_of(&only(&large_reset, "TemplateEditor::reset-touch")).3;
        assert!(
            large_header.3 > small_header.3 + 1.0,
            "at {width} px the header is {} px at 100 percent and {} px at {RESET_GROWTH_SCALE} scale",
            small_header.3,
            large_header.3
        );
        assert!(
            large_reset_height > small_reset_height + 1.0,
            "at {width} px the Reset button is {small_reset_height} px at 100 percent and {large_reset_height} px at {RESET_GROWTH_SCALE} scale"
        );
    }
}

/// The keyboard reaches each control in the same order at every width and text size.
#[test]
fn the_keyboard_reaches_each_control_in_the_same_order() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = editor_at(width, WINDOW_HEIGHT, scale);
            app.set_editor_can_reset(true);
            settle();
            advance(100);
            if width < 600.0 {
                assert_eq!(
                    focus_label(&app),
                    "editor-back",
                    "at {width} px and {scale} scale the narrow editor starts on Back"
                );
                tap(&app, "Tab");
                assert_eq!(
                    focus_label(&app),
                    "reset",
                    "at {width} px and {scale} scale"
                );
                tap(&app, "Tab");
                assert_eq!(
                    focus_label(&app),
                    "template-field",
                    "at {width} px and {scale} scale"
                );
                tap(&app, "Tab");
                assert_eq!(
                    focus_label(&app),
                    "insert-field-0",
                    "at {width} px and {scale} scale"
                );
            } else {
                assert_eq!(
                    focus_label(&app),
                    "settings-list",
                    "at {width} px and {scale} scale the wide editor starts beside the Settings list"
                );
                tap(&app, "Tab");
                assert_eq!(
                    focus_label(&app),
                    "reset",
                    "at {width} px and {scale} scale Tab reaches Reset"
                );
                tap(&app, "Tab");
                assert_eq!(
                    focus_label(&app),
                    "template-field",
                    "at {width} px and {scale} scale"
                );
                tap(&app, "Tab");
                assert_eq!(
                    focus_label(&app),
                    "insert-field-0",
                    "at {width} px and {scale} scale"
                );
            }
            for index in 1..7 {
                tap(&app, "Tab");
                assert_eq!(
                    focus_label(&app),
                    format!("insert-field-{index}"),
                    "at {width} px and {scale} scale"
                );
            }
        }
    }
}

/// Collects every label a screen reader hears on the template editor at `app`,
/// sorted and unique.
fn heard_labels(app: &AppWindow) -> Vec<String> {
    let page = only_page(app);
    let mut labels: Vec<String> = page
        .query_descendants()
        .match_inherits("FocusStop")
        .find_all()
        .into_iter()
        .filter(|element| return element.computed_opacity() > 0.05)
        .chain(
            page.query_descendants()
                .match_inherits("Text")
                .find_all()
                .into_iter()
                .filter(|element| {
                    let size = element.size();
                    return element.computed_opacity() > 0.05
                        && size.width > 0.0
                        && size.height > 0.0;
                }),
        )
        .filter_map(|element| return element.accessible_label())
        .map(|label| return label.to_string())
        .collect();
    labels.sort();
    labels.dedup();
    return labels;
}

/// A screen reader hears the same page at every width and text size,
/// with its Back target where it has one and its controls named.
#[test]
fn a_screen_reader_hears_the_same_at_every_width_and_text_size() {
    let mut other_widths: Option<Vec<String>> = None;
    for width in WIDTHS {
        let mut at_scale_one: Option<Vec<String>> = None;
        for scale in SCALES {
            let app = editor_at(width, WINDOW_HEIGHT, scale);
            app.set_editor_can_reset(true);
            settle();
            advance(100);
            let labels = heard_labels(&app);
            if let Some(previous) = &at_scale_one {
                assert_eq!(
                    &labels, previous,
                    "at {width} px the labels differ between 100 and 200 percent"
                );
            } else {
                at_scale_one = Some(labels.clone());
            }
            let stops: Vec<String> = only_page(&app)
                .query_descendants()
                .match_inherits("FocusStop")
                .find_all()
                .into_iter()
                .filter_map(|element| return element.accessible_label())
                .map(|label| return label.to_string())
                .collect();
            assert!(
                stops.iter().any(|label| return label == "Reset to default"),
                "at {width} px and {scale} scale the Reset button is named"
            );
            assert!(
                stops
                    .iter()
                    .any(|label| return label.starts_with("Insert ")),
                "at {width} px and {scale} scale the field rows are named"
            );
            if width < 600.0 {
                assert!(
                    stops.iter().any(|label| return label == "Back"),
                    "at {width} px and {scale} scale the Back target is named"
                );
            }
            let field = only(&app, "TemplateEditor::field-input");
            assert_eq!(
                field.accessible_label().as_deref(),
                Some("Template"),
                "at {width} px and {scale} scale the template field is named"
            );
            let without_back: Vec<String> = labels
                .into_iter()
                .filter(|label| return label != "Back")
                .collect();
            if let Some(previous) = &other_widths {
                assert_eq!(
                    &without_back, previous,
                    "at {width} px and {scale} scale the page differs from the other widths"
                );
            } else {
                other_widths = Some(without_back);
            }
        }
    }
}
