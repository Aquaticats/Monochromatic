//! Tests of the Text size page and its typed numbers (D145,
//! D146):
//! the row opens a page beside the Settings list when wide and with a Back control when narrow,
//! and each value can be jumped over with the minus and plus buttons or typed in.
//! What:
//! the tests drive the real window through its accessible elements,
//! its focus labels and its key events,
//! then read the sizes,
//! the save records and the element boxes back.
//! Why:
//! the behaviour is what a user meets:
//! a click or Tab starts typing,
//! Enter or leaving applies,
//! Escape restores the old number,
//! and the page keeps the same shape at every size.

use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
use music_player::text_size::{
    MAX_TEXT_SIZE_PX,
    MIN_TEXT_SIZE_PX,
    TextElement,
    TextSizes,
};
use music_player::track_measure::TrackMeasure;
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
    SharedString,
};

use crate::ui_screen::{
    project,
    read_state,
    update_state,
};
use crate::ui_settings::open_settings;
use crate::ui_test_support::{
    RecordingHost,
    advance,
    focus_label,
    fresh_window_at,
    load_library,
    settle,
    tap,
};
use crate::{
    AppWindow,
    TextSize,
    ui_screen_view::Route,
};

/// What:
/// the width of a window that shows the Settings list and the Text size page side by side.
/// Why:
/// the wide form begins at the Settings breakpoint;
/// a window wider than it takes the two-pane shape.
const WIDE_WIDTH: f32 = 900.0;

/// What:
/// the width of a window narrower than the Settings breakpoint.
/// Why:
/// the narrow form shows the Text size page by itself with a Back control.
const NARROW_WIDTH: f32 = 443.0;

/// What:
/// the height of the test window.
/// Why:
/// every page fits in it without a vertical scroll hiding a target.
const WINDOW_HEIGHT: f32 = 900.0;

thread_local! {
    /// What:
    /// `SAVED` holds the text-size lists the window asked to save during a test.
    /// Why:
    /// the window saves through a callback that the production run wires to a file,
    /// so the tests replace that callback and read every record instead of touching files.
    static SAVED: RefCell<Vec<TextSizes>> = const { RefCell::new(Vec::new()) };
}

/// What:
/// `record_save` keeps one saved list for the test to read and reports success.
/// Why:
/// `replace_saver` takes a function that would write the session file;
/// this one records its value in the thread-local list instead.
fn record_save(sizes: TextSizes) -> std::io::Result<()> {
    SAVED.with(|saved| return saved.borrow_mut().push(sizes));
    return Ok(());
}

/// What:
/// `saves` gives the lists saved since the last clear.
/// Why:
/// the tests assert how many saves an action made and what they held.
fn saves() -> Vec<TextSizes> {
    return SAVED.with(|saved| return saved.borrow().clone());
}

/// What:
/// `clear_saves` forgets the earlier saves.
/// Why:
/// an action's own saves are what each test checks.
fn clear_saves() {
    SAVED.with(|saved| return saved.borrow_mut().clear());
}

/// What:
/// `window_at` builds a window at `width` with the saver replaced and a library loaded.
/// Why:
/// every test starts from the same empty record and the same invented library.
fn window_at(width: f32) -> AppWindow {
    let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
    clear_saves();
    crate::ui_text_size::replace_saver(record_save);
    load_library(&app);
    return app;
}

/// What:
/// `window_with_host_at` gives the window and the host commands it sent.
/// Why:
/// a shortcut test asserts that typing fired no command on the host.
fn window_with_host_at(width: f32) -> (AppWindow, Rc<RecordingHost>) {
    let (app, host) = fresh_window_at(width, WINDOW_HEIGHT);
    clear_saves();
    crate::ui_text_size::replace_saver(record_save);
    load_library(&app);
    return (app, host);
}

/// What:
/// `settings_at` builds the window and opens Settings on it.
/// Why:
/// the row and its summary live in the Settings list.
fn settings_at(width: f32) -> AppWindow {
    let app = window_at(width);
    open_settings(&app);
    settle();
    return app;
}

/// What:
/// `page_at` opens Settings and then the Text size page.
/// Why:
/// most tests start on the page itself.
fn page_at(width: f32) -> AppWindow {
    let app = settings_at(width);
    labelled(&app, "Text size").invoke_accessible_default_action();
    settle();
    advance(160);
    return app;
}

/// What:
/// `labelled` finds the visible element whose accessible label is `label`.
/// Why:
/// the tests click and read controls by the name a screen reader would announce.
fn labelled(
    app: &AppWindow,
    label: &str,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(app, label)
        .filter(|element| return element.accessible_role() != Some(AccessibleRole::Text))
        .collect();
    assert_eq!(
        found.len(),
        1,
        "exactly one non-text element is labelled {label:?}, found {}",
        found.len()
    );
    return found.remove(0);
}

/// What:
/// `has_type` tells whether a component type is mounted.
/// Why:
/// the wide and narrow forms keep or drop the list and the page.
fn has_type(
    app: &AppWindow,
    name: &str,
) -> bool {
    return ElementHandle::find_by_element_type_name(app, name).count() > 0;
}

/// What:
/// `box_of` gives an element's window position and size as `(x, y, width, height)`.
/// Why:
/// layout tests compare where the panes and the controls sit.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `elements` lists the elements with a qualified id,
/// in tree order.
/// Why:
/// layout tests find repeated rows and controls by id.
fn elements(
    app: &AppWindow,
    id: &str,
) -> Vec<ElementHandle> {
    return ElementHandle::find_by_element_id(app, id).collect();
}

/// What:
/// `sizes` reads the four sizes in the screen state.
/// Why:
/// a test checks what the window keeps and saves.
fn sizes() -> TextSizes {
    return read_state(|state| return state.text_sizes);
}

/// What:
/// `global_sizes` reads the four sizes the `TextSize` global holds,
/// in sp.
/// Why:
/// the markup starts from its own defaults,
/// and the live window must show the state in the global.
fn global_sizes(app: &AppWindow) -> [f32; 4] {
    let global = app.global::<TextSize>();
    return [
        global.get_pane_title(),
        global.get_group_heading(),
        global.get_folder_name(),
        global.get_track_title(),
    ];
}

/// What:
/// `all_at` gives sizes with every element at `sp`.
/// Why:
/// a test sets one size for all four without stepping each.
fn all_at(px: u16) -> TextSizes {
    return TextElement::ALL
        .iter()
        .fold(TextSizes::default(), |next, element| {
            return next.with(*element, px);
        });
}

/// What:
/// `click_center` sends a press and release at the middle of `element`.
/// Why:
/// a click on a target is what a user does;
/// the Slint testing backend takes pointer events in logical window positions.
fn click_center(
    app: &AppWindow,
    element: &ElementHandle,
) {
    let origin = element.absolute_position();
    let size = element.size();
    let position = LogicalPosition::new(origin.x + size.width / 2.0, origin.y + size.height / 2.0);
    app.window().dispatch_event(WindowEvent::PointerPressed {
        button: PointerEventButton::Left,
        position,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        button: PointerEventButton::Left,
        position,
    });
    settle();
}

/// What:
/// `number_label` builds the accessible label of one text-size number.
/// Why:
/// the label carries the name of the text it sizes and the size in sp.
fn number_label(
    element: TextElement,
    pixels: u16,
) -> String {
    return format!("{}, {pixels} sp", element.label());
}

/// What:
/// `row` gives the TextSize that row `index` edits.
/// Why:
/// the rows follow the order of TextElement::ALL.
fn row(index: usize) -> TextElement {
    return TextElement::ALL[index];
}

/// What:
/// `click_number` clicks the number of `element` at `pixels`.
/// Why:
/// a click is one of the ways a user starts typing a size.
fn click_number(
    app: &AppWindow,
    element: TextElement,
    pixels: u16,
) {
    let target = labelled(app, &number_label(element, pixels));
    click_center(app, &target);
}

/// What:
/// `type_text` sends `text` as input to the focused element.
/// Why:
/// typing digits and pasted text both arrive as text input;
/// the testing backend takes them as key presses carrying text.
fn type_text(
    app: &AppWindow,
    text: &str,
) {
    app.window().dispatch_event(WindowEvent::KeyPressed {
        text: SharedString::from(text),
    });
    app.window().dispatch_event(WindowEvent::KeyReleased {
        text: SharedString::from(text),
    });
    settle();
}

/// What:
/// `number_of` gives the accessible element of a text size number.
/// Why:
/// focus and accessible-name tests read that element.
fn number_of(
    app: &AppWindow,
    element: TextElement,
    pixels: u16,
) -> ElementHandle {
    return labelled(app, &number_label(element, pixels));
}

/// What:
/// `tab_to_number` presses Tab until the number of `index` starts editing.
/// Why:
/// Tab onto a number starts typing with the old value selected,
/// and the focus label names the text field once editing starts.
fn tab_to_number(
    app: &AppWindow,
    index: usize,
) -> String {
    let field = format!("text-size-{index}-field");
    for _ in 0..24 {
        tap(app, "Tab");
        let label = focus_label(app);
        if label == field {
            return label;
        }
    }
    panic!(
        "Tab never reached the field of row {index}, focus is {:?}",
        focus_label(app)
    );
}

/// What:
/// `show_sizes` puts `sizes` into the state and window without saving.
/// Why:
/// a layout test sets sizes directly instead of stepping through a user's clicks.
fn show_sizes(
    app: &AppWindow,
    next: TextSizes,
) {
    update_state(|state| {
        state.text_sizes = next;
    });
    project(app);
    advance(64);
}

