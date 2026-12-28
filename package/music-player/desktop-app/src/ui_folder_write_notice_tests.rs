//! Window tests of the folder write Settings line (D147).
//!
//! What:
//! these tests build the real composed window,
//! open Settings and check that the one line appears only while set,
//! keeps a 48 by 48 Learn more target,
//! and hands the release-pinned help address to its callback.
//! Why:
//! the system notification carries the message now,
//! and Settings keeps the one line with the same link for as long as the folder cannot be written.

/// Imports the handle on one element of the built window.
use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
/// Imports the component handle and pointer event types.
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
};

/// Imports the window under test.
use crate::AppWindow;
/// Imports the helpers that build a window and settle layouts.
use crate::ui_test_support::{
    focus_label,
    focused_accessible,
    fresh_window_at,
    settle,
    tap,
};
/// Imports the decision type the tests turn into the Settings line.
use music_player::folder_write_failure::{
    FolderWriteFailureNotice,
    FolderWriteFailureSituation,
};
/// Imports the view builder and help address under test.
use music_player::folder_write_notice::{
    help_page_url,
    notice_view,
};

thread_local! {
    /// The addresses the Settings line asked this test thread's opener to open.
    static OPENED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What:
/// `MIN_TARGET_PX` is the 48 px minimum hit target the Learn more action keeps.
/// Why:
/// the design requires every action to be at least 48 by 48.
const MIN_TARGET_PX: f32 = 48.0;

/// What:
/// `Box` is an element's window position and size (x,
/// y,
/// width,
/// height).
/// Why:
/// the target-size test compares these four numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Box = [number, number, number, number];
/// ```
type Box = (f32, f32, f32, f32);

/// What:
/// `box_of` reads an element's box in window coordinates.
/// Why:
/// the target-size assertion is measured in the window frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boxOf(element: ElementHandle): Box { return [element.x, element.y, element.width, element.height]; }
/// ```
fn box_of(element: &ElementHandle) -> Box {
    // What:     `absolute_position()` gives the top-left corner and `size()` the width and height.
    // Why:      both come from the testing backend's laid-out element tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const position = element.absolutePosition; const size = element.size;
    // ```
    let position = element.absolute_position();
    let size = element.size();
    // Tail expression: the tuple of the four numbers.
    return (position.x, position.y, size.width, size.height);
}

/// What:
/// `element` finds the one visible element with the given qualified id.
/// Why:
/// a missing or duplicated element should fail by name instead of measuring nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function element(app: AppWindow, id: string): ElementHandle { const found = [...findByElementId(app, id)]; if (found.length !== 1) throw new Error(`${id}: ${found.length}`); return found[0]; }
/// ```
fn element(
    app: &AppWindow,
    id: &str,
) -> ElementHandle {
    // What:     `find_by_element_id` answers all matching elements; `collect` drains them into a vector.
    // Why:      the count is checked before the first one is used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = [...findByElementId(app, id)];
    // ```
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_element_id(app, id).collect();
    assert_eq!(
        found.len(),
        1,
        "exactly one element is {id}, found {}",
        found.len()
    );
    // What:     `remove(0)` takes the only element out of the vector. Tail expression.
    // Why:      the caller keeps the handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found.shift();
    // ```
    return found.remove(0);
}

/// What:
/// `click_center` presses and releases the left pointer button at an element's centre.
/// Why:
/// the Learn more action is clicked like a person uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clickCenter(app: AppWindow, target: ElementHandle): void { dispatch pointer down and up at its centre; settle(); }
/// ```
fn click_center(
    app: &AppWindow,
    target: &ElementHandle,
) {
    // What:     `absolute_position()` and `size()` give the centre point of the element.
    // Why:      a real pointer press at the centre triggers the TouchArea.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const p = target.absolutePosition; const s = target.size; const x = p.x + s.width / 2; const y = p.y + s.height / 2;
    // ```
    let position = target.absolute_position();
    let size = target.size();
    let x: f32 = position.x + size.width / 2.0;
    let y: f32 = position.y + size.height / 2.0;
    // What:     `PointerPressed` and `PointerReleased` deliver a complete left click at that point.
    // Why:      Slint activates the control on release inside its TouchArea.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // app.window().dispatchEvent({ kind: "PointerPressed", position: { x, y }, button: "Left" });
    // app.window().dispatchEvent({ kind: "PointerReleased", position: { x, y }, button: "Left" });
    // ```
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position: LogicalPosition::new(x, y),
        button: PointerEventButton::Left,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position: LogicalPosition::new(x, y),
        button: PointerEventButton::Left,
    });
    settle();
}

