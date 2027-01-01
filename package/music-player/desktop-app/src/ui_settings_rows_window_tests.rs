//! Window tests of the Settings list rows:
//! the switch row and the volume row,
//! the template,
//! Text size,
//! Memory,
//! Permissions and Licenses rows,
//! their growth with the system text size,
//! the 48 by 48 targets,
//! the fold clearance,
//! the keyboard order and the screen reader's words.

use i_slint_backend_testing::{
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
use music_player::settings_layout::{
    SIDE_MARGIN,
    list_pane_width,
    row_height,
};
use music_player::text_scale::{
    scaled_px,
    table_for_factor,
};
use slint::ComponentHandle;
use slint::Model;

use crate::AppWindow;
use crate::Focus;
use crate::SettingsTemplateRow;
use crate::ui_settings::open_settings;
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    load_library,
    settle,
    tap,
};

/// The three widths at which the rows are measured.
const WIDTHS: [f32; 3] = [443.0, 850.0, 1100.0];
/// The two system text sizes.
const SCALES: [f32; 2] = [1.0, 2.0];
/// The smallest side a hit area may have.
const TARGET_SIZE: f32 = 48.0;
/// Height of the made-up lying fold band used by the Settings fold tests.
const LYING_FOLD_HEIGHT: f32 = 40.0;
/// Slack in px for two edges that must meet or stay inside a bound.
const FOLD_SLACK: f32 = 0.5;
/// A window tall enough to draw the whole Settings list at 200 percent text.
const WINDOW_HEIGHT: f32 = 1800.0;

/// One box as `(x, y, width, height)` in window pixels.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// Every element with the qualified id,
/// in tree order.
fn roots(
    app: &AppWindow,
    id: &str,
) -> Vec<ElementHandle> {
    return ElementHandle::find_by_element_id(app, id).collect();
}

/// The only element with the qualified id.
fn only(
    app: &AppWindow,
    id: &str,
) -> ElementHandle {
    let mut found = roots(app, id);
    assert_eq!(found.len(), 1, "exactly one {id}, found {}", found.len());
    return found.remove(0);
}

/// The visible text boxes inside `root`,
/// ordered from top to bottom.
fn text_boxes_of(root: &ElementHandle) -> Vec<(f32, f32, f32, f32)> {
    let mut boxes: Vec<(f32, f32, f32, f32)> = root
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
    boxes.sort_by(|a, b| return a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    return boxes;
}

/// The visible text boxes inside the only row with the qualified id.
fn row_texts(
    app: &AppWindow,
    row_id: &str,
) -> Vec<(f32, f32, f32, f32)> {
    return text_boxes_of(&only(app, row_id));
}

/// One line of text at `base` logical pixels with `ratio` line height,
/// at `scale`.
fn one_line(
    base: f32,
    ratio: f32,
    scale: f32,
) -> f32 {
    let table = table_for_factor(scale);
    return scaled_px(base, &table) * ratio;
}

/// Builds a window with the library and Settings open at `width` and `scale`.
fn settings_at(
    width: f32,
    height: f32,
    scale: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, height);
    load_library(&app);
    settle();
    open_settings(&app);
    crate::ui_text_scale::set_text_scale(&app, scale);
    settle();
    advance(200);
    return app;
}

