//! Window tests of the Memory for track levels setting (D144):
//! the Settings row and its Memory page,
//! the power-of-two steps,
//! the typed number and its clamp,
//! the reset to Automatic,
//! the spoken names,
//! the saves and a failed save,
//! and the layout at six digits,
//! at the narrowest window and at both text size ends.

use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
use music_player::memory_limit::{
    MEMORY_LABEL,
    automatic_megabytes,
    largest_megabytes,
};
use music_player::settings_layout::{
    SIDE_MARGIN,
    row_height,
};
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
    Model,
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
    only_under,
    settle,
    tap,
};
use crate::{
    AppWindow,
    ui_screen_view::Route,
};

/// What:
/// `WIDE_WIDTH` is a window that shows the Settings list and the Memory page side by side.
/// Why:
/// the wide form begins at the Settings breakpoint.
const WIDE_WIDTH: f32 = 900.0;

/// What:
/// `NARROW_WIDTH` is a window narrower than the Settings breakpoint.
/// Why:
/// the narrow form shows the Memory page by itself with a Back control.
const NARROW_WIDTH: f32 = 443.0;

/// What:
/// `NARROWEST_WIDTH` is the narrowest window the app allows.
/// Why:
/// the layout must hold at six digits at the narrowest window as well.
const NARROWEST_WIDTH: f32 = 360.0;

/// `STEPPER_WIDTH` is the memory page's stepper at the default text size:
/// two buttons of 48 px and the number cell of 104 px between them.
/// The cell holds six digits with their unit and 8 px on each side.
const STEPPER_WIDTH: f32 = 200.0;

/// What:
/// `WINDOW_HEIGHT` is the height of the test window.
/// Why:
/// every page fits in it without a vertical scroll hiding a target.
const WINDOW_HEIGHT: f32 = 900.0;

/// What:
/// `SIX_DIGIT_MB` is a whole-MB size with six digits.
/// Why:
/// the widest number the control must hold without moving.
const SIX_DIGIT_MB: usize = 500_000;

/// What:
/// `TARGET_SIZE` is the smallest side a hit area may have.
/// Why:
/// every button of the page must stay at least 48 by 48 px at every text size.
const TARGET_SIZE: f32 = 48.0;