//region
/// What:
/// `the_text_size_row_opens_the_page_beside_the_list_in_a_wide_window` checks the wide form:
/// the list stays,
/// the page is the right pane,
/// and the row is marked selected.
/// Why:
/// D146 makes the row a selected list item that opens the four sizes and Reset beside it,
/// the way template rows and Licenses do.
#[test]
fn the_text_size_row_opens_the_page_beside_the_list_in_a_wide_window() {
    let app = settings_at(WIDE_WIDTH);
    let summary = app.get_text_size_summary().to_string();
    assert_eq!(
        summary, "Default sizes",
        "the list row says the sizes are the defaults"
    );
    let spoken = app.get_text_size_spoken().to_string();
    assert!(
        spoken.contains("Pane titles 20 sp"),
        "the row speaks each name, got {spoken:?}"
    );
    assert!(
        spoken.contains("Track titles 14 sp"),
        "the row speaks the last size, got {spoken:?}"
    );
    assert_eq!(app.get_route(), Route::Settings.to_int());
    assert!(has_type(&app, "SettingsPage"), "the wide list is mounted");
    assert!(!has_type(&app, "TextSizePage"), "the page starts closed");
    let text_size_row = labelled(&app, "Text size");
    assert_eq!(
        text_size_row.accessible_role(),
        Some(AccessibleRole::Button)
    );
    assert!(
        !text_size_row
            .accessible_description()
            .unwrap_or_default()
            .starts_with("Current page"),
        "no row is the open page until its page opens"
    );

    text_size_row.invoke_accessible_default_action();
    settle();

    assert_eq!(app.get_route(), Route::TextSize.to_int());
    assert!(
        has_type(&app, "SettingsPage"),
        "the wide list stays mounted"
    );
    assert!(has_type(&app, "TextSizePage"), "the page is mounted");
    let page = ElementHandle::find_by_element_type_name(&app, "TextSizePage")
        .next()
        .expect("the Text size page is mounted");
    assert!(
        page.query_descendants()
            .match_id("SettingsPageHeader::back-touch")
            .find_all()
            .is_empty(),
        "the wide form has no Back control"
    );
    assert!(
        page.absolute_position().x > 0.0,
        "the page sits in the right pane, got x {}",
        page.absolute_position().x
    );
    let selected = labelled(&app, "Text size");
    assert!(
        selected
            .accessible_description()
            .unwrap_or_default()
            .starts_with("Current page"),
        "the row says it is the open page at the list side"
    );
    for element in TextElement::ALL {
        let label = number_label(element, element.default_px());
        assert_eq!(
            number_of(&app, element, element.default_px())
                .accessible_label()
                .as_deref(),
            Some(label.as_str())
        );
    }
}

/// What:
/// `the_narrow_page_has_back_and_returns_focus_to_the_text_size_row` checks the narrow form:
/// Back is shown,
/// it returns to Settings with focus on the row,
/// and Enter reopens the page.
/// Why:
/// D146 gives a narrow window a page with Back rather than a split view.
#[test]
fn the_narrow_page_has_back_and_returns_focus_to_the_text_size_row() {
    let app = settings_at(NARROW_WIDTH);
    tap(&app, "End");
    tap(&app, "Up");
    assert_eq!(focus_label(&app), "settings-list");
    let text_size_row = labelled(&app, "Text size");
    text_size_row.invoke_accessible_default_action();
    settle();
    assert_eq!(app.get_route(), Route::TextSize.to_int());
    assert!(
        !has_type(&app, "SettingsPage"),
        "the narrow page replaces the list"
    );
    let page = ElementHandle::find_by_element_type_name(&app, "TextSizePage")
        .next()
        .expect("the page is mounted");
    assert_eq!(page.absolute_position().x, 0.0);
    let back = labelled(&app, "Back");
    assert_eq!(
        back.absolute_position().x,
        16.0,
        "Back sits 16 px from the page edge"
    );
    assert!(
        back.size().width >= 48.0 && back.size().height >= 48.0,
        "Back is a 48 px target"
    );

    back.invoke_accessible_default_action();
    settle();
    assert_eq!(app.get_route(), Route::Settings.to_int());
    assert!(has_type(&app, "SettingsPage"));
    assert!(!has_type(&app, "TextSizePage"));
    assert_eq!(focus_label(&app), "settings-list");

    tap(&app, "Enter");
    settle();
    assert_eq!(app.get_route(), Route::TextSize.to_int());
}

/// What:
/// `escape_leaves_the_narrow_page_and_closes_the_wide_settings` checks Escape in both forms.
/// Why:
/// Escape returns from the page to the list in a narrow window and closes the whole Settings overlay in a wide one,
/// matching the Licenses page.
#[test]
fn escape_leaves_the_narrow_page_and_closes_the_wide_settings() {
    let narrow = page_at(NARROW_WIDTH);
    tap(&narrow, "Escape");
    settle();
    assert_eq!(narrow.get_route(), Route::Settings.to_int());
    assert_eq!(focus_label(&narrow), "settings-list");
    tap(&narrow, "Escape");
    settle();
    assert_eq!(narrow.get_route(), Route::Player.to_int());

    let wide = page_at(WIDE_WIDTH);
    tap(&wide, "Escape");
    settle();
    assert_eq!(wide.get_route(), Route::Player.to_int());
    assert!(!has_type(&wide, "TextSizePage"));
}

/// What:
/// `the_page_follows_a_width_change_between_its_two_forms` resizes while the page is open.
/// Why:
/// D146 requires the open page to switch between the side pane and the full page with Back.
#[test]
fn the_page_follows_a_width_change_between_its_two_forms() {
    let app = page_at(NARROW_WIDTH);
    assert!(labelled(&app, "Back").size().width >= 48.0);
    app.window().set_size(slint::PhysicalSize::new(
        WIDE_WIDTH as u32,
        WINDOW_HEIGHT as u32,
    ));
    settle();
    settle();
    assert_eq!(app.get_route(), Route::TextSize.to_int());
    assert!(has_type(&app, "SettingsPage"));
    let page = ElementHandle::find_by_element_type_name(&app, "TextSizePage")
        .next()
        .expect("the page stays mounted");
    assert!(
        page.query_descendants()
            .match_id("SettingsPageHeader::back-touch")
            .find_all()
            .is_empty(),
        "the wide form removes the Back control"
    );
    assert!(
        labelled(&app, "Text size")
            .accessible_description()
            .unwrap_or_default()
            .starts_with("Current page")
    );
    assert!(page.absolute_position().x > 0.0);

    app.window().set_size(slint::PhysicalSize::new(
        NARROW_WIDTH as u32,
        WINDOW_HEIGHT as u32,
    ));
    settle();
    settle();
    assert_eq!(app.get_route(), Route::TextSize.to_int());
    assert!(!has_type(&app, "SettingsPage"));
    let back = labelled(&app, "Back");
    assert_eq!(back.absolute_position().x, 16.0);
    let narrow_page = ElementHandle::find_by_element_type_name(&app, "TextSizePage")
        .next()
        .expect("the page stays mounted");
    assert_eq!(narrow_page.absolute_position().x, 0.0);
}

/// What:
/// `a_size_change_shows_at_once_in_the_page_and_the_list_beside_it` checks both views of one change.
/// Why:
/// D146 requires the page and the list row to update together when a size changes.
#[test]
fn a_size_change_shows_at_once_in_the_page_and_the_list_beside_it() {
    let app = page_at(WIDE_WIDTH);
    assert_eq!(app.get_text_size_summary(), "Default sizes");
    assert!(
        labelled(&app, "Text size")
            .accessible_description()
            .unwrap_or_default()
            .contains("Pane titles 20 sp")
    );
    labelled(&app, "Larger Pane titles").invoke_accessible_default_action();
    settle();
    assert_eq!(
        number_of(&app, row(0), 21).accessible_value().as_deref(),
        Some("21 sp")
    );
    let summary = labelled(&app, "Text size")
        .accessible_description()
        .unwrap_or_default();
    assert!(
        summary.contains("Pane titles 21 sp"),
        "the list row speaks the new value at once, got {summary:?}"
    );
    assert_eq!(
        app.get_text_size_summary(),
        "Custom sizes",
        "the list row says the sizes are custom at once"
    );
}

/// What:
/// `selecting_a_template_row_while_the_text_size_page_is_open_returns_to_its_editor` checks leaving the page.
/// Why:
/// a template row opened from the wide list replaces the right pane and clears the page's editing state.
#[test]
fn selecting_a_template_row_while_the_text_size_page_is_open_returns_to_its_editor() {
    let app = page_at(WIDE_WIDTH);
    elements(&app, "SettingsPage::row-touch")[0].invoke_accessible_default_action();
    settle();
    assert_eq!(app.get_route(), Route::Settings.to_int());
    assert!(!has_type(&app, "TextSizePage"));
    assert!(has_type(&app, "TemplateEditor"));
    assert!(
        !labelled(&app, "Text size")
            .accessible_description()
            .unwrap_or_default()
            .starts_with("Current page")
    );
    assert_eq!(
        elements(&app, "SettingsPage::row-touch")[0]
            .accessible_description()
            .as_deref(),
        Some("Current page")
    );
}

/// What:
/// `clicking_the_number_starts_typing_with_the_old_value_selected_and_enter_applies` checks click,
/// replacement and Enter.
/// Why:
/// D145 says a click starts typing with the old number selected and Enter applies the typed number.
#[test]
fn clicking_the_number_starts_typing_with_the_old_value_selected_and_enter_applies() {
    let app = page_at(WIDE_WIDTH);
    click_number(&app, row(0), 20);
    assert_eq!(focus_label(&app), "text-size-0-field");
    type_text(&app, "15");
    assert_eq!(
        sizes().get(TextElement::PaneTitle),
        20,
        "typing waits for Enter"
    );
    tap(&app, "Enter");
    assert_eq!(sizes().get(TextElement::PaneTitle), 15);
    assert_eq!(
        saves(),
        vec![TextSizes::default().with(TextElement::PaneTitle, 15)]
    );
    assert_eq!(focus_label(&app), "text-size-0-number");
    assert_eq!(app.get_text_size_summary(), "Custom sizes");
    assert!(
        labelled(&app, "Text size")
            .accessible_description()
            .unwrap_or_default()
            .contains("Pane titles 15 sp")
    );
}

