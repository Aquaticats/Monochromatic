//! Window tests of the Licenses row of Settings and the Licenses page it opens.
//!
//! What:
//! each test builds the real window on the testing backend (or the software renderer for the focus ring),
//! sends real pointer and key events and accessibility actions,
//! and reads what the row says to assistive technology,
//! where its parts sit,
//! which page is shown,
//! and what the page holds.
//! Why:
//! the row,
//! the route,
//! Escape and the notice list only exist together in the composed window,
//! and Slint's Royalty-free license is met only if the page really shows the AboutSlint widget.
//! Note:
//! element lookup by id needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the repo test task sets.

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
use music_player::settings_layout::{
    ICON_DIAMETER,
    ICON_X_FROM_EDGE,
    ROW_GAP,
    SIDE_MARGIN,
    TITLE_X_FROM_EDGE,
    header_height,
    list_pane_width,
    row_height,
    row_width,
};
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
    Model,
    ModelRc,
};

use crate::AppWindow;
use crate::ui_focus_ring_tests::{
    Case,
    case,
    check_focused,
    run_case,
};
use crate::ui_licenses::NoticeBlocks;
use crate::ui_render_support::Rendered;
use crate::ui_screen::{
    read_state,
    update_state,
};
use crate::ui_screen_view::Route;
use crate::ui_settings::open_settings;
use crate::ui_test_support::{
    advance,
    chord,
    focus_label,
    fresh_window_at,
    only_under,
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

/// Height of the section heading above a group:
/// 16 above the label,
/// the label,
/// and 8 below.
const HEADING_HEIGHT: f32 = 44.0;

/// What:
/// `open_settings_at` builds a window of the given width and opens Settings on it.
fn open_settings_at(width: f32) -> AppWindow {
    // Tall enough for the whole list: the Text size group put the Licenses row below 900 px, and a row outside the window
    // is not listed by the element search.
    let (app, _host) = fresh_window_at(width, 1800.0);
    open_settings(&app);
    settle();
    return app;
}

/// What:
/// `elements` lists the elements with a qualified id,
/// in tree order.
fn elements(
    app: &AppWindow,
    id: &str,
) -> Vec<ElementHandle> {
    return ElementHandle::find_by_element_id(app, id).collect();
}

/// What:
/// `only` gives the single element with a qualified id.
fn only(
    app: &AppWindow,
    id: &str,
) -> ElementHandle {
    let mut found = elements(app, id);
    assert_eq!(found.len(), 1, "exactly one {id}, found {}", found.len());
    return found.remove(0);
}

/// What:
/// `box_of` gives an element's window position and size as `(x, y, width, height)`.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `click_center` presses and releases the left pointer button at the middle of `element`.
/// Why:
/// a pointer click is how a person activates a row beside an open page.
fn click_center(
    app: &AppWindow,
    element: &ElementHandle,
) {
    let (x, y, width, height) = box_of(element);
    let position = LogicalPosition::new(x + width / 2.0, y + height / 2.0);
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position,
        button: PointerEventButton::Left,
    });
    settle();
}

/// What:
/// `focus_settings_list` moves the keyboard back to the Settings list with Shift+Tab.
/// Why:
/// the list stays beside a page in a wide window,
/// and Enter or Space acts on its focused row.
fn focus_settings_list(app: &AppWindow) {
    for _ in 0..40 {
        if focus_label(app) == "settings-list" {
            return;
        }
        chord(app, &["Shift"], "Tab");
        settle();
    }
    panic!(
        "Shift+Tab never reached the Settings list, focus is {:?}",
        focus_label(app)
    );
}

/// What:
/// `count_of` counts the elements of one component type under the window.
fn count_of(
    app: &AppWindow,
    type_name: &str,
) -> usize {
    return ElementHandle::find_by_element_type_name(app, type_name).count();
}

/// What:
/// `escape` classifies and runs an Escape key press the way the window's key scope does.
fn escape(app: &AppWindow) -> bool {
    let key_scope_used =
        app.invoke_key_pressed("\u{1b}".into(), false, false, false, false, false, false);
    settle();
    return key_scope_used;
}

/// What:
/// `open_licenses_by_keyboard` moves the keyboard to the Licenses row with End and presses Enter.
fn open_licenses_by_keyboard(app: &AppWindow) {
    tap(app, "End");
    tap(app, "Enter");
}

/// The invented notice text with a section title,
/// wrapped prose,
/// a subsection title and two library lines.
const BLOCK_NOTICES: &str = "========================================\nInvented section title\n========================================\n\nThis invented paragraph is long enough to count as a wrapped line of prose.\nIts second line is also long enough to count in the page's reader.\nend.\n\nInvented subsection title\n----------------------------------------\n\ninvented.example:first:1.0\ninvented.example:second:2.0\n";

/// The joined prose paragraph the invented notice text holds.
const BLOCK_PROSE: &str = "This invented paragraph is long enough to count as a wrapped line of prose. Its second line is also long enough to count in the page's reader. end.";

/// The element ids of the four text kinds a notice block can draw.
const NOTICE_TEXT_IDS: [&str; 2] = ["LicensesPage::section-heading", "LicensesPage::lines-text"];

/// Every notice block text element the page has built,
/// of all four kinds.
fn notice_texts(app: &AppWindow) -> Vec<ElementHandle> {
    let mut texts: Vec<ElementHandle> = Vec::new();
    for id in NOTICE_TEXT_IDS {
        texts.extend(elements(app, id));
    }
    return texts;
}

/// What:
/// `y_of_first_notice_line` gives the window y of the first block text the list has built.
fn y_of_first_notice_line(app: &AppWindow) -> f32 {
    return notice_texts(app)
        .iter()
        .map(|line| return box_of(line).1)
        .fold(f32::MAX, f32::min);
}

//region The row

