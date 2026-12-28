//! Window tests of the Settings row a screen reader hears while the keyboard moves over the list (D197).
//!
//! What:
//! the tests open Settings in one pane and in two,
//! move the ring with the real keys,
//! and ask the item that holds keyboard focus for its role,
//! name,
//! state and place,
//! resolving delegated focus the way AccessKit does;
//! they also check that a switch and the volume slider speak their new state after their keys,
//! and that every row that opens a page keeps its role and default action for a screen reader's own keys.
//! Why:
//! the keyboard sits on one stop for the whole list,
//! while the row with the ring is what a screen reader must hear;
//! only the focused item's own accessible properties prove that the row itself is the focused element.

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
use i_slint_core::accessibility::{
    AccessibleStringProperty,
    accessible_descendents,
    accessible_focus_delegate_position,
    nearest_accessible_item,
};
use i_slint_core::window::WindowInner;
use music_player::row_activation::AUTO_PLAY_ON_SELECT_TITLE;
use slint::ComponentHandle;

use crate::AppWindow;
use crate::Focus;
use crate::Theme;
use crate::ui_screen_view::Route;
use crate::ui_settings::open_settings;
use crate::ui_test_support::{
    advance,
    focus_label,
    focused_accessible,
    fresh_window_at,
    load_library,
    settle,
    tap,
};

/// Single-column Settings width.
const NARROW_WIDTH: f32 = 443.0;
/// A window that shows the Settings list beside its detail pane.
const WIDE_WIDTH: f32 = 850.0;
/// Tall enough for the whole Settings list,
/// so a row's accessible element exists without scrolling.
const WINDOW_HEIGHT: f32 = 1800.0;

/// The one-pane and two-pane Settings widths every keyboard test runs at.
const WIDTHS: [f32; 2] = [NARROW_WIDTH, WIDE_WIDTH];

/// What:
/// the labels and roles of the fixed Settings rows that follow the template rows,
/// in list order.
/// Why:
/// the list's row order is the input the keyboard walk checks,
/// and the switches,
/// slider and page rows each have a role of their own.
const FIXED_ROWS: [(&str, AccessibleRole); 7] = [
    (AUTO_PLAY_ON_SELECT_TITLE, AccessibleRole::Switch),
    ("Volume", AccessibleRole::Slider),
    ("Invert theme", AccessibleRole::Switch),
    ("Text size", AccessibleRole::Button),
    ("Memory for track levels", AccessibleRole::Button),
    ("Permissions", AccessibleRole::Button),
    ("Licenses", AccessibleRole::Button),
];

/// What:
/// `SpokenRow` holds what a screen reader is given for the focused element when delegated focus is resolved.
/// Why:
/// each Settings test checks the row's role,
/// its name and its state and place together,
/// as AccessKit finds them.
struct SpokenRow {
    role: AccessibleRole,
    name: String,
    description: Option<String>,
    checkable: Option<bool>,
    checked: Option<bool>,
    value: Option<String>,
    item_index: Option<usize>,
    item_count: Option<usize>,
}

/// What:
/// `read_bool` turns an accessible property's string value into a boolean.
/// Why:
/// Slint reports accessible booleans as the text `true` or `false`.
fn read_bool(
    focus: &i_slint_core::item_tree::ItemRc,
    property: AccessibleStringProperty,
) -> Option<bool> {
    return focus
        .accessible_string_property(property)
        .map(|text| return text.as_str() == "true");
}

/// What:
/// `read_text` turns an accessible property's string value into a Rust string.
/// Why:
/// tests compare the description and the slider value with the strings a person reads.
fn read_text(
    focus: &i_slint_core::item_tree::ItemRc,
    property: AccessibleStringProperty,
) -> Option<String> {
    return focus
        .accessible_string_property(property)
        .map(|text| return text.to_string())
        .filter(|text| return !text.is_empty());
}