/// What:
/// `tab_to_the_number_starts_typing_and_enter_on_a_number_starts_typing_too` checks Tab and Enter opening the field.
/// Why:
/// D145 names click,
/// Tab and Enter as ways to start typing;
/// Tab moves onto another row and Enter starts on the currently focused number.
#[test]
fn tab_to_the_number_starts_typing_and_enter_on_a_number_starts_typing_too() {
    let enter_app = page_at(WIDE_WIDTH);
    assert_eq!(focus_label(&enter_app), "text-size-0-number");
    tap(&enter_app, "Enter");
    assert_eq!(focus_label(&enter_app), "text-size-0-field");
    type_text(&enter_app, "25");
    tap(&enter_app, "Enter");
    assert_eq!(sizes().get(TextElement::PaneTitle), 25);
    assert_eq!(
        saves(),
        vec![TextSizes::default().with(TextElement::PaneTitle, 25)]
    );

    let tab_app = page_at(WIDE_WIDTH);
    assert_eq!(tab_to_number(&tab_app, 1), "text-size-1-field");
    type_text(&tab_app, "23");
    tap(&tab_app, "Enter");
    assert_eq!(
        sizes(),
        TextSizes::default().with(TextElement::GroupHeading, 23)
    );
    assert_eq!(
        saves(),
        vec![TextSizes::default().with(TextElement::GroupHeading, 23)]
    );
}

/// What:
/// `leaving_the_field_applies_the_typed_number` checks Tab out of the field commits.
/// Why:
/// D145 says leaving the field applies the number,
/// and the focus moves to the next control.
#[test]
fn leaving_the_field_applies_the_typed_number() {
    let app = page_at(WIDE_WIDTH);
    click_number(&app, row(3), 14);
    type_text(&app, "18");
    tap(&app, "Tab");
    assert_eq!(
        sizes(),
        TextSizes::default().with(TextElement::TrackTitle, 18)
    );
    assert_eq!(
        saves(),
        vec![TextSizes::default().with(TextElement::TrackTitle, 18)]
    );
    assert_ne!(focus_label(&app), "text-size-3-field");
}

/// What:
/// `escape_puts_the_old_number_back_and_keeps_the_page_open` checks Escape while typing.
/// Why:
/// D145 says Escape restores the old number,
/// and the page stays open;
/// a second Escape then leaves the page as usual.
#[test]
fn escape_puts_the_old_number_back_and_keeps_the_page_open() {
    let app = page_at(WIDE_WIDTH);
    click_number(&app, row(3), 14);
    type_text(&app, "29");
    tap(&app, "Escape");
    assert!(saves().is_empty(), "Escape saves nothing");
    assert_eq!(sizes(), TextSizes::default());
    assert_eq!(app.get_route(), Route::TextSize.to_int());
    assert_eq!(focus_label(&app), "text-size-3-number");
    tap(&app, "Escape");
    settle();
    assert_eq!(app.get_route(), Route::Player.to_int());
}

/// What:
/// `a_number_out_of_range_becomes_the_nearest_allowed_one` checks both ends of the range.
/// Why:
/// D145 clamps an out-of-range typed number to the nearest allowed size.
#[test]
fn a_number_out_of_range_becomes_the_nearest_allowed_one() {
    let app = page_at(WIDE_WIDTH);
    click_number(&app, row(3), 14);
    type_text(&app, "99");
    tap(&app, "Enter");
    assert_eq!(sizes().get(TextElement::TrackTitle), 32);
    click_number(&app, row(3), 32);
    type_text(&app, "0");
    tap(&app, "Enter");
    assert_eq!(sizes().get(TextElement::TrackTitle), 10);
    assert_eq!(
        saves(),
        vec![
            TextSizes::default().with(TextElement::TrackTitle, 32),
            TextSizes::default().with(TextElement::TrackTitle, 10)
        ]
    );
    assert_eq!(
        number_of(&app, row(3), 10).accessible_value().as_deref(),
        Some("10 sp")
    );
}

/// What:
/// `an_empty_field_keeps_the_old_value` checks clearing the field and applying.
/// Why:
/// D145 says an empty field keeps the old number.
#[test]
fn an_empty_field_keeps_the_old_value() {
    let app = page_at(WIDE_WIDTH);
    click_number(&app, row(3), 14);
    tap(&app, "Delete");
    tap(&app, "Enter");
    assert_eq!(sizes(), TextSizes::default());
    assert!(saves().is_empty(), "an unchanged value is not saved again");
    assert_eq!(focus_label(&app), "text-size-3-number");
}

/// What:
/// `only_digits_get_in_and_pasted_text_is_filtered` checks letters and pasted text.
/// Why:
/// D145 accepts only digits and ignores letters;
/// a multi-character input is handled as one text edit and is rejected if it contains anything else.
#[test]
fn only_digits_get_in_and_pasted_text_is_filtered() {
    let app = page_at(WIDE_WIDTH);
    click_number(&app, row(3), 14);
    type_text(&app, "abc");
    tap(&app, "Enter");
    assert_eq!(sizes().get(TextElement::TrackTitle), 14);
    assert!(saves().is_empty());

    click_number(&app, row(3), 14);
    type_text(&app, "q");
    type_text(&app, "27");
    tap(&app, "Enter");
    assert_eq!(sizes().get(TextElement::TrackTitle), 27);
    assert_eq!(
        saves(),
        vec![TextSizes::default().with(TextElement::TrackTitle, 27)]
    );

    click_number(&app, row(3), 27);
    type_text(&app, "2x7");
    tap(&app, "Enter");
    assert_eq!(sizes().get(TextElement::TrackTitle), 27);
    assert_eq!(
        saves(),
        vec![TextSizes::default().with(TextElement::TrackTitle, 27)]
    );
}

/// What:
/// `buttons_after_typing_step_from_the_typed_value` checks a button after a typed commit.
/// Why:
/// D145 says buttons keep working after typing and step from the applied number.
#[test]
fn buttons_after_typing_step_from_the_typed_value() {
    let app = page_at(WIDE_WIDTH);
    click_number(&app, row(3), 14);
    type_text(&app, "20");
    tap(&app, "Enter");
    assert_eq!(sizes().get(TextElement::TrackTitle), 20);
    labelled(&app, "Larger Track titles").invoke_accessible_default_action();
    settle();
    assert_eq!(sizes().get(TextElement::TrackTitle), 21);
    labelled(&app, "Smaller Track titles").invoke_accessible_default_action();
    settle();
    assert_eq!(sizes().get(TextElement::TrackTitle), 20);
    assert_eq!(
        saves(),
        vec![
            TextSizes::default().with(TextElement::TrackTitle, 20),
            TextSizes::default().with(TextElement::TrackTitle, 21),
            TextSizes::default().with(TextElement::TrackTitle, 20)
        ]
    );
}

/// What:
/// `clicking_a_button_while_typing_applies_the_typed_number_and_steps_it` checks the button's commit and step.
/// Why:
/// a user may type a number and click plus without pressing Enter first;
/// the click must not drop the typed draft.
#[test]
fn clicking_a_button_while_typing_applies_the_typed_number_and_steps_it() {
    let app = page_at(WIDE_WIDTH);
    click_number(&app, row(3), 14);
    type_text(&app, "20");
    labelled(&app, "Larger Track titles").invoke_accessible_default_action();
    settle();
    assert_eq!(sizes().get(TextElement::TrackTitle), 21);
    assert_eq!(
        saves().last().copied(),
        Some(TextSizes::default().with(TextElement::TrackTitle, 21))
    );
}

/// What:
/// `typing_does_not_fire_player_shortcuts` checks the focus zone while typing.
/// Why:
/// D117 and the Search field and template editor keep shortcuts off while a text field has focus;
/// the number field must do the same.
#[test]
fn typing_does_not_fire_player_shortcuts() {
    let (app, host) = window_with_host_at(WIDE_WIDTH);
    open_settings(&app);
    settle();
    labelled(&app, "Text size").invoke_accessible_default_action();
    settle();
    advance(16);
    click_number(&app, row(3), 14);
    assert_eq!(focus_label(&app), "text-size-3-field");
    assert_eq!(app.global::<crate::Focus>().get_zone(), 7);
    type_text(&app, "f");
    type_text(&app, " ");
    type_text(&app, "15x");
    tap(&app, "Escape");
    assert_eq!(app.get_route(), Route::TextSize.to_int());
    assert!(
        host.sent_texts().is_empty(),
        "typing sent no player command, got {:?}",
        host.sent_texts()
    );
}

/// What:
/// `the_focused_number_announces_its_name_and_value` checks the accessible name and value.
/// Why:
/// D145 requires the keyboard holder to read like "Track titles,
/// 14 sp" with the value;
/// the page opens with the first number focused.
#[test]
fn the_focused_number_announces_its_name_and_value() {
    let app = page_at(WIDE_WIDTH);
    assert_eq!(focus_label(&app), "text-size-0-number");
    let number = number_of(&app, row(0), 20);
    assert_eq!(number.accessible_role(), Some(AccessibleRole::Spinbox));
    assert_eq!(
        number.accessible_label().as_deref(),
        Some("Pane titles, 20 sp")
    );
    assert_eq!(number.accessible_value().as_deref(), Some("20 sp"));
    assert_eq!(focus_label(&app), "text-size-0-number");
    for element in [row(1), row(2), row(3)] {
        let value = format!("{} sp", element.default_px());
        let label = format!("{}, {value}", element.label());
        let handle = number_of(&app, element, element.default_px());
        assert_eq!(handle.accessible_label().as_deref(), Some(label.as_str()));
        assert_eq!(handle.accessible_value().as_deref(), Some(value.as_str()));
    }
}