#[test]
fn the_licenses_row_is_a_labelled_button_under_an_about_heading_in_both_forms() {
    for width in [360.0, 443.0, 850.0] {
        let app = open_settings_at(width);
        let touch = only(&app, "SettingsPage::licenses-touch");
        assert_eq!(
            touch.accessible_role(),
            Some(AccessibleRole::Button),
            "width {width}"
        );
        assert_eq!(
            touch.accessible_label().as_deref(),
            Some("Licenses"),
            "width {width}"
        );
        assert_eq!(
            touch.accessible_description().as_deref(),
            Some("Third-party notices"),
            "width {width}"
        );
        // The row ends the About group: below the Permissions row, which sits one 44 px heading below the Memory row,
        // 16 px in from the pane edges and as tall as every row.
        let switch = only(&app, "SettingsPage::switch-row");
        let memory = only(&app, "SettingsPage::memory-touch");
        let (switch_x, _switch_y, switch_width, _switch_height) = box_of(&switch);
        let (_memory_x, memory_y, _memory_width, memory_height) = box_of(&memory);
        let (x, y, row_wide, row_high) = box_of(&touch);
        assert_eq!(
            (x, row_high),
            (SIDE_MARGIN, row_height(1.0)),
            "width {width}"
        );
        assert_eq!(x, switch_x, "width {width}");
        assert_eq!(
            row_wide,
            switch_width.min(row_width(list_pane_width(width))),
            "width {width}"
        );
        let (_permissions_x, permissions_y, _permissions_width, permissions_height) =
            box_of(&only(&app, "SettingsPage::permissions-touch"));
        assert_eq!(
            permissions_y,
            memory_y + memory_height + HEADING_HEIGHT,
            "width {width}"
        );
        assert_eq!(
            y,
            permissions_y + permissions_height + ROW_GAP,
            "width {width}"
        );
    }
}

#[test]
fn the_licenses_row_icon_and_title_sit_where_a_template_row_puts_them() {
    let app = open_settings_at(443.0);
    let (row_x, row_y, _width, _height) = box_of(&only(&app, "SettingsPage::licenses-touch"));
    let (icon_x, icon_y, icon_width, icon_height) = box_of(&only_under(
        &app,
        "SettingsPage::licenses-row",
        "SettingsListRow::row-icon",
    ));
    assert_eq!(
        (icon_x, icon_width, icon_height),
        (ICON_X_FROM_EDGE, ICON_DIAMETER, ICON_DIAMETER)
    );
    assert_eq!(
        icon_y,
        row_y + (row_height(1.0) - ICON_DIAMETER) / 2.0,
        "the circle is centered on the row"
    );
    assert_eq!(
        box_of(&only_under(
            &app,
            "SettingsPage::licenses-row",
            "SettingsListRow::row-title"
        ))
        .0,
        TITLE_X_FROM_EDGE
    );
    assert_eq!(row_x, SIDE_MARGIN);
}

#[test]
fn the_accessibility_action_of_the_licenses_row_opens_the_page_and_keeps_the_editor() {
    for width in [443.0, 850.0] {
        let app = open_settings_at(width);
        let kind_before =
            read_state(|state| return state.editor.as_ref().map(|editor| return editor.kind()));
        only(&app, "SettingsPage::licenses-touch").invoke_accessible_default_action();
        settle();
        assert_eq!(app.get_route(), Route::Licenses.to_int(), "width {width}");
        assert_eq!(count_of(&app, "LicensesPage"), 1, "width {width}");
        assert_eq!(
            count_of(&app, "SettingsPage"),
            usize::from(app.get_unfolded()),
            "wide windows keep the list at width {width}"
        );
        assert_eq!(
            count_of(&app, "TemplateEditor"),
            0,
            "so is the editor pane at width {width}"
        );
        let kind_now =
            read_state(|state| return state.editor.as_ref().map(|editor| return editor.kind()));
        assert_eq!(
            kind_now, kind_before,
            "the open template is kept at width {width}"
        );
    }
}

#[test]
fn a_click_on_the_licenses_row_opens_the_page() {
    let app = open_settings_at(443.0);
    let touch = only(&app, "SettingsPage::licenses-touch");
    let (x, y, width, height) = box_of(&touch);
    let position = slint::LogicalPosition::new(x + width / 2.0, y + height / 2.0);
    app.window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved {
            position,
        });
    app.window()
        .dispatch_event(slint::platform::WindowEvent::PointerPressed {
            position,
            button: slint::platform::PointerEventButton::Left,
        });
    app.window()
        .dispatch_event(slint::platform::WindowEvent::PointerReleased {
            position,
            button: slint::platform::PointerEventButton::Left,
        });
    settle();
    assert_eq!(app.get_route(), Route::Licenses.to_int());
}

//endregion

//region The page

#[test]
fn the_page_shows_the_made_with_slint_widget_the_royalty_free_license_asks_for() {
    for width in [360.0, 443.0, 850.0] {
        let app = open_settings_at(width);
        open_licenses_by_keyboard(&app);
        assert_eq!(app.get_route(), Route::Licenses.to_int(), "width {width}");
        let widgets =
            ElementHandle::find_by_element_type_name(&app, "AboutSlint").collect::<Vec<_>>();
        assert_eq!(
            widgets.len(),
            1,
            "the page holds exactly one AboutSlint at width {width}"
        );
        let (x, y, widget_width, widget_height) = box_of(&widgets[0]);
        assert!(
            widget_width > 0.0 && widget_height >= 60.0,
            "the widget has room: {widget_width} by {widget_height}"
        );
        assert!(
            x >= 0.0 && x + widget_width <= width + 0.5,
            "the widget is inside the window at width {width}"
        );
        assert!(
            y >= header_height(1.0),
            "the widget is below the header at width {width}"
        );
        let mut labels = Vec::new();
        for image in ElementHandle::find_by_element_type_name(&app, "Image") {
            labels.extend(image.accessible_label());
        }
        assert!(
            labels.iter().any(|label| return label == "#MadeWithSlint"),
            "the widget's logo is announced: {labels:?}"
        );
    }
}

