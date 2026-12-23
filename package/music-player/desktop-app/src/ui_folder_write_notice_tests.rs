//! Window tests of the folder write failure notice and its Settings line.
//!
//! What:
//! these tests build the real composed window,
//! show a decided notice in its two placements,
//! and read the boxes,
//! the pixels' structure and the callbacks the window exposes.
//! Why:
//! the notice must keep the whole text readable,
//! keep every action at least 48 by 48,
//! leave the list usable and take no keyboard focus,
//! and hand the release-pinned help address to its callback without opening anything.

/// Imports the handle on one element of the built window.
use i_slint_backend_testing::ElementHandle;
/// Imports the component handle and pointer/window event types.
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
};

/// Imports the decision types the tests turn into the notice view.
use music_player::folder_write_failure::{
    FolderWriteFailureNotice,
    FolderWriteFailureSituation,
};
/// Imports the view builder and help address under test.
use music_player::folder_write_notice::{
    FolderWriteNoticeView,
    help_page_url,
    notice_view,
};
/// Imports the window under test.
use crate::AppWindow;
/// Imports the helpers that build a window and load invented tracks.
use crate::ui_test_support::{
    fresh_window_at,
    load_library,
    settle,
};

/// What:
/// `NARROW_WINDOW` is the narrowest supported window,
/// 360 by 600 logical pixels.
/// Why:
/// the whole notice text must stay readable even here at the largest text size.
const NARROW_WINDOW: (f32, f32) = (360.0, 600.0);
/// What:
/// `COVER_WINDOW` is the folded cover size used by the app's pictures,
/// 443 by 900.
/// Why:
/// the placements are checked at the width the owner sees them.
const COVER_WINDOW: (f32, f32) = (443.0, 900.0);
/// What:
/// `UNFOLDED_WINDOW` is a two-pane window,
/// 1000 by 800.
/// Why:
/// the wide placement has its own top bar and track pane.
const UNFOLDED_WINDOW: (f32, f32) = (1000.0, 800.0);

/// What:
/// `TOLERANCE_PX` is the fractional layout slack under one whole pixel.
/// Why:
/// Slint lays text in fractional pixels,
/// so exact equality would fail on rounding alone.
const TOLERANCE_PX: f32 = 1.0;

/// What:
/// `MIN_TARGET_PX` is the 48 px minimum hit target every action keeps.
/// Why:
/// the brief and the design require every action to be at least 48 by 48.
const MIN_TARGET_PX: f32 = 48.0;

/// What:
/// `Box` is an element's window position and size (x,
/// y,
/// width,
/// height).
/// Why:
/// the placement and fit tests compare these four numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Box = [number, number, number, number];
/// ```
type Box = (f32, f32, f32, f32);