/// What:
/// `reset_puts_all_four_back_and_does_nothing_at_the_defaults` checks the Reset row.
/// Why:
/// D146 moves Reset into the page beside the four sizes.
#[test]
fn reset_puts_all_four_back_and_does_nothing_at_the_defaults() {
    let app = page_at(WIDE_WIDTH);
    let reset = labelled(&app, "Reset text sizes");
    assert!(
        reset.absolute_position().y > labelled(&app, "Track titles, 14 sp").absolute_position().y
    );
    reset.invoke_accessible_default_action();
    assert!(saves().is_empty(), "Reset at the defaults changes nothing");
    show_sizes(&app, all_at(27));
    labelled(&app, "Reset text sizes").invoke_accessible_default_action();
    settle();
    assert_eq!(sizes(), TextSizes::default());
    assert_eq!(saves(), vec![TextSizes::default()]);
    show_sizes(&app, all_at(27));
    labelled(&app, "Reset text sizes").invoke_accessible_default_action();
    settle();
    assert_eq!(saves(), vec![TextSizes::default(), TextSizes::default()]);
}

/// What:
/// `a_button_at_the_end_is_disabled_and_steps_nothing` checks both range ends.
/// Why:
/// D145 keeps the minus and plus buttons from going past the allowed sizes.
#[test]
fn a_button_at_the_end_is_disabled_and_steps_nothing() {
    let app = page_at(WIDE_WIDTH);
    show_sizes(&app, all_at(10));
    let minus = labelled(&app, "Smaller Pane titles");
    minus.invoke_accessible_default_action();
    settle();
    assert!(saves().is_empty());
    let minus_action = labelled(&app, "Smaller Pane titles");
    assert_eq!(minus_action.accessible_role(), Some(AccessibleRole::Button));
    assert!(minus_action.absolute_position().x >= 0.0);

    show_sizes(&app, all_at(32));
    labelled(&app, "Larger Track titles").invoke_accessible_default_action();
    settle();
    assert!(saves().is_empty());
}

/// What:
/// `left_and_right_step_the_focused_number_and_enter_starts_typing` checks the arrow keys.
/// Why:
/// the number keeps the list's Left and Right stepping while focused,
/// and Enter switches to typing.
#[test]
fn left_and_right_step_the_focused_number_and_enter_starts_typing() {
    let app = page_at(WIDE_WIDTH);
    assert_eq!(focus_label(&app), "text-size-0-number");
    tap(&app, "Right");
    assert_eq!(sizes().get(TextElement::PaneTitle), 21);
    tap(&app, "Left");
    assert_eq!(sizes().get(TextElement::PaneTitle), 20);
    tap(&app, "Left");
    assert_eq!(sizes().get(TextElement::PaneTitle), 19);
    assert_eq!(saves().len(), 3);
    tap(&app, "Enter");
    assert_eq!(focus_label(&app), "text-size-0-field");
    type_text(&app, "25");
    tap(&app, "Enter");
    assert_eq!(sizes().get(TextElement::PaneTitle), 25);
}

/// What:
/// `a_stepper_index_that_does_not_exist_changes_nothing` checks the bounds of the callback indexes.
/// Why:
/// a stale click or press from a page that closed must not write an out-of-range size.
#[test]
fn a_stepper_index_that_does_not_exist_changes_nothing() {
    let app = page_at(WIDE_WIDTH);
    app.invoke_settings_step_text_size(4, 1);
    app.invoke_settings_step_text_size(-1, 1);
    app.invoke_settings_set_text_size(4, 20);
    app.invoke_settings_set_text_size(-1, 20);
    settle();
    assert_eq!(sizes(), TextSizes::default());
    assert!(saves().is_empty());
}

/// What:
/// `a_saved_typed_size_is_the_same_record_as_a_button_change` checks the save record of a typed value.
/// Why:
/// D145 applies typed numbers through the same path as the buttons,
/// so both save the same list and both write the summary.
#[test]
fn a_saved_typed_size_is_the_same_record_as_a_button_change() {
    let app = page_at(WIDE_WIDTH);
    click_number(&app, row(2), 14);
    type_text(&app, "17");
    tap(&app, "Enter");
    assert_eq!(
        saves(),
        vec![TextSizes::default().with(TextElement::FolderName, 17)]
    );
    assert_eq!(
        number_of(&app, row(2), 17).accessible_label().as_deref(),
        Some("Folder names, 17 sp")
    );
    assert_eq!(app.get_text_size_summary(), "Custom sizes");
    assert!(
        labelled(&app, "Text size")
            .accessible_description()
            .unwrap_or_default()
            .contains("Folder names 17 sp")
    );
}

/// What:
/// `the_markup_defaults_equal_the_element_defaults_and_the_limits` checks the markup's starting global.
/// Why:
/// a window built before Rust writes the global still draws the old sizes and offers the same limits.
#[test]
fn the_markup_defaults_equal_the_element_defaults_and_the_limits() {
    let (_first, _host) = fresh_window_at(800.0, 600.0);
    let bare = AppWindow::new().expect("a second window builds");
    let expected = TextElement::ALL.map(|element| return f32::from(element.default_px()));
    assert_eq!(global_sizes(&bare), expected);
    assert_eq!(global_sizes(&bare), [20.0, 20.0, 14.0, 14.0]);
    let global = bare.global::<TextSize>();
    assert_eq!(global.get_min_size(), f32::from(MIN_TEXT_SIZE_PX));
    assert_eq!(global.get_max_size(), f32::from(MAX_TEXT_SIZE_PX));
}

/// What:
/// `the_window_starts_at_the_default_sizes_and_saves_nothing` checks the Settings row's starting summary.
/// Why:
/// opening Settings shows the four sizes in force and writes nothing until a size changes.
#[test]
fn the_window_starts_at_the_default_sizes_and_saves_nothing() {
    let app = settings_at(WIDE_WIDTH);
    assert_eq!(global_sizes(&app), [20.0, 20.0, 14.0, 14.0]);
    assert_eq!(sizes(), TextSizes::default());
    assert!(app.get_text_sizes_default());
    assert_eq!(app.get_text_size_summary(), "Default sizes");
    assert!(app.get_text_size_spoken().contains("Pane titles 20 sp"));
    assert!(
        app.get_text_size_spoken()
            .contains("Group heading letter 20 sp")
    );
    assert!(app.get_text_size_spoken().contains("Folder names 14 sp"));
    assert!(app.get_text_size_spoken().contains("Track titles 14 sp"));
    assert!(saves().is_empty());
}

/// What:
/// `each_button_moves_only_its_own_element` checks every minus and plus button.
/// Why:
/// each of the four rows edits its own text and leaves the other three alone.
#[test]
fn each_button_moves_only_its_own_element() {
    for element in TextElement::ALL {
        let app = page_at(WIDE_WIDTH);
        let default = element.default_px();
        labelled(&app, &format!("Larger {}", element.label())).invoke_accessible_default_action();
        settle();
        assert_eq!(
            sizes(),
            TextSizes::default().with(element, default + 1),
            "{element:?} plus"
        );
        labelled(&app, &format!("Smaller {}", element.label())).invoke_accessible_default_action();
        settle();
        assert_eq!(sizes(), TextSizes::default(), "{element:?} back");
    }
}

/// What:
/// `every_text_size_target_is_at_least_48_by_48_px_in_both_forms` checks target sizes in wide and narrow windows.
/// Why:
/// D145 requires every minus,
/// plus and number target to be at least 48 by 48 px,
/// and the narrowest window has the least room for them.
#[test]
fn every_text_size_target_is_at_least_48_by_48_px_in_both_forms() {
    for width in [360.0, NARROW_WIDTH, WIDE_WIDTH] {
        let app = page_at(width);
        let page = ElementHandle::find_by_element_type_name(&app, "TextSizePage")
            .next()
            .expect("the page is mounted");
        let page_box = box_of(&page);
        for element in TextElement::ALL {
            let default = element.default_px();
            for label in [
                format!("Smaller {}", element.label()),
                format!("Larger {}", element.label()),
                number_label(element, default),
            ] {
                let (x, _y, target_width, target_height) = box_of(&labelled(&app, &label));
                assert!(
                    target_width >= 48.0 && target_height >= 48.0,
                    "{label} is {target_width} by {target_height} at width {width}"
                );
                assert!(
                    x >= page_box.0 && x + target_width <= page_box.0 + page_box.2 + 0.5,
                    "{label} stays inside the page at width {width}"
                );
            }
        }
        let (x, _y, reset_width, reset_height) = box_of(&labelled(&app, "Reset text sizes"));
        assert!(
            reset_width >= 48.0 && reset_height >= 48.0,
            "Reset is a 48 px target at width {width}"
        );
        assert!(x >= page_box.0 && x + reset_width <= page_box.0 + page_box.2 + 0.5);
        if width < 600.0 {
            let (back_x, _back_y, back_width, back_height) = box_of(&labelled(&app, "Back"));
            assert!(
                back_width >= 48.0 && back_height >= 48.0,
                "Back is a 48 px target"
            );
            assert!(back_x >= 0.0 && back_x + back_width <= 600.0);
        }
    }
}