#[test]
fn the_page_gives_the_list_the_notice_lines_and_releases_them_on_close() {
    let app = open_settings_at(443.0);
    assert_eq!(
        app.get_licenses_blocks().row_count(),
        0,
        "Settings holds no notice text"
    );
    open_licenses_by_keyboard(&app);
    let expected = NoticeBlocks::new(music_player::licenses::NOTICES).row_count();
    assert!(expected >= 1);
    assert_eq!(
        app.get_licenses_blocks().row_count(),
        expected,
        "every block of the embedded notices"
    );
    assert!(escape(&app));
    assert_eq!(
        app.get_licenses_blocks().row_count(),
        0,
        "the text is released when the page closes"
    );
}

/// The page shows section and subsection titles as heading texts,
/// prose as one paragraph,
/// and library lines as one block.
/// Why:
/// a listener sees the four kinds of notice block as the hand-written Android page showed them.
#[test]
fn the_page_shows_notice_blocks_as_titles_prose_and_preformatted_lines() {
    let app = open_settings_at(443.0);
    open_licenses_by_keyboard(&app);
    app.set_licenses_blocks(ModelRc::new(NoticeBlocks::new(BLOCK_NOTICES)));
    settle();
    advance(200);
    let headings: Vec<String> = ElementHandle::find_by_element_type_name(&app, "HeadingText")
        .into_iter()
        .filter_map(|element| return element.accessible_label())
        .map(|label| return label.to_string())
        .collect();
    assert!(
        headings
            .iter()
            .any(|label| return label == "Invented section title"),
        "the section title is a heading text: {headings:?}"
    );
    assert!(
        headings
            .iter()
            .any(|label| return label == "Invented subsection title"),
        "the subsection title is a heading text: {headings:?}"
    );
    let prose = page_text_labelled(&app, BLOCK_PROSE);
    assert!(
        ElementHandle::find_by_element_type_name(&app, "HeadingText").all(|element| {
            return element.accessible_label().as_deref() != Some(BLOCK_PROSE);
        }),
        "the prose paragraph is not a heading: {}",
        prose.accessible_label().unwrap_or_default()
    );
    let lines = page_text_labelled(
        &app,
        "invented.example:first:1.0\ninvented.example:second:2.0",
    );
    assert_eq!(
        lines.accessible_label().as_deref(),
        Some("invented.example:first:1.0\ninvented.example:second:2.0"),
        "the two library lines keep their break in one preformatted block"
    );
}

#[test]
fn the_list_builds_only_the_blocks_in_view_of_a_40000_line_text() {
    let app = open_settings_at(443.0);
    open_licenses_by_keyboard(&app);
    let text: &'static str = Box::leak(
        (0..40_000)
            .map(|line| format!("Line {line} of a long license text\n\n"))
            .collect::<String>()
            .into_boxed_str(),
    );
    app.set_licenses_blocks(ModelRc::new(NoticeBlocks::new(text)));
    settle();
    let built = notice_texts(&app).len();
    assert!(built > 5, "some lines are drawn: {built}");
    assert!(built < 150, "far fewer than 40000 lines are built: {built}");
}

#[test]
fn the_page_announces_its_text_and_its_back_button() {
    let app = open_settings_at(443.0);
    open_licenses_by_keyboard(&app);
    let text = only(&app, "LicensesPage::text-focus");
    assert_eq!(text.accessible_label().as_deref(), Some("License notices"));
    assert_eq!(text.accessible_role(), Some(AccessibleRole::Groupbox));
    let back = only(&app, "SettingsPageHeader::back-stop");
    assert_eq!(back.accessible_role(), Some(AccessibleRole::Button));
    assert_eq!(back.accessible_label().as_deref(), Some("Back"));
}

/// The notice scrollbar's accessible offset in pixels,
/// zero at the top and positive scrolls down.
fn licenses_scroll_value(app: &AppWindow) -> f32 {
    let text = only(app, "LicensesPage::scrollbar")
        .accessible_value()
        .unwrap_or_default()
        .to_string();
    return text.parse::<f32>().unwrap_or(0.0);
}

#[test]
fn the_arrow_and_page_keys_scroll_the_notices_and_home_returns_to_the_top() {
    let app = open_settings_at(443.0);
    open_licenses_by_keyboard(&app);
    let text: &'static str = Box::leak(
        (0..400)
            .map(|line| format!("Line {line} of a long license text\n\n"))
            .collect::<String>()
            .into_boxed_str(),
    );
    app.set_licenses_blocks(ModelRc::new(NoticeBlocks::new(text)));
    settle();
    let top = y_of_first_notice_line(&app);
    assert_eq!(
        licenses_scroll_value(&app),
        0.0,
        "the list starts at its top"
    );
    tap(&app, "Down");
    let after_down = licenses_scroll_value(&app);
    assert!(after_down > 0.0, "Down scrolls down: {after_down}");
    tap(&app, "PageDown");
    let after_page = licenses_scroll_value(&app);
    assert!(
        after_page > after_down + 1.0,
        "Page Down scrolls further: {after_down} to {after_page}"
    );
    tap(&app, "Up");
    let after_up = licenses_scroll_value(&app);
    assert!(
        after_up < after_page,
        "Up scrolls back: {after_page} to {after_up}"
    );
    tap(&app, "End");
    assert!(
        licenses_scroll_value(&app) > after_up + 1.0,
        "End scrolls to the end"
    );
    tap(&app, "Home");
    assert_eq!(licenses_scroll_value(&app), 0.0, "Home returns to the top");
    assert_eq!(
        y_of_first_notice_line(&app),
        top,
        "Home returns to the first block"
    );
}

//endregion

//region Closing

#[test]
fn escape_leaves_the_detail_on_narrow_windows_and_closes_wide_settings() {
    for width in [443.0, 850.0] {
        let app = open_settings_at(width);
        open_licenses_by_keyboard(&app);
        assert_eq!(app.get_route(), Route::Licenses.to_int(), "width {width}");
        assert!(
            escape(&app),
            "the key scope uses Escape on the Licenses page at width {width}"
        );
        if app.get_unfolded() {
            assert_eq!(app.get_route(), Route::Player.to_int());
            assert_eq!(app.get_licenses_blocks().row_count(), 0);
            continue;
        }
        assert_eq!(
            app.get_route(),
            Route::Settings.to_int(),
            "Escape returns to Settings at width {width}"
        );
        assert_eq!(count_of(&app, "SettingsPage"), 1, "width {width}");
        assert!(
            read_state(|state| return state.editor.is_some()),
            "the editor value is still held at width {width}"
        );
        assert!(escape(&app));
        assert_eq!(
            app.get_route(),
            Route::Player.to_int(),
            "a second Escape closes Settings at width {width}"
        );
    }
}

