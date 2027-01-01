//! Window tests that a text field keeps the keyboard,
//! its text,
//! its caret and its selection when
//! the window changes between the folded and the unfolded layout,
//! becomes short,
//! or a fold appears
//! and leaves.
//!
//! What:
//! each test drives the real window with real key events and pointer clicks,
//! changes the window
//! size or applies a made-up fold,
//! and checks the focus,
//! the field text and the next typed key.
//! Why:
//! a listener typing a query,
//! a template or a number must go on typing wherever the window goes,
//! and the field must not be replaced by another element under an `if`.

/// Imports the accessibility role the tests check on the focused field.
use i_slint_backend_testing::AccessibleRole;
/// Imports the handle that finds a named element and reads its text.
use i_slint_backend_testing::ElementHandle;
/// Imports the made-up fold types so the tests can report a fold the system adapter also reports.
use music_player::fold::{
    Fold,
    FoldAnswer,
    FoldBounds,
    FoldOcclusion,
    FoldOrientation,
};
/// Imports the action name of opening Search from the binding table.
use music_player::keymap::ShortcutAction;
/// Imports the spoken name prefix of the Memory stepper the memory test reads.
use music_player::memory_limit::MEMORY_LABEL;
/// Imports the text element whose size the Text size stepper test reads.
use music_player::text_size::TextElement;
/// Imports the component handle that reaches the window and its globals.
use slint::ComponentHandle;
/// Imports the logical position of a pointer event.
use slint::LogicalPosition;
/// Imports the mouse button for a click.
use slint::platform::PointerEventButton;
/// Imports the window events for a real pointer click.
use slint::platform::WindowEvent;

/// Imports the state reader that yields the applied text size.
use crate::ui_screen::read_state;
/// Imports the helper that opens Settings the way the app does.
use crate::ui_settings::open_settings;
/// Imports the shortcut helper that presses an action's real chord.
use crate::ui_test_shortcuts::press;
/// Imports the key and window helpers shared by the window tests.
use crate::ui_test_support::{
    advance,
    chord,
    focus_label,
    fresh_window_at,
    settle,
    tap,
};
/// Imports the window under test and the focus and route types it exposes.
use crate::{
    AppWindow,
    Focus,
    ui_screen_view::Route,
};

/// What:
/// the wide window every scenario starts from.
/// Why:
/// at this width the player,
/// Search and Settings use the unfolded two-pane layout.
const WIDE: (f32, f32) = (1_100.0, 700.0);

/// What:
/// a wide window tall enough for the lower rows of Settings.
/// Why:
/// the Memory row sits below the fold at 700 px high,
/// so the Settings number checks start in a 900 px tall window.
const WIDE_TALL: (f32, f32) = (1_100.0, 900.0);

/// What:
/// a window narrow enough to fold the layout.
/// Why:
/// the breakpoint is 600 px,
/// so 599 crosses into the folded layout.
const NARROW: (f32, f32) = (599.0, 600.0);

/// What:
/// a narrow window tall enough for the whole template editor page and Settings pages.
/// Why:
/// the Settings pages' lower rows and the template field sit lower than 600 px.
const NARROW_TALL: (f32, f32) = (599.0, 900.0);

/// What:
/// a window at the size the owner reported staying put while crossing no layout limit.
/// Why:
/// a window at 900 by 600 keeps the unfolded layout and the full deck.
const UNCHANGED_SIZE: (f32, f32) = (900.0, 600.0);

/// What:
/// a very short window.
/// Why:
/// its height changes the deck into the round button without changing the width or the page.
const SHORT: (f32, f32) = (1_100.0, 70.0);

/// What:
/// `upright_fold` makes an upright fold centred at x 700 of a window `height` tall.
/// Why:
/// an upright fold at 700 moves the pane split away from the default half at 550,
/// so the fields
/// change width without changing the window size.
fn upright_fold(height: f32) -> FoldAnswer {
    // What:     `FoldAnswer::Fold` wraps one known fold in the answer type the system adapter returns.
    // Why:      the window binding takes the same answer a real system report would produce.
    return FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: 650.0,
            top: 0.0,
            right: 750.0,
            bottom: height,
        },
        orientation: FoldOrientation::Upright,
        separating: true,
        occlusion: FoldOcclusion::Hides,
    });
}