/// The row of an upright fold at `centre_x`,
/// `width` logical pixels wide.
fn upright_fold(
    centre_x: f32,
    width: f32,
    height: f32,
) -> FoldAnswer {
    return FoldAnswer::Fold(music_player::fold::Fold {
        bounds: music_player::fold::FoldBounds {
            left: centre_x - width / 2.0,
            top: 0.0,
            right: centre_x + width / 2.0,
            bottom: height,
        },
        orientation: music_player::fold::FoldOrientation::Upright,
        separating: true,
        occlusion: music_player::fold::FoldOcclusion::Hides,
    });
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

/// Asserts a made-up lying fold across the target's text moves the whole target row below the band and leaves no
/// visible text of the Settings page on the band.
fn assert_lying_fold_hops_row(
    app: &AppWindow,
    width: f32,
    height: f32,
    id: &str,
    index: usize,
    label: &str,
) {
    let target = roots(app, id)
        .into_iter()
        .nth(index)
        .unwrap_or_else(|| panic!("{label} is drawn"));
    let before_box = box_of(&target);
    let before_texts = text_boxes_of(&target);
    assert!(!before_texts.is_empty(), "{label} draws text");
    let text_top = before_texts
        .iter()
        .map(|text| return text.1)
        .fold(f32::INFINITY, f32::min);
    let text_bottom = before_texts
        .iter()
        .map(|text| return text.1 + text.3)
        .fold(f32::NEG_INFINITY, f32::max);
    let fold = lying_fold((text_top + text_bottom) / 2.0, LYING_FOLD_HEIGHT, width);
    let band = music_player::fold::lying_band(&fold, width, height)
        .expect("the lying fold crosses the window");
    crate::ui_fold::apply_answer(app, &fold);
    settle();
    advance(200);
    let page = ElementHandle::find_by_element_type_name(app, "SettingsPage")
        .next()
        .expect("the Settings page is drawn");
    for (x, y, text_width, text_height) in text_boxes_of(&page) {
        let bottom = y + text_height;
        let touches = bottom > band.0 + FOLD_SLACK && y < band.1 - FOLD_SLACK;
        assert!(
            !touches,
            "{label}: a text box at x {x}, y {y}..{bottom} (width {text_width}) sits on the lying fold band {band:?}"
        );
    }
    let moved = roots(app, id)
        .into_iter()
        .nth(index)
        .unwrap_or_else(|| panic!("{label} is still drawn"));
    let moved_box = box_of(&moved);
    assert!(
        moved_box.1 > before_box.1 + FOLD_SLACK,
        "{label} did not hop below the band at width {width}: y {} became {}",
        before_box.1,
        moved_box.1
    );
    for (_x, y, _text_width, _text_height) in text_boxes_of(&moved) {
        assert!(
            y >= band.1 - FOLD_SLACK,
            "{label}: text at y {y} sits above the band bottom {}",
            band.1
        );
    }
    crate::ui_fold::apply_answer(app, &FoldAnswer::NoFoldKnown);
    settle();
    advance(200);
}

/// The name Settings reports for the row under the keyboard.
fn settings_row(app: &AppWindow) -> String {
    return app.global::<Focus>().get_settings_row().to_string();
}

/// The one TouchArea inside a row root.
fn row_touch(root: &ElementHandle) -> ElementHandle {
    let mut found = root
        .query_descendants()
        .match_inherits("TouchArea")
        .find_all();
    assert_eq!(found.len(), 1, "exactly one touch area in a row");
    return found.remove(0);
}

/// At 850 px and 200 percent text the Memory,
/// Permissions and Licenses rows wrap their name and their line onto
/// the lines they need instead of cutting them with dots.
#[test]
fn the_memory_permissions_and_licenses_rows_wrap_their_name_and_line_at_large_text() {
    let width = 850.0;
    let scale = 2.0;
    let app = settings_at(width, WINDOW_HEIGHT, scale);
    let title_one = one_line(16.0, 3.0 / 2.0, scale);
    let line_one = one_line(14.0, 10.0 / 7.0, scale);
    let memory_line_one = one_line(12.0, 4.0 / 3.0, scale);
    let memory = row_texts(&app, "SettingsPage::memory-row");
    assert!(memory.len() >= 2, "the Memory row draws its title and line");
    assert!(
        memory[0].3 > title_one * 1.2,
        "at {width} px and {scale} scale the Memory title is {} px tall, one line is {title_one} px",
        memory[0].3
    );
    assert!(
        memory[memory.len() - 1].3 > memory_line_one * 1.2,
        "at {width} px and {scale} scale the Memory line is {} px tall, one line is {memory_line_one} px",
        memory[memory.len() - 1].3
    );
    for (row_id, name) in [
        ("SettingsPage::permissions-row", "Permissions"),
        ("SettingsPage::licenses-row", "Licenses"),
    ] {
        let texts = row_texts(&app, row_id);
        assert!(texts.len() >= 2, "{name} draws its title and line");
        let line = texts[texts.len() - 1];
        assert!(
            line.3 > line_one * 1.2,
            "at {width} px and {scale} scale the {name} line is {} px tall, one line is {line_one} px",
            line.3
        );
        let row = box_of(&only(&app, row_id));
        assert!(
            line.1 + line.3 <= row.1 + row.3 + 0.5,
            "at {width} px and {scale} scale the {name} line stays inside its row"
        );
    }
}

/// A template row with a long invented name and line wraps both at 200 percent text instead of cutting them.
#[test]
fn a_template_row_wraps_its_name_and_line_at_large_text() {
    let width = 850.0;
    let scale = 2.0;
    let app = settings_at(width, WINDOW_HEIGHT, scale);
    let invented = vec![
        SettingsTemplateRow {
            label: "Track rows with an invented long name".into(),
            line: "1 of 16 with an invented long line that needs a second line in the narrow pane"
                .into(),
            icon: "queue_music".into(),
        },
        SettingsTemplateRow {
            label: "Playing track with an invented long name".into(),
            line: "3:20 with an invented long line that needs a second line in the narrow pane"
                .into(),
            icon: "play_circle".into(),
        },
    ];
    app.set_settings_rows(slint::ModelRc::new(slint::VecModel::from(invented)));
    settle();
    advance(200);
    let title_one = one_line(16.0, 3.0 / 2.0, scale);
    let line_one = one_line(14.0, 10.0 / 7.0, scale);
    for root in roots(&app, "SettingsPage::row-box") {
        let texts = text_boxes_of(&root);
        assert!(texts.len() >= 2, "a template row draws its name and line");
        assert!(
            texts[0].3 > title_one * 1.2,
            "the template name is {} px tall, one line is {title_one} px",
            texts[0].3
        );
        assert!(
            texts[texts.len() - 1].3 > line_one * 1.2,
            "the template line is {} px tall, one line is {line_one} px",
            texts[texts.len() - 1].3
        );
    }
}

/// At 600 px and 200 percent text the silent volume text wraps inside the narrow list pane instead of being cut.
#[test]
fn the_volume_row_wraps_its_percentage_at_large_text_in_the_narrow_list_pane() {
    let width = 600.0;
    let scale = 2.0;
    let app = settings_at(width, WINDOW_HEIGHT, scale);
    app.set_app_volume_text("0%, silent".into());
    settle();
    advance(100);
    let line_one = one_line(14.0, 10.0 / 7.0, scale);
    let texts = row_texts(&app, "SettingsPage::volume-row");
    assert!(
        texts.len() >= 2,
        "the Volume row draws its title and percentage"
    );
    let percentage = texts[texts.len() - 1];
    assert!(
        percentage.3 > line_one * 1.2,
        "at {width} px and {scale} scale the percentage text is {} px tall, one line is {line_one} px",
        percentage.3
    );
    let row = box_of(&only(&app, "SettingsPage::volume-row"));
    assert!(
        percentage.1 + percentage.3 + 48.0 <= row.1 + row.3 + 0.5,
        "the slider stays below the wrapped percentage inside the Volume row"
    );
}

/// At a row width of 302 px,
/// above the 300 px breakpoint,
/// the switch stands beside the text rather than under it.
#[test]
fn the_switch_stands_beside_the_text_at_302_px_of_row_width() {
    let width = 918.0;
    let app = settings_at(width, WINDOW_HEIGHT, 1.0);
    let row = only(&app, "SettingsPage::switch-row");
    let row_box = box_of(&row);
    let expected = list_pane_width(width) - 2.0 * SIDE_MARGIN;
    assert!(
        (row_box.2 - expected).abs() < 1.0,
        "the row is {} px wide, expected {expected} px",
        row_box.2
    );
    assert!(
        expected > 300.0 && expected < 304.0,
        "the test window places the row just above the 300 px breakpoint: {expected}"
    );
    let texts = text_boxes_of(&row);
    assert!(texts.len() >= 2, "the switch row draws its title and line");
    let mut tracks = ElementHandle::find_by_element_id(&app, "SettingSwitch::track");
    let track = box_of(&tracks.next().expect("the playback switch is drawn"));
    let title = texts[0];
    let line = texts[1];
    assert!(
        title.0 + title.2 <= track.0 + 0.5 && line.0 + line.2 <= track.0 + 0.5,
        "the switch at x {} stands after the text (title ends at {}, line at {})",
        track.0,
        title.0 + title.2,
        line.0 + line.2
    );
}

/// At the ordinary text size every Settings row keeps its one-line elided look and its 72 px height.
#[test]
fn the_ordinary_text_size_keeps_the_rows_as_today() {
    for width in WIDTHS {
        let app = settings_at(width, WINDOW_HEIGHT, 1.0);
        for id in [
            "SettingsPage::memory-row",
            "SettingsPage::permissions-row",
            "SettingsPage::licenses-row",
            "SettingsPage::size-toggle",
        ] {
            let height = box_of(&only(&app, id)).3;
            assert!(
                (height - row_height(1.0)).abs() < 0.6,
                "at {width} px and 100 percent {id} is {height} px tall, not the 72 px row"
            );
        }
        for root in roots(&app, "SettingsPage::row-box") {
            let height = box_of(&root).3;
            assert!(
                (height - row_height(1.0)).abs() < 0.6,
                "at {width} px and 100 percent a template row is {height} px tall, not the 72 px row"
            );
        }
        let volume = box_of(&only(&app, "SettingsPage::volume-row")).3;
        assert!(
            (volume - 114.0).abs() < 0.6,
            "at {width} px and 100 percent the Volume row is {volume} px tall, not 114 px"
        );
    }
}

/// The switch row,
/// the volume row and the list rows grow with the system text size at every width.
#[test]
fn every_row_grows_with_its_text_at_every_width() {
    for width in WIDTHS {
        let small = settings_at(width, WINDOW_HEIGHT, 1.0);
        let large = settings_at(width, WINDOW_HEIGHT, 2.0);
        for id in [
            "SettingsPage::switch-row",
            "SettingsPage::volume-row",
            "SettingsPage::size-toggle",
            "SettingsPage::memory-row",
            "SettingsPage::permissions-row",
            "SettingsPage::licenses-row",
        ] {
            let small_height = box_of(&only(&small, id)).3;
            let large_height = box_of(&only(&large, id)).3;
            assert!(
                large_height > small_height + 1.0,
                "at {width} px {id} is {small_height} px at 100 percent and {large_height} px at 200 percent"
            );
        }
        let small_templates: Vec<f32> = roots(&small, "SettingsPage::row-box")
            .iter()
            .map(|root| return box_of(root).3)
            .collect();
        let large_templates: Vec<f32> = roots(&large, "SettingsPage::row-box")
            .iter()
            .map(|root| return box_of(root).3)
            .collect();
        assert_eq!(small_templates.len(), large_templates.len());
        for (small_height, large_height) in small_templates.iter().zip(large_templates.iter()) {
            assert!(
                large_height > &(small_height + 1.0),
                "at {width} px a template row is {small_height} px at 100 percent and {large_height} px at 200 percent"
            );
        }
    }
}

/// Every button target of the rows is at least 48 by 48 at every width and text size.
#[test]
fn every_button_of_the_rows_is_at_least_48_by_48() {
    for width in WIDTHS {
        for scale in SCALES {
            let app = settings_at(width, WINDOW_HEIGHT, scale);
            for id in [
                "SettingsPage::switch-row",
                "SettingsPage::volume-row",
                "SettingsPage::size-toggle",
                "SettingsPage::memory-row",
                "SettingsPage::permissions-row",
                "SettingsPage::licenses-row",
            ] {
                let root = only(&app, id);
                let touch = row_touch(&root);
                let size = touch.size();
                assert!(
                    size.width >= TARGET_SIZE && size.height >= TARGET_SIZE,
                    "at {width} px and {scale} scale {id} is {} by {} px",
                    size.width,
                    size.height
                );
            }
            for root in roots(&app, "SettingsPage::row-box") {
                let touch = row_touch(&root);
                let size = touch.size();
                assert!(
                    size.width >= TARGET_SIZE && size.height >= TARGET_SIZE,
                    "at {width} px and {scale} scale a template row is {} by {} px",
                    size.width,
                    size.height
                );
            }
        }
    }
}

/// How far each scroll bar of the window says its content can move,
/// in tree order.
fn scroll_ranges(app: &AppWindow) -> Vec<f32> {
    let mut ranges: Vec<f32> = Vec::new();
    for bar in ElementHandle::find_by_element_type_name(app, "Scrollbar") {
        ranges.push(bar.accessible_value_maximum().unwrap_or_default());
    }
    return ranges;
}

/// Without a fold nothing stands in the way of a row that scrolls across the window's top edge,
/// so the page is as long at its end as at its start.
#[test]
fn without_a_fold_scrolling_the_settings_page_leaves_its_length_alone() {
    let app = settings_at(443.0, 400.0, 1.0);
    let ranges = scroll_ranges(&app);
    let longest = ranges.iter().copied().fold(0.0_f32, f32::max);
    assert!(
        longest > 200.0,
        "the page scrolls in a low window: {ranges:?}"
    );
    let position = slint::LogicalPosition::new(200.0, 300.0);
    app.window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved {
            position,
        });
    let mut scrolled: f32 = 0.0;
    while scrolled < longest {
        // A step smaller than a line of text, so that every row is met while it crosses the edge.
        app.window()
            .dispatch_event(slint::platform::WindowEvent::PointerScrolled {
                position,
                delta_x: 0.0,
                delta_y: -10.0,
            });
        advance(200);
        scrolled += 10.0;
        assert_eq!(
            scroll_ranges(&app),
            ranges,
            "the page changed its length after {scrolled} px"
        );
    }
}