#[test]
fn the_back_arrow_returns_to_settings_and_the_keyboard_is_on_the_licenses_row() {
    let app = open_settings_at(443.0);
    open_licenses_by_keyboard(&app);
    only(&app, "SettingsPageHeader::back-stop").invoke_accessible_default_action();
    settle();
    assert_eq!(app.get_route(), Route::Settings.to_int());
    // Enter acts on the focused row: it is the Licenses row again, so the page opens a second time.
    tap(&app, "Enter");
    assert_eq!(
        app.get_route(),
        Route::Licenses.to_int(),
        "focus came back on the Licenses row"
    );
}

#[test]
fn wide_settings_keeps_the_list_and_can_reselect_the_same_template_after_licenses() {
    let app = open_settings_at(850.0);
    open_licenses_by_keyboard(&app);
    let row = only(&app, "SettingsPage::licenses-touch");
    assert_eq!(
        row.accessible_description().as_deref(),
        Some("Current page. Third-party notices")
    );
    let (left, _, width, _) = box_of(&row);
    let list = only(&app, "LicensesPage::notice-list");
    assert!(box_of(&list).0 >= left + width);
    assert!(
        only_page(&app)
            .query_descendants()
            .match_id("SettingsPageHeader::back-touch")
            .find_all()
            .is_empty(),
        "the wide Licenses page has no Back control"
    );
    let templates = elements(&app, "SettingsPage::row-touch");
    assert!(
        templates
            .iter()
            .all(|target| return target.accessible_description().as_deref() != Some("Current page"))
    );
    templates[0].invoke_accessible_default_action();
    settle();
    assert_eq!(app.get_route(), Route::Settings.to_int());
    assert_eq!(count_of(&app, "TemplateEditor"), 1);
    assert_eq!(app.get_licenses_blocks().row_count(), 0);
}

#[test]
fn settings_opened_afresh_starts_on_the_first_row_not_on_licenses() {
    let app = open_settings_at(443.0);
    open_licenses_by_keyboard(&app);
    assert!(escape(&app));
    assert!(escape(&app), "closes Settings");
    assert_eq!(app.get_route(), Route::Player.to_int());
    update_state(|state| state.route = Route::Player);
    press(&app, ShortcutAction::Settings);
    settle();
    assert_eq!(app.get_route(), Route::Settings.to_int());
    tap(&app, "Enter");
    assert_eq!(
        app.get_route(),
        Route::TemplateEditor.to_int(),
        "Enter acts on the first row after a fresh open"
    );
}

#[test]
fn a_template_editor_visited_after_licenses_returns_to_the_first_row_not_to_licenses() {
    let app = open_settings_at(443.0);
    open_licenses_by_keyboard(&app);
    assert!(escape(&app));
    assert_eq!(app.get_route(), Route::Settings.to_int());
    tap(&app, "Home");
    tap(&app, "Enter");
    assert_eq!(
        app.get_route(),
        Route::TemplateEditor.to_int(),
        "Home then Enter opens the first template"
    );
    app.invoke_editor_back();
    settle();
    assert_eq!(app.get_route(), Route::Settings.to_int());
    tap(&app, "Enter");
    assert_eq!(
        app.get_route(),
        Route::TemplateEditor.to_int(),
        "the keyboard is on the first row again, not on Licenses"
    );
}

//endregion

//region Switching between pages

/// Every page row opens its page from another page or a template by click,
/// Enter and Space.
/// Why:
/// the three open functions used to return unless the route was Settings,
/// so in a wide window the rows beside an open page did nothing.
#[test]
fn every_page_row_opens_from_another_page_or_a_template_by_click_enter_and_space() {
    let rows = [
        (
            "SettingsPage::size-touch",
            "Text size",
            Route::TextSize,
            "TextSizePage",
            "text-size-0-number",
        ),
        (
            "SettingsPage::memory-touch",
            "Memory for track levels",
            Route::Memory,
            "MemoryPage",
            "memory-number",
        ),
        (
            "SettingsPage::permissions-touch",
            "Permissions",
            Route::Permissions,
            "PermissionsPage",
            "settings-list",
        ),
        (
            "SettingsPage::licenses-touch",
            "Licenses",
            Route::Licenses,
            "LicensesPage",
            "licenses-text",
        ),
    ];
    let sources: [Option<&str>; 5] = [
        None,
        Some("SettingsPage::size-touch"),
        Some("SettingsPage::memory-touch"),
        Some("SettingsPage::permissions-touch"),
        Some("SettingsPage::licenses-touch"),
    ];
    for source in sources {
        for (target_row, target_label, target_route, _target_page, target_focus) in rows {
            if source == Some(target_row) {
                continue;
            }
            for method in ["click", "Enter", " "] {
                let app = open_settings_at(850.0);
                if let Some(source_row) = source {
                    only(&app, source_row).invoke_accessible_default_action();
                    settle();
                    advance(160);
                } else {
                    assert_eq!(
                        count_of(&app, "TemplateEditor"),
                        1,
                        "a template sits in the right pane"
                    );
                }
                if source == Some("SettingsPage::licenses-touch") {
                    assert!(
                        app.get_licenses_blocks().row_count() > 0,
                        "the source Licenses page holds its text"
                    );
                }
                if method == "click" {
                    click_center(&app, &only(&app, target_row));
                } else {
                    focus_settings_list(&app);
                    tap(&app, "End");
                    if target_route != Route::Licenses {
                        tap(&app, "Up");
                    }
                    if target_route == Route::TextSize {
                        tap(&app, "Up");
                    }
                    if target_route == Route::TextSize || target_route == Route::Memory {
                        tap(&app, "Up");
                    }
                    tap(&app, method);
                }
                settle();
                advance(160);
                assert_eq!(
                    app.get_route(),
                    target_route.to_int(),
                    "{method} on {target_label} from {source:?}"
                );
                for (_row_id, _label, route, page, _focus) in rows {
                    assert_eq!(
                        count_of(&app, page),
                        usize::from(route == target_route),
                        "{page} presence after opening {target_label}"
                    );
                }
                assert_eq!(
                    count_of(&app, "SettingsPage"),
                    1,
                    "the wide list stays mounted"
                );
                assert!(
                    labelled_by_id_or_label(&app, target_label)
                        .accessible_description()
                        .is_some_and(|description| return description.starts_with("Current page")),
                    "the {target_label} row is open"
                );
                assert_eq!(
                    focus_label(&app),
                    target_focus,
                    "focus after opening {target_label}"
                );
                if source == Some("SettingsPage::licenses-touch") {
                    assert_eq!(
                        app.get_licenses_blocks().row_count(),
                        0,
                        "leaving Licenses released the notice text"
                    );
                }
                assert!(
                    escape(&app),
                    "Escape closes wide Settings from {target_label}"
                );
                assert_eq!(
                    app.get_route(),
                    Route::Player.to_int(),
                    "the way back closes Settings"
                );
            }
        }
    }
}