/// What:
/// `lying_fold` makes a lying fold across a window `width` wide at y 300.
/// Why:
/// a lying fold adds a hinge band across the window without moving the sideways split.
fn lying_fold(width: f32) -> FoldAnswer {
    return FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: 0.0,
            top: 280.0,
            right: width,
            bottom: 320.0,
        },
        orientation: FoldOrientation::Lying,
        separating: true,
        occlusion: FoldOcclusion::Hides,
    });
}

/// What:
/// `resize` sets the window's logical size and lets the layout settle.
/// Why:
/// a resize is what a person does with the window edge or a screen turn.
fn resize(
    app: &AppWindow,
    width: f32,
    height: f32,
) {
    app.window()
        .set_size(slint::LogicalSize::new(width, height));
    settle();
    advance(16);
}

/// What:
/// `apply_fold` writes a made-up fold into the window through the same binding the system uses.
/// Why:
/// a fold that appears or leaves changes the layout like a resize.
fn apply_fold(
    app: &AppWindow,
    answer: &FoldAnswer,
) {
    crate::ui_fold::apply_answer(app, answer);
    settle();
    advance(16);
}

/// What:
/// `click_center` sends a real pointer press and release at the middle of `element`.
/// Why:
/// a click is how a person puts the caret in a field.
fn click_center(
    app: &AppWindow,
    element: &ElementHandle,
) {
    let origin = element.absolute_position();
    let size = element.size();
    let position = LogicalPosition::new(origin.x + size.width / 2.0, origin.y + size.height / 2.0);
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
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
/// `type_chars` types each character of `text` as a key press and release.
/// Why:
/// the tests check where the next key goes after a layout change.
fn type_chars(
    app: &AppWindow,
    text: &str,
) {
    for character in text.chars() {
        tap(app, &character.to_string());
    }
}

/// What:
/// `note` records one failed expectation in `failures`.
/// Why:
/// one run then shows every size and fold that lost the field,
/// not only the first.
fn note(
    failures: &mut Vec<String>,
    condition: bool,
    message: String,
) {
    if !condition {
        failures.push(message);
    }
}

/// What:
/// `search_value` reads the query text the Search field holds.
/// Why:
/// a screen reader and a listener read the same value.
fn search_value(app: &AppWindow) -> String {
    let field = ElementHandle::find_by_element_id(app, "SearchPage::field-area")
        .next()
        .expect("the Search field exists");
    return field.accessible_value().unwrap_or_default().to_string();
}

/// What:
/// `check_search_change` checks one way of changing the layout while typing in Search.
/// Why:
/// every size and fold changes Search's width in its own way,
/// and each must leave the caret,
/// the selection and the next key with the field.
fn check_search_change(
    failures: &mut Vec<String>,
    name: &str,
    change: impl Fn(&AppWindow),
    restore: impl Fn(&AppWindow),
) {
    let (app, host) = fresh_window_at(WIDE.0, WIDE.1);
    press(&app, ShortcutAction::Search);
    settle();
    advance(200);
    note(
        failures,
        focus_label(&app) == "search-field" && app.global::<Focus>().get_zone() == 7,
        format!(
            "{name}: Search opens with focus {:?} zone {}, wanted search-field zone 7",
            focus_label(&app),
            app.global::<Focus>().get_zone()
        ),
    );
    type_chars(&app, "tone");
    // Moving left once leaves the caret between the n and the e, not at either end.
    tap(&app, "Left");
    note(
        failures,
        search_value(&app) == "tone",
        format!(
            "{name}: before the change the field held {:?}",
            search_value(&app)
        ),
    );
    change(&app);
    note(
        failures,
        focus_label(&app) == "search-field" && app.global::<Focus>().get_zone() == 7,
        format!(
            "{name}: after the change focus is {:?} zone {} and text {:?}, wanted search-field zone 7",
            focus_label(&app),
            app.global::<Focus>().get_zone(),
            search_value(&app)
        ),
    );
    note(
        failures,
        search_value(&app) == "tone",
        format!(
            "{name}: the change changed the text to {:?}",
            search_value(&app)
        ),
    );
    type_chars(&app, "x");
    note(
        failures,
        search_value(&app) == "tonxe",
        format!(
            "{name}: after typing x the text is {:?}, wanted \"tonxe\" (the caret kept its place)",
            search_value(&app)
        ),
    );
    chord(&app, &["Ctrl"], "a");
    settle();
    restore(&app);
    note(
        failures,
        focus_label(&app) == "search-field" && app.global::<Focus>().get_zone() == 7,
        format!(
            "{name} back: focus is {:?} zone {}, wanted search-field zone 7",
            focus_label(&app),
            app.global::<Focus>().get_zone()
        ),
    );
    type_chars(&app, "z");
    note(
        failures,
        search_value(&app) == "z",
        format!(
            "{name} back: after typing z the text is {:?}, wanted \"z\" (the selection came back)",
            search_value(&app)
        ),
    );
    note(
        failures,
        host.sent_texts().is_empty(),
        format!(
            "{name}: typing sent player commands {:?} instead of nothing",
            host.sent_texts()
        ),
    );
}

/// What:
/// `search_field_keeps_keyboard_text_caret_and_selection_across_layout_changes` checks Search at
/// every size and fold change.
/// Why:
/// the owner reported the keyboard leaving Search between the wide and narrow layouts and in a
/// very short window.
#[test]
fn search_field_keeps_keyboard_text_caret_and_selection_across_layout_changes() {
    let mut failures: Vec<String> = Vec::new();
    check_search_change(
        &mut failures,
        "old width 900x600",
        |app| return resize(app, UNCHANGED_SIZE.0, UNCHANGED_SIZE.1),
        |app| return resize(app, WIDE.0, WIDE.1),
    );
    check_search_change(
        &mut failures,
        "narrow 599x600",
        |app| return resize(app, NARROW.0, NARROW.1),
        |app| return resize(app, WIDE.0, WIDE.1),
    );
    check_search_change(
        &mut failures,
        "short 1100x70",
        |app| return resize(app, SHORT.0, SHORT.1),
        |app| return resize(app, WIDE.0, WIDE.1),
    );
    check_search_change(
        &mut failures,
        "upright fold appearing",
        |app| return apply_fold(app, &upright_fold(WIDE.1)),
        |app| return apply_fold(app, &FoldAnswer::NoFoldKnown),
    );
    check_search_change(
        &mut failures,
        "lying fold appearing",
        |app| return apply_fold(app, &lying_fold(WIDE.0)),
        |app| return apply_fold(app, &FoldAnswer::NoFoldKnown),
    );
    assert!(
        failures.is_empty(),
        "the Search field lost what the listener typed:\n{}",
        failures.join("\n")
    );
}

/// What:
/// `template_field` gives the visible template text input.
/// Why:
/// wide Settings embeds it and the narrow editor page shows it alone.
fn template_field(app: &AppWindow) -> ElementHandle {
    return ElementHandle::find_by_element_id(app, "TemplateEditor::field-input")
        .find(|element| return element.size().width > 0.0)
        .expect("the template field is shown");
}

/// What:
/// `open_template_field` opens the template editor in the given starting form and puts the
/// keyboard and a caret inside the field.
/// Why:
/// the test then changes the layout and asks where the next key goes.
fn open_template_field(
    app: &AppWindow,
    narrow: bool,
) {
    open_settings(app);
    settle();
    if narrow {
        let row = ElementHandle::find_by_element_id(app, "SettingsPage::row-touch")
            .next()
            .expect("the first template row exists");
        click_center(app, &row);
        settle();
    }
    advance(200);
    let field = template_field(app);
    click_center(app, &field);
    settle();
    chord(app, &["Ctrl"], "a");
    settle();
    type_chars(app, "made up line");
    // Leaving the caret between the i and the n tests a place that is not either end.
    tap(app, "Left");
    tap(app, "Left");
    settle();
}

/// What:
/// `check_template_change` checks one layout change while the template field holds the keyboard.
/// Why:
/// the template editor is replaced when the wide Settings pane becomes the narrow page unless the
/// one editor stays mounted through the change.
fn check_template_change(
    failures: &mut Vec<String>,
    name: &str,
    start_narrow: bool,
    change: impl Fn(&AppWindow),
    restore: impl Fn(&AppWindow),
    after_change_route: Route,
) {
    let (app, _host) = fresh_window_at(
        if start_narrow {
            NARROW_TALL.0
        } else {
            WIDE_TALL.0
        },
        if start_narrow {
            NARROW_TALL.1
        } else {
            WIDE_TALL.1
        },
    );
    open_template_field(&app, start_narrow);
    note(
        failures,
        focus_label(&app) == "template-field" && app.global::<Focus>().get_zone() == 7,
        format!(
            "{name}: the field starts with focus {:?} zone {}",
            focus_label(&app),
            app.global::<Focus>().get_zone()
        ),
    );
    note(
        failures,
        app.get_editor_text().as_str() == "made up line",
        format!(
            "{name}: before the change the template held {:?}",
            app.get_editor_text()
        ),
    );
    change(&app);
    note(
        failures,
        app.get_route() == after_change_route.to_int(),
        format!(
            "{name}: after the change the route is {}, wanted {}",
            app.get_route(),
            after_change_route.to_int()
        ),
    );
    note(
        failures,
        focus_label(&app) == "template-field" && app.global::<Focus>().get_zone() == 7,
        format!(
            "{name}: after the change focus is {:?} zone {}, wanted template-field zone 7",
            focus_label(&app),
            app.global::<Focus>().get_zone()
        ),
    );
    note(
        failures,
        app.get_editor_text().as_str() == "made up line",
        format!(
            "{name}: the change changed the template to {:?}",
            app.get_editor_text()
        ),
    );
    type_chars(&app, "X");
    note(
        failures,
        app.get_editor_text().as_str() == "made up liXne",
        format!(
            "{name}: after typing X the template is {:?}, wanted \"made up liXne\"",
            app.get_editor_text()
        ),
    );
    chord(&app, &["Ctrl"], "a");
    settle();
    restore(&app);
    note(
        failures,
        focus_label(&app) == "template-field" && app.global::<Focus>().get_zone() == 7,
        format!(
            "{name} back: focus is {:?} zone {}, wanted template-field zone 7",
            focus_label(&app),
            app.global::<Focus>().get_zone()
        ),
    );
    type_chars(&app, "Q");
    note(
        failures,
        app.get_editor_text().as_str() == "Q",
        format!(
            "{name} back: after typing Q the template is {:?}, wanted \"Q\"",
            app.get_editor_text()
        ),
    );
}

/// What:
/// `template_editor_keeps_keyboard_text_caret_and_selection_across_layout_changes` checks the
/// template field both ways between its narrow page and the wide Settings pane,
/// and across folds.
/// Why:
/// the owner asked the template editor to keep the keyboard the same way as Search.
#[test]
fn template_editor_keeps_keyboard_text_caret_and_selection_across_layout_changes() {
    let mut failures: Vec<String> = Vec::new();
    check_template_change(
        &mut failures,
        "narrow editor widened",
        true,
        |app| return resize(app, 850.0, WIDE_TALL.1),
        |app| return resize(app, NARROW_TALL.0, NARROW_TALL.1),
        Route::Settings,
    );
    check_template_change(
        &mut failures,
        "wide editor narrowed",
        false,
        |app| return resize(app, NARROW_TALL.0, NARROW_TALL.1),
        |app| return resize(app, WIDE_TALL.0, WIDE_TALL.1),
        Route::TemplateEditor,
    );
    check_template_change(
        &mut failures,
        "wide editor while upright fold appears",
        false,
        |app| return apply_fold(app, &upright_fold(WIDE_TALL.1)),
        |app| return apply_fold(app, &FoldAnswer::NoFoldKnown),
        Route::Settings,
    );
    check_template_change(
        &mut failures,
        "wide editor while lying fold appears",
        false,
        |app| return apply_fold(app, &lying_fold(WIDE_TALL.0)),
        |app| return apply_fold(app, &FoldAnswer::NoFoldKnown),
        Route::Settings,
    );
    assert!(
        failures.is_empty(),
        "the template field lost what the listener typed:\n{}",
        failures.join("\n")
    );
}

/// What:
/// `open_text_size_number` opens the Text size page and starts typing in the first number,
/// selecting the old value.
/// Why:
/// a click on the number is what a person does before typing a size.
fn open_text_size_number(app: &AppWindow) {
    open_settings(app);
    settle();
    let row = ElementHandle::find_by_accessible_label(app, "Text size")
        .find(|element| return element.accessible_role() != Some(AccessibleRole::Text))
        .expect("the Text size row exists");
    row.invoke_accessible_default_action();
    settle();
    advance(160);
    let number = ElementHandle::find_by_accessible_label(app, "Pane titles, 20 sp")
        .find(|element| return element.accessible_role() != Some(AccessibleRole::Text))
        .expect("the first text size number exists");
    click_center(app, &number);
    settle();
}

/// What:
/// `check_text_size_change` checks one layout change while a text size number is being typed.
/// Why:
/// the number stepper lives on a page that switches between the wide pane and the narrow page
/// without closing,
/// and its typed text and selection must stay with it.
fn check_text_size_change(
    failures: &mut Vec<String>,
    name: &str,
    change: impl Fn(&AppWindow),
    restore: impl Fn(&AppWindow),
) {
    let (app, host) = fresh_window_at(WIDE_TALL.0, WIDE_TALL.1);
    open_text_size_number(&app);
    note(
        failures,
        focus_label(&app) == "text-size-0-field" && app.global::<Focus>().get_zone() == 7,
        format!(
            "{name}: typing starts with focus {:?} zone {}",
            focus_label(&app),
            app.global::<Focus>().get_zone()
        ),
    );
    // The old value 20 is selected; typing one digit replaces it and moves the caret to the start
    // so that the digit typed after the change lands before it.
    type_chars(&app, "1");
    tap(&app, "Left");
    change(&app);
    note(
        failures,
        focus_label(&app) == "text-size-0-field" && app.global::<Focus>().get_zone() == 7,
        format!(
            "{name}: after the change focus is {:?} zone {}, wanted text-size-0-field zone 7",
            focus_label(&app),
            app.global::<Focus>().get_zone()
        ),
    );
    type_chars(&app, "2");
    tap(&app, "Enter");
    settle();
    let carried_size = read_state(|state| return state.text_sizes.get(TextElement::PaneTitle));
    note(
        failures,
        carried_size == 21,
        format!(
            "{name}: after typing 2 before the 1 the size is {carried_size}, wanted 21 (the caret kept its place)"
        ),
    );
    // Enter leaves the keyboard on the number. Enter again starts typing with the whole 21
    // selected, and after the layout comes back one digit replaces that selection. Below the
    // minimum of 10 the applied size is 10, while a lost selection would keep the old digits and
    // clamp to 32.
    tap(&app, "Enter");
    settle();
    restore(&app);
    type_chars(&app, "1");
    tap(&app, "Enter");
    settle();
    let selected_size = read_state(|state| return state.text_sizes.get(TextElement::PaneTitle));
    note(
        failures,
        selected_size == 10,
        format!(
            "{name} back: after typing 1 over the selected value the size is {selected_size}, wanted 10 (the selection came back)"
        ),
    );
    note(
        failures,
        host.sent_texts().is_empty(),
        format!(
            "{name}: typing sent player commands {:?} instead of nothing",
            host.sent_texts()
        ),
    );
}

/// What:
/// `open_memory_number` opens the Memory page and starts typing in its number,
/// selecting the old value.
/// Why:
/// the Memory page shares the NumberStepper with the Text size page,
/// and a click on its number is what a person does before typing a limit.
fn open_memory_number(app: &AppWindow) {
    open_settings(app);
    settle();
    let row = ElementHandle::find_by_accessible_label(app, "Memory for track levels")
        .find(|element| return element.accessible_role() != Some(AccessibleRole::Text))
        .expect("the Memory for track levels row exists");
    row.invoke_accessible_default_action();
    settle();
    advance(160);
    let label = format!("{MEMORY_LABEL}, {} megabytes", app.get_memory_value());
    let number = ElementHandle::find_by_accessible_label(app, label.as_str())
        .find(|element| return element.accessible_role() != Some(AccessibleRole::Text))
        .expect("the memory number exists");
    click_center(app, &number);
    settle();
}

/// What:
/// `check_memory_change` checks one layout change while the Memory number is being typed.
/// Why:
/// the Memory page shares the NumberStepper and lives beside the Settings list when wide,
/// so it must keep the keyboard,
/// its text,
/// its caret and its selection the same way as the Text size page.
fn check_memory_change(
    failures: &mut Vec<String>,
    name: &str,
    change: impl Fn(&AppWindow),
    restore: impl Fn(&AppWindow),
) {
    let (app, host) = fresh_window_at(WIDE_TALL.0, WIDE_TALL.1);
    open_memory_number(&app);
    note(
        failures,
        focus_label(&app) == "memory-field" && app.global::<Focus>().get_zone() == 7,
        format!(
            "{name}: typing starts with focus {:?} zone {}",
            focus_label(&app),
            app.global::<Focus>().get_zone()
        ),
    );
    // The old value is selected; typing 12 leaves the caret between the two digits.
    type_chars(&app, "12");
    tap(&app, "Left");
    change(&app);
    note(
        failures,
        focus_label(&app) == "memory-field" && app.global::<Focus>().get_zone() == 7,
        format!(
            "{name}: after the change focus is {:?} zone {}, wanted memory-field zone 7",
            focus_label(&app),
            app.global::<Focus>().get_zone()
        ),
    );
    type_chars(&app, "5");
    tap(&app, "Enter");
    settle();
    let carried_limit = read_state(|state| return state.memory_limit_mb);
    note(
        failures,
        carried_limit == Some(152),
        format!(
            "{name}: after typing 5 between the 1 and the 2 the limit is {carried_limit:?}, wanted Some(152) (the caret kept its place)"
        ),
    );
    tap(&app, "Enter");
    settle();
    restore(&app);
    type_chars(&app, "2");
    tap(&app, "Enter");
    settle();
    let selected_limit = read_state(|state| return state.memory_limit_mb);
    note(
        failures,
        selected_limit == Some(2),
        format!(
            "{name} back: after typing 2 over the selected value the limit is {selected_limit:?}, wanted Some(2) (the selection came back)"
        ),
    );
    note(
        failures,
        host.sent_texts().is_empty(),
        format!(
            "{name}: typing sent player commands {:?} instead of nothing",
            host.sent_texts()
        ),
    );
}

/// What:
/// `number_stepper_keeps_keyboard_text_caret_and_selection_across_layout_changes` checks the
/// Text size and Memory steppers across the width switch,
/// the short window and a fold.
/// Why:
/// the owner asked the other text fields to keep the keyboard the same way as Search.
#[test]
fn number_stepper_keeps_keyboard_text_caret_and_selection_across_layout_changes() {
    let mut failures: Vec<String> = Vec::new();
    check_text_size_change(
        &mut failures,
        "text size narrowed",
        |app| return resize(app, NARROW_TALL.0, NARROW_TALL.1),
        |app| return resize(app, WIDE_TALL.0, WIDE_TALL.1),
    );
    check_text_size_change(
        &mut failures,
        "text size window becomes short",
        |app| return resize(app, SHORT.0, SHORT.1),
        |app| return resize(app, WIDE_TALL.0, WIDE_TALL.1),
    );
    check_text_size_change(
        &mut failures,
        "text size upright fold appears",
        |app| return apply_fold(app, &upright_fold(WIDE_TALL.1)),
        |app| return apply_fold(app, &FoldAnswer::NoFoldKnown),
    );
    check_memory_change(
        &mut failures,
        "memory narrowed",
        |app| return resize(app, NARROW_TALL.0, NARROW_TALL.1),
        |app| return resize(app, WIDE_TALL.0, WIDE_TALL.1),
    );
    check_memory_change(
        &mut failures,
        "memory window becomes short",
        |app| return resize(app, SHORT.0, SHORT.1),
        |app| return resize(app, WIDE_TALL.0, WIDE_TALL.1),
    );
    check_memory_change(
        &mut failures,
        "memory upright fold appears",
        |app| return apply_fold(app, &upright_fold(WIDE_TALL.1)),
        |app| return apply_fold(app, &FoldAnswer::NoFoldKnown),
    );
    assert!(
        failures.is_empty(),
        "the number stepper lost what the listener typed:\n{}",
        failures.join("\n")
    );
}