/// What:
/// `the_stepper_width_and_row_places_do_not_move_with_the_digits_or_the_size` checks the fixed row geometry.
/// Why:
/// D145 requires no layout jumps:
/// the row width is fixed however many digits the number has and at every allowed size,
/// and the four rows line up.
#[test]
fn the_stepper_width_and_row_places_do_not_move_with_the_digits_or_the_size() {
    for width in [360.0, WIDE_WIDTH] {
        let app = page_at(width);
        let snapshot = || -> Vec<(String, (f32, f32, f32, f32))> {
            let mut boxes: Vec<(String, (f32, f32, f32, f32))> = Vec::new();
            for (index, handle) in
                ElementHandle::find_by_element_type_name(&app, "NumberStepper").enumerate()
            {
                boxes.push((format!("stepper-{index}"), box_of(&handle)));
            }
            boxes.push((
                "reset".to_owned(),
                box_of(&labelled(&app, "Reset text sizes")),
            ));
            return boxes;
        };
        let default_boxes = snapshot();
        let steppers: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&app, "NumberStepper").collect();
        assert_eq!(steppers.len(), 4);
        let row_width = box_of(&steppers[0]).2;
        let row_x = box_of(&steppers[0]).0;
        for stepper in &steppers {
            let (x, _y, stepper_width, height) = box_of(stepper);
            assert_eq!(
                (stepper_width, height),
                (row_width, 48.0),
                "each row has the same stepper cell at width {width}"
            );
            assert_eq!(
                x, row_x,
                "the four steppers share one column at width {width}"
            );
            assert_eq!(
                stepper_width, 156.0,
                "two 48 px buttons and the 60 px number cell"
            );
        }
        assert_eq!(default_boxes, snapshot(), "no move at the defaults");
        for px in [MIN_TEXT_SIZE_PX, MAX_TEXT_SIZE_PX] {
            show_sizes(&app, all_at(px));
            assert_eq!(
                default_boxes,
                snapshot(),
                "no move at {px} px in width {width}"
            );
        }
        show_sizes(&app, TextSizes::default());
        let before_draft = snapshot();
        click_number(&app, row(3), 14);
        type_text(&app, "1");
        assert_eq!(
            before_draft,
            snapshot(),
            "typing a digit moves nothing at width {width}"
        );
        tap(&app, "Escape");
    }
}

/// What:
/// `nothing_is_cut_or_overlaps_at_both_size_ends_in_the_narrowest_window` checks the stacked narrow rows.
/// Why:
/// D145 requires nothing cut or overlapping at the minimum and maximum size in the narrowest window,
/// where the name sits above the stepper.
#[test]
fn nothing_is_cut_or_overlaps_at_both_size_ends_in_the_narrowest_window() {
    let (app, _host) = fresh_window_at(360.0, 600.0);
    clear_saves();
    crate::ui_text_size::replace_saver(record_save);
    load_library(&app);
    open_settings(&app);
    settle();
    tap(&app, "End");
    tap(&app, "Up");
    tap(&app, "Up");
    tap(&app, "Up");
    labelled(&app, "Text size").invoke_accessible_default_action();
    settle();
    advance(160);
    for px in [MIN_TEXT_SIZE_PX, MAX_TEXT_SIZE_PX] {
        show_sizes(&app, all_at(px));
        let page = ElementHandle::find_by_element_type_name(&app, "TextSizePage")
            .next()
            .expect("the page is mounted");
        let page_box = box_of(&page);
        assert_eq!(page_box.0, 0.0);
        assert!(
            page_box.2 <= 360.5,
            "the page stays inside the 360 px window"
        );
        let rows: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&app, "TextSizeRow").collect();
        assert_eq!(rows.len(), 4, "four rows at {px} px");
        let labels = elements(&app, "TextSizeRow::label-line");
        let controls = elements(&app, "TextSizeRow::controls");
        assert_eq!(labels.len(), 4, "four labels at {px} px");
        assert_eq!(controls.len(), 4, "four steppers at {px} px");
        let mut previous_bottom = 0.0_f32;
        for index in 0..4 {
            let (row_x, row_y, row_width, row_height) = box_of(&rows[index]);
            let (label_x, label_y, label_width, label_height) = box_of(&labels[index]);
            let (control_x, control_y, control_width, control_height) = box_of(&controls[index]);
            assert!(
                row_x >= page_box.0 && row_x + row_width <= page_box.0 + page_box.2 + 0.5,
                "row {index} inside the page at {px} px"
            );
            assert!(
                row_y >= previous_bottom - 0.5,
                "row {index} starts after the previous row at {px} px"
            );
            previous_bottom = row_y + row_height;
            assert!(
                label_x >= row_x && label_x + label_width <= row_x + row_width + 0.5,
                "label {index} inside its row at {px} px"
            );
            assert!(
                label_y >= row_y && label_y + label_height <= row_y + row_height + 0.5,
                "label {index} inside its row height at {px} px"
            );
            assert!(
                control_x >= row_x && control_x + control_width <= row_x + row_width + 0.5,
                "controls {index} inside the row at {px} px"
            );
            assert!(
                control_y >= row_y && control_y + control_height <= row_y + row_height + 0.5,
                "controls {index} inside the row height at {px} px"
            );
            assert!(
                label_y + label_height <= control_y + 0.01
                    || label_x + label_width <= control_x + 0.01,
                "label {index} meets its controls at {px} px: label {label_x},{label_y} {label_width}x{label_height}, controls {control_x},{control_y} {control_width}x{control_height}"
            );
        }
        let (reset_x, reset_y, reset_width, reset_height) =
            box_of(&labelled(&app, "Reset text sizes"));
        assert!(
            reset_y >= previous_bottom - 0.5,
            "Reset starts after the last row at {px} px"
        );
        assert!(
            reset_x >= page_box.0 && reset_x + reset_width <= page_box.0 + page_box.2 + 0.5,
            "Reset stays inside the page at {px} px"
        );
        assert!(
            reset_y + reset_height <= page_box.1 + page_box.3 + 0.5,
            "Reset stays inside the page height at {px} px"
        );
    }
}

//endregion

//region Layout at every text size and fold

/// What:
/// `TARGET_SIZE` is the smallest side a hit area may have.
/// Why:
/// every button of the page must stay at least 48 by 48 px at every text size.
const TARGET_SIZE: f32 = 48.0;

/// What:
/// `text_size_page_at` opens the Text size page at `width`,
/// `height` and `scale` with the recording saver.
/// Why:
/// the layout tests set the window size and the system text size on the real window.
fn text_size_page_at(
    width: f32,
    height: f32,
    scale: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, height);
    clear_saves();
    crate::ui_text_size::replace_saver(record_save);
    load_library(&app);
    open_settings(&app);
    settle();
    app.invoke_settings_open_text_size();
    crate::ui_text_scale::set_text_scale(&app, scale);
    settle();
    advance(200);
    return app;
}

/// Gives every visible text of the Text size page as `(x, y, width, height)` in window pixels.
fn text_size_page_text_boxes(app: &AppWindow) -> Vec<(f32, f32, f32, f32)> {
    let page = ElementHandle::find_by_element_type_name(app, "TextSizePage")
        .next()
        .expect("the Text size page");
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

/// A lying fold across each row of the Text size page moves that row's text below its band at every width and text
/// size,
/// leaving no text of the page on the band.
#[test]
fn a_lying_fold_moves_each_text_size_row_off_its_band_at_every_width_and_text_size() {
    const TALL_WINDOW_HEIGHT: f32 = 1200.0;
    const LYING_FOLD_HEIGHT: f32 = 40.0;
    for width in [NARROW_WIDTH, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            for row in 0..5 {
                let app = text_size_page_at(width, TALL_WINDOW_HEIGHT, scale);
                let before = text_size_page_text_boxes(&app);
                let row_box = if row < 4 {
                    let handle = ElementHandle::find_by_element_type_name(&app, "TextSizeRow")
                        .nth(row)
                        .expect("the Text size row");
                    box_of(&handle)
                } else {
                    box_of(&labelled(&app, "Reset text sizes"))
                };
                let row_text = before
                    .iter()
                    .filter(|(_x, y, _width, height)| {
                        let centre = y + height / 2.0;
                        return centre > row_box.1 && centre < row_box.1 + row_box.3;
                    })
                    .min_by(|left, right| return left.1.total_cmp(&right.1))
                    .copied()
                    .expect("the row's text is drawn");
                let centre = row_text.1 + row_text.3 / 2.0;
                let fold = lying_fold(centre, LYING_FOLD_HEIGHT, width);
                let band = music_player::fold::lying_band(&fold, width, TALL_WINDOW_HEIGHT)
                    .expect("the lying fold crosses the window");
                crate::ui_fold::apply_answer(&app, &fold);
                settle();
                advance(200);
                let after = text_size_page_text_boxes(&app);
                for (x, y, text_width, text_height) in &after {
                    let top = *y;
                    let bottom = *y + *text_height;
                    let touches = bottom > band.0 + 0.5 && top < band.1 - 0.5;
                    assert!(
                        !touches,
                        "row {row} at {width} px and {scale} scale: a text box at x {x}, y {top}..{bottom} (width {text_width}) sits on the lying fold band {band:?}"
                    );
                }
                assert!(
                    after
                        .iter()
                        .any(|(_x, y, _width, _height)| return *y >= band.1 - 0.5),
                    "row {row} at {width} px and {scale} scale moved below the band {band:?}"
                );
            }
        }
    }
}

/// An upright fold beside the wide Text size page keeps its title,
/// row text and stepper controls clear of the fold at both text sizes.
#[test]
fn an_upright_fold_keeps_the_wide_text_size_page_clear_of_its_band() {
    const TALL_WINDOW_HEIGHT: f32 = 1000.0;
    for width in [850.0, 1100.0] {
        let centre = width * 0.43;
        let fold = upright_fold(centre, 100.0, TALL_WINDOW_HEIGHT);
        let split_x = centre.round();
        let clearance = 50.0;
        for scale in [1.0_f32, 2.0_f32] {
            let (app, _host) = fresh_window_at(width, TALL_WINDOW_HEIGHT);
            load_library(&app);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            open_settings(&app);
            settle();
            app.invoke_settings_open_text_size();
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            let page = ElementHandle::find_by_element_type_name(&app, "TextSizePage")
                .next()
                .expect("the Text size page");
            assert_eq!(
                page.absolute_position().x,
                split_x,
                "at {width} px and {scale} scale the page starts at the fold"
            );
            for (x, y, text_width, text_height) in text_size_page_text_boxes(&app) {
                assert!(
                    x >= split_x + clearance - 0.5,
                    "at {width} px and {scale} scale a text box at x {x}, y {y}..{} (width {text_width}, height {text_height}) starts left of the fold clearance {}",
                    y + text_height,
                    split_x + clearance
                );
            }
            for element in ElementHandle::find_by_element_type_name(&app, "NumberStepper") {
                let (x, _y, _width, _height) = box_of(&element);
                assert!(
                    x >= split_x + clearance - 0.5,
                    "at {width} px and {scale} scale the stepper at x {x} starts left of the fold clearance {}",
                    split_x + clearance
                );
            }
        }
    }
}