/// An upright fold leaves every row box and every row text before the fold clearance at both text sizes.
#[test]
fn an_upright_fold_keeps_every_row_clear_of_its_band() {
    const HEIGHT: f32 = 2000.0;
    for width in [850.0_f32, 1100.0_f32] {
        let centre = width * 0.43;
        let fold = upright_fold(centre, 100.0, HEIGHT);
        let split_x = centre.round();
        let clearance = 50.0;
        for scale in SCALES {
            let (app, _host) = fresh_window_at(width, HEIGHT);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            load_library(&app);
            settle();
            open_settings(&app);
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            for id in [
                "SettingsPage::switch-row",
                "SettingsPage::volume-row",
                "SettingsPage::size-toggle",
                "SettingsPage::memory-row",
                "SettingsPage::permissions-row",
                "SettingsPage::licenses-row",
            ] {
                let root = only(&app, id);
                let root_box = box_of(&root);
                assert!(
                    root_box.0 + root_box.2 <= split_x - clearance + 0.5,
                    "at {width} px and {scale} scale {id} ends at {}, past the fold clear limit {}",
                    root_box.0 + root_box.2,
                    split_x - clearance
                );
                for text in text_boxes_of(&root) {
                    assert!(
                        text.0 + text.2 <= split_x - clearance + 0.5,
                        "at {width} px and {scale} scale a text of {id} ends at {}, past the fold clear limit {}",
                        text.0 + text.2,
                        split_x - clearance
                    );
                }
            }
            for id in ["SettingSwitch::track", "SettingsVolumeSlider::handle"] {
                for element in ElementHandle::find_by_element_id(&app, id) {
                    let element_box = box_of(&element);
                    if element_box.0 < split_x {
                        assert!(
                            element_box.0 + element_box.2 <= split_x - clearance + 0.5,
                            "at {width} px and {scale} scale {id} ends at {}, past the fold clear limit {}",
                            element_box.0 + element_box.2,
                            split_x - clearance
                        );
                    }
                }
            }
        }
    }
}