/// What:
/// `labelled_by_id_or_label` finds the Settings row whose accessible label is `label`.
/// Why:
/// one row's touch element is matched by the name a screen reader announces.
fn labelled_by_id_or_label(
    app: &AppWindow,
    label: &str,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(app, label)
        .filter(|element| return element.accessible_role() == Some(AccessibleRole::Button))
        .collect();
    assert_eq!(found.len(), 1, "exactly one button is labelled {label:?}");
    return found.remove(0);
}

/// Leaving a number page for another page applies its open field and clears number editing.
/// Why:
/// D144 applies a typed number when its field is left,
/// and the old page's editing flag used to stay set,
/// so the next Escape did nothing.
#[test]
fn leaving_a_number_page_for_another_page_applies_the_open_field() {
    let pairs = [
        (
            "SettingsPage::size-touch",
            "SettingsPage::memory-touch",
            Route::Memory,
            "Text size",
            "memory-field",
        ),
        (
            "SettingsPage::memory-touch",
            "SettingsPage::permissions-touch",
            Route::Permissions,
            "Memory for track levels",
            "settings-list",
        ),
        (
            "SettingsPage::memory-touch",
            "SettingsPage::licenses-touch",
            Route::Licenses,
            "Memory for track levels",
            "licenses",
        ),
    ];
    for (source_row, target_row, target_route, target_label, _target_focus) in pairs {
        let app = open_settings_at(850.0);
        only(&app, source_row).invoke_accessible_default_action();
        settle();
        advance(160);
        tap(&app, "Enter");
        assert_eq!(
            focus_label(&app),
            if source_row == "SettingsPage::size-touch" {
                "text-size-0-field"
            } else {
                "memory-field"
            }
        );
        app.window().dispatch_event(WindowEvent::KeyPressed {
            text: slint::SharedString::from("29"),
        });
        app.window().dispatch_event(WindowEvent::KeyReleased {
            text: slint::SharedString::from("29"),
        });
        settle();
        assert!(
            app.get_number_editing(),
            "the field is editing before the switch"
        );
        only(&app, target_row).invoke_accessible_default_action();
        settle();
        advance(160);
        assert_eq!(
            app.get_route(),
            target_route.to_int(),
            "the {target_label} row opened its page"
        );
        assert!(
            !app.get_number_editing(),
            "leaving the page closed the open field"
        );
        if source_row == "SettingsPage::size-touch" {
            assert_eq!(
                read_state(|state| return state.text_sizes),
                music_player::text_size::TextSizes::default()
                    .with(music_player::text_size::TextElement::PaneTitle, 29),
                "leaving the field applied the typed size"
            );
        } else {
            assert_eq!(
                read_state(|state| return state.memory_limit_mb),
                Some(29),
                "leaving the field applied the typed limit"
            );
        }
        assert!(escape(&app), "Escape closes wide Settings after the switch");
        assert_eq!(app.get_route(), Route::Player.to_int());
    }
}

/// A template row pressed while a number is typed applies the number and shows the template.
/// Why:
/// a press on a row does not take the keyboard from the field,
/// so the page is told to apply what was typed before it goes.
#[test]
fn a_template_row_pressed_while_typing_applies_the_number() {
    let app = open_settings_at(850.0);
    only(&app, "SettingsPage::memory-touch").invoke_accessible_default_action();
    settle();
    advance(160);
    tap(&app, "Enter");
    assert_eq!(focus_label(&app), "memory-field");
    app.window().dispatch_event(WindowEvent::KeyPressed {
        text: slint::SharedString::from("29"),
    });
    app.window().dispatch_event(WindowEvent::KeyReleased {
        text: slint::SharedString::from("29"),
    });
    settle();
    click_center(&app, &elements(&app, "SettingsPage::row-touch")[1]);
    settle();
    advance(160);
    assert_eq!(
        app.get_route(),
        Route::Settings.to_int(),
        "the template sits beside the list again"
    );
    assert!(!app.get_number_editing());
    assert_eq!(read_state(|state| return state.memory_limit_mb), Some(29));
    assert_eq!(
        elements(&app, "SettingsPage::row-touch")[1]
            .accessible_description()
            .as_deref(),
        Some("Current page"),
        "the pressed template row is open"
    );
}

//endregion

//region The ring