/// What:
/// `focused_row` asks the element that has keyboard focus for its accessible role and name through the shared
/// `focused_accessible` helper,
/// and for its state and place through the focused item,
/// resolving delegated focus the way AccessKit does.
/// Why:
/// the tests must see the row itself and not the stop that holds the keyboard.
fn focused_row(app: &AppWindow) -> SpokenRow {
    let (role, spoken) = focused_accessible(app);
    let name = spoken.unwrap_or_default();
    let inner = WindowInner::from_pub(app.window());
    let label = focus_label(app);
    let focused = inner
        .focus_item
        .borrow()
        .upgrade()
        .unwrap_or_else(|| panic!("no focused item while the focus label is {label:?}"));
    let parent = nearest_accessible_item(focused);
    let delegated = accessible_focus_delegate_position(&parent)
        .and_then(|position| return accessible_descendents(&parent).nth(position));
    let row = delegated.unwrap_or(parent);
    let item_index = row
        .accessible_string_property(AccessibleStringProperty::ItemIndex)
        .and_then(|text| return text.parse::<usize>().ok());
    let item_count = row
        .accessible_string_property(AccessibleStringProperty::ItemCount)
        .and_then(|text| return text.parse::<usize>().ok());
    return SpokenRow {
        role,
        name,
        description: read_text(&row, AccessibleStringProperty::Description),
        checkable: read_bool(&row, AccessibleStringProperty::Checkable),
        checked: read_bool(&row, AccessibleStringProperty::Checked),
        value: read_text(&row, AccessibleStringProperty::Value),
        item_index,
        item_count,
    };
}

/// What:
/// `settings_window` builds a window with the library loaded and Settings open.
/// Why:
/// every test asks about the Settings list after its page took the keyboard.
fn settings_window(
    width: f32,
    height: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, height);
    load_library(&app);
    open_settings(&app);
    advance(32);
    settle();
    return app;
}

/// What:
/// `ring_on` presses Down until the Settings ring stands on the row named `wanted`.
/// Why:
/// the row the test wants is named by `Focus.settings_row`,
/// so a test never counts template rows to reach it.
fn ring_on(
    app: &AppWindow,
    wanted: &str,
) {
    for _ in 0..64 {
        if app.global::<Focus>().get_settings_row().as_str() == wanted {
            return;
        }
        tap(app, "Down");
        settle();
    }
    panic!(
        "the ring never reached {wanted}, it stopped at {}",
        app.global::<Focus>().get_settings_row()
    );
}

/// What:
/// `accessible_row` finds the visible accessible element with label `label` and role `role`.
/// Why:
/// a screen reader's own keys find a row by its name and role,
/// without the keyboard sitting on it.
fn accessible_row(
    app: &AppWindow,
    label: &str,
    role: AccessibleRole,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(app, label)
        .filter(|element| return element.accessible_role() == Some(role))
        .collect();
    assert_eq!(
        found.len(),
        1,
        "exactly one element is labelled {label:?} with role {role:?}, found {}",
        found.len()
    );
    return found.remove(0);
}

/// What:
/// `template_label` gives the accessible name of template row `index`,
/// its heading and its applied line together.
/// Why:
/// the template rows combine both texts in one spoken name.
fn template_label(
    app: &AppWindow,
    index: usize,
) -> String {
    let rows = app.get_settings_rows();
    let row = slint::Model::row_data(&rows, index).expect("the template row exists");
    return format!("{}, {}", row.label, row.line);
}

/// What:
/// `template_heading` gives the heading of template row `index`.
/// Why:
/// the test checks that the row's heading is spoken once in its combined name.
fn template_heading(
    app: &AppWindow,
    index: usize,
) -> String {
    let rows = app.get_settings_rows();
    let row = slint::Model::row_data(&rows, index).expect("the template row exists");
    return row.label.to_string();
}