/// The reset line wraps inside its row at 200 percent instead of being cut on one line.
#[test]
fn the_reset_line_wraps_inside_its_row_at_200_percent() {
    const TALL_WINDOW_HEIGHT: f32 = 1200.0;
    let app = text_size_page_at(NARROW_WIDTH, TALL_WINDOW_HEIGHT, 2.0);
    show_sizes(&app, all_at(15));
    settle();
    advance(200);
    let reset = labelled(&app, "Reset text sizes");
    let position = reset.absolute_position();
    let size = reset.size();
    let top = position.y;
    let bottom = top + size.height;
    let mut texts: Vec<(f32, f32, f32, f32)> = text_size_page_text_boxes(&app)
        .into_iter()
        .filter(|(_x, y, _width, height)| {
            let centre = y + height / 2.0;
            return centre > top && centre < bottom;
        })
        .collect();
    texts.sort_by(|left, right| return left.1.total_cmp(&right.1));
    assert!(
        texts.len() >= 2,
        "the reset row draws its title and line, found {texts:?}"
    );
    let line = texts[texts.len() - 1];
    let table = music_player::text_scale::table_for_factor(2.0);
    let one_line = music_player::text_scale::scaled_px(14.0, &table) * 10.0 / 7.0;
    assert!(
        line.3 > one_line * 1.5,
        "at 443 px and 200 percent the reset line needs more than one line: its box is {} px tall and one 14 sp line is {one_line} px",
        line.3
    );
}

/// The Text size rows and their controls grow with the system text size at every width.
#[test]
fn the_text_size_rows_grow_with_the_text_at_every_width() {
    const TALL_WINDOW_HEIGHT: f32 = 1200.0;
    for width in [NARROW_WIDTH, 850.0, 1100.0] {
        let small = text_size_page_at(width, TALL_WINDOW_HEIGHT, 1.0);
        let large = text_size_page_at(width, TALL_WINDOW_HEIGHT, 2.0);
        let reset_small = box_of(&labelled(&small, "Reset text sizes")).3;
        let reset_large = box_of(&labelled(&large, "Reset text sizes")).3;
        assert!(
            reset_large > reset_small + 1.0,
            "at {width} px the reset row is {reset_small} px at 100 percent and {reset_large} px at 200 percent"
        );
        let small_texts = text_size_page_text_boxes(&small);
        let large_texts = text_size_page_text_boxes(&large);
        assert!(
            large_texts
                .iter()
                .map(|(_x, _y, _width, height)| return *height)
                .sum::<f32>()
                > small_texts
                    .iter()
                    .map(|(_x, _y, _width, height)| return *height)
                    .sum::<f32>(),
            "at {width} px the texts grow with the system text size"
        );
        let small_rows: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&small, "TextSizeRow").collect();
        let large_rows: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&large, "TextSizeRow").collect();
        let small_steppers: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&small, "NumberStepper").collect();
        let large_steppers: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&large, "NumberStepper").collect();
        assert_eq!(small_rows.len(), TextElement::ALL.len(), "at {width} px");
        assert_eq!(large_rows.len(), TextElement::ALL.len(), "at {width} px");
        for index in 0..TextElement::ALL.len() {
            let row_small = box_of(&small_rows[index]).3;
            let row_large = box_of(&large_rows[index]).3;
            let stepper_small = box_of(&small_steppers[index]).2;
            let stepper_large = box_of(&large_steppers[index]).2;
            assert!(
                row_large > row_small + 0.5 || stepper_large > stepper_small + 0.5,
                "at {width} px row {index} is {row_small} px tall with a {stepper_small} px stepper at 100 percent and {row_large} px tall with a {stepper_large} px stepper at 200 percent"
            );
        }
    }
}

/// Every button of the Text size page is at least 48 by 48 px at both text sizes and every width.
#[test]
fn every_button_of_the_text_size_page_is_at_least_48_by_48() {
    const TALL_WINDOW_HEIGHT: f32 = 1200.0;
    for width in [NARROW_WIDTH, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = text_size_page_at(width, TALL_WINDOW_HEIGHT, scale);
            for id in [
                "NumberStepper::number-stop",
                "TextSizePage::reset-stop",
                "TextSizePage::reset-touch",
            ] {
                let found: Vec<ElementHandle> =
                    ElementHandle::find_by_element_id(&app, id).collect();
                assert!(
                    !found.is_empty(),
                    "the page has {id} at {width} px and {scale} scale"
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
            let step_buttons: Vec<ElementHandle> =
                ElementHandle::find_by_element_type_name(&app, "NumberStepButton").collect();
            assert_eq!(
                step_buttons.len(),
                2 * TextElement::ALL.len(),
                "the page has two step buttons per row at {width} px and {scale} scale"
            );
            for element in step_buttons {
                let size = element.size();
                assert!(
                    size.width >= TARGET_SIZE && size.height >= TARGET_SIZE,
                    "at {width} px and {scale} scale a step button is {} by {} px",
                    size.width,
                    size.height
                );
            }
            for id in [
                "SettingsPageHeader::back-touch",
                "SettingsPageHeader::back-stop",
            ] {
                let found: Vec<ElementHandle> =
                    ElementHandle::find_by_element_id(&app, id).collect();
                if width < 600.0 {
                    assert_eq!(found.len(), 1, "the narrow page has {id} at {width} px");
                    let size = found[0].size();
                    assert!(
                        size.width >= TARGET_SIZE && size.height >= TARGET_SIZE,
                        "at {width} px and {scale} scale {id} is {} by {} px",
                        size.width,
                        size.height
                    );
                } else {
                    let page = ElementHandle::find_by_element_type_name(&app, "TextSizePage")
                        .next()
                        .expect("the Text size page is mounted");
                    assert!(
                        page.query_descendants().match_id(id).find_all().is_empty(),
                        "the wide page has no {id} at {width} px"
                    );
                }
            }
        }
    }
}

/// The keyboard reaches each control of the Text size page in the same order at every width and text size.
#[test]
fn the_keyboard_reaches_each_control_in_the_same_order() {
    const TALL_WINDOW_HEIGHT: f32 = 1200.0;
    for width in [NARROW_WIDTH, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = text_size_page_at(width, TALL_WINDOW_HEIGHT, scale);
            assert_eq!(
                focus_label(&app),
                "text-size-0-number",
                "at {width} px and {scale} scale the first number takes the keyboard"
            );
            let mut page_controls: Vec<String> =
                vec!["text-size-back".to_owned(), "reset-text-sizes".to_owned()];
            for index in 0..TextElement::ALL.len() {
                for suffix in ["-number", "-minus", "-plus", "-field"] {
                    page_controls.push(format!("text-size-{index}{suffix}"));
                }
            }
            let mut order: Vec<String> = vec![focus_label(&app)];
            for _ in 0..80 {
                tap(&app, "Tab");
                settle();
                advance(160);
                let label = focus_label(&app);
                if !page_controls.contains(&label) {
                    continue;
                }
                if order.contains(&label) {
                    break;
                }
                order.push(label);
            }
            let mut expected: Vec<String> = vec![
                "text-size-0-number".to_owned(),
                "text-size-0-plus".to_owned(),
            ];
            for index in 1..TextElement::ALL.len() {
                expected.push(format!("text-size-{index}-minus"));
                expected.push(format!("text-size-{index}-field"));
                expected.push(format!("text-size-{index}-plus"));
            }
            expected.push("reset-text-sizes".to_owned());
            if width < 600.0 {
                expected.push("text-size-back".to_owned());
            }
            expected.push("text-size-0-minus".to_owned());
            expected.push("text-size-0-field".to_owned());
            assert_eq!(order, expected, "at {width} px and {scale} scale");
        }
    }
}

/// A screen reader hears the same Text size page at every width and text size:
/// its title,
/// Back where it has one,
/// and every stepper and reset control with its words and value.
#[test]
fn a_screen_reader_hears_the_same_at_every_width_and_text_size() {
    const TALL_WINDOW_HEIGHT: f32 = 1200.0;
    for width in [NARROW_WIDTH, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = text_size_page_at(width, TALL_WINDOW_HEIGHT, scale);
            let page = ElementHandle::find_by_element_type_name(&app, "TextSizePage")
                .next()
                .expect("the Text size page");
            let mut labels: Vec<String> = page
                .query_descendants()
                .match_inherits("FocusStop")
                .find_all()
                .into_iter()
                .filter(|element| return element.accessible_role() != Some(AccessibleRole::None))
                .chain(page.query_descendants().match_inherits("Text").find_all())
                .filter_map(|element| return element.accessible_label())
                .map(|label| return label.to_string())
                .collect();
            labels.sort();
            labels.dedup();
            let mut expected: Vec<String> =
                vec!["Text size".to_owned(), "Reset text sizes".to_owned()];
            for element in TextElement::ALL {
                expected.push(format!("Smaller {}", element.label()));
                expected.push(format!("Larger {}", element.label()));
                expected.push(number_label(element, element.default_px()));
            }
            if width < 600.0 {
                expected.push("Back".to_owned());
            }
            expected.sort();
            expected.dedup();
            assert_eq!(labels, expected, "at {width} px and {scale} scale");
            let reset = labelled(&app, "Reset text sizes");
            assert_eq!(
                reset.accessible_description().as_deref(),
                Some("All four are at their default sizes"),
                "at {width} px and {scale} scale"
            );
            for element in TextElement::ALL {
                let number = number_of(&app, element, element.default_px());
                assert_eq!(
                    number.accessible_value().as_deref(),
                    Some(format!("{} sp", element.default_px()).as_str()),
                    "at {width} px and {scale} scale"
                );
            }
        }
    }
}