/// A made-up lying fold at each Settings row,
/// template rows included,
/// hops that whole row and the rows after it below
/// the band at every width and text size.
#[test]
fn a_lying_fold_moves_every_settings_row_off_its_band() {
    const FOLD_WINDOW_HEIGHT: f32 = 2000.0;
    for width in WIDTHS {
        for scale in SCALES {
            let app = settings_at(width, FOLD_WINDOW_HEIGHT, scale);
            for (id, index, label) in [
                ("SettingsPage::row-box", 0, "first template row"),
                ("SettingsPage::row-box", 1, "second template row"),
                ("SettingsPage::switch-row", 0, "Auto-play row"),
                ("SettingsPage::volume-row", 0, "Volume row"),
                ("SettingsPage::invert-row", 0, "Invert theme row"),
                ("SettingsPage::size-toggle", 0, "Text size row"),
                ("SettingsPage::memory-row", 0, "Memory row"),
                ("SettingsPage::permissions-row", 0, "Permissions row"),
                ("SettingsPage::licenses-row", 0, "Licenses row"),
            ] {
                assert_lying_fold_hops_row(&app, width, FOLD_WINDOW_HEIGHT, id, index, label);
            }
        }
    }
}

/// A made-up lying fold at the notice card above the list hops the whole card and the rows after it below the band at
/// every width and text size.
#[test]
fn a_lying_fold_moves_the_notice_above_the_list_off_its_band() {
    const FOLD_WINDOW_HEIGHT: f32 = 2000.0;
    for width in WIDTHS {
        for scale in SCALES {
            let app = settings_at(width, FOLD_WINDOW_HEIGHT, scale);
            app.set_keystore_notice(
                "The system keystore is unavailable, so the session cannot be saved yet.".into(),
            );
            settle();
            advance(200);
            assert_lying_fold_hops_row(
                &app,
                width,
                FOLD_WINDOW_HEIGHT,
                "SettingsPage::keystore-notice-card",
                0,
                "keystore notice",
            );
        }
    }
}