/// What:
/// `the_settings_row_the_ring_is_on_is_the_focused_accessible_element_as_the_ring_moves` moves the ring with Down,
/// Up,
/// Home and End through the whole list in one pane and in two,
/// and checks the focused element is the row itself.
/// Why:
/// a screen reader used to hear the window title on the Settings list and nothing on Down;
/// each move must make the new row the focused element with its role,
/// name,
/// state and place,
/// said once.
#[test]
fn the_settings_row_the_ring_is_on_is_the_focused_accessible_element_as_the_ring_moves() {
    for width in WIDTHS {
        let wide = width == WIDE_WIDTH;
        let app = settings_window(width, WINDOW_HEIGHT);
        assert_eq!(focus_label(&app), "settings-list", "width {width}");
        let template_rows = app.get_settings_rows();
        let template_count = slint::Model::row_count(&template_rows);
        let expected_total = template_count + FIXED_ROWS.len();
        let mut template_names: Vec<String> = Vec::new();
        let mut template_labels: Vec<String> = Vec::new();
        for index in 0..template_count {
            template_names.push(template_label(&app, index));
            template_labels.push(template_heading(&app, index));
        }
        let first = focused_row(&app);
        assert_eq!(
            first.role,
            AccessibleRole::Button,
            "the focused element of the first row at {width}"
        );
        assert_eq!(first.name, template_names[0], "at {width}");
        assert_eq!(first.item_index, Some(0), "at {width}");
        assert_eq!(first.item_count, Some(expected_total), "at {width}");
        for step in 0..expected_total {
            let row = focused_row(&app);
            assert_eq!(row.item_index, Some(step), "width {width} step {step}");
            assert_eq!(
                row.item_count,
                Some(expected_total),
                "width {width} step {step}"
            );
            assert_ne!(
                row.role,
                AccessibleRole::List,
                "the focused element is the row, not the list at {width} step {step}"
            );
            assert_ne!(
                row.role,
                AccessibleRole::None,
                "the row has a role at {width} step {step}"
            );
            if step < template_count {
                assert_eq!(
                    row.role,
                    AccessibleRole::Button,
                    "width {width} step {step}"
                );
                assert_eq!(row.name, template_names[step], "width {width}");
                assert_eq!(
                    row.name.matches(&template_labels[step]).count(),
                    1,
                    "the row is said once: {}",
                    row.name
                );
                assert_eq!(
                    row.checkable, None,
                    "a template row is no toggle button at {width} step {step}"
                );
                assert_eq!(
                    row.checked, None,
                    "a template row has no checked state at {width} step {step}"
                );
                let expected_description = if wide { Some("Current page") } else { None };
                assert_eq!(
                    row.description.as_deref(),
                    expected_description,
                    "the open template row says Current page only in two panes at {width} step {step}"
                );
            } else {
                let (label, role) = FIXED_ROWS[step - template_count];
                assert_eq!(row.role, role, "width {width} row {label}");
                assert_eq!(row.name, label, "width {width} row {label}");
                assert_eq!(
                    row.name.matches(label).count(),
                    1,
                    "the row is said once: {}",
                    row.name
                );
                match label {
                    AUTO_PLAY_ON_SELECT_TITLE => {
                        assert_eq!(row.checkable, Some(true), "width {width}");
                        assert_eq!(
                            row.checked,
                            Some(app.get_auto_play_on_select()),
                            "width {width} row {label}"
                        );
                    }
                    "Volume" => {
                        assert_eq!(
                            row.value,
                            Some(app.get_app_volume_percent().to_string()),
                            "width {width} row {label}"
                        );
                    }
                    "Invert theme" => {
                        assert_eq!(row.checkable, Some(true), "width {width}");
                        assert_eq!(
                            row.checked,
                            Some(app.global::<Theme>().get_invert_theme()),
                            "width {width} row {label}"
                        );
                    }
                    "Text size" => {
                        assert_eq!(row.checkable, None, "width {width}");
                        assert_eq!(row.checked, None, "width {width}");
                        assert_eq!(
                            row.description.as_deref(),
                            Some(app.get_text_size_spoken().as_str()),
                            "the Text size row names each size at {width}"
                        );
                    }
                    "Memory for track levels" => {
                        assert_eq!(row.checkable, None, "width {width}");
                        assert_eq!(row.checked, None, "width {width}");
                        assert_eq!(
                            row.description.as_deref(),
                            Some(app.get_memory_summary().as_str()),
                            "width {width}"
                        );
                    }
                    "Permissions" => {
                        assert_eq!(row.checkable, None, "width {width}");
                        assert_eq!(row.checked, None, "width {width}");
                        assert_eq!(
                            row.description.as_deref(),
                            Some("What the player may access")
                        );
                    }
                    "Licenses" => {
                        assert_eq!(row.checkable, None, "width {width}");
                        assert_eq!(row.checked, None, "width {width}");
                        assert_eq!(row.description.as_deref(), Some("Third-party notices"));
                    }
                    other => panic!("unexpected fixed Settings row {other}"),
                }
            }
            if step + 1 < expected_total {
                tap(&app, "Down");
                settle();
            }
        }
        let last = focused_row(&app);
        assert_eq!(last.name, FIXED_ROWS[FIXED_ROWS.len() - 1].0, "at {width}");
        assert_eq!(last.item_index, Some(expected_total - 1), "at {width}");
        tap(&app, "Up");
        settle();
        let up = focused_row(&app);
        assert_eq!(up.name, FIXED_ROWS[FIXED_ROWS.len() - 2].0, "at {width}");
        assert_eq!(up.item_index, Some(expected_total - 2), "at {width}");
        tap(&app, "Home");
        settle();
        let home = focused_row(&app);
        assert_eq!(home.name, template_names[0], "Home at {width}");
        assert_eq!(home.item_index, Some(0), "Home at {width}");
        tap(&app, "End");
        settle();
        let end = focused_row(&app);
        assert_eq!(
            end.name,
            FIXED_ROWS[FIXED_ROWS.len() - 1].0,
            "End at {width}"
        );
        assert_eq!(end.item_index, Some(expected_total - 1), "End at {width}");
    }
}