//endregion

/// What:
/// `two_line_window_at` builds the window at `width` with measured tracks,
/// so every track row has its second line.
fn two_line_window_at(width: f32) -> AppWindow {
    let app = window_at(width);
    update_state(|state| {
        let paths = std::sync::Arc::clone(&state.paths);
        for path in paths.iter() {
            state.measures.insert(
                path,
                TrackMeasure {
                    duration_secs: Some(200.0),
                    peak_dbtp: Some(-1.0),
                    peak_exact: true,
                },
            );
        }
    });
    project(&app);
    advance(64);
    return app;
}

/// What:
/// `visible` keeps the elements that are inside the window,
/// so the copy of a list the other layout built is left out.
fn visible(
    app: &AppWindow,
    id: &str,
) -> Vec<ElementHandle> {
    let window_width = app.window().size().width as f32 / app.window().scale_factor();
    return elements(app, id)
        .into_iter()
        .filter(|element| {
            let (x, _y, width, height) = box_of(element);
            return width > 0.0 && height > 0.0 && x < window_width;
        })
        .collect();
}

/// A track row is as tall as its title,
/// caption and 12 px above and below,
/// at least 72 px with a supporting line;
/// at 32 px the title ends before its caption starts and the caption ends inside the row,
/// at both ends of the range,
/// in the two-pane form and in the single form.
#[test]
fn a_track_title_never_meets_its_caption_in_a_row_that_holds_its_lines() {
    for width in [400.0, 1200.0] {
        for px in [MIN_TEXT_SIZE_PX, MAX_TEXT_SIZE_PX] {
            let app = two_line_window_at(width);
            show_sizes(&app, TextSizes::default().with(TextElement::TrackTitle, px));
            let titles = visible(&app, "SongRow::title-text");
            let captions = visible(&app, "SongRow::supporting-text");
            assert!(
                titles.len() >= 3,
                "the rows are built at width {width}: {}",
                titles.len()
            );
            assert_eq!(titles.len(), captions.len(), "a caption under every title");
            let row_height: f32 =
                (12.0 + box_of(&titles[0]).3 + 2.0 + box_of(&captions[0]).3 + 12.0).max(72.0);
            for (title, caption) in titles.iter().zip(&captions) {
                let (_tx, title_y, _tw, title_height) = box_of(title);
                let (_cx, caption_y, _cw, caption_height) = box_of(caption);
                let row_top = title_y - 12.0;
                assert!(
                    title_y + title_height <= caption_y + 0.01,
                    "title {title_y}+{title_height} meets caption at {caption_y} ({px} px, width {width})"
                );
                assert!(
                    caption_y + caption_height <= row_top + row_height + 0.01,
                    "caption ends at {} past the row end {} ({px} px, width {width})",
                    caption_y + caption_height,
                    row_top + row_height
                );
            }
            let pitches: Vec<f32> = titles
                .windows(2)
                .map(|pair| return box_of(&pair[1]).1 - box_of(&pair[0]).1)
                .collect();
            assert!(
                pitches
                    .iter()
                    .all(|pitch| return (*pitch - row_height).abs() < 0.01),
                "the rows keep their {row_height} px pitch: {pitches:?}"
            );
        }
    }
}

/// A row without a second line gives its one-line title 12 px above and below,
/// at least the 48 px target;
/// at 32 px the row grows with its title line.
#[test]
fn a_single_line_track_title_keeps_twelve_px_above_and_below_its_text() {
    for px in [MIN_TEXT_SIZE_PX, MAX_TEXT_SIZE_PX] {
        let app = window_at(1200.0);
        show_sizes(&app, TextSizes::default().with(TextElement::TrackTitle, px));
        let mut titles = visible(&app, "SongRow::title-text");
        let mut rows = visible(&app, "TrackListPane::item");
        assert!(titles.len() >= 3);
        titles.sort_by(|left, right| return box_of(left).1.total_cmp(&box_of(right).1));
        rows.sort_by(|left, right| return box_of(left).1.total_cmp(&box_of(right).1));
        assert_eq!(rows.len(), titles.len(), "a row for every title at {px} px");
        let row_height: f32 = (12.0 + box_of(&titles[0]).3 + 12.0).max(48.0);
        for (title, row) in titles.iter().zip(&rows) {
            let (_rx, row_y, _rw, drawn_row_height) = box_of(row);
            let (_tx, title_y, _tw, title_height) = box_of(title);
            assert!(
                (title_y - (row_y + 12.0)).abs() < 0.6,
                "a {px} px title starts 12 px inside its row: title {title_y}, row {row_y}"
            );
            assert!(
                ((row_y + drawn_row_height) - (title_y + title_height) - 12.0).abs() < 0.6,
                "a {px} px title ends 12 px above its row end: title bottom {}, row bottom {}",
                title_y + title_height,
                row_y + drawn_row_height
            );
            assert!(
                (drawn_row_height - row_height).abs() < 0.6,
                "the row keeps its {row_height} px height at {px} px, drawn {drawn_row_height}"
            );
        }
        let pitches: Vec<f32> = rows
            .windows(2)
            .map(|pair| return box_of(&pair[1]).1 - box_of(&pair[0]).1)
            .collect();
        assert!(
            pitches
                .iter()
                .all(|pitch| return (*pitch - row_height).abs() < 0.01),
            "the rows keep their {row_height} px pitch: {pitches:?}"
        );
    }
}

/// A very long title at 32 px stays inside the pane (it ends in an ellipsis) and does not wrap onto the caption.
#[test]
fn a_long_title_at_32_px_ends_in_an_ellipsis_inside_the_pane() {
    let long = "A very long title ".repeat(12);
    let (app, _host) = fresh_window_at(1200.0, WINDOW_HEIGHT);
    crate::ui_text_size::replace_saver(record_save);
    let names = vec![format!("Folder/{long}.mp3"), "Folder/Short.mp3".to_owned()];
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::Library(paths.clone().into()),
    );
    crate::ui_screen::apply_update(&app, &music_player::command::Update::Queue(names.into()));
    update_state(|state| {
        for path in &paths {
            state.measures.insert(
                path,
                TrackMeasure {
                    duration_secs: Some(200.0),
                    peak_dbtp: Some(-1.0),
                    peak_exact: true,
                },
            );
        }
    });
    show_sizes(
        &app,
        TextSizes::default().with(TextElement::TrackTitle, MAX_TEXT_SIZE_PX),
    );
    let titles = visible(&app, "SongRow::title-text");
    assert_eq!(titles.len(), 2);
    let line_height = f32::from(MAX_TEXT_SIZE_PX) * 1.3;
    for title in &titles {
        let (x, _y, width, height) = box_of(title);
        assert!(
            x + width <= 1200.0 - 16.0 + 0.5,
            "the title ends inside the pane at {}",
            x + width
        );
        assert!(
            height <= (2.0 * line_height).ceil() + 0.01,
            "the title takes at most two lines of {line_height} px, not {height}"
        );
    }
}

/// The group heading letter has the room its size needs:
/// the letter's box ends inside its row,
/// so it never runs into the first folder name below it,
/// at both ends of the range,
/// in the two-pane form and in the folded picker.
#[test]
fn a_group_heading_letter_ends_inside_its_row() {
    for width in [400.0, 1200.0] {
        for px in [MIN_TEXT_SIZE_PX, MAX_TEXT_SIZE_PX] {
            let app = window_at(width);
            if width < 600.0 {
                update_state(|state| {
                    state.picker_open = true;
                });
            }
            show_sizes(
                &app,
                TextSizes::default().with(TextElement::GroupHeading, px),
            );
            let headings = visible(&app, "FolderPickerPane::heading-label");
            let rows = visible(&app, "FolderPickerPane::name-row");
            assert!(!headings.is_empty(), "headings show at width {width}");
            for heading in &headings {
                let (_hx, heading_y, _hw, heading_height) = box_of(heading);
                let row = rows
                    .iter()
                    .map(box_of)
                    .find(|(_x, y, _w, height)| {
                        return heading_y >= *y - 0.01 && heading_y < *y + *height;
                    })
                    .expect("a heading sits in a row");
                assert!(
                    heading_y + heading_height <= row.1 + row.3 + 0.01,
                    "a {px} px heading ends at {} past its row end {} (width {width})",
                    heading_y + heading_height,
                    row.1 + row.3
                );
            }
        }
    }
}

/// Folder name rows keep their 48 px pitch at both ends of the range.
#[test]
fn folder_name_rows_keep_their_48_px_height() {
    for px in [MIN_TEXT_SIZE_PX, MAX_TEXT_SIZE_PX] {
        let app = window_at(1200.0);
        show_sizes(&app, TextSizes::default().with(TextElement::FolderName, px));
        let targets = visible(&app, "FolderPickerPane::name-touch");
        assert!(!targets.is_empty());
        for target in &targets {
            assert_eq!(box_of(target).3, 48.0, "name target height at {px} px");
        }
    }
}

/// Selecting another folder never changes the width or place of any name,
/// because the width probe and the visible name read the same size:
/// nothing re-wraps,
/// at the largest size.
#[test]
fn selecting_a_folder_never_rewraps_the_names_at_32_px() {
    let app = window_at(1200.0);
    show_sizes(
        &app,
        TextSizes::default().with(TextElement::FolderName, MAX_TEXT_SIZE_PX),
    );
    let layout = |window: &AppWindow| -> Vec<(f32, f32, f32, f32)> {
        return visible(window, "FolderPickerPane::name-row")
            .iter()
            .map(box_of)
            .collect();
    };
    app.set_current_folder("Abba".into());
    settle();
    let first = layout(&app);
    app.set_current_folder("Beck".into());
    settle();
    let second = layout(&app);
    app.set_current_folder("Zed".into());
    settle();
    let third = layout(&app);
    assert!(!first.is_empty());
    assert_eq!(first, second, "selecting Beck moved or resized a name");
    assert_eq!(first, third, "selecting Zed moved or resized a name");
}