/// What:
/// `box_of` reads an element's box in window coordinates.
/// Why:
/// every geometry assertion is measured in the window frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boxOf(element: ElementHandle): Box { const p = element.absolutePosition; const s = element.size; return [p.x, p.y, s.width, s.height]; }
/// ```
fn box_of(element: &ElementHandle) -> Box {
    // What:     `absolute_position()` gives the top-left corner and `size()` the width and height.
    // Why:      both come from the testing backend's laid-out element tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const position = element.absolutePosition;
    // const size = element.size;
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
/// `element_of_type` finds the one visible element of a component type.
/// Why:
/// the track list and deck have no id at the call site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementOfType(app: AppWindow, name: string): ElementHandle { const found = [...findByElementTypeName(app, name)]; if (found.length !== 1) throw new Error(`${name}: ${found.length}`); return found[0]; }
/// ```
fn element_of_type(
    app: &AppWindow,
    type_name: &str,
) -> ElementHandle {
    // What:     `find_by_element_type_name` lists every element of that component type.
    // Why:      the layouts draw one track list and one deck.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = [...findByElementTypeName(app, typeName)];
    // ```
    let mut found: Vec<ElementHandle> =
        ElementHandle::find_by_element_type_name(app, type_name).collect();
    assert_eq!(
        found.len(),
        1,
        "exactly one element is {type_name}, found {}",
        found.len()
    );
    // Tail expression: the only matching element.
    return found.remove(0);
}

/// What:
/// `view_for` builds the notice view for one situation from the design's text.
/// Why:
/// the tests show real decided notices rather than a second copy of their words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function viewFor(situation: FolderWriteFailureSituation): FolderWriteNoticeView { return noticeView({ situation, text: situation.text("") }); }
/// ```
fn view_for(situation: FolderWriteFailureSituation) -> FolderWriteNoticeView {
    // What:     `situation.text("")` fills the design text with no system reason.
    // Why:      the preview situations ignore the reason.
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
/// `window_with_library` builds the real window at the given size with invented tracks loaded and the notice wired.
/// Why:
/// every placement test starts from the same composed window and never touches a real library or session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowWithLibrary(width: number, height: number): AppWindow { const [app] = freshWindowAt(width, height); loadLibrary(app); uiFolderWriteNotice.wire(app); return app; }
/// ```
fn window_with_library(
    width: f32,
    height: f32,
) -> AppWindow {
    // What:     `fresh_window_at` builds the window on the testing backend with a recording host. The tuple is destructured to the window.
    // Why:      the tests need the composed window without an engine or audio service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [app] = freshWindowAt(width, height);
    // ```
    let (app, _host): (AppWindow, std::rc::Rc<crate::ui_test_support::RecordingHost>) =
        fresh_window_at(width, height);
    // What:     `load_library` fills the window with the test's invented tracks.
    // Why:      the track list and deck need real rows for their geometry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // loadLibrary(app);
    // ```
    load_library(&app);
    // What:     `wire` registers the notice's OK and Learn more callbacks on this window.
    // Why:      the tests click real controls and read the recorded help address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // uiFolderWriteNotice.wire(app);
    // ```
    crate::ui_folder_write_notice::wire(&app);
    // What:     `settle()` runs Slint's pending handlers before a box is read.
    // Why:      the first layout pass runs after the properties are written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // settle();
    // ```
    settle();
    return app;
}

/// What:
/// `show` writes a view into the window at a placement and lets the layout settle.
/// Why:
/// each placement test uses one call to put the notice on screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function show(app: AppWindow, view: FolderWriteNoticeView, placement: number): void { uiFolderWriteNotice.showNotice(app, view, placement); settle(); }
/// ```
fn show(
    app: &AppWindow,
    view: &FolderWriteNoticeView,
    placement: i32,
) {
    crate::ui_folder_write_notice::show_notice(app, view, placement);
    settle();
}

/// What:
/// `click_center` presses and releases the left pointer button at an element's centre.
/// Why:
/// the notice's OK and Learn more actions are clicked like a person uses them.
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
    // What:     `PointerPressed` and `PointerReleased` deliver a complete left click at that point. `LogicalPosition::new` builds it.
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
    // What:     `settle()` runs the click's handlers before the test reads the result.
    // Why:      the callback and property writes run on the event loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // settle();
    // ```
    settle();
}

/// What:
/// `near` compares two lengths within one whole pixel.
/// Why:
/// fractional layout steps are not a visible difference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function near(a: number, b: number): boolean { return Math.abs(a - b) < 1; }
/// ```
fn near(
    left: f32,
    right: f32,
) -> bool {
    return (left - right).abs() < TOLERANCE_PX;
}

/// What:
/// Every notice action,
/// in both placements and in the Settings line,
/// is at least 48 by 48.
/// Why:
/// the brief requires the minimum hit target on every action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const placement of [1, 2]) { assert ok and learn boxes >= 48 }
/// ```
#[test]
fn every_notice_action_is_at_least_48_by_48() {
    let view: FolderWriteNoticeView = view_for(FolderWriteFailureSituation::SharedFolder);
    let app: AppWindow = window_with_library(COVER_WINDOW.0, COVER_WINDOW.1);
    for placement in [1, 2] {
        show(&app, &view, placement);
        for id in ["FolderWriteNotice::ok-touch", "FolderWriteNotice::learn-more-touch"] {
            let (_, _, width, height): Box = box_of(&element(&app, id));
            assert!(
                width >= MIN_TARGET_PX && height >= MIN_TARGET_PX,
                "{id} at placement {placement} is {width} by {height}, under {MIN_TARGET_PX}"
            );
        }
    }
    app.set_folder_write_notice_settings_line(slint::SharedString::from(view.settings_line.as_str()));
    app.set_folder_write_notice_help_url(slint::SharedString::from(view.help_url.as_str()));
    crate::ui_settings::open_settings(&app);
    settle();
    let settings_learn: Box = box_of(&element(&app, "FolderWriteNoticeSettingsLine::line-learn-touch"));
    assert!(
        settings_learn.2 >= MIN_TARGET_PX && settings_learn.3 >= MIN_TARGET_PX,
        "the Settings Learn more target is {} by {}, under {MIN_TARGET_PX}",
        settings_learn.2,
        settings_learn.3
    );
}

/// What:
/// The whole notice text fits without overlap or clipping at the narrowest window and both text-size ends.
/// Why:
/// the owner requires every word readable at every window and text size,
/// without being cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const placement of [1, 2]) { show long view at 360x600; assert title bottom <= body top <= action top and notice within window }
/// ```
#[test]
fn the_whole_notice_text_fits_in_the_narrowest_window_at_both_text_size_ends() {
    let view: FolderWriteNoticeView = view_for(FolderWriteFailureSituation::SharedFolder);
    for track_title_px in [14_u16, 32_u16] {
        let app: AppWindow = window_with_library(NARROW_WINDOW.0, NARROW_WINDOW.1);
        let text_size = app.global::<crate::TextSize>();
        text_size.set_pane_title(f32::from(track_title_px));
        text_size.set_group_heading(f32::from(track_title_px));
        text_size.set_folder_name(f32::from(track_title_px));
        text_size.set_track_title(f32::from(track_title_px));
        settle();
        for placement in [1, 2] {
            show(&app, &view, placement);
            let title: Box = box_of(&element(&app, "FolderWriteNotice::title-text"));
            let body: Box = box_of(&element(&app, "FolderWriteNotice::body-text"));
            let ok: Box = box_of(&element(&app, "FolderWriteNotice::ok-touch"));
            let learn: Box = box_of(&element(&app, "FolderWriteNotice::learn-more-touch"));
            let card: Box = box_of(&element_of_type(&app, "FolderWriteNotice"));
            assert!(
                title.1 + title.3 <= body.1 + TOLERANCE_PX,
                "at placement {placement}, size {track_title_px}: the title overlaps the paragraph"
            );
            assert!(
                body.1 + body.3 <= ok.1 + TOLERANCE_PX,
                "at placement {placement}, size {track_title_px}: the paragraph overlaps the actions"
            );
            assert!(
                learn.1 + learn.3 <= card.1 + card.3 + TOLERANCE_PX,
                "at placement {placement}, size {track_title_px}: the actions fall outside the card"
            );
            assert!(
                card.1 >= 0.0 && card.1 + card.3 <= NARROW_WINDOW.1 + TOLERANCE_PX,
                "at placement {placement}, size {track_title_px}: the card is cut by the window ({card:?})"
            );
        }
    }
}

/// What:
/// Placement 1 moves the track list down under the top bar and leaves the deck and folder pane where they were.
/// Why:
/// the brief says this placement takes its room from the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = boxOf(list); show room; const after = boxOf(list); assert after.y >= before.y + notice.height;
/// ```
#[test]
fn room_placement_moves_the_list_down_and_keeps_the_rest() {
    let view: FolderWriteNoticeView = view_for(FolderWriteFailureSituation::SharedFolder);
    for (width, height) in [COVER_WINDOW, UNFOLDED_WINDOW] {
        let app: AppWindow = window_with_library(width, height);
        let list_before: Box = box_of(&element_of_type(&app, "TrackListPane"));
        let deck_before: Box = box_of(&element_of_type(&app, "TransportDeck"));
        let folders_before: Option<Box> = ElementHandle::find_by_element_type_name(&app, "FolderPickerPane")
            .next()
            .map(|element| return box_of(&element));
        show(&app, &view, 1);
        let notice: Box = box_of(&element_of_type(&app, "FolderWriteNotice"));
        let list_after: Box = box_of(&element_of_type(&app, "TrackListPane"));
        let deck_after: Box = box_of(&element_of_type(&app, "TransportDeck"));
        assert!(
            list_after.1 >= list_before.1 + notice.3 - TOLERANCE_PX,
            "at {width} wide: the list top did not move below the notice ({list_before:?} -> {list_after:?}, notice {notice:?})"
        );
        assert!(
            near(deck_after.1, deck_before.1) && near(deck_after.3, deck_before.3),
            "at {width} wide: the deck moved ({deck_before:?} -> {deck_after:?})"
        );
        if let Some(before) = folders_before {
            let after: Box = box_of(&element_of_type(&app, "FolderPickerPane"));
            assert!(
                near(before.0, after.0) && near(before.1, after.1) && near(before.3, after.3),
                "at {width} wide: the folder pane moved ({before:?} -> {after:?})"
            );
        }
    }
}

/// What:
/// Placement 2 leaves the list,
/// the deck and the keyboard focus where they were,
/// and its bottom edge clears the deck.
/// Why:
/// the notice lies over the end of the list above the player's controls,
/// takes no keyboard focus and is no dialog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listBefore = boxOf(list); const deckBefore = boxOf(deck); const focusBefore = Focus.label; show overlay; assert all equal; assert notice.bottom <= deck.y - 16;
/// ```
#[test]
fn overlay_placement_leaves_the_list_the_deck_and_the_focus_unchanged() {
    let view: FolderWriteNoticeView = view_for(FolderWriteFailureSituation::SharedFolder);
    for (width, height) in [COVER_WINDOW, UNFOLDED_WINDOW] {
        let app: AppWindow = window_with_library(width, height);
        let list_before: Box = box_of(&element_of_type(&app, "TrackListPane"));
        let deck_before: Box = box_of(&element_of_type(&app, "TransportDeck"));
        let focus_before: String = app.global::<crate::Focus>().get_label().to_string();
        let zone_before: i32 = app.global::<crate::Focus>().get_zone();
        show(&app, &view, 2);
        let list_after: Box = box_of(&element_of_type(&app, "TrackListPane"));
        let deck_after: Box = box_of(&element_of_type(&app, "TransportDeck"));
        let notice: Box = box_of(&element_of_type(&app, "FolderWriteNotice"));
        assert!(
            near(list_before.0, list_after.0)
                && near(list_before.1, list_after.1)
                && near(list_before.2, list_after.2)
                && near(list_before.3, list_after.3),
            "at {width} wide: the overlay moved the list ({list_before:?} -> {list_after:?})"
        );
        assert!(
            near(deck_before.0, deck_after.0)
                && near(deck_before.1, deck_after.1)
                && near(deck_before.2, deck_after.2)
                && near(deck_before.3, deck_after.3),
            "at {width} wide: the overlay moved the deck ({deck_before:?} -> {deck_after:?})"
        );
        assert_eq!(
            app.global::<crate::Focus>().get_label().to_string(),
            focus_before,
            "at {width} wide: showing the notice moved keyboard focus"
        );
        assert_eq!(
            app.global::<crate::Focus>().get_zone(),
            zone_before,
            "at {width} wide: showing the notice changed the focus zone"
        );
        let overlaps_deck: bool = notice.0 < deck_before.0 + deck_before.2
            && notice.0 + notice.2 > deck_before.0
            && notice.1 < deck_before.1 + deck_before.3
            && notice.1 + notice.3 > deck_before.1;
        assert!(
            !overlaps_deck,
            "at {width} wide: the notice overlaps the player's controls ({notice:?}, deck {deck_before:?})"
        );
        if width < 600.0 {
            assert!(
                notice.1 + notice.3 <= deck_before.1 - 16.0 + TOLERANCE_PX,
                "at {width} wide: the folded notice does not clear the deck by the owner separation ({notice:?}, deck {deck_before:?})"
            );
        }
    }
}

/// What:
/// OK closes the notice,
/// the list returns to its room,
/// and the Settings line stays.
/// Why:
/// closing the notice is enough,
/// while Settings states the fact for as long as it is true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// show room; click ok; assert placement 0, title "", settingsLine kept, list top restored;
/// ```
#[test]
fn ok_closes_the_notice_and_keeps_the_settings_line() {
    let view: FolderWriteNoticeView = view_for(FolderWriteFailureSituation::FullDrive);
    let app: AppWindow = window_with_library(COVER_WINDOW.0, COVER_WINDOW.1);
    let list_before: Box = box_of(&element_of_type(&app, "TrackListPane"));
    show(&app, &view, 1);
    let ok: ElementHandle = element(&app, "FolderWriteNotice::ok-touch");
    click_center(&app, &ok);
    assert_eq!(app.get_folder_write_notice_placement(), 0, "OK closes the notice");
    assert!(app.get_folder_write_notice_title().is_empty(), "OK clears the title");
    assert_eq!(
        app.get_folder_write_notice_settings_line().as_str(),
        view.settings_line,
        "the Settings line stays for as long as the folder cannot be written"
    );
    let list_after: Box = box_of(&element_of_type(&app, "TrackListPane"));
    assert!(
        near(list_after.1, list_before.1),
        "closing the notice gives the room back to the list ({list_before:?} -> {list_after:?})"
    );
}

/// What:
/// Learn more hands the release help address to its callback and changes nothing on screen.
/// Why:
/// the component opens nothing itself in a preview or test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// click learnMore; assert learnedUrl === helpPageUrl(APP_VERSION);
/// ```
#[test]
fn learn_more_hands_the_help_address_to_the_callback_and_opens_nothing() {
    let view: FolderWriteNoticeView = view_for(FolderWriteFailureSituation::SharedFolder);
    let app: AppWindow = window_with_library(COVER_WINDOW.0, COVER_WINDOW.1);
    crate::ui_folder_write_notice::reset_preview_state(&app);
    show(&app, &view, 2);
    let learn: ElementHandle = element(&app, "FolderWriteNotice::learn-more-touch");
    click_center(&app, &learn);
    assert_eq!(
        crate::ui_folder_write_notice::learned_url(),
        Some(help_page_url(env!("CARGO_PKG_VERSION"))),
        "Learn more hands the release-pinned help address to its callback"
    );
    assert_eq!(
        app.get_folder_write_notice_placement(),
        2,
        "Learn more alone leaves the notice where it was"
    );
    crate::ui_folder_write_notice::reset_preview_state(&app);
    app.set_folder_write_notice_settings_line(slint::SharedString::from(view.settings_line.as_str()));
    app.set_folder_write_notice_help_url(slint::SharedString::from(view.help_url.as_str()));
    crate::ui_settings::open_settings(&app);
    settle();
    let settings_learn: ElementHandle =
        element(&app, "FolderWriteNoticeSettingsLine::line-learn-touch");
    click_center(&app, &settings_learn);
    assert_eq!(
        crate::ui_folder_write_notice::learned_url(),
        Some(help_page_url(env!("CARGO_PKG_VERSION"))),
        "the Settings line carries the same help address"
    );
}

/// What:
/// In the overlay placement the last track scrolls clear of the notice and can still be played.
/// Why:
/// the owner asked that the last track never stays trapped under the notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// show overlay; wheel to bottom; assert last row bottom <= notice top; click last row and assert it plays;
/// ```
#[test]
fn the_last_track_scrolls_clear_of_the_overlay_and_plays() {
    let view: FolderWriteNoticeView = view_for(FolderWriteFailureSituation::SharedFolder);
    let (app, host): (AppWindow, std::rc::Rc<crate::ui_test_support::RecordingHost>) =
        fresh_window_at(COVER_WINDOW.0, COVER_WINDOW.1);
    crate::ui_folder_write_notice::wire(&app);
    // What:     Twenty invented tracks in one folder give the list more rows than the window.
    // Why:      a list that already fits cannot show whether the last row scrolls clear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = Array.from({ length: 20 }, (_, i) => `Camellia/${i + 1} Track.flac`);
    // ```
    let names: Vec<String> = (1..=20)
        .map(|number| return format!("Camellia/{number:02} Track.flac"))
        .collect();
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(&app, &music_player::command::Update::Library(paths));
    crate::ui_screen::apply_update(&app, &music_player::command::Update::Queue(names));
    crate::ui_test_support::advance(64);
    show(&app, &view, 2);
    let notice: Box = box_of(&element_of_type(&app, "FolderWriteNotice"));
    let list: Box = box_of(&element_of_type(&app, "TrackListPane"));
    let wheel_x: f32 = list.0 + list.2 / 2.0;
    let wheel_y: f32 = list.1 + 80.0;
    // What:     `PointerScrolled` with a large negative `delta_y` scrolls the track list to its end.
    // Why:      the last row must be reachable with the wheel while the notice floats over the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dispatch pointer move and scroll at the list centre; advance(400);
    // ```
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: LogicalPosition::new(wheel_x, wheel_y),
    });
    app.window().dispatch_event(WindowEvent::PointerScrolled {
        position: LogicalPosition::new(wheel_x, wheel_y),
        delta_x: 0.0,
        delta_y: -2000.0,
    });
    crate::ui_test_support::advance(400);
    let mut last_row: Option<ElementHandle> = None;
    let mut labels: Vec<String> = Vec::new();
    for row in ElementHandle::find_by_element_id(&app, "TrackListPane::row-touch") {
        let label: String = row.accessible_label().unwrap_or_default().to_string();
        labels.push(label.clone());
        if label.contains("20") {
            last_row = Some(row);
        }
    }
    let last: ElementHandle = last_row
        .unwrap_or_else(|| panic!("the last track row should be built at the bottom; labels {labels:?}"));
    let last_box: Box = box_of(&last);
    assert!(
        last_box.1 + last_box.3 <= notice.1 + TOLERANCE_PX,
        "the last track must scroll clear of the notice: row {last_box:?}, notice {notice:?}"
    );
    host.clear();
    click_center(&app, &last);
    assert!(
        host.sent_texts().iter().any(|text| return text == "select 19"),
        "clicking the last track plays it while the notice is open: {:?}",
        host.sent_texts()
    );
}

/// What:
/// Only a change text draws the leading marker;
/// a plain information text has none.
/// Why:
/// the three change texts stand out by shape and fill,
/// never by colour alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// show sharedFolder; assert no rail; show fullDrive; assert one rail;
/// ```
#[test]
fn only_a_change_text_draws_the_leading_marker() {
    let app: AppWindow = window_with_library(COVER_WINDOW.0, COVER_WINDOW.1);
    let ordinary: FolderWriteNoticeView = view_for(FolderWriteFailureSituation::SharedFolder);
    show(&app, &ordinary, 1);
    assert_eq!(
        ElementHandle::find_by_element_id(&app, "FolderWriteNotice::leading-rail").count(),
        0,
        "a plain info notice draws no leading marker"
    );
    let changed: FolderWriteNoticeView = view_for(FolderWriteFailureSituation::FullDrive);
    show(&app, &changed, 1);
    assert_eq!(
        ElementHandle::find_by_element_id(&app, "FolderWriteNotice::leading-rail").count(),
        1,
        "a change text draws its leading marker"
    );
}