thread_local! {
    /// What:
    /// `SAVED` holds the limits the window asked to save during a test.
    /// Why:
    /// the window saves through a callback the production run writes to a file,
    /// so the tests replace that callback and read every record instead.
    static SAVED: RefCell<Vec<Option<usize>>> = const { RefCell::new(Vec::new()) };
    /// What:
    /// `APPLIED` holds the limits the window handed to the cache actor during a test.
    /// Why:
    /// the tests check the actor receives the same limit the window shows.
    static APPLIED: RefCell<Vec<Option<usize>>> = const { RefCell::new(Vec::new()) };
    /// What:
    /// `FAIL_SAVES` makes the recording saver return an error while it is true.
    /// Why:
    /// a failed save must still leave the limit in force and log the error.
    static FAIL_SAVES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What:
/// `record_save` keeps one saved limit for the test to read and reports success or the injected failure.
/// Why:
/// `replace_saver` takes a function that would write the session file;
/// this one records its value instead.
fn record_save(chosen: Option<usize>) -> std::io::Result<()> {
    SAVED.with(|saved| return saved.borrow_mut().push(chosen));
    if FAIL_SAVES.with(std::cell::Cell::get) {
        return Err(std::io::Error::other(
            "the session file could not be written",
        ));
    }
    return Ok(());
}

/// What:
/// `saves` gives the limits saved since the last clear.
/// Why:
/// the tests assert how many saves an action made and what they held.
fn saves() -> Vec<Option<usize>> {
    return SAVED.with(|saved| return saved.borrow().clone());
}

/// What:
/// `applied` gives the limits handed to the cache actor since the last clear.
/// Why:
/// the tests assert the actor received the same limit.
fn applied() -> Vec<Option<usize>> {
    return APPLIED.with(|applied| return applied.borrow().clone());
}

/// What:
/// `clear_records` forgets the earlier saves and actor messages.
/// Why:
/// an action's own records are what each test checks.
fn clear_records() {
    SAVED.with(|saved| return saved.borrow_mut().clear());
    APPLIED.with(|applied| return applied.borrow_mut().clear());
}

/// What:
/// `window_at` builds a window at `width` with recording savers,
/// a recording actor applier and a library loaded.
/// Why:
/// every test starts from the same empty records and the same invented library.
fn window_at(width: f32) -> AppWindow {
    let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
    clear_records();
    crate::ui_memory::replace_saver(record_save);
    crate::ui_memory::set_applier(|chosen| {
        APPLIED.with(|applied| return applied.borrow_mut().push(chosen));
    });
    FAIL_SAVES.with(|flag| return flag.set(false));
    load_library(&app);
    return app;
}

/// What:
/// `window_with_host_at` gives the window and the host commands it sent.
/// Why:
/// a shortcut test asserts that typing fired no command on the host.
fn window_with_host_at(width: f32) -> (AppWindow, Rc<RecordingHost>) {
    let (app, host) = fresh_window_at(width, WINDOW_HEIGHT);
    clear_records();
    crate::ui_memory::replace_saver(record_save);
    crate::ui_memory::set_applier(|chosen| {
        APPLIED.with(|applied| return applied.borrow_mut().push(chosen));
    });
    FAIL_SAVES.with(|flag| return flag.set(false));
    load_library(&app);
    return (app, host);
}

/// What:
/// `settings_at` builds the window and opens Settings on it.
/// Why:
/// the row and its supporting line live in the Settings list.
fn settings_at(width: f32) -> AppWindow {
    let app = window_at(width);
    open_settings(&app);
    settle();
    return app;
}

/// What:
/// `page_at` opens Settings and then the Memory page.
/// Why:
/// most tests start on the page itself.
fn page_at(width: f32) -> AppWindow {
    let app = settings_at(width);
    labelled(&app, "Memory for track levels").invoke_accessible_default_action();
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
/// `limit` reads the chosen whole-MB limit in the screen state.
/// Why:
/// a test checks what the window keeps.
fn limit() -> Option<usize> {
    return read_state(|state| return state.memory_limit_mb);
}

/// What:
/// `shown` reads the whole MB the Memory page shows.
/// Why:
/// while Automatic holds the number shown is the automatic size.
fn shown(app: &AppWindow) -> i32 {
    return app.get_memory_value();
}

/// What:
/// `click_center` sends a press and release at the middle of `element`.
/// Why:
/// a click on a target is what a user does.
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
/// `type_text` sends `text` as input to the focused element.
/// Why:
/// typed digits arrive as text input on the testing backend.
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
/// `number_label` builds the accessible label of the memory number at `megabytes`.
/// Why:
/// the label carries the setting's name and the number in megabytes.
fn number_label(megabytes: usize) -> String {
    return format!("{MEMORY_LABEL}, {megabytes} megabytes");
}

/// What:
/// `number_of` gives the accessible element of the memory number.
/// Why:
/// focus and stepping tests start from that element.
fn number_of(
    app: &AppWindow,
    megabytes: usize,
) -> ElementHandle {
    return labelled(app, &number_label(megabytes));
}

/// What:
/// `show_limit` puts `chosen` into the state and projects without saving.
/// Why:
/// a layout test sets a value directly instead of stepping through a user's clicks.
fn show_limit(
    app: &AppWindow,
    chosen: Option<usize>,
) {
    update_state(|state| {
        state.memory_limit_mb = chosen;
    });
    project(app);
    advance(64);
}

/// What:
/// `next_power` gives the next larger power of two in MB that fits the device.
/// Why:
/// the step test asserts against the rule's own arithmetic.
fn next_power(value: usize) -> Option<usize> {
    return music_player::memory_limit::next_power_of_two_megabytes(value, largest_megabytes());
}

/// What:
/// `previous_power` gives the next smaller power of two in MB.
/// Why:
/// the step test asserts against the rule's own arithmetic.
fn previous_power(value: usize) -> Option<usize> {
    return music_player::memory_limit::previous_power_of_two_megabytes(value);
}

/// What:
/// `SharedBuffer` is a writer that appends every record to one shared byte list.
/// Why:
/// the window test checks that a failed save wrote a warning without touching stderr.
#[derive(Clone)]
struct SharedBuffer {
    /// Bytes written so far,
    /// shared with the test.
    bytes: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
}

/// Writes record bytes into the shared buffer.
impl std::io::Write for SharedBuffer {
    /// Appends the whole slice and reports its length.
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        self.bytes
            .lock()
            .expect("the capture buffer is readable")
            .extend_from_slice(bytes);
        return Ok(bytes.len());
    }

    /// Does nothing,
    /// because an in-memory buffer needs no flushing.
    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// Hands the subscriber one handle on the shared buffer per record.
impl<'writer> tracing_subscriber::fmt::MakeWriter<'writer> for SharedBuffer {
    /// The writer type,
    /// which is this same buffer handle.
    type Writer = SharedBuffer;

    /// Returns another handle on the shared buffer.
    fn make_writer(&'writer self) -> Self::Writer {
        return self.clone();
    }
}

/// What:
/// `capture_log` runs `emit` under a scoped subscriber writing the application's records into a buffer.
/// Why:
/// the failed-save test checks the warning text without installing a global subscriber.
fn capture_log(emit: impl FnOnce()) -> String {
    let bytes: std::sync::Arc<std::sync::Mutex<Vec<u8>>> = std::sync::Arc::default();
    let sink = SharedBuffer {
        bytes: std::sync::Arc::clone(&bytes),
    };
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(music_player::logging::filter(None))
        .with_ansi(false)
        .with_writer(sink)
        .finish();
    let guard = tracing::subscriber::set_default(subscriber);
    emit();
    drop(guard);
    return String::from_utf8_lossy(&bytes.lock().expect("the capture buffer is readable"))
        .into_owned();
}

//region
/// The Memory row shows Automatic's supporting line at a fresh start.
#[test]
fn the_memory_row_shows_automatic_and_its_automatic_size() {
    let app = settings_at(NARROW_WIDTH);
    let automatic = automatic_megabytes();
    let expected = format!("Automatic, up to {automatic} MB on this device");
    assert_eq!(app.get_memory_summary(), expected);
    assert_eq!(limit(), None);
    assert_eq!(shown(&app) as usize, automatic);
    let row = labelled(&app, "Memory for track levels");
    assert_eq!(
        row.accessible_description().as_deref(),
        Some(expected.as_str())
    );
}

/// The Memory row opens its own page in both forms,
/// marks the row selected wide,
/// and Back returns.
#[test]
fn the_memory_row_opens_its_page_in_both_forms() {
    let wide = page_at(WIDE_WIDTH);
    assert_eq!(read_state(|state| return state.route), Route::Memory);
    assert!(
        has_type(&wide, "SettingsPage"),
        "the wide form keeps the list mounted"
    );
    assert!(
        has_type(&wide, "MemoryPage"),
        "the page fills the right pane"
    );
    let page = ElementHandle::find_by_element_type_name(&wide, "MemoryPage")
        .next()
        .expect("the Memory page");
    let page_box = box_of(&page);
    assert!(
        page_box.0 >= WIDE_WIDTH * 0.36 - 1.0,
        "the page starts in the right pane: {page_box:?}"
    );
    assert!(
        page.query_descendants()
            .match_id("SettingsPageHeader::back-touch")
            .find_all()
            .is_empty(),
        "the wide Memory page has no Back control"
    );
    assert_eq!(
        wide.get_settings_selected(),
        0,
        "the selected template stays selected"
    );

    let narrow = page_at(NARROW_WIDTH);
    assert_eq!(read_state(|state| return state.route), Route::Memory);
    assert!(has_type(&narrow, "MemoryPage"));
    assert!(
        !has_type(&narrow, "SettingsPage"),
        "the narrow form shows the page alone"
    );
    let narrow_page = ElementHandle::find_by_element_type_name(&narrow, "MemoryPage")
        .next()
        .expect("the Memory page");
    let narrow_page_box = box_of(&narrow_page);
    assert_eq!(narrow_page_box.0, 0.0);
    assert!(narrow_page_box.2 <= NARROW_WIDTH + 0.5);
    assert_eq!(
        ElementHandle::find_by_element_id(&narrow, "SettingsPageHeader::back-touch").count(),
        1,
        "the narrow form has a Back control"
    );
}

/// The keyboard opens the page on its number and leaves it with Escape or Back.
#[test]
fn the_keyboard_opens_and_leaves_the_memory_page() {
    let app = page_at(NARROW_WIDTH);
    assert_eq!(
        focus_label(&app),
        "memory-number",
        "the number takes the keyboard when the page opens"
    );
    let used = app.invoke_key_pressed("\u{1b}".into(), false, false, false, false, false, false);
    settle();
    assert!(used, "Escape was used on the Memory page");
    assert_eq!(
        read_state(|state| return state.route),
        Route::Settings,
        "Escape returned to the Settings list in the narrow form"
    );
    assert!(
        app.get_settings_start_on_memory(),
        "the list asks for the Memory row to hold the keyboard"
    );
    let wide = page_at(WIDE_WIDTH);
    let wide_used =
        wide.invoke_key_pressed("\u{1b}".into(), false, false, false, false, false, false);
    settle();
    assert!(wide_used);
    assert_eq!(
        read_state(|state| return state.route),
        Route::Player,
        "Escape closes Settings in the wide form, as the Text size page does"
    );
}

/// Minus and plus step to the next smaller and larger power of two in MB and save each change.
#[test]
fn minus_and_plus_step_between_powers_of_two_and_save() {
    let app = page_at(NARROW_WIDTH);
    let automatic = automatic_megabytes();
    let up = next_power(automatic).expect("the test machine can step above the automatic size");
    let down = previous_power(automatic);
    let minus = labelled(
        &app,
        &format!(
            "{}",
            music_player::memory_limit::decrease_description(automatic)
        ),
    );
    click_center(&app, &minus);
    settle();
    if let Some(down_megabytes) = down {
        assert_eq!(
            limit(),
            Some(down_megabytes),
            "minus chose the smaller power of two"
        );
        assert_eq!(shown(&app) as usize, down_megabytes);
        assert_eq!(
            app.get_memory_summary(),
            format!("Up to {down_megabytes} MB")
        );
        assert_eq!(saves(), vec![Some(down_megabytes)]);
        assert_eq!(applied(), vec![Some(down_megabytes)]);
    }
    let plus = labelled(
        &app,
        &format!(
            "{}",
            music_player::memory_limit::increase_description(automatic, largest_megabytes())
        ),
    );
    click_center(&app, &plus);
    settle();
    assert_eq!(limit(), Some(up), "plus chose the larger power of two");
    assert_eq!(shown(&app) as usize, up);
    assert_eq!(app.get_memory_summary(), format!("Up to {up} MB"));
    assert_eq!(saves().last(), Some(&Some(up)));
    assert_eq!(applied().last(), Some(&Some(up)));
    // A click on the same button again steps to the next larger power of two.
    let next = next_power(up).expect("the test machine can step once more");
    let plus_again = labelled(
        &app,
        &music_player::memory_limit::increase_description(up, largest_megabytes()),
    );
    click_center(&app, &plus_again);
    settle();
    assert_eq!(limit(), Some(next));
}

/// The typed number applies on Enter and on leaving,
/// clamps outside the range and an empty field keeps the old value.
#[test]
fn the_typed_number_applies_clamps_and_keeps_the_old_value_when_empty() {
    let app = page_at(NARROW_WIDTH);
    let automatic = automatic_megabytes();
    let automatic_target = number_of(&app, automatic);
    click_center(&app, &automatic_target);
    settle();
    assert_eq!(focus_label(&app), "memory-field", "a click starts typing");
    type_text(&app, "200");
    tap(&app, "Enter");
    settle();
    assert_eq!(limit(), Some(200));
    assert_eq!(shown(&app), 200);
    assert_eq!(saves().last(), Some(&Some(200)));
    // Typing past the device's memory becomes the largest allowed size on leaving the field.
    let target_after_200 = number_of(&app, 200);
    click_center(&app, &target_after_200);
    settle();
    type_text(&app, "999999999");
    tap(&app, "Escape");
    settle();
    assert_eq!(limit(), Some(200), "Escape restored the old number");
    let target_for_clamp = number_of(&app, 200);
    click_center(&app, &target_for_clamp);
    settle();
    type_text(&app, "999999999");
    tap(&app, "Tab");
    settle();
    let largest = largest_megabytes();
    assert_eq!(
        limit(),
        Some(largest),
        "an oversized number becomes the device's memory"
    );
    // Zero becomes the smallest allowed size.
    let target_at_largest = number_of(&app, largest);
    click_center(&app, &target_at_largest);
    settle();
    type_text(&app, "0");
    tap(&app, "Enter");
    settle();
    assert_eq!(limit(), Some(1));
    // An empty field keeps the old value and saves nothing.
    let before = saves().len();
    let target_at_one = number_of(&app, 1);
    click_center(&app, &target_at_one);
    settle();
    tap(&app, "Backspace");
    tap(&app, "Backspace");
    tap(&app, "Enter");
    settle();
    assert_eq!(limit(), Some(1));
    assert_eq!(saves().len(), before, "an empty field saves nothing");
}

/// The reset is active only when a size was chosen,
/// restores Automatic and saves it.
#[test]
fn the_reset_returns_to_automatic_only_when_a_size_was_chosen() {
    let app = page_at(NARROW_WIDTH);
    let reset = labelled(&app, "Reset to Automatic");
    assert_eq!(
        reset.accessible_enabled(),
        Some(false),
        "the reset is disabled at Automatic"
    );
    let before = saves().len();
    reset.invoke_accessible_default_action();
    settle();
    assert_eq!(limit(), None);
    assert_eq!(saves().len(), before, "the disabled reset saves nothing");
    show_limit(&app, Some(64));
    let chosen_reset = labelled(&app, "Reset to Automatic");
    assert_eq!(chosen_reset.accessible_enabled(), Some(true));
    chosen_reset.invoke_accessible_default_action();
    settle();
    assert_eq!(limit(), None, "the reset put the limit back to Automatic");
    assert_eq!(shown(&app) as usize, automatic_megabytes());
    assert_eq!(saves().last(), Some(&None));
    assert_eq!(applied().last(), Some(&None));
}

/// The number speaks its name,
/// value and unit,
/// each button the size it leads to,
/// and the reset what it does.
#[test]
fn the_spoken_names_match_the_shown_size_and_the_actions() {
    let app = page_at(NARROW_WIDTH);
    let automatic = automatic_megabytes();
    let number = number_of(&app, automatic);
    assert_eq!(number.accessible_role(), Some(AccessibleRole::Spinbox));
    assert_eq!(
        number.accessible_value().as_deref(),
        Some(format!("{automatic} megabytes").as_str())
    );
    let minus = labelled(
        &app,
        &music_player::memory_limit::decrease_description(automatic),
    );
    assert_eq!(minus.accessible_role(), Some(AccessibleRole::Button));
    let plus = labelled(
        &app,
        &music_player::memory_limit::increase_description(automatic, largest_megabytes()),
    );
    assert_eq!(plus.accessible_role(), Some(AccessibleRole::Button));
    let reset = labelled(&app, "Reset to Automatic");
    assert_eq!(
        reset.accessible_description().as_deref(),
        Some("Automatic is already in use")
    );
    show_limit(&app, Some(64));
    let chosen_reset = labelled(&app, "Reset to Automatic");
    let expected_reset = format!("Use the automatic limit, up to {automatic} MB on this device");
    assert_eq!(
        chosen_reset.accessible_description().as_deref(),
        Some(expected_reset.as_str())
    );
}

/// A failed save leaves the limit in force,
/// still reaches the actor and logs the error.
#[test]
fn a_failed_save_keeps_the_limit_in_force_and_logs_the_error() {
    let app = page_at(NARROW_WIDTH);
    FAIL_SAVES.with(|flag| return flag.set(true));
    let automatic = automatic_megabytes();
    let up = next_power(automatic).expect("the test machine can step up");
    let records = capture_log(|| {
        let plus = labelled(
            &app,
            &music_player::memory_limit::increase_description(automatic, largest_megabytes()),
        );
        click_center(&app, &plus);
        settle();
    });
    assert_eq!(
        limit(),
        Some(up),
        "the limit stays in force after a failed save"
    );
    assert_eq!(shown(&app) as usize, up);
    assert_eq!(
        applied(),
        vec![Some(up)],
        "the actor still received the limit"
    );
    assert!(
        records.contains("failed to save the memory limit setting"),
        "the failed save is logged: {records}"
    );
}

/// Another Settings row chosen from the wide list leaves the Memory page for that row's editor.
#[test]
fn selecting_another_row_leaves_the_memory_page_for_its_editor() {
    let app = page_at(WIDE_WIDTH);
    let row = elements(&app, "SettingsPage::row-touch")[1].clone();
    click_center(&app, &row);
    settle();
    assert_eq!(read_state(|state| return state.route), Route::Settings);
    assert!(has_type(&app, "TemplateEditor"));
    assert!(!has_type(&app, "MemoryPage"));
    assert_eq!(
        app.get_memory_summary(),
        format!(
            "Automatic, up to {} MB on this device",
            automatic_megabytes()
        ),
        "leaving the page keeps the setting in the list"
    );
}

/// The stepper and reset keep their target sizes,
/// the fixed stepper width and the row geometry.
#[test]
fn the_memory_controls_keep_their_targets_and_fixed_geometry() {
    let app = page_at(NARROW_WIDTH);
    let stepper = ElementHandle::find_by_element_type_name(&app, "NumberStepper")
        .next()
        .expect("the page has one stepper");
    let (x, _y, width, height) = box_of(&stepper);
    assert!(x >= 0.0);
    assert_eq!(width, STEPPER_WIDTH, "two buttons and the number cell");
    assert_eq!(height, 48.0);
    let reset = labelled(&app, "Reset to Automatic");
    let (_rx, _ry, _rw, reset_height) = box_of(&reset);
    assert!(
        reset_height >= 48.0,
        "the reset target is at least 48 px tall"
    );
    let stepper_width = width;
    show_limit(&app, Some(SIX_DIGIT_MB));
    let stepper_six_digits = ElementHandle::find_by_element_type_name(&app, "NumberStepper")
        .next()
        .expect("the page has one stepper");
    assert_eq!(
        box_of(&stepper_six_digits).2,
        stepper_width,
        "six digits do not move the stepper"
    );
    show_limit(&app, Some(1));
    let stepper_one_digit = ElementHandle::find_by_element_type_name(&app, "NumberStepper")
        .next()
        .expect("the page has one stepper");
    assert_eq!(
        box_of(&stepper_one_digit).2,
        stepper_width,
        "one digit does not move the stepper"
    );
}

/// Six digits fit at the narrowest window and at both text size ends without cutting or overlapping.
#[test]
fn six_digits_fit_at_the_narrowest_window_and_both_text_size_ends() {
    for px in [10_u16, 32_u16] {
        for width in [NARROWEST_WIDTH, WIDE_WIDTH] {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            clear_records();
            crate::ui_memory::replace_saver(record_save);
            crate::ui_memory::set_applier(|chosen| {
                APPLIED.with(|applied| return applied.borrow_mut().push(chosen));
            });
            load_library(&app);
            open_settings(&app);
            settle();
            update_state(|state| {
                state.text_sizes = music_player::text_size::TextSizes::default()
                    .with(music_player::text_size::TextElement::PaneTitle, px)
                    .with(music_player::text_size::TextElement::GroupHeading, px)
                    .with(music_player::text_size::TextElement::FolderName, px)
                    .with(music_player::text_size::TextElement::TrackTitle, px);
                state.memory_limit_mb = Some(SIX_DIGIT_MB);
            });
            project(&app);
            advance(64);
            labelled(&app, "Memory for track levels").invoke_accessible_default_action();
            settle();
            advance(160);
            let page = ElementHandle::find_by_element_type_name(&app, "MemoryPage")
                .next()
                .expect("the Memory page is mounted");
            let page_box = box_of(&page);
            assert!(
                page_box.2 <= width + 0.5,
                "the page stays inside {width} px"
            );
            let row = ElementHandle::find_by_element_type_name(&app, "MemoryRow")
                .next()
                .expect("the memory row");
            let label = elements(&app, "MemoryRow::label-line")
                .into_iter()
                .next()
                .expect("the memory row label");
            let controls = elements(&app, "MemoryRow::controls")
                .into_iter()
                .next()
                .expect("the memory row controls");
            let (rx, ry, rw, rh) = box_of(&row);
            let (lx, ly, lw, lh) = box_of(&label);
            let (cx, cy, cw, ch) = box_of(&controls);
            assert!(
                rx >= page_box.0 && rx + rw <= page_box.0 + page_box.2 + 0.5,
                "row inside the page at {px} px"
            );
            assert!(
                lx >= rx && lx + lw <= rx + rw + 0.5,
                "label inside its row at {px} px"
            );
            assert!(
                ly >= ry && ly + lh <= ry + rh + 0.5,
                "label inside the row height at {px} px"
            );
            assert!(
                cx >= rx && cx + cw <= rx + rw + 0.5,
                "controls inside the row at {px} px"
            );
            assert!(
                cy >= ry && cy + ch <= ry + rh + 0.5,
                "controls inside the row height at {px} px"
            );
            assert!(
                ly + lh <= cy + 0.01 || lx + lw <= cx + 0.01,
                "label meets its controls at {px} px in {width} px"
            );
            assert_eq!(
                box_of(&controls).2,
                STEPPER_WIDTH,
                "the six-digit stepper keeps its fixed width"
            );
            let reset = labelled(&app, "Reset to Automatic");
            let (rsx, rsy, rsw, rsh) = box_of(&reset);
            assert!(
                rsx >= page_box.0 && rsx + rsw <= page_box.0 + page_box.2 + 0.5,
                "reset stays inside the page at {px} px"
            );
            assert!(
                rsy + rsh <= page_box.1 + page_box.3 + 0.5,
                "reset stays inside the page height at {px} px"
            );
        }
    }
}

/// The Settings row keeps the Settings geometry at both text size ends.
#[test]
fn the_settings_memory_row_keeps_the_row_geometry() {
    let app = settings_at(NARROW_WIDTH);
    let row = elements(&app, "SettingsPage::memory-row")
        .into_iter()
        .next()
        .expect("the Memory row in the Settings list");
    let (_x, y, w, h) = box_of(&row);
    assert_eq!(
        h,
        row_height(1.0),
        "the row keeps the 72 px height at {y} and width {w}"
    );
    let icon = only_under(
        &app,
        "SettingsPage::memory-row",
        "SettingsListRow::row-icon",
    );
    let (ix, _iy, _iw, ih) = box_of(&icon);
    assert_eq!(
        ix,
        SIDE_MARGIN + 16.0,
        "the icon circle sits at x = 32 px from the window edge"
    );
    assert_eq!(ih, 40.0, "the icon circle is 40 px across");
}

/// Typing a number fires no engine command.
#[test]
fn typing_a_memory_limit_sends_no_engine_command() {
    let (app, host) = window_with_host_at(NARROW_WIDTH);
    open_settings(&app);
    settle();
    labelled(&app, "Memory for track levels").invoke_accessible_default_action();
    settle();
    advance(160);
    host.clear();
    let automatic = automatic_megabytes();
    let target = number_of(&app, automatic);
    click_center(&app, &target);
    settle();
    type_text(&app, "128");
    tap(&app, "Enter");
    settle();
    assert_eq!(limit(), Some(128));
    assert!(
        host.sent_texts().is_empty(),
        "no engine command: {:?}",
        host.sent_texts()
    );
}

//region Page faults

/// Reset to Automatic pressed while a number is being typed holds after leaving the field or pressing Enter.
/// Why:
/// an open field used to keep the old draft and apply it later,
/// undoing the reset.
#[test]
fn reset_to_automatic_while_typing_holds_after_the_field_is_left() {
    let app = page_at(WIDE_WIDTH);
    show_limit(&app, Some(64));
    click_center(&app, &number_of(&app, 64));
    settle();
    assert_eq!(focus_label(&app), "memory-field");
    type_text(&app, "200");
    labelled(&app, "Reset to Automatic").invoke_accessible_default_action();
    settle();
    assert_eq!(limit(), None, "the reset put the limit back to Automatic");
    tap(&app, "Tab");
    settle();
    assert_eq!(
        limit(),
        None,
        "leaving the field after the reset keeps the reset"
    );
    show_limit(&app, Some(64));
    click_center(&app, &number_of(&app, 64));
    settle();
    type_text(&app, "200");
    labelled(&app, "Reset to Automatic").invoke_accessible_default_action();
    settle();
    tap(&app, "Enter");
    settle();
    assert_eq!(limit(), None, "Enter after the reset keeps the reset");
}

/// The Memory Back arrow while typing applies the number and Escape leaves the page next time.
/// Why:
/// Back used to drop the typed number and leave number editing set,
/// so the next Escape did nothing.
#[test]
fn the_back_arrow_while_typing_applies_the_number_and_escape_works_next_time() {
    let app = page_at(NARROW_WIDTH);
    let automatic = automatic_megabytes();
    click_center(&app, &number_of(&app, automatic));
    settle();
    assert_eq!(focus_label(&app), "memory-field");
    type_text(&app, "200");
    click_center(&app, &labelled(&app, "Back"));
    settle();
    assert_eq!(read_state(|state| return state.route), Route::Settings);
    assert_eq!(limit(), Some(200), "Back applied what was typed");
    assert!(
        !app.get_number_editing(),
        "leaving the page cleared number editing"
    );
    tap(&app, "Enter");
    settle();
    advance(160);
    assert_eq!(read_state(|state| return state.route), Route::Memory);
    tap(&app, "Escape");
    settle();
    assert_eq!(
        read_state(|state| return state.route),
        Route::Settings,
        "Escape left the Memory page on its first press"
    );
}

/// In a wide window the three pages switch between each other by click,
/// Enter and Space.
/// Why:
/// each open function used to return unless the route was Settings.
#[test]
fn the_three_pages_switch_between_each_other_in_a_wide_window() {
    let app = page_at(WIDE_WIDTH);
    assert_eq!(read_state(|state| return state.route), Route::Memory);
    let automatic = automatic_megabytes();
    click_center(&app, &number_of(&app, automatic));
    settle();
    type_text(&app, "200");
    click_center(&app, &labelled(&app, "Text size"));
    settle();
    assert_eq!(read_state(|state| return state.route), Route::TextSize);
    assert!(
        has_type(&app, "TextSizePage"),
        "the Text size page is shown"
    );
    assert!(!has_type(&app, "MemoryPage"), "the Memory page is gone");
    assert_eq!(
        limit(),
        Some(200),
        "leaving the Memory page applied the typed limit"
    );
    assert!(
        !app.get_number_editing(),
        "leaving the Memory page cleared number editing"
    );
    assert!(
        labelled(&app, "Text size")
            .accessible_description()
            .unwrap_or_default()
            .starts_with("Current page"),
        "the Text size row says it is the open page"
    );
    assert_eq!(
        focus_label(&app),
        "settings-list",
        "the keyboard is on the list"
    );
    // Down passes the Memory and Permissions rows to Licenses.
    tap(&app, "Down");
    tap(&app, "Down");
    tap(&app, "Down");
    tap(&app, "Enter");
    settle();
    assert_eq!(read_state(|state| return state.route), Route::Licenses);
    assert!(has_type(&app, "LicensesPage"));
    assert!(
        app.get_licenses_blocks().row_count() > 0,
        "the notice text is loaded"
    );
    assert!(
        labelled(&app, "Licenses")
            .accessible_description()
            .unwrap_or_default()
            .starts_with("Current page"),
        "the Licenses row says it is the open page"
    );
    labelled(&app, "Text size").invoke_accessible_default_action();
    settle();
    assert_eq!(
        read_state(|state| return state.route),
        Route::TextSize,
        "the Text size row opened its page"
    );
    assert_eq!(
        app.get_licenses_blocks().row_count(),
        0,
        "leaving Licenses released the notice text"
    );
    labelled(&app, "Memory for track levels").invoke_accessible_default_action();
    settle();
    assert_eq!(read_state(|state| return state.route), Route::Memory);
    assert!(has_type(&app, "MemoryPage"));
    assert!(
        labelled(&app, "Memory for track levels")
            .accessible_description()
            .unwrap_or_default()
            .starts_with("Current page")
    );
    labelled(&app, "Licenses").invoke_accessible_default_action();
    settle();
    assert_eq!(read_state(|state| return state.route), Route::Licenses);
    assert!(has_type(&app, "LicensesPage"));
}

/// A page opened narrow can switch rows after the window widens,
/// and its Back works after it narrows again.
/// Why:
/// the widths change whether the Settings list is mounted beside a page.
#[test]
fn a_page_switched_after_widening_keeps_its_way_back_when_narrowed() {
    let app = page_at(NARROW_WIDTH);
    app.window().set_size(slint::PhysicalSize::new(
        WIDE_WIDTH as u32,
        WINDOW_HEIGHT as u32,
    ));
    settle();
    settle();
    assert!(
        has_type(&app, "SettingsPage"),
        "the list is mounted beside the page"
    );
    labelled(&app, "Text size").invoke_accessible_default_action();
    settle();
    assert_eq!(read_state(|state| return state.route), Route::TextSize);
    assert!(has_type(&app, "TextSizePage"));
    app.window().set_size(slint::PhysicalSize::new(
        NARROW_WIDTH as u32,
        WINDOW_HEIGHT as u32,
    ));
    settle();
    settle();
    assert!(!has_type(&app, "SettingsPage"));
    click_center(&app, &labelled(&app, "Back"));
    settle();
    assert_eq!(read_state(|state| return state.route), Route::Settings);
    tap(&app, "Enter");
    settle();
    assert_eq!(
        read_state(|state| return state.route),
        Route::TextSize,
        "the Text size row holds the keyboard"
    );
}

//region Layout, fold and text size

/// Opens the Memory page at `width` and `height` with the system text scale at `scale`.
fn memory_page_at(
    width: f32,
    height: f32,
    scale: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, height);
    clear_records();
    crate::ui_memory::replace_saver(record_save);
    crate::ui_memory::set_applier(|chosen| {
        APPLIED.with(|applied| return applied.borrow_mut().push(chosen));
    });
    load_library(&app);
    open_settings(&app);
    settle();
    app.invoke_settings_open_memory();
    crate::ui_text_scale::set_text_scale(&app, scale);
    settle();
    advance(200);
    return app;
}

/// Gives every visible text of the Memory page as `(x, y, width, height)` in window pixels.
fn memory_page_text_boxes(app: &AppWindow) -> Vec<(f32, f32, f32, f32)> {
    let page = ElementHandle::find_by_element_type_name(app, "MemoryPage")
        .next()
        .expect("the Memory page");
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

/// A lying fold across each row of the Memory page moves that row's text below its band at every width and text
/// size,
/// leaving no text of the page on the band.
#[test]
fn a_lying_fold_moves_each_memory_row_off_its_band_at_every_width_and_text_size() {
    const TALL_WINDOW_HEIGHT: f32 = 1200.0;
    const LYING_FOLD_HEIGHT: f32 = 40.0;
    for width in [NARROW_WIDTH, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            for row in 0..2 {
                let app = memory_page_at(width, TALL_WINDOW_HEIGHT, scale);
                let before = memory_page_text_boxes(&app);
                let row_box = if row == 0 {
                    let label = ElementHandle::find_by_element_id(&app, "MemoryRow::label-line")
                        .next()
                        .expect("the memory row label");
                    let position = label.absolute_position();
                    let size = label.size();
                    (position.x, position.y, size.width, size.height)
                } else {
                    let reset = labelled(&app, "Reset to Automatic");
                    let position = reset.absolute_position();
                    let size = reset.size();
                    (position.x, position.y, size.width, size.height)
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
                let after = memory_page_text_boxes(&app);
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

/// The reset line wraps instead of being cut on one line at 200 percent text.
#[test]
fn the_reset_line_wraps_inside_its_row_at_200_percent() {
    let app = memory_page_at(NARROW_WIDTH, 1200.0, 2.0);
    // A chosen size gives the reset row its long line: Use the automatic limit, up to N MB on this device.
    show_limit(&app, Some(64));
    settle();
    advance(200);
    let reset = labelled(&app, "Reset to Automatic");
    let position = reset.absolute_position();
    let size = reset.size();
    let top = position.y;
    let bottom = top + size.height;
    let mut texts: Vec<(f32, f32, f32, f32)> = memory_page_text_boxes(&app)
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

/// The Memory page rows grow with the system text size at every width.
#[test]
fn the_memory_rows_grow_with_the_text_at_every_width() {
    for width in [NARROW_WIDTH, 850.0, 1100.0] {
        let small = memory_page_at(width, 1200.0, 1.0);
        let large = memory_page_at(width, 1200.0, 2.0);
        let reset_small = box_of(&labelled(&small, "Reset to Automatic")).3;
        let reset_large = box_of(&labelled(&large, "Reset to Automatic")).3;
        assert!(
            reset_large > reset_small + 1.0,
            "at {width} px the reset row is {reset_small} px at 100 percent and {reset_large} px at 200 percent"
        );
        let small_texts = memory_page_text_boxes(&small);
        let large_texts = memory_page_text_boxes(&large);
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
        if width < 600.0 {
            let memory_small = ElementHandle::find_by_element_type_name(&small, "MemoryRow")
                .next()
                .expect("the memory row")
                .size()
                .height;
            let memory_large = ElementHandle::find_by_element_type_name(&large, "MemoryRow")
                .next()
                .expect("the memory row")
                .size()
                .height;
            assert!(
                memory_large > memory_small + 1.0,
                "at {width} px the memory row is {memory_small} px at 100 percent and {memory_large} px at 200 percent"
            );
        }
    }
}

/// Every button of the Memory page is at least 48 by 48 px at both text sizes and every width.
#[test]
fn every_button_of_the_memory_page_is_at_least_48_by_48() {
    for width in [NARROW_WIDTH, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = memory_page_at(width, 1200.0, scale);
            for id in [
                "NumberStepper::number-stop",
                "MemoryPage::reset-stop",
                "MemoryPage::reset-touch",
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
                2,
                "the page has two step buttons at {width} px and {scale} scale"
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
            if width < 600.0 {
                for id in [
                    "SettingsPageHeader::back-touch",
                    "SettingsPageHeader::back-stop",
                ] {
                    let found: Vec<ElementHandle> =
                        ElementHandle::find_by_element_id(&app, id).collect();
                    assert!(!found.is_empty(), "the narrow page has {id} at {width} px");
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
            } else {
                let page = ElementHandle::find_by_element_type_name(&app, "MemoryPage")
                    .next()
                    .expect("the Memory page is mounted");
                assert!(
                    page.query_descendants()
                        .match_id("SettingsPageHeader::back-touch")
                        .find_all()
                        .is_empty(),
                    "the wide page has no Back control at {width} px and {scale} scale"
                );
            }
        }
    }
}

/// The keyboard reaches each control of the Memory page in the same order at every width and text size.
#[test]
fn the_keyboard_reaches_each_control_in_the_same_order() {
    for width in [NARROW_WIDTH, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = memory_page_at(width, 1200.0, scale);
            assert_eq!(
                focus_label(&app),
                "memory-number",
                "at {width} px and {scale} scale the number takes the keyboard"
            );
            let mut order: Vec<String> = vec![focus_label(&app)];
            let page_controls = [
                "memory-back",
                "memory-number",
                "memory-minus",
                "memory-plus",
                "memory-field",
                "reset-memory",
            ];
            for _ in 0..20 {
                tap(&app, "Tab");
                settle();
                advance(160);
                let label = focus_label(&app);
                if !page_controls.contains(&label.as_str()) {
                    continue;
                }
                if order.contains(&label) {
                    break;
                }
                order.push(label);
            }
            let expected: Vec<&str> = if width < 600.0 {
                vec![
                    "memory-number",
                    "memory-plus",
                    "reset-memory",
                    "memory-back",
                    "memory-minus",
                    "memory-field",
                ]
            } else {
                vec![
                    "memory-number",
                    "memory-plus",
                    "reset-memory",
                    "memory-minus",
                    "memory-field",
                ]
            };
            assert_eq!(order, expected, "at {width} px and {scale} scale");
        }
    }
}

/// A screen reader hears the same Memory page at every width and text size:
/// its title,
/// Back where it has one,
/// and the stepper and reset controls with their words and values.
#[test]
fn a_screen_reader_hears_the_same_at_every_width_and_text_size() {
    for width in [NARROW_WIDTH, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let app = memory_page_at(width, 1200.0, scale);
            let page = ElementHandle::find_by_element_type_name(&app, "MemoryPage")
                .next()
                .expect("the Memory page");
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
            let automatic = automatic_megabytes();
            let mut expected: Vec<String> = vec![
                music_player::memory_limit::decrease_description(automatic),
                music_player::memory_limit::increase_description(automatic, largest_megabytes()),
                "Memory for track levels".to_owned(),
                number_label(automatic),
                "Reset to Automatic".to_owned(),
            ];
            if width < 600.0 {
                expected.push("Back".to_owned());
            }
            expected.sort();
            expected.dedup();
            assert_eq!(labels, expected, "at {width} px and {scale} scale");
            let number = number_of(&app, automatic);
            assert_eq!(
                number.accessible_value().as_deref(),
                Some(format!("{automatic} megabytes").as_str()),
                "at {width} px and {scale} scale"
            );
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

/// An upright fold beside the wide Memory page keeps its title,
/// row text and stepper clear of the fold at both text sizes.
#[test]
fn an_upright_fold_keeps_the_wide_memory_page_clear_of_its_band() {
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
            app.invoke_settings_open_memory();
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            let page = ElementHandle::find_by_element_type_name(&app, "MemoryPage")
                .next()
                .expect("the Memory page");
            assert_eq!(
                page.absolute_position().x,
                split_x,
                "at {width} px and {scale} scale the page starts at the fold"
            );
            for (x, y, text_width, text_height) in memory_page_text_boxes(&app) {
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

/// In the wide form the Memory page's row label and reset title start at its heading's edge at both text sizes.
#[test]
fn the_wide_memory_page_starts_on_the_heading_edge() {
    for scale in [1.0_f32, 2.0_f32] {
        let app = memory_page_at(WIDE_WIDTH, WINDOW_HEIGHT, scale);
        let page = ElementHandle::find_by_element_type_name(&app, "MemoryPage")
            .next()
            .expect("the Memory page");
        let heading = page
            .query_descendants()
            .match_inherits("HeadingText")
            .find_all()
            .into_iter()
            .next()
            .expect("the page title");
        let label = ElementHandle::find_by_element_id(&app, "MemoryRow::label-line")
            .next()
            .expect("the row label");
        let reset = ElementHandle::find_by_element_id(&app, "MemoryPage::reset-title")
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