/// What:
/// `a_focused_switch_says_its_state_and_its_new_state_once_after_return_and_space` lands the ring on Auto-play on
/// select,
/// checks the focused element is the switch with its state,
/// and moves it with Return and Space.
/// Why:
/// the switch already carried its checked state,
/// but the focused element was the unnamed list,
/// and each key must leave the same switch focused with its new state.
#[test]
fn a_focused_switch_says_its_state_and_its_new_state_once_after_return_and_space() {
    for width in WIDTHS {
        let app = settings_window(width, WINDOW_HEIGHT);
        ring_on(&app, "auto-play");
        let before = focused_row(&app);
        assert_eq!(before.role, AccessibleRole::Switch, "at {width}");
        assert_eq!(before.name, AUTO_PLAY_ON_SELECT_TITLE, "at {width}");
        assert_eq!(before.checkable, Some(true), "at {width}");
        assert_eq!(
            before.checked,
            Some(app.get_auto_play_on_select()),
            "at {width}"
        );
        assert!(
            !before.description.unwrap_or_default().trim().is_empty(),
            "the switch keeps its supporting line at {width}"
        );
        tap(&app, "Enter");
        settle();
        let after_return = focused_row(&app);
        assert_eq!(after_return.role, AccessibleRole::Switch, "at {width}");
        assert_eq!(after_return.name, AUTO_PLAY_ON_SELECT_TITLE, "at {width}");
        assert_eq!(after_return.checked, Some(true), "Return turns it on");
        assert!(app.get_auto_play_on_select(), "at {width}");
        advance(64);
        settle();
        assert_eq!(
            focused_row(&app).checked,
            Some(true),
            "the new state stays the one said at {width}"
        );
        tap(&app, " ");
        settle();
        let after_space = focused_row(&app);
        assert_eq!(after_space.role, AccessibleRole::Switch, "at {width}");
        assert_eq!(after_space.name, AUTO_PLAY_ON_SELECT_TITLE, "at {width}");
        assert_eq!(after_space.checked, Some(false), "Space turns it off");
        assert!(!app.get_auto_play_on_select(), "at {width}");
        assert_eq!(focus_label(&app), "settings-list", "at {width}");
    }
}