/// The keyboard reaches each Settings row in the same order at every width and text size.
#[test]
fn the_keyboard_reaches_each_control_in_the_same_order() {
    let expected = [
        "template-0",
        "template-1",
        "auto-play",
        "volume",
        "invert-theme",
        "text-size",
        "memory",
        "permissions",
        "licenses",
    ];
    for width in WIDTHS {
        for scale in SCALES {
            let app = settings_at(width, WINDOW_HEIGHT, scale);
            tap(&app, "Home");
            let mut reached: Vec<String> = vec![settings_row(&app)];
            for _ in 0..expected.len() + 2 {
                tap(&app, "Down");
                let name = settings_row(&app);
                if reached.last() == Some(&name) {
                    break;
                }
                reached.push(name);
            }
            assert_eq!(reached, expected, "at {width} px and {scale} scale");
        }
    }
}

/// A screen reader hears the same rows,
/// roles,
/// names and descriptions at every width and text size.
#[test]
fn a_screen_reader_hears_the_same_rows_at_every_width_and_text_size() {
    for width in WIDTHS {
        let wide = width >= music_player::settings_layout::WIDE_FROM_WIDTH;
        for scale in SCALES {
            let app = settings_at(width, WINDOW_HEIGHT, scale);
            let switch_row = only(&app, "SettingsPage::switch-row");
            let switch_touch = row_touch(&switch_row);
            assert_eq!(switch_touch.accessible_role(), Some(AccessibleRole::Switch));
            assert_eq!(
                switch_touch.accessible_label().as_deref(),
                Some("Auto-play on select")
            );
            assert_eq!(
                switch_touch.accessible_description().as_deref(),
                Some(app.get_auto_play_on_select_text().as_str())
            );
            assert_eq!(
                switch_touch.accessible_checked(),
                Some(app.get_auto_play_on_select())
            );

            let volume_row = only(&app, "SettingsPage::volume-row");
            let slider = row_touch(&volume_row);
            assert_eq!(slider.accessible_role(), Some(AccessibleRole::Slider));
            assert_eq!(slider.accessible_label().as_deref(), Some("Volume"));

            let invert_row = only(&app, "SettingsPage::invert-row");
            let invert = row_touch(&invert_row);
            assert_eq!(invert.accessible_role(), Some(AccessibleRole::Switch));
            assert_eq!(invert.accessible_label().as_deref(), Some("Invert theme"));

            let size_touch = row_touch(&only(&app, "SettingsPage::size-toggle"));
            assert_eq!(size_touch.accessible_role(), Some(AccessibleRole::Button));
            assert_eq!(size_touch.accessible_label().as_deref(), Some("Text size"));
            assert_eq!(
                size_touch.accessible_description().as_deref(),
                Some(app.get_text_size_spoken().as_str())
            );

            for (id, label, description) in [
                (
                    "SettingsPage::memory-row",
                    "Memory for track levels",
                    app.get_memory_summary().to_string(),
                ),
                (
                    "SettingsPage::permissions-row",
                    "Permissions",
                    "What the player may access".to_owned(),
                ),
                (
                    "SettingsPage::licenses-row",
                    "Licenses",
                    "Third-party notices".to_owned(),
                ),
            ] {
                let touch = row_touch(&only(&app, id));
                assert_eq!(touch.accessible_role(), Some(AccessibleRole::Button));
                assert_eq!(touch.accessible_label().as_deref(), Some(label));
                assert_eq!(
                    touch.accessible_description().as_deref(),
                    Some(description.as_str())
                );
            }

            let templates = app.get_settings_rows();
            let template_roots = roots(&app, "SettingsPage::row-box");
            assert_eq!(template_roots.len(), templates.row_count());
            for (index, root) in template_roots.iter().enumerate() {
                let row = templates.row_data(index).expect("a template row");
                let touch = row_touch(root);
                assert_eq!(touch.accessible_role(), Some(AccessibleRole::Button));
                assert_eq!(
                    touch.accessible_label().as_deref(),
                    Some(format!("{}, {}", row.label, row.line).as_str())
                );
                let current = wide && app.get_settings_selected() == index as i32;
                assert_eq!(
                    touch.accessible_description().as_deref(),
                    Some(if current { "Current page" } else { "" })
                );
            }
        }
    }
}