#[test]
fn the_about_rows_rings_follow_their_group_corners_and_the_page_back_ring_is_a_circle() {
    let rendered = Rendered::new(443, 900);
    press(&rendered.app, ShortcutAction::Settings);
    rendered.wait(300);
    assert_eq!(rendered.app.get_route(), Route::Settings.to_int());
    // The Permissions row opens the About group, so its ring is round at the top and nearly square at the joint.
    tap(&rendered.app, "End");
    tap(&rendered.app, "Up");
    let permissions = Case {
        radii: [14.0, 14.0, 2.0, 2.0],
        ..case(
            "settings-list",
            "SettingsPage::permissions-row",
            (0.0, 0.0),
            0.0,
        )
    };
    check_focused(&rendered, &permissions);
    tap(&rendered.app, "End");
    let row = Case {
        radii: [2.0, 2.0, 14.0, 14.0],
        ..case(
            "settings-list",
            "SettingsPage::licenses-row",
            (0.0, 0.0),
            0.0,
        )
    };
    check_focused(&rendered, &row);
    tap(&rendered.app, "Enter");
    rendered.wait(300);
    assert_eq!(rendered.app.get_route(), Route::Licenses.to_int());
    run_case(
        &rendered,
        &case(
            "licenses-back",
            "SettingsPageHeader::back-stop",
            (0.0, 0.0),
            28.0,
        ),
    );
}

//endregion

//region Layout, folds and text size

/// The widths the page is checked at:
/// the narrow cover,
/// an ordinary unfolded window,
/// and a wide unfolded one.
const PAGE_WIDTHS: [f32; 3] = [443.0, 850.0, 1100.0];
/// A tall window that shows the whole Settings list and a long notice list.
const TALL_PAGE_HEIGHT: f32 = 1800.0;
/// A window tall enough for the page and its fold checks.
const PAGE_HEIGHT: f32 = 1200.0;
/// The system text scales the page is checked at.
const PAGE_SCALES: [f32; 2] = [1.0, 2.0];
/// Height of the made-up lying fold's widened band.
const LYING_FOLD_HEIGHT: f32 = 40.0;
/// The smallest side a hit area may have.
const TARGET_SIZE: f32 = 48.0;

/// Opens the Licenses page at `width` and `height` with the system text scale at `scale`.
fn licenses_page_at(
    width: f32,
    height: f32,
    scale: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, height);
    crate::ui_test_support::load_library(&app);
    open_settings(&app);
    settle();
    app.invoke_settings_open_licenses();
    settle();
    advance(160);
    crate::ui_text_scale::set_text_scale(&app, scale);
    settle();
    advance(200);
    return app;
}

/// Gives the mounted Licenses page.
fn only_page(app: &AppWindow) -> ElementHandle {
    return ElementHandle::find_by_element_type_name(app, "LicensesPage")
        .next()
        .expect("the Licenses page");
}

/// Gives the page's visible text boxes as `(x, y, width, height)` in window pixels.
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

/// In the wide form the Licenses page's Notices heading and first notice title start at its heading's edge at both text sizes.
#[test]
fn the_wide_licenses_page_starts_on_the_heading_edge() {
    for scale in PAGE_SCALES {
        let app = licenses_page_at(PAGE_WIDTHS[2], PAGE_HEIGHT, scale);
        let page = only_page(&app);
        let headings: Vec<ElementHandle> = page
            .query_descendants()
            .match_inherits("HeadingText")
            .find_all()
            .into_iter()
            .collect();
        let labelled_heading = |label: &str| -> f32 {
            let found: Vec<&ElementHandle> = headings
                .iter()
                .filter(|element| return element.accessible_label().as_deref() == Some(label))
                .collect();
            assert_eq!(found.len(), 1, "exactly one {label} heading");
            return box_of(found[0]).0;
        };
        let heading_x = labelled_heading("Licenses");
        let notices_x = labelled_heading("Notices");
        let first_block = ElementHandle::find_by_element_id(&app, "LicensesPage::section-heading")
            .next()
            .or_else(|| {
                return ElementHandle::find_by_element_id(&app, "LicensesPage::lines-text").next();
            })
            .expect("the first notice block text");
        for (name, x) in [
            ("Notices heading", notices_x),
            ("first notice text", box_of(&first_block).0),
        ] {
            assert!(
                (x - heading_x).abs() <= 0.5,
                "at {scale} scale the {name} starts at {x}, not at the heading edge {heading_x}"
            );
        }
    }
}

/// Gives the one page text whose accessible label is `label`.
fn page_text_labelled(
    app: &AppWindow,
    label: &str,
) -> ElementHandle {
    let page = only_page(app);
    let mut found: Vec<ElementHandle> = page
        .query_descendants()
        .match_inherits("Text")
        .find_all()
        .into_iter()
        .filter(|element| return element.accessible_label().as_deref() == Some(label))
        .collect();
    assert_eq!(found.len(), 1, "exactly one text labelled {label:?}");
    return found.remove(0);
}

/// Replaces the real notices with invented one-line blocks whose wrappings and heights the layout checks read.
fn show_invented_notice_lines(app: &AppWindow) {
    let text: &'static str = Box::leak(
        (0..200)
            .map(|line| {
                return format!(
                    "Invented notice line {line} with words to wrap on a narrow page\n\n"
                );
            })
            .collect::<String>()
            .into_boxed_str(),
    );
    app.set_licenses_blocks(ModelRc::new(NoticeBlocks::new(text)));
    settle();
    advance(200);
}

/// A made-up lying fold across the whole window width at `centre_y`,
/// `height` logical pixels tall.
fn lying_fold(
    centre_y: f32,
    height: f32,
    width: f32,
) -> music_player::fold::FoldAnswer {
    return music_player::fold::FoldAnswer::Fold(music_player::fold::Fold {
        bounds: music_player::fold::FoldBounds {
            left: 0.0,
            top: centre_y - height / 2.0,
            right: width,
            bottom: centre_y + height / 2.0,
        },
        orientation: music_player::fold::FoldOrientation::Lying,
        separating: true,
        occlusion: music_player::fold::FoldOcclusion::Hides,
    });
}