/// What:
/// `view_for` builds the Settings line and help address for one situation from the design's text.
/// Why:
/// the tests use real decided notices rather than a second copy of their words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function viewFor(situation: FolderWriteFailureSituation) { return noticeView({ situation, text: situation.text("") }); }
/// ```
fn view_for(
    situation: FolderWriteFailureSituation
) -> music_player::folder_write_notice::FolderWriteNoticeView {
    // What:     `situation.text("")` fills the design text with no system reason.
    // Why:      the tests show a real decided notice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notice = { situation, text: situation.text("") };
    // ```
    let notice: FolderWriteFailureNotice = FolderWriteFailureNotice {
        text: situation.text(""),
        situation,
    };
    // Tail expression: the view with title, body, prominence, help address and Settings line.
    return notice_view(&notice);
}

/// What:
/// `window_with_settings` builds the real window and wires the Settings line callbacks.
/// Why:
/// every Settings line test starts from the same composed window without a real library or session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowWithSettings(width: number, height: number): AppWindow { const [app] = freshWindowAt(width, height); uiFolderWriteNotice.wire(app); settle(); return app; }
/// ```
fn window_with_settings(
    width: f32,
    height: f32,
) -> AppWindow {
    // What:     `fresh_window_at` builds the window on the testing backend with a recording host.
    // Why:      the tests need the composed window without an engine or audio service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [app] = freshWindowAt(width, height);
    // ```
    let (app, _host): (
        AppWindow,
        std::rc::Rc<crate::ui_test_support::RecordingHost>,
    ) = fresh_window_at(width, height);
    // What:     `wire` registers the Settings line's Learn more callback on this window.
    // Why:      the tests click the real control and read the recorded help address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // uiFolderWriteNotice.wire(app);
    // ```
    // What:     The opener given here only writes the address into the thread's list, so no browser starts.
    // Why:      the tests read what Learn more asked to open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // uiFolderWriteNotice.wire(app, (url) => opened.push(url));
    // ```
    OPENED.with(|opened| return opened.borrow_mut().clear());
    crate::ui_folder_write_notice::wire(&app, |url: &str| {
        OPENED.with(|opened| return opened.borrow_mut().push(url.to_string()));
    });
    settle();
    return app;
}

/// What:
/// `show_line` puts a view's Settings line and help address into the window and opens Settings.
/// Why:
/// each Settings line test starts with the line set and Settings open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showLine(app: AppWindow, view: FolderWriteNoticeView): void { app.folderWriteNoticeSettingsLine = view.settingsLine; app.folderWriteNoticeHelpUrl = view.helpUrl; openSettings(app); settle(); }
/// ```
fn show_line(
    app: &AppWindow,
    view: &music_player::folder_write_notice::FolderWriteNoticeView,
) {
    // What:     Each setter copies an owned Rust string into a Slint `SharedString`.
    // Why:      Settings draws the line and hands the help address on Learn more.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // app.folderWriteNoticeSettingsLine = view.settingsLine; app.folderWriteNoticeHelpUrl = view.helpUrl;
    // ```
    app.set_folder_write_notice_settings_line(slint::SharedString::from(
        view.settings_line.as_str(),
    ));
    app.set_folder_write_notice_help_url(slint::SharedString::from(view.help_url.as_str()));
    // What:     `open_settings` switches the window to the Settings route.
    // Why:      the line lives inside the Settings page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openSettings(app);
    // ```
    crate::ui_settings::open_settings(app);
    settle();
}