/// The pane titles keep inside their 56 px header at both ends of the range.
#[test]
fn the_pane_titles_fit_their_header_at_both_ends_of_the_range() {
    for px in [MIN_TEXT_SIZE_PX, MAX_TEXT_SIZE_PX] {
        let app = window_at(1200.0);
        show_sizes(&app, TextSizes::default().with(TextElement::PaneTitle, px));
        for kind in ["UnfoldedFoldersHeader", "UnfoldedTrackHeader"] {
            let headers: Vec<ElementHandle> =
                ElementHandle::find_by_element_type_name(&app, kind).collect();
            assert_eq!(headers.len(), 1, "{kind}");
            assert_eq!(
                box_of(&headers[0]).3,
                56.0,
                "{kind} keeps its height at {px} px"
            );
        }
    }
}

/// The five sites read the setting and keep no pixel literal of their own.
#[test]
fn the_five_text_sites_read_the_global_and_hold_no_literal_size() {
    let read = |file: &str| -> String {
        return std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("ui")
                .join(file),
        )
        .expect("the markup file reads");
    };
    let count = |text: &str, needle: &str| -> usize { return text.matches(needle).count() };
    let bars = read("bars.slint");
    let folders = read("folders.slint");
    let tracks = read("tracks.slint");
    assert_eq!(
        count(&bars, "font-size: Sp.of(TextSize.pane-title / 1px);"),
        3,
        "both pane titles and the left pane title's width probe, which D139 needs to tell a cut title from a whole one"
    );
    assert_eq!(
        count(&folders, "font-size: Sp.of(TextSize.group-heading / 1px);"),
        2,
        "the shared heading row Android draws and the heading row the desktop draws, both read the global"
    );
    assert_eq!(
        count(&folders, "font-size: Sp.of(TextSize.folder-name / 1px);"),
        4,
        "the visible name and its invisible copy in the shared target Android draws and in the desktop row, each copy telling a cut name from a whole one for the tooltip; the Rust side measures the name at the same size (ui_picker/widths.rs)"
    );
    assert_eq!(
        count(
            &tracks,
            "property <length> title-font: Sp.of(TextSize.track-title / 1px);"
        ),
        1,
        "the track row's title size, which the song row component reads as a property"
    );
    for (file, text) in [
        ("bars.slint", &bars),
        ("folders.slint", &folders),
        ("tracks.slint", &tracks),
    ] {
        for literal in ["font-size: 14px;", "font-size: 20px;"] {
            assert_eq!(count(text, literal), 0, "{file} still holds {literal}");
        }
    }
}

//region Page faults

/// Reset text sizes pressed while a number is being typed holds after leaving the field or pressing Enter.
/// Why:
/// an open field used to keep the old draft and apply it later,
/// undoing the reset.
#[test]
fn reset_text_sizes_while_typing_holds_after_the_field_is_left() {
    let app = page_at(WIDE_WIDTH);
    show_sizes(&app, TextSizes::default().with(TextElement::TrackTitle, 15));
    click_number(&app, row(3), 15);
    assert_eq!(focus_label(&app), "text-size-3-field");
    type_text(&app, "29");
    labelled(&app, "Reset text sizes").invoke_accessible_default_action();
    settle();
    assert_eq!(sizes(), TextSizes::default(), "the reset put all four back");
    tap(&app, "Tab");
    settle();
    assert_eq!(
        sizes(),
        TextSizes::default(),
        "leaving the field after the reset keeps the reset"
    );
    show_sizes(&app, TextSizes::default().with(TextElement::TrackTitle, 15));
    click_number(&app, row(3), 15);
    type_text(&app, "29");
    labelled(&app, "Reset text sizes").invoke_accessible_default_action();
    settle();
    tap(&app, "Enter");
    settle();
    assert_eq!(
        sizes(),
        TextSizes::default(),
        "Enter after the reset keeps the reset"
    );
}

/// The Back arrow pressed while typing applies the typed number and clears editing.
/// Why:
/// leaving the page used to drop the draft and leave number editing set.
#[test]
fn the_back_arrow_while_typing_applies_the_number() {
    let app = page_at(NARROW_WIDTH);
    click_number(&app, row(0), 20);
    assert_eq!(focus_label(&app), "text-size-0-field");
    type_text(&app, "25");
    let back = labelled(&app, "Back");
    click_center(&app, &back);
    settle();
    assert_eq!(app.get_route(), Route::Settings.to_int());
    assert_eq!(
        sizes().get(TextElement::PaneTitle),
        25,
        "Back applied what was typed"
    );
    assert!(
        !app.get_number_editing(),
        "leaving the page cleared number editing"
    );
}

/// Escape leaves the page after its Back arrow was pressed while typing.
/// Why:
/// a stale number-editing flag used to make the next visit's Escape do nothing.
#[test]
fn escape_leaves_the_page_after_the_back_arrow_was_pressed_while_typing() {
    let app = page_at(NARROW_WIDTH);
    click_number(&app, row(0), 20);
    type_text(&app, "25");
    let back = labelled(&app, "Back");
    click_center(&app, &back);
    settle();
    tap(&app, "Enter");
    settle();
    advance(160);
    assert_eq!(app.get_route(), Route::TextSize.to_int());
    tap(&app, "Escape");
    settle();
    assert_eq!(
        app.get_route(),
        Route::Settings.to_int(),
        "Escape left the page on its first press"
    );
}

/// The Settings Back arrow pressed while typing applies the typed number.
/// Why:
/// closing wide Settings used to discard the open field's draft.
#[test]
fn the_settings_back_arrow_while_typing_applies_the_number() {
    let app = page_at(WIDE_WIDTH);
    click_number(&app, row(3), 14);
    assert_eq!(focus_label(&app), "text-size-3-field");
    type_text(&app, "18");
    let back = labelled(&app, "Back");
    click_center(&app, &back);
    settle();
    assert_eq!(app.get_route(), Route::Player.to_int());
    assert_eq!(
        sizes().get(TextElement::TrackTitle),
        18,
        "the wide Back arrow applied what was typed"
    );
    assert!(
        !app.get_number_editing(),
        "closing Settings cleared number editing"
    );
}

/// A width change while typing keeps the draft until Back applies it,
/// and a reset holds across the change.
/// Why:
/// the two forms mount and drop the Settings list around the page,
/// and neither may leave number editing set.
#[test]
fn a_width_change_while_typing_keeps_the_draft_and_escape_after_back() {
    let app = page_at(NARROW_WIDTH);
    click_number(&app, row(0), 20);
    type_text(&app, "25");
    app.window().set_size(slint::PhysicalSize::new(
        WIDE_WIDTH as u32,
        WINDOW_HEIGHT as u32,
    ));
    settle();
    settle();
    advance(160);
    assert_eq!(
        app.get_route(),
        Route::TextSize.to_int(),
        "the page stays open across the widening"
    );
    app.window().set_size(slint::PhysicalSize::new(
        NARROW_WIDTH as u32,
        WINDOW_HEIGHT as u32,
    ));
    settle();
    settle();
    click_center(&app, &labelled(&app, "Back"));
    settle();
    assert_eq!(app.get_route(), Route::Settings.to_int());
    assert_eq!(
        sizes().get(TextElement::PaneTitle),
        25,
        "the typed size survived the width changes and was applied by Back"
    );
    assert!(!app.get_number_editing(), "number editing was cleared");
    tap(&app, "Enter");
    settle();
    advance(160);
    assert_eq!(app.get_route(), Route::TextSize.to_int());
    tap(&app, "Escape");
    settle();
    assert_eq!(
        app.get_route(),
        Route::Settings.to_int(),
        "Escape left the page after Back"
    );
    tap(&app, "Enter");
    settle();
    advance(160);

    show_sizes(&app, TextSizes::default().with(TextElement::TrackTitle, 15));
    click_number(&app, row(3), 15);
    type_text(&app, "29");
    labelled(&app, "Reset text sizes").invoke_accessible_default_action();
    settle();
    app.window().set_size(slint::PhysicalSize::new(
        WIDE_WIDTH as u32,
        WINDOW_HEIGHT as u32,
    ));
    settle();
    settle();
    advance(160);
    app.window().set_size(slint::PhysicalSize::new(
        NARROW_WIDTH as u32,
        WINDOW_HEIGHT as u32,
    ));
    settle();
    settle();
    tap(&app, "Tab");
    settle();
    assert_eq!(
        sizes(),
        TextSizes::default(),
        "the reset held across the width changes and leaving the field"
    );
}

/// In the wide form the Text size page's first row label and reset title start at its heading's edge at both text sizes.
#[test]
fn the_wide_text_size_page_starts_on_the_heading_edge() {
    for scale in [1.0_f32, 2.0_f32] {
        let app = text_size_page_at(WIDE_WIDTH, WINDOW_HEIGHT, scale);
        let page = ElementHandle::find_by_element_type_name(&app, "TextSizePage")
            .next()
            .expect("the Text size page");
        let heading = page
            .query_descendants()
            .match_inherits("HeadingText")
            .find_all()
            .into_iter()
            .next()
            .expect("the page title");
        let label = ElementHandle::find_by_element_id(&app, "TextSizeRow::label-line")
            .next()
            .expect("the first row label");
        let reset = ElementHandle::find_by_element_id(&app, "TextSizePage::reset-title")
            .next()
            .expect("the reset title");
        let heading_x = box_of(&heading).0;
        for (name, element) in [("row label", &label), ("reset title", &reset)] {
            let x = box_of(element).0;
            assert!(
                (x - heading_x).abs() <= 0.5,
                "at {scale} scale the {name} starts at {x}, not at the heading edge {heading_x}"
            );
        }
    }
}

//endregion