/// A lying fold across the header,
/// the heading and a notice line moves each text whole below its band at every width
/// and text size,
/// leaving no text of the page on the band.
#[test]
fn a_lying_fold_moves_the_licenses_page_off_its_band_at_every_width_and_text_size() {
    let labels = [
        "Licenses",
        "Notices",
        "Invented notice line 0 with words to wrap on a narrow page",
    ];
    for width in PAGE_WIDTHS {
        for scale in PAGE_SCALES {
            for label in labels {
                let app = licenses_page_at(width, PAGE_HEIGHT, scale);
                show_invented_notice_lines(&app);
                let before_target = page_text_labelled(&app, label);
                let (_x, y, _text_width, target_height) = box_of(&before_target);
                let centre = y + target_height / 2.0;
                let fold = lying_fold(centre, LYING_FOLD_HEIGHT, width);
                let band = music_player::fold::lying_band(&fold, width, PAGE_HEIGHT)
                    .expect("the lying fold crosses the window");
                crate::ui_fold::apply_answer(&app, &fold);
                settle();
                advance(200);
                let after_target = page_text_labelled(&app, label);
                assert!(
                    box_of(&after_target).1 >= band.1 - 0.5,
                    "{label:?} at {width} px and {scale} scale stayed at y {} above the band {band:?}",
                    box_of(&after_target).1
                );
                for (x, top, text_width, box_height) in page_text_boxes(&app) {
                    let bottom = top + box_height;
                    let touches = bottom > band.0 + 0.5 && top < band.1 - 0.5;
                    assert!(
                        !touches,
                        "at {width} px and {scale} scale a text box at x {x}, y {top}..{bottom} (width {text_width}) sits on the lying fold band {band:?}"
                    );
                }
            }
        }
    }
}