/// What:
/// `the_focused_volume_row_says_its_percentage_and_the_new_one_after_each_arrow_key` lands the ring on Volume,
/// checks the focused element is the slider with its percentage,
/// and moves it with Left,
/// Right,
/// Home and End.
/// Why:
/// the numeric slider hands its value through AT-SPI,
/// and each arrow key must leave the same slider focused with the new percentage said once.
#[test]
fn the_focused_volume_row_says_its_percentage_and_the_new_one_after_each_arrow_key() {
    for width in WIDTHS {
        let app = settings_window(width, WINDOW_HEIGHT);
        ring_on(&app, "volume");
        let before = focused_row(&app);
        assert_eq!(before.role, AccessibleRole::Slider, "at {width}");
        assert_eq!(before.name, "Volume", "at {width}");
        assert_eq!(before.value, Some("100".to_owned()), "at {width}");
        for (key, expected) in [
            ("Left", "95"),
            ("Right", "100"),
            ("Home", "0"),
            ("End", "100"),
        ] {
            tap(&app, key);
            settle();
            let after = focused_row(&app);
            assert_eq!(after.role, AccessibleRole::Slider, "{key} at {width}");
            assert_eq!(after.name, "Volume", "{key} at {width}");
            assert_eq!(after.value.as_deref(), Some(expected), "{key} at {width}");
            assert_eq!(
                app.get_app_volume_percent().to_string(),
                expected,
                "{key} at {width}"
            );
            advance(64);
            settle();
            assert_eq!(
                focused_row(&app).value.as_deref(),
                Some(expected),
                "the percentage stays the one said after {key} at {width}"
            );
        }
    }
}