/// What:
/// The Settings line appears only while a folder cannot be written and draws no in-window notice card.
/// Why:
/// D147 keeps the line in Settings and takes the two in-window placements out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// open settings with empty line: 0 lines; set line: 1 line; no notice card;
/// ```
#[test]
fn the_settings_line_draws_only_while_a_folder_cannot_be_written_and_no_notice_card_exists() {
    let view = view_for(FolderWriteFailureSituation::SharedFolder);
    let app = window_with_settings(443.0, 900.0);
    crate::ui_settings::open_settings(&app);
    settle();
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "FolderWriteNoticeSettingsLine").count(),
        0,
        "no line is drawn while the folder can be written"
    );
    show_line(&app, &view);
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "FolderWriteNoticeSettingsLine").count(),
        1,
        "the one Settings line is drawn while the folder cannot be written"
    );
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "FolderWriteNotice").count(),
        0,
        "no notice card is drawn inside the window"
    );
}

/// What:
/// The Settings Learn more action is at least 48 by 48.
/// Why:
/// the brief requires the minimum hit target on every action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert settings learn box >= 48
/// ```
#[test]
fn the_settings_line_learn_more_action_is_at_least_48_by_48() {
    let view = view_for(FolderWriteFailureSituation::SharedFolder);
    let app = window_with_settings(443.0, 900.0);
    show_line(&app, &view);
    let settings_learn: Box = box_of(&element(
        &app,
        "FolderWriteNoticeSettingsLine::line-learn-touch",
    ));
    assert!(
        settings_learn.2 >= MIN_TARGET_PX && settings_learn.3 >= MIN_TARGET_PX,
        "the Settings Learn more target is {} by {}, under {MIN_TARGET_PX}",
        settings_learn.2,
        settings_learn.3
    );
}

/// What:
/// Learn more hands the release help address to the opener and changes nothing on screen.
/// Why:
/// a link that opens nothing is the fault this guards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// click learnMore; assert opened === [helpPageUrl(APP_VERSION)];
/// ```
#[test]
fn the_settings_line_learn_more_opens_the_help_address() {
    let view = view_for(FolderWriteFailureSituation::SharedFolder);
    let app = window_with_settings(443.0, 900.0);
    show_line(&app, &view);
    let settings_learn: ElementHandle =
        element(&app, "FolderWriteNoticeSettingsLine::line-learn-touch");
    click_center(&app, &settings_learn);
    assert_eq!(
        OPENED.with(|opened| return opened.borrow().clone()),
        vec![help_page_url(env!("CARGO_PKG_VERSION"))],
        "the opener got the release-pinned help address once"
    );
    assert_eq!(
        ElementHandle::find_by_element_type_name(&app, "FolderWriteNoticeSettingsLine").count(),
        1,
        "Learn more leaves the Settings line in place"
    );
}

/// What:
/// The Settings Learn more stop tells a screen reader its button role and name while focused.
/// Why:
/// the keyboard can stop on Learn more,
/// and D197 requires the focused control itself to be spoken.
#[test]
fn the_settings_line_learn_more_is_named_when_focused() {
    let view = view_for(FolderWriteFailureSituation::SharedFolder);
    let (app, _host) = fresh_window_at(443.0, 900.0);
    show_line(&app, &view);
    for _ in 0..32 {
        tap(&app, "Tab");
        if focus_label(&app) == "settings-folder-write-learn-more" {
            break;
        }
    }
    assert_eq!(focus_label(&app), "settings-folder-write-learn-more");
    assert_eq!(
        focused_accessible(&app),
        (AccessibleRole::Button, Some("Learn more".to_owned()))
    );
}