/// A made-up upright fold of `width` logical pixels centred at `centre_x`,
/// running the whole window height.
fn upright_fold(
    centre_x: f32,
    width: f32,
    height: f32,
) -> music_player::fold::FoldAnswer {
    return music_player::fold::FoldAnswer::Fold(music_player::fold::Fold {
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

/// The header title,
/// the heading and a notice line grow with the system text size at every width.
#[test]
fn the_header_the_heading_and_a_notice_line_grow_with_the_system_text_size() {
    for width in PAGE_WIDTHS {
        let small = licenses_page_at(width, TALL_PAGE_HEIGHT, 1.0);
        let large = licenses_page_at(width, TALL_PAGE_HEIGHT, 2.0);
        for label in ["Licenses", "Notices"] {
            let small_height = box_of(&page_text_labelled(&small, label)).3;
            let large_height = box_of(&page_text_labelled(&large, label)).3;
            assert!(
                large_height > small_height + 1.0,
                "at {width} px {label:?} is {small_height} px tall at 100 percent and {large_height} px at 200 percent"
            );
        }
        let small_line = box_of(&first_notice_line(&small)).3;
        let large_line = box_of(&first_notice_line(&large)).3;
        assert!(
            large_line > small_line + 1.0,
            "at {width} px a notice line is {small_line} px tall at 100 percent and {large_line} px at 200 percent"
        );
    }
}

/// Gives the first visible line of the notice list.
fn first_notice_line(app: &AppWindow) -> ElementHandle {
    let mut lines: Vec<(f32, ElementHandle)> = notice_texts(app)
        .into_iter()
        .filter_map(|element| {
            let (_x, y, width, height) = box_of(&element);
            if width <= 0.0
                || height <= 0.0
                || element.computed_opacity() <= 0.05
                || element
                    .accessible_label()
                    .is_none_or(|label| return label.trim().is_empty())
            {
                return None;
            }
            return Some((y, element));
        })
        .collect();
    lines.sort_by(|left, right| return left.0.total_cmp(&right.0));
    return lines.remove(0).1;
}

/// Every button of the page is at least 48 by 48 px at both text sizes and every width.
#[test]
fn every_button_of_the_licenses_page_is_at_least_48_by_48() {
    for width in PAGE_WIDTHS {
        for scale in PAGE_SCALES {
            let app = licenses_page_at(width, TALL_PAGE_HEIGHT, scale);
            let mut buttons: Vec<(String, ElementHandle)> = Vec::new();
            if width < 600.0 {
                for id in [
                    "SettingsPageHeader::back-touch",
                    "SettingsPageHeader::back-stop",
                ] {
                    let found: Vec<ElementHandle> =
                        ElementHandle::find_by_element_id(&app, id).collect();
                    assert_eq!(found.len(), 1, "exactly one {id} at {width} px");
                    for element in found {
                        buttons.push((id.to_owned(), element));
                    }
                }
            }
            let page = only_page(&app);
            for stop in page
                .query_descendants()
                .match_inherits("FocusStop")
                .find_all()
            {
                if stop.accessible_role() == Some(AccessibleRole::Button) {
                    buttons.push(("FocusStop button".to_owned(), stop));
                }
            }
            if width < 600.0 {
                assert!(!buttons.is_empty(), "the narrow page has its Back button");
            }
            for (name, element) in buttons {
                let size = element.size();
                assert!(
                    size.width >= TARGET_SIZE && size.height >= TARGET_SIZE,
                    "at {width} px and {scale} scale {name} is {} by {} px",
                    size.width,
                    size.height
                );
            }
        }
    }
}

/// The keyboard reaches each control of the page in the same order at every width and text size:
/// the notices take the keyboard when the page opens,
/// and in a narrow window Tab reaches Back and Shift+Tab returns to the notices.
#[test]
fn the_keyboard_reaches_each_control_in_the_same_order() {
    for width in PAGE_WIDTHS {
        for scale in PAGE_SCALES {
            let app = licenses_page_at(width, TALL_PAGE_HEIGHT, scale);
            assert_eq!(
                focus_label(&app),
                "licenses-text",
                "at {width} px and {scale} scale the notices take the keyboard"
            );
            if width < 600.0 {
                tap(&app, "Tab");
                assert_eq!(
                    focus_label(&app),
                    "licenses-back",
                    "at {width} px and {scale} scale Tab reaches Back"
                );
                chord(&app, &["Shift"], "Tab");
                settle();
                advance(160);
                assert_eq!(
                    focus_label(&app),
                    "licenses-text",
                    "at {width} px and {scale} scale Shift+Tab returns to the notices"
                );
            } else {
                assert!(
                    only_page(&app)
                        .query_descendants()
                        .match_id("SettingsPageHeader::back-stop")
                        .find_all()
                        .is_empty(),
                    "at {width} px the wide page has no Back control"
                );
            }
        }
    }
}

/// A screen reader hears the same page at every width and text size:
/// the title,
/// the Notices heading,
/// the notices group and Back where there is one,
/// the Slint attribution and readable notice lines.
#[test]
fn a_screen_reader_hears_the_same_at_every_width_and_text_size() {
    for width in PAGE_WIDTHS {
        for scale in PAGE_SCALES {
            let app = licenses_page_at(width, TALL_PAGE_HEIGHT, scale);
            let page = only_page(&app);
            let stops: Vec<String> = page
                .query_descendants()
                .match_inherits("FocusStop")
                .find_all()
                .into_iter()
                .filter_map(|element| return element.accessible_label())
                .map(|label| return label.to_string())
                .collect();
            let mut expected_stops: Vec<&str> = vec!["License notices"];
            if width < 600.0 {
                expected_stops.push("Back");
            }
            let mut sorted_stops = stops.clone();
            sorted_stops.sort();
            expected_stops.sort();
            assert_eq!(
                sorted_stops, expected_stops,
                "focus stops at {width} px and {scale} scale"
            );
            for label in ["Licenses", "Notices"] {
                let found: Vec<ElementHandle> = page
                    .query_descendants()
                    .match_inherits("Text")
                    .find_all()
                    .into_iter()
                    .filter(|element| {
                        return element.accessible_label().as_deref() == Some(label);
                    })
                    .collect();
                assert_eq!(
                    found.len(),
                    1,
                    "one {label:?} text at {width} px and {scale} scale"
                );
            }
            let images: Vec<String> = page
                .query_descendants()
                .match_inherits("Image")
                .find_all()
                .into_iter()
                .filter_map(|element| return element.accessible_label())
                .map(|label| return label.to_string())
                .collect();
            assert!(
                images.iter().any(|label| return label == "#MadeWithSlint"),
                "the Slint attribution is announced at {width} px and {scale} scale: {images:?}"
            );
            let lines = notice_texts(&app);
            assert!(
                lines.iter().any(|line| {
                    return line
                        .accessible_label()
                        .is_some_and(|label| return !label.trim().is_empty());
                }),
                "notice lines are readable at {width} px and {scale} scale"
            );
        }
    }
}

/// A made-up upright fold beside the wide page moves the split and keeps the page text clear of its band at both text
/// sizes.
#[test]
fn an_upright_fold_keeps_the_wide_licenses_page_clear_of_its_band() {
    const WINDOW_HEIGHT: f32 = 1000.0;
    for width in [850.0, 1100.0] {
        let centre = width * 0.43;
        let fold = upright_fold(centre, 100.0, WINDOW_HEIGHT);
        let split_x = centre.round();
        let clearance = 50.0;
        for scale in PAGE_SCALES {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            crate::ui_test_support::load_library(&app);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            open_settings(&app);
            settle();
            app.invoke_settings_open_licenses();
            settle();
            advance(160);
            let page = only_page(&app);
            assert_eq!(
                page.absolute_position().x,
                split_x,
                "at {width} px and {scale} scale the page starts at the fold"
            );
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            for (x, y, text_width, text_height) in page_text_boxes(&app) {
                assert!(
                    x >= split_x + clearance - 0.5,
                    "at {width} px and {scale} scale a text box at x {x}, y {y}..{} (width {text_width}, height {text_height}) starts left of the fold clearance {}",
                    y + text_height,
                    split_x + clearance
                );
            }
        }
    }
}

//endregion

//region The notice rule's width

/// Reads a length property in pixels from a Slint source file.
fn px_property(
    source: &str,
    name: &str,
) -> f32 {
    let line = source
        .lines()
        .find(|line| return line.contains(name))
        .expect("the property is in the source");
    let value = line
        .split(name)
        .nth(1)
        .expect("the value follows the name")
        .split(':')
        .nth(1)
        .expect("a colon follows the property name")
        .trim()
        .split("px")
        .next()
        .expect("the value has pixels")
        .trim();
    return value
        .parse::<f32>()
        .expect("the value is a number of pixels");
}

/// The dividing line of the notice file fits the narrowest Licenses pane,
/// derived from the UI sources.
#[test]
fn the_notice_rule_fits_the_narrowest_licenses_pane() {
    let (app, _host) = fresh_window_at(360.0, 1800.0);
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let window = std::fs::read_to_string(root.join("ui/app_window.slint")).expect("window source");
    let licenses =
        std::fs::read_to_string(root.join("ui/licenses.slint")).expect("licenses source");
    let min_width = px_property(&window, "min-width");
    let text_inset = px_property(&licenses, "text-inset");
    let scrollbar_room = px_property(&licenses, "scrollbar-room");
    let body_small = app.global::<crate::Theme>().get_body_small();
    let pane_width = min_width - text_inset - scrollbar_room;
    let script = std::fs::read_to_string(root.join("../../third-party-notices/core/src/format.ts"))
        .expect("notices format source");
    let length = script
        .lines()
        .find_map(|line| return line.trim().strip_prefix("const RULE_LENGTH = "))
        .and_then(|rest| return rest.strip_suffix(";"))
        .and_then(|number| return number.parse::<usize>().ok())
        .expect("the notices format source declares RULE_LENGTH");
    let rule: String = "=".repeat(length);
    let mut fonts = i_slint_core::context::with_existing_context(|context| {
        return context.font_context().borrow().inner.clone();
    })
    .expect("the window has a font context");
    let mut layout_context = i_slint_core::textlayout::sharedparley::parley::LayoutContext::new();
    let measured = crate::ui_deck_labels::layout_text(
        &mut fonts,
        &mut layout_context,
        &rule,
        body_small,
        i_slint_core::textlayout::sharedparley::parley::style::FontWeight::NORMAL,
        0.0,
    )
    .full_width();
    assert!(
        measured <= pane_width,
        "the {} character rule measures {measured} px, wider than the {pane_width} px pane at {min_width} px",
        rule.chars().count()
    );
}

//endregion