/// What:
/// `each_settings_row_that_opens_a_page_keeps_its_role_and_default_action_and_an_open_row_is_told_apart` finds every
/// row that opens a page by its name and button role,
/// runs its default action,
/// and checks the open row in the two-pane form.
/// Why:
/// a screen reader's own keys reach each row with its name and default action;
/// no opening row is a toggle button,
/// and only in the two-pane form the row that is open says `Current page` before its description.
#[test]
fn each_settings_row_that_opens_a_page_keeps_its_role_and_default_action_and_an_open_row_is_told_apart()
 {
    let page_rows = [
        ("Permissions", Route::Permissions),
        ("Licenses", Route::Licenses),
        ("Text size", Route::TextSize),
        ("Memory for track levels", Route::Memory),
    ];
    for width in WIDTHS {
        let wide = width == WIDE_WIDTH;
        let app = settings_window(width, WINDOW_HEIGHT);
        let template_count = slint::Model::row_count(&app.get_settings_rows());
        let template_labels: Vec<String> = (0..template_count)
            .map(|index| return template_label(&app, index))
            .collect();
        if !wide {
            for label in &template_labels {
                let row = accessible_row(&app, label, AccessibleRole::Button);
                assert_eq!(
                    row.accessible_description().unwrap_or_default().as_str(),
                    "",
                    "a one-pane template row says nothing of an open page at {width}"
                );
                assert_eq!(row.accessible_checkable(), None, "at {width} for {label}");
                assert_eq!(row.accessible_checked(), None, "at {width} for {label}");
            }
            for (label, _route) in page_rows {
                let row = accessible_row(&app, label, AccessibleRole::Button);
                let description = row.accessible_description().unwrap_or_default();
                assert!(
                    !description.contains("Current page"),
                    "a one-pane row says nothing of an open page at {width}: {label} says {description:?}"
                );
                assert_eq!(row.accessible_checkable(), None, "at {width} for {label}");
                assert_eq!(row.accessible_checked(), None, "at {width} for {label}");
            }
        }
        for (label, expected_route) in page_rows {
            let row = accessible_row(&app, label, AccessibleRole::Button);
            assert_eq!(
                row.accessible_checkable(),
                None,
                "a row that opens a page is no toggle button at {width} for {label}"
            );
            assert_eq!(
                row.accessible_checked(),
                None,
                "a row that opens a page has no checked state at {width} for {label}"
            );
            let base = row.accessible_description().unwrap_or_default().to_string();
            assert!(
                !base.contains("Current page"),
                "no row is open before {label} is pressed at {width}: {base:?}"
            );
            row.invoke_accessible_default_action();
            settle();
            advance(32);
            assert_eq!(
                app.get_route(),
                expected_route.to_int(),
                "{label} at {width}"
            );
            if wide {
                let opened = accessible_row(&app, label, AccessibleRole::Button);
                assert_eq!(
                    opened.accessible_description().as_deref(),
                    Some(format!("Current page. {base}").as_str()),
                    "the open row {label} says Current page before its description at {width}"
                );
                assert_eq!(opened.accessible_checkable(), None, "width {width}");
                assert_eq!(opened.accessible_checked(), None, "width {width}");
                for (other, _other_route) in page_rows {
                    if other != label {
                        let closed = accessible_row(&app, other, AccessibleRole::Button)
                            .accessible_description()
                            .unwrap_or_default();
                        assert!(
                            !closed.contains("Current page"),
                            "the closed row {other} says nothing of an open page at {width}: {closed:?}"
                        );
                    }
                }
                for template in &template_labels {
                    let closed = accessible_row(&app, template, AccessibleRole::Button)
                        .accessible_description()
                        .unwrap_or_default();
                    assert!(
                        !closed.contains("Current page"),
                        "the template row {template} says nothing of an open page at {width}: {closed:?}"
                    );
                }
            }
            open_settings(&app);
            settle();
            advance(32);
            assert_eq!(
                app.get_route(),
                Route::Settings.to_int(),
                "reopened at {width}"
            );
        }
        let chosen = template_count - 1;
        let chosen_label = template_labels[chosen].clone();
        let first_label = template_labels[0].clone();
        let first = accessible_row(&app, &first_label, AccessibleRole::Button);
        let chosen_row = accessible_row(&app, &chosen_label, AccessibleRole::Button);
        assert_eq!(first.accessible_checkable(), None, "at {width}");
        assert_eq!(chosen_row.accessible_checkable(), None, "at {width}");
        assert_eq!(first.accessible_checked(), None, "at {width}");
        assert_eq!(chosen_row.accessible_checked(), None, "at {width}");
        if wide {
            assert_eq!(
                first.accessible_description().as_deref(),
                Some("Current page"),
                "the open template row says Current page at {width}"
            );
            assert_eq!(
                chosen_row
                    .accessible_description()
                    .unwrap_or_default()
                    .as_str(),
                "",
                "the other template row says nothing of an open page at {width}"
            );
        } else {
            assert_eq!(
                first.accessible_description().unwrap_or_default().as_str(),
                "",
                "a one-pane template row says nothing of an open page at {width}"
            );
            assert_eq!(
                chosen_row
                    .accessible_description()
                    .unwrap_or_default()
                    .as_str(),
                "",
                "a one-pane template row says nothing of an open page at {width}"
            );
        }
        chosen_row.invoke_accessible_default_action();
        settle();
        advance(160);
        if wide {
            assert_eq!(
                app.get_route(),
                Route::Settings.to_int(),
                "the wide form keeps the list and selects the template beside it at {width}"
            );
            assert_eq!(
                accessible_row(&app, &chosen_label, AccessibleRole::Button)
                    .accessible_description()
                    .as_deref(),
                Some("Current page"),
                "the chosen template row says Current page at {width}"
            );
            assert_eq!(
                accessible_row(&app, &first_label, AccessibleRole::Button)
                    .accessible_description()
                    .unwrap_or_default()
                    .as_str(),
                "",
                "the other template row says nothing of an open page at {width}"
            );
        } else {
            assert_eq!(
                app.get_route(),
                Route::TemplateEditor.to_int(),
                "the one-pane form opens the template editor at {width}"
            );
        }
    }
}

/// What:
/// `the_settings_list_is_named_for_the_screen_readers_own_navigation` checks the list stop is a named list that
/// keeps its rows reachable by name while the keyboard is not on them.
/// Why:
/// a screen reader navigating the accessibility tree needs the list name beside the focused row.
#[test]
fn the_settings_list_is_named_for_the_screen_readers_own_navigation() {
    let app = settings_window(WIDE_WIDTH, WINDOW_HEIGHT);
    let lists: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(&app, "Settings")
        .filter(|element| return element.accessible_role() == Some(AccessibleRole::List))
        .collect();
    assert_eq!(lists.len(), 1, "one list named Settings");
    let switch = accessible_row(&app, AUTO_PLAY_ON_SELECT_TITLE, AccessibleRole::Switch);
    assert_eq!(
        switch.accessible_label().as_deref(),
        Some(AUTO_PLAY_ON_SELECT_TITLE)
    );
}
