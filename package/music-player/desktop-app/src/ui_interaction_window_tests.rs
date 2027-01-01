//! Window tests of the interaction defects of the second polish review:
//! click-through on Search and on a toast,
//! the track menu's position and width,
//! the Play focus ring,
//! the seek handle at the ends,
//! the accessible names of track and menu rows,
//! the header geometry,
//! the Reset button,
//! the editor's layout while typing,
//! and the fade on appearing.
//!
//! What:
//! each test builds the real window on the testing backend,
//! sends real pointer and key events at coordinates,
//! and reads what reached the recording host or where an element sits.
//! Why:
//! these defects live in the composed window (a touch area that is missing,
//! a coordinate frame that is wrong),
//! so a test of pure logic cannot see them.
//! The end-to-end run repeats the main ones through the nested compositor.
//! Note:
//! element lookup by id needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the repo test task sets.

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
    ElementQuery,
};
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
    Model,
};

use std::time::{
    Duration,
    Instant,
};

use crate::AppWindow;
use crate::Focus;
use crate::ui_screen::{
    read_state,
    update_state,
};
use crate::ui_screen_view::Route;
use crate::ui_test_support::{
    RecordingHost,
    advance,
    chord,
    file_details_value,
    focus_label,
    fresh_window_at,
    load_library,
    settle,
    tab_labels,
    tap,
};
// What:     `use` brings the shortcut helpers of the window tests.
// Why:      The keys pressed come from the binding table of the running map.
//
// In TS you'd write (pseudocode):
// ```ts
// import { press, shown } from "./uiTestShortcuts";
// ```
use crate::ui_test_shortcuts::{
    press,
    shown,
};
// What:     `use` brings in the action names of the binding table.
// Why:      The test names what it does, and the table says which keys that is on each system.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ShortcutAction } from "./keymap";
// ```
use music_player::keymap::ShortcutAction;

/// Longer than any step of these tests takes on a loaded host.
const PATIENCE: Duration = monochromatic_waiting_in_tests::A_HANG;

/// Waits for the dialog's facts after its click,
/// letting the event loop's deliver step run as a person's window would.
fn wait_for_details(app: &AppWindow) {
    let end = Instant::now() + PATIENCE;
    while !app.get_details_open() || app.get_file_details().reading {
        assert!(Instant::now() < end, "the file details never arrived");
        crate::ui_file_details::deliver(app);
        std::thread::yield_now();
    }
    settle();
}

/// What:
/// `library_window` builds a window of the given size with the library loaded.
fn library_window(
    width: f32,
    height: f32,
) -> (AppWindow, std::rc::Rc<RecordingHost>) {
    let (app, host) = fresh_window_at(width, height);
    load_library(&app);
    return (app, host);
}

/// What:
/// `box_of` gives an element's window position and size as `(x, y, width, height)`.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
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
/// `click` presses and releases a pointer button at a window position.
fn click(
    app: &AppWindow,
    x: f32,
    y: f32,
    button: PointerEventButton,
) {
    let position = LogicalPosition::new(x, y);
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position,
        button,
    });
    settle();
}

/// What:
/// `left_click` clicks the left button at a window position.
fn left_click(
    app: &AppWindow,
    x: f32,
    y: f32,
) {
    click(app, x, y, PointerEventButton::Left);
}

/// What:
/// `open_search` opens the Search page with the Search chord,
/// as a user does.
fn open_search(app: &AppWindow) {
    press(app, ShortcutAction::Search);
    advance(200);
    assert_eq!(
        app.get_route(),
        Route::Search.to_int(),
        "the Search chord opened Search"
    );
}

// ---- CT1: Search owns every pixel it covers ----

#[test]
fn search_swallows_clicks_on_the_hidden_track_list_in_the_two_pane_layout() {
    let (app, host) = library_window(1200.0, 800.0);
    open_search(&app);
    host.clear();
    assert_eq!(
        focus_label(&app),
        "search-field",
        "the query field has the typing focus"
    );
    // The first track rows of the right pane sit at y 56 and below; the first review's clicks were here.
    for y in [90.0, 150.0, 224.0, 296.0] {
        left_click(&app, 900.0, y);
    }
    assert_eq!(
        host.sent_texts(),
        Vec::<String>::new(),
        "no click reached the hidden player"
    );
    assert_eq!(
        app.get_route(),
        Route::Search.to_int(),
        "Search is still open"
    );
    assert_eq!(
        focus_label(&app),
        "search-field",
        "the query field keeps the focus"
    );
}

#[test]
fn search_swallows_clicks_on_the_hidden_deck_in_the_folded_layout() {
    let (app, host) = library_window(443.0, 994.0);
    open_search(&app);
    host.clear();
    // The first review's points: the empty result area, the mode group and the pause button.
    for (x, y) in [
        (200.0, 296.0),
        (66.0, 953.0),
        (221.0, 898.0),
        (40.0, 700.0),
        (400.0, 850.0),
    ] {
        left_click(&app, x, y);
    }
    assert_eq!(
        host.sent_texts(),
        Vec::<String>::new(),
        "no click reached the hidden player"
    );
    assert_eq!(app.get_route(), Route::Search.to_int());
    assert_eq!(focus_label(&app), "search-field");
}

#[test]
fn a_click_on_the_empty_search_page_leaves_typing_working() {
    let (app, host) = library_window(443.0, 994.0);
    open_search(&app);
    host.clear();
    left_click(&app, 200.0, 400.0);
    tap(&app, "t");
    tap(&app, "o");
    assert_eq!(app.global::<Focus>().get_label().as_str(), "search-field");
    let field = elements(&app, "SearchPage::field-area")
        .into_iter()
        .next()
        .expect("the query field's accessible element");
    assert_eq!(
        field.accessible_value().unwrap_or_default().as_str(),
        "to",
        "the field took the keys that were typed after the click"
    );
    assert_eq!(host.sent_texts(), Vec::<String>::new());
}

#[test]
fn the_back_button_of_the_search_page_still_takes_clicks() {
    let (app, host) = library_window(443.0, 994.0);
    open_search(&app);
    let back = ElementHandle::find_by_accessible_label(&app, "Back")
        .next()
        .expect("the Search page has a Back button");
    let (x, y, width, height) = box_of(&back);
    left_click(&app, x + width / 2.0, y + height / 2.0);
    assert_eq!(
        app.get_route(),
        Route::Player.to_int(),
        "Back leaves Search, so the shield is under the controls"
    );
    assert_eq!(host.sent_texts(), Vec::<String>::new());
}

// ---- CT2 and MN3: a toast takes its own clicks, stays in its pane and stays long enough to read ----

/// What:
/// `toast_card` finds the first toast card.
fn toast_card(app: &AppWindow) -> ElementHandle {
    return elements(app, "FeedbackOverlay::card")
        .into_iter()
        .next()
        .expect("a toast is showing");
}

/// What:
/// `LONG_FOLDER_TRACKS` is how many tracks `load_long_library` puts in the one folder it opens:
/// more than the ten rows a track pane of the wide window shows,
/// so a message at the pane's bottom edge sits over a row.
/// Why:
/// a message placed 16 px above the pane's bottom now covers the list's own rows rather than the deck,
/// so the row under it is what a click on the message must not reach.
const LONG_FOLDER_TRACKS: usize = 20;

/// What:
/// `load_long_library` gives the window a folder of `LONG_FOLDER_TRACKS` tracks and a selected one,
/// through the same engine updates the app sends.
/// Why:
/// the shared test library's folder holds three tracks,
/// which end well above the bottom of a wide window,
/// so no row would sit under a message there.
fn load_long_library(app: &AppWindow) {
    /// Imports the update type that tests send into the window.
    use music_player::command::Update;
    let mut names: Vec<String> = Vec::with_capacity(LONG_FOLDER_TRACKS);
    let mut paths: Vec<std::path::PathBuf> = Vec::with_capacity(LONG_FOLDER_TRACKS);
    for number in 1..=LONG_FOLDER_TRACKS {
        let name = format!("{number:02} Tone");
        names.push(name.clone());
        paths.push(
            std::path::PathBuf::from("/nonexistent-library")
                .join("Many Tones")
                .join(format!("{name}.wav")),
        );
    }
    crate::ui_screen::apply_update(app, &Update::Library(paths.into()));
    crate::ui_screen::apply_update(app, &Update::Queue(names.into()));
    crate::ui_screen::apply_update(
        app,
        &Update::NowPlaying {
            index: Some(1),
            name: "02 Tone".to_owned(),
            duration: 200.0,
        },
    );
    settle();
}

#[test]
fn a_toast_body_swallows_the_click_that_would_reach_the_track_row_under_it() {
    let (app, host) = fresh_window_at(1200.0, 800.0);
    load_long_library(&app);
    crate::ui_overlays::show_notice(
        &app,
        "04 Quo Vadis.wav \u{b7} 1.3 MB \u{b7} \u{2026}/lib-main/Camellia",
    );
    advance(300);
    let (card_x, card_y, card_width, card_height) = box_of(&toast_card(&app));
    // The point sits on the message text, left of the dismiss button, over a track row of the pane.
    let point = (card_x + card_width / 4.0, card_y + card_height / 2.0);
    let row_under = elements(&app, "TrackListPane::row-touch")
        .into_iter()
        .map(|row| return box_of(&row))
        .find(|(x, y, width, height)| {
            return point.0 > *x && point.0 < x + width && point.1 > *y && point.1 < y + height;
        });
    row_under.expect("a track row sits under the message in this window");
    host.clear();
    left_click(&app, point.0, point.1);
    assert_eq!(
        host.sent_texts(),
        Vec::<String>::new(),
        "the click on the message did not reach the row under it"
    );
    // The control for the click above: the same point answers once the message has gone, which is the state the expiry
    // and the dismiss control both project.
    app.set_feedback_items(Default::default());
    advance(300);
    host.clear();
    left_click(&app, point.0, point.1);
    let sent = host.sent_texts();
    assert_eq!(
        sent.len(),
        1,
        "the same click reached the row under the message once it left, and sent {sent:?}"
    );
}

#[test]
fn a_toast_still_dismisses_from_its_own_button() {
    let (app, _host) = library_window(443.0, 900.0);
    let dismissed = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let counter = std::rc::Rc::clone(&dismissed);
    app.on_feedback_dismiss(move |_id| counter.set(counter.get() + 1));
    crate::ui_overlays::show_notice(&app, "Copied 04 Quo Vadis.wav to the clipboard");
    advance(300);
    let dismiss = ElementHandle::find_by_accessible_label(&app, "Dismiss")
        .next()
        .expect("the toast has a dismiss button");
    let (x, y, width, height) = box_of(&dismiss);
    left_click(&app, x + width / 2.0, y + height / 2.0);
    assert_eq!(
        dismissed.get(),
        1,
        "the shield is under the dismiss button, which still reports its press"
    );
}

#[test]
fn on_the_two_pane_layout_a_toast_stays_over_the_track_pane() {
    let (app, _host) = library_window(1200.0, 800.0);
    crate::ui_overlays::show_notice(
        &app,
        "04 Quo Vadis with a long title that would run across the whole window.wav \u{b7} 1.3 MB \u{b7} \u{2026}/lib-main/Camellia",
    );
    advance(300);
    let (x, _y, width, _height) = box_of(&toast_card(&app));
    assert!(x >= 600.0, "the toast starts in the right pane, at {x}");
    assert!(
        x + width <= 1200.0 - 12.0 + 0.5,
        "and ends inside the window, at {}",
        x + width
    );
}

// ---- MN1 and MN2: the track menu opens at the pointer and shows its whole shortcut ----

/// What:
/// `row_point` gives a point inside the first track row of the visible track list.
fn row_point(
    app: &AppWindow,
    unfolded: bool,
) -> (f32, f32) {
    let rows: Vec<ElementHandle> = elements(app, "TrackListPane::row-touch");
    let wanted_x = if unfolded { 600.0 } else { 0.0 };
    let row = rows
        .iter()
        .find(|row| return box_of(row).0 >= wanted_x && box_of(row).2 > 0.0)
        .expect("a visible track row");
    let (x, y, width, height) = box_of(row);
    return (x + width / 2.0, y + height / 2.0);
}

#[test]
fn the_menu_opens_at_the_pointer_in_the_two_pane_layout() {
    // The card is about 320 px wide, so a pointer up to 880 px keeps the card inside the 1200 px window unclamped.
    for pointer_x in [650.0_f32, 700.0, 850.0] {
        let (app, _host) = library_window(1200.0, 800.0);
        let (_x, y) = row_point(&app, true);
        click(&app, pointer_x, y, PointerEventButton::Right);
        advance(32);
        assert!(app.get_menu_open(), "a right click opened the menu");
        assert!(
            (app.get_menu_card_x() - pointer_x).abs() < 1.0,
            "x {} should be the pointer {}",
            app.get_menu_card_x(),
            pointer_x
        );
        assert!(
            (app.get_menu_card_y() - y).abs() < 1.0,
            "y {} should be the pointer {}",
            app.get_menu_card_y(),
            y
        );
    }
}

#[test]
fn the_menu_opens_at_the_pointer_in_the_folded_layout() {
    let (app, _host) = library_window(443.0, 900.0);
    let (_x, y) = row_point(&app, false);
    click(&app, 100.0, y, PointerEventButton::Right);
    advance(32);
    assert!(app.get_menu_open());
    assert!(
        (app.get_menu_card_x() - 100.0).abs() < 1.0,
        "x {}",
        app.get_menu_card_x()
    );
    assert!(
        (app.get_menu_card_y() - y).abs() < 1.0,
        "y {} should be the pointer {}",
        app.get_menu_card_y(),
        y
    );
}

#[test]
fn the_menu_is_pulled_back_inside_the_window_near_the_right_edge() {
    let (app, _host) = library_window(1200.0, 800.0);
    let (_x, y) = row_point(&app, true);
    click(&app, 1190.0, y, PointerEventButton::Right);
    advance(32);
    assert!(app.get_menu_open());
    let right_edge = app.get_menu_card_x() + app.get_menu_card_width();
    assert!(
        (right_edge - 1200.0).abs() < 1.0,
        "the card ends at the window edge, not at {right_edge}"
    );
}

#[test]
fn the_menu_key_opens_the_menu_inside_the_track_pane_of_the_two_pane_layout() {
    let (app, _host) = library_window(1200.0, 800.0);
    chord(&app, &["Alt"], "2");
    tap(&app, "Menu");
    advance(32);
    assert!(app.get_menu_open());
    assert!(
        (app.get_menu_card_x() - 632.0).abs() < 1.0,
        "32 px inside the track pane, not {}",
        app.get_menu_card_x()
    );
}

#[test]
fn the_menu_is_wide_enough_for_its_longest_shortcut() {
    let (app, _host) = library_window(1200.0, 800.0);
    chord(&app, &["Alt"], "2");
    tap(&app, "Menu");
    advance(32);
    assert!(app.get_menu_open());
    let card_width = app.get_menu_card_width();
    assert!(
        (280.0..=360.0).contains(&card_width),
        "the card is {card_width} px wide"
    );
    // The widest shortcut is the chord of Show in file manager; its text must end inside the card.
    let shortcuts: Vec<ElementHandle> = ElementQuery::from_root(&app)
        .match_descendants()
        .match_predicate(|element| {
            return element
                .accessible_description()
                .is_some_and(|text| return text.as_str() == shown(ShortcutAction::RowShow));
        })
        .find_all();
    assert!(
        !shortcuts.is_empty(),
        "the Show in file manager row is described by its shortcut"
    );
    for row in shortcuts {
        let (x, _y, width, _height) = box_of(&row);
        assert!(
            x + width <= app.get_menu_card_x() + card_width + 0.5,
            "the row {x}+{width} fits the card ({card_width})"
        );
    }
}

// ---- KF2: track rows and menu rows are named controls ----

#[test]
fn every_track_row_is_a_named_list_item_with_its_state_and_action() {
    let (app, host) = library_window(1200.0, 800.0);
    // The window builds both layouts; the track list on screen is the one in the right pane.
    let rows: Vec<ElementHandle> = elements(&app, "TrackListPane::row-touch")
        .into_iter()
        .filter(|row| return box_of(row).0 >= 600.0)
        .collect();
    assert_eq!(
        rows.len(),
        3,
        "the three tracks of the first folder, found {}",
        rows.len()
    );
    assert!(
        rows.iter()
            .all(|row| return row.accessible_role() == Some(AccessibleRole::ListItem)),
        "each row is a list item"
    );
    let current: Vec<&ElementHandle> = rows
        .iter()
        .filter(|row| return row.accessible_item_selected() == Some(true))
        .collect();
    assert_eq!(current.len(), 1, "only the playing track is selected");
    assert!(
        current[0]
            .accessible_label()
            .is_some_and(|label| return label.starts_with("02 Fernando")),
        "it is the second track"
    );
    assert_eq!(
        current[0].accessible_description().as_deref(),
        Some("Current track"),
        "the current track says so in words"
    );
    assert!(
        rows.iter()
            .all(|row| return row.accessible_checkable().is_none()
                && row.accessible_checked().is_none()),
        "no row is a toggle button"
    );
    assert!(
        rows.iter()
            .filter(|row| return row.accessible_item_selectable() == Some(true))
            .count()
            == 1,
        "only the current track is exposed as selectable"
    );
    host.clear();
    let waterloo = rows
        .iter()
        .find(|row| {
            return row
                .accessible_label()
                .is_some_and(|label| return label.starts_with("01 Waterloo"));
        })
        .expect("the first track's row");
    waterloo.invoke_accessible_default_action();
    settle();
    assert_eq!(
        host.sent_texts(),
        ["select 0"],
        "the row's default action only selects it; it stays paused (D124)"
    );
}

#[test]
fn a_left_click_on_the_selected_row_toggles_play_and_pause_and_never_reloads_it() {
    let (app, host) = library_window(1200.0, 800.0);
    let current: ElementHandle = elements(&app, "TrackListPane::row-touch")
        .into_iter()
        .filter(|row| return box_of(row).0 >= 600.0)
        .find(|row| return row.accessible_item_selected() == Some(true))
        .expect("the selected track's row");
    let (x, y, width, height) = box_of(&current);
    host.clear();
    left_click(&app, x + width / 2.0, y + height / 2.0);
    assert_eq!(
        host.sent_texts(),
        ["toggle"],
        "a click on the selected row only toggles play and pause"
    );
}

#[test]
fn a_left_click_on_an_unselected_row_only_selects_it() {
    let (app, host) = library_window(1200.0, 800.0);
    let unselected: ElementHandle = elements(&app, "TrackListPane::row-touch")
        .into_iter()
        .filter(|row| return box_of(row).0 >= 600.0)
        .find(|row| return row.accessible_item_selected() == Some(false))
        .expect("a row that is not the selected track");
    let (x, y, width, height) = box_of(&unselected);
    host.clear();
    left_click(&app, x + width / 2.0, y + height / 2.0);
    let sent = host.sent_texts();
    assert_eq!(sent.len(), 1, "one command, and no play after it: {sent:?}");
    assert!(
        sent[0].starts_with("select "),
        "the click selects the row: {sent:?}"
    );
}

#[test]
fn every_menu_row_is_a_named_button_with_its_shortcut_as_description() {
    let (app, _host) = library_window(1200.0, 800.0);
    chord(&app, &["Alt"], "2");
    tap(&app, "Menu");
    advance(32);
    let rows: Vec<ElementHandle> = elements(&app, "TrackMenu::row-touch");
    assert_eq!(rows.len(), 6, "the menu has six action rows");
    assert!(
        rows.iter()
            .all(|row| return row.accessible_role() == Some(AccessibleRole::Button)),
        "each row is a button"
    );
    let labels: Vec<String> = rows
        .iter()
        .map(|row| return row.accessible_label().unwrap_or_default().to_string())
        .collect();
    assert_eq!(labels[0], "Play");
    assert!(
        labels[2].starts_with("File details"),
        "the size follows the name: {}",
        labels[2]
    );
    let last = rows.last().expect("the last row");
    assert_eq!(
        last.accessible_label().unwrap_or_default().as_str(),
        music_player::track_menu::label(music_player::track_menu::TrackMenuAction::MoveToTrash)
    );
    assert_eq!(
        last.accessible_description().unwrap_or_default().as_str(),
        "Delete"
    );
}

// ---- KF1 and VD3: the Play ring and the seek handle ----

#[test]
fn the_play_button_ring_is_drawn_flush_outside_its_filled_circle() {
    let (app, _host) = library_window(850.0, 900.0);
    tab_labels(&app, 6);
    assert_eq!(focus_label(&app), "play", "Tab reached Play");
    assert!(
        app.global::<Focus>().get_ring_visible(),
        "the keyboard ring is on"
    );
    let touches = ElementHandle::find_by_accessible_label(&app, "Play").collect::<Vec<_>>();
    let play = touches
        .iter()
        .find(|touch| return touch.size().width > 0.0)
        .expect("the Play button");
    let (px, py, pw, ph) = box_of(play);
    // The ring is a FocusRing the size of the 40 px filled circle (the target less 4 px on each side). Its near ring is 2 px
    // wide and flush outside the circle, and its outer ring is 1 px wide around that, so a ring of the same primary role as the
    // circle's fill is still a separate band: the outer ring in the on-primary role sets it apart.
    let boxes_of = |id: &str| {
        return ElementHandle::find_by_element_id(&app, id)
            .map(|ring| return box_of(&ring))
            .collect::<Vec<_>>();
    };
    let has = |boxes: &[(f32, f32, f32, f32)], wanted: (f32, f32, f32, f32)| {
        return boxes.iter().any(|(x, y, width, height)| {
            return (*x - wanted.0).abs() < 0.5
                && (*y - wanted.1).abs() < 0.5
                && (*width - wanted.2).abs() < 0.5
                && (*height - wanted.3).abs() < 0.5;
        });
    };
    let rings: Vec<(f32, f32, f32, f32)> =
        ElementHandle::find_by_element_type_name(&app, "FocusRing")
            .map(|ring| return box_of(&ring))
            .collect();
    assert!(
        has(&rings, (px + 4.0, py + 4.0, pw - 8.0, ph - 8.0)),
        "a ring is the filled circle's size"
    );
    assert!(
        has(
            &boxes_of("FocusRing::ring-box"),
            (px + 2.0, py + 2.0, pw - 4.0, ph - 4.0)
        ),
        "its near ring is the circle grown by 2 px"
    );
    assert!(
        has(
            &boxes_of("FocusRing::outer-ring"),
            (px + 1.0, py + 1.0, pw - 2.0, ph - 2.0)
        ),
        "its outer ring is the circle grown by 3 px"
    );
}

#[test]
fn the_seek_handle_sits_on_the_track_ends_and_keeps_its_gap_to_the_bars() {
    use music_player::command::Update;
    let (app, _host) = library_window(443.0, 900.0);
    for (position, label) in [(0.0, "start"), (100.0, "middle"), (200.0, "end")] {
        crate::ui_screen::apply_update(&app, &Update::Position(position));
        settle();
        let thumbs = elements(&app, "TransportDeck::seek-thumb");
        let touches = elements(&app, "TransportDeck::seek-touch");
        let filled = elements(&app, "TransportDeck::seek-filled");
        let unfilled = elements(&app, "TransportDeck::seek-unfilled");
        assert_eq!(thumbs.len(), touches.len());
        for index in 0..thumbs.len() {
            let (thumb_x, _ty, thumb_width, _th) = box_of(&thumbs[index]);
            let (touch_x, _y, touch_width, _h) = box_of(&touches[index]);
            let (filled_x, _fy, filled_width, _fh) = box_of(&filled[index]);
            let (unfilled_x, _uy, unfilled_width, _uh) = box_of(&unfilled[index]);
            match label {
                "start" => {
                    assert!(
                        (thumb_x - touch_x).abs() < 0.5,
                        "at 0 the handle starts on the track start: {thumb_x} against {touch_x}"
                    );
                    assert!(
                        filled_width < 0.5,
                        "nothing is filled at 0, not a stub: {filled_width}"
                    );
                }
                "end" => {
                    assert!(
                        ((thumb_x + thumb_width) - (touch_x + touch_width)).abs() < 0.5,
                        "at the end the handle ends on the track end"
                    );
                    assert!(unfilled_width < 0.5, "nothing is left unfilled at the end");
                }
                _ => {
                    assert!(
                        (thumb_x - (filled_x + filled_width) - 6.0).abs() < 0.5,
                        "the gap before the handle is 6 px in the middle"
                    );
                }
            }
            if unfilled_width > 0.5 {
                assert!(
                    (unfilled_x - (thumb_x + thumb_width) - 6.0).abs() < 0.5,
                    "the gap after the handle is 6 px at the {label}: {unfilled_x} against {thumb_x}+{thumb_width}"
                );
            }
        }
    }
}

// ---- VD2: the template editor page header matches the Settings header ----

#[test]
fn the_editor_page_header_has_the_geometry_of_the_settings_header() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    crate::ui_settings::open_settings(&app);
    advance(200);
    let settings_back = box_of(&elements(&app, "SettingsPageHeader::back-touch")[0]);
    app.invoke_settings_open_template(0);
    advance(200);
    assert_eq!(app.get_route(), Route::TemplateEditor.to_int());
    let editor_back = box_of(&elements(&app, "SettingsPageHeader::back-touch")[0]);
    assert_eq!(
        editor_back, settings_back,
        "the Back target is in the same place on both pages"
    );
}

// ---- KF4: Reset to default is in the header ----

#[test]
fn reset_to_default_sits_in_the_header_and_only_while_the_template_differs() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    crate::ui_settings::open_settings(&app);
    app.invoke_settings_open_template(0);
    advance(200);
    assert!(
        elements(&app, "TemplateEditor::reset-touch")
            .into_iter()
            .next()
            .is_none(),
        "nothing to reset at the default"
    );
    app.invoke_editor_text_edited("Edited".into(), 6, 6);
    advance(32);
    let reset = elements(&app, "TemplateEditor::reset-touch")
        .into_iter()
        .next()
        .expect("Reset appears once the text differs");
    let (_x, y, _width, height) = box_of(&reset);
    assert!(
        y + height <= 64.0 + 0.5,
        "Reset is in the 64 px header, at y {y}, not below the fields"
    );
    let reset_action = elements(&app, "TemplateEditor::reset-stop")
        .into_iter()
        .next()
        .expect("Reset carries the accessible action");
    reset_action.invoke_accessible_default_action();
    advance(32);
    assert_eq!(
        app.get_editor_text().as_str(),
        "$tf(mi(len), m:ss)$ $mi(peak)$",
        "the text is the default again"
    );
    assert!(
        elements(&app, "TemplateEditor::reset-touch")
            .into_iter()
            .next()
            .is_none(),
        "Reset restored the default"
    );
}

// ---- TE2: typing moves nothing ----

/// What:
/// `editor_field_top` gives the top of the template field.
fn editor_field_top(app: &AppWindow) -> f32 {
    return box_of(&elements(app, "TemplateEditor::field-input")[0]).1;
}

/// What:
/// `first_field_row_top` gives the top of the first row of the Fields list.
fn first_field_row_top(app: &AppWindow) -> f32 {
    return box_of(&elements(app, "TemplateEditor::field-touch")[0]).1;
}

/// What:
/// `the_editor_reports_the_mistake_the_shared_row_templates_crate_reports` checks that the mistake sentence the
/// template editor shows while a listener types is the one the shared `row-templates` crate writes.
/// Why:
/// the parser and its mistake sentences move out of the desktop app into the crate,
/// so the typing feedback must keep matching the crate's answer.
#[test]
fn the_editor_reports_the_mistake_the_shared_row_templates_crate_reports() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    crate::ui_settings::open_settings(&app);
    app.invoke_settings_open_template(0);
    advance(200);
    // What: `template` is a half-typed unknown field a listener meets while fixing a template.
    // Why: the window must show the crate's plain sentence for it.
    let template = "$mi(nope)$";
    app.invoke_editor_text_edited(
        template.into(),
        template.len() as i32,
        template.len() as i32,
    );
    advance(32);
    // What: `shown` lists the mistake lines the real editor page draws.
    // Why: a listener reads these lines under the template field.
    let shown: Vec<String> = app
        .get_editor_mistakes()
        .iter()
        .map(|line| return line.to_string())
        .collect();
    // What: `fields` is a stand-in track's template fields.
    // Why: the template's refusal does not depend on a track, but evaluation needs one.
    let fields = row_templates::template_model::TrackFields {
        title: "Track title".to_string(),
        file: "File name".to_string(),
        ext: "flac".to_string(),
        folder: "Folder".to_string(),
        path: "Folder/File name.flac".to_string(),
        len: Some(200.0),
        peak: Some("\u{2212}1.0 dBTP".to_string()),
    };
    // What: `errors` are the crate's own mistakes for the typed template.
    // Why: the expected sentences come from the crate, not from copied wording.
    let errors = match row_templates::template_eval::evaluate_template(
        template,
        &fields,
        &row_templates::template_model::track_template_fields(),
    ) {
        row_templates::template_model::TemplateResult::Refused(errors) => errors,
        row_templates::template_model::TemplateResult::Shown(_) => {
            panic!("the unknown field must be refused")
        }
    };
    let expected = row_templates::template_plain::plain_lines(template, &errors);
    assert_eq!(
        shown, expected,
        "the editor page shows the crate's mistake lines"
    );
}

/// What:
/// `the_editor_reports_parsed_mistakes_beside_an_unfinished_formula` types a template whose first formula has a mistake and
/// whose second formula is unfinished.
/// Why:
/// the editor tells every mistake of every formula that parsed,
/// also while another formula cannot be parsed.
#[test]
fn the_editor_reports_parsed_mistakes_beside_an_unfinished_formula() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    crate::ui_settings::open_settings(&app);
    app.invoke_settings_open_template(0);
    advance(200);
    let template = "$mi(nope)$ $mi(";
    app.invoke_editor_text_edited(
        template.into(),
        template.len() as i32,
        template.len() as i32,
    );
    advance(32);
    let shown: Vec<String> = app
        .get_editor_mistakes()
        .iter()
        .map(|line| return line.to_string())
        .collect();
    assert_eq!(
        shown,
        vec![
            "mi has no field called nope. Pick a name from the Fields list.".to_string(),
            "The $ at character 12 has no closing $. Add a $ where the formula ends.".to_string(),
        ],
        "the editor shows the parsed formula's mistake beside the unfinished formula's one"
    );
}

#[test]
fn typing_an_invalid_template_moves_neither_the_field_nor_the_field_list() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    crate::ui_settings::open_settings(&app);
    app.invoke_settings_open_template(0);
    advance(200);
    let field_top = editor_field_top(&app);
    let list_top = first_field_row_top(&app);
    app.invoke_editor_focus_changed(true);
    // Type three templates one character at a time, as a person does: every prefix is checked, so the moments with a mistake
    // line, with the help, with both and with neither are all covered.
    for template in [
        "$tf(mi(len), q:q)$ ",
        "$mi(nope)$ $tc(up, mi(title))$",
        "$mi(title)$ $zzz(1)$",
        "$$",
    ] {
        let mut typed = String::new();
        for character in template.chars() {
            typed.push(character);
            let end = i32::try_from(typed.len()).unwrap_or(0);
            app.invoke_editor_text_edited(typed.as_str().into(), end, end);
            advance(16);
            assert!(
                (editor_field_top(&app) - field_top).abs() < 0.5,
                "the field moved at {typed:?}"
            );
            assert!(
                (first_field_row_top(&app) - list_top).abs() < 0.5,
                "the Fields list moved at {typed:?}"
            );
        }
    }
}

#[test]
fn the_help_under_the_field_moves_nothing_either() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    crate::ui_settings::open_settings(&app);
    app.invoke_settings_open_template(0);
    advance(200);
    let list_top = first_field_row_top(&app);
    app.invoke_editor_focus_changed(true);
    // The caret inside tf( shows the three-line help.
    app.invoke_editor_text_edited("$tf(".into(), 4, 4);
    advance(32);
    assert!(app.get_editor_has_help());
    assert!(
        (first_field_row_top(&app) - list_top).abs() < 0.5,
        "the Fields list stayed put when the help opened"
    );
}

// ---- TE3: a draft that does not apply is kept ----

#[test]
fn a_draft_that_does_not_apply_survives_leaving_and_reopening_the_editor() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    crate::ui_settings::open_settings(&app);
    app.invoke_settings_open_template(0);
    advance(200);
    app.invoke_editor_text_edited("$mi(nope".into(), 8, 8);
    advance(32);
    assert!(app.get_editor_mistakes().row_count() > 0);
    app.invoke_editor_back();
    advance(32);
    assert_eq!(app.get_route(), Route::Settings.to_int());
    app.invoke_settings_open_template(0);
    advance(200);
    assert_eq!(
        app.get_editor_text().as_str(),
        "$mi(nope",
        "the draft is still there"
    );
    assert!(
        app.get_editor_mistakes().row_count() > 0,
        "with its mistake"
    );
    assert!(
        !app.get_editor_kept_note().is_empty(),
        "and the note that the rows keep the last valid template"
    );
    // Leaving Settings altogether keeps it too.
    app.invoke_settings_back();
    advance(32);
    crate::ui_settings::open_settings(&app);
    app.invoke_settings_open_template(0);
    advance(200);
    assert_eq!(
        app.get_editor_text().as_str(),
        "$mi(nope",
        "the draft survives closing Settings"
    );
    update_state(|state| {
        state.editor = None;
    });
    assert!(read_state(|state| return state.editor.is_none()));
}

// ---- VD4: pages, the picker overlay, the menu and a toast fade in, in 150 ms or less ----

/// What:
/// `opacity_of` gives the opacity of the first element matching a type name or a qualified id.
fn opacity_of(
    app: &AppWindow,
    wanted: &str,
) -> f32 {
    let element = if wanted.contains("::") {
        elements(app, wanted).into_iter().next()
    } else {
        ElementHandle::find_by_element_type_name(app, wanted).next()
    };
    return element
        .unwrap_or_else(|| panic!("no {wanted} element"))
        .computed_opacity();
}

/// What:
/// `assert_fades_in` checks an element starts transparent,
/// is part way after 60 ms and is fully opaque within 150 ms.
fn assert_fades_in(
    app: &AppWindow,
    wanted: &str,
) {
    // The change handler that restarts the fade runs on the event loop's next turn, as it does before a frame is drawn.
    settle();
    let start = opacity_of(app, wanted);
    assert!(start < 0.99, "{wanted} starts transparent, at {start}");
    advance(60);
    let middle = opacity_of(app, wanted);
    assert!(
        middle > start && middle < 1.0,
        "{wanted} is part way after 60 ms, at {middle}"
    );
    advance(90);
    assert!(
        (opacity_of(app, wanted) - 1.0).abs() < 0.001,
        "{wanted} is opaque within 150 ms"
    );
}

#[test]
fn search_settings_and_the_editor_page_fade_in() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    load_library(&app);
    press(&app, ShortcutAction::Search);
    assert_fades_in(&app, "SearchPage");
    tap(&app, "Escape");
    advance(200);
    crate::ui_settings::open_settings(&app);
    assert_fades_in(&app, "SettingsPage");
    app.invoke_settings_open_template(0);
    assert_fades_in(&app, "TemplateEditor");
}

#[test]
fn the_folder_picker_overlay_fades_in_on_the_folded_layout() {
    let (app, _host) = library_window(443.0, 900.0);
    press(&app, ShortcutAction::Picker);
    assert!(app.get_picker_open(), "the picker chord opened the picker");
    assert_fades_in(&app, "FolderPickerPane");
}

#[test]
fn a_toast_fades_in() {
    let (app, _host) = library_window(443.0, 900.0);
    crate::ui_overlays::show_notice(&app, "Copied 04 Quo Vadis.wav to the clipboard");
    assert_fades_in(&app, "FeedbackOverlay::card");
}

#[test]
fn the_menu_card_fades_in_when_the_menu_opens() {
    let (app, _host) = library_window(1200.0, 800.0);
    chord(&app, &["Alt"], "2");
    tap(&app, "Menu");
    advance(16);
    assert!(app.get_menu_open());
    assert_fades_in(&app, "TrackMenu");
}

// ---- MN3 and MN4: the menu actions that change nothing visible answer with a toast ----

/// What:
/// `FakeEffects` answers the two file effects at once and records what it was asked.
/// Why:
/// the real ones write the clipboard and start a file manager,
/// which a test must not do.
struct FakeEffects {
    /// Whether both effects fail.
    fail: bool,
    /// Whether the file manager reports only its folder opened.
    folder_only: bool,
    /// The texts written to the clipboard.
    copied: std::cell::RefCell<Vec<String>>,
    /// How many times the file manager was asked for.
    shown: std::cell::Cell<u32>,
}

/// The fake file effects.
impl crate::ui_menu::FileEffects for FakeEffects {
    /// What:
    /// `copy_text` records the text,
    /// or fails.
    fn copy_text(
        &self,
        text: &str,
    ) -> Result<(), crate::ui_files::FileActionError> {
        if self.fail {
            return Err(crate::ui_files::FileActionError::Clipboard(
                "no clipboard here".to_string(),
            ));
        }
        self.copied.borrow_mut().push(text.to_string());
        return Ok(());
    }

    /// What:
    /// `show_in_file_manager` counts the request and answers at once,
    /// or answers a failure.
    fn show_in_file_manager(
        &self,
        _path: &std::path::Path,
        _activation_token: Option<&str>,
        answer: Box<dyn FnOnce(monochromatic_show_in_file_manager::Answer) + Send + 'static>,
    ) -> Result<(), crate::ui_files::FileActionError> {
        if self.fail {
            answer(Err(
                monochromatic_show_in_file_manager::ShowError::CouldNotStart(
                    "no file manager here".to_string(),
                ),
            ));
            return Ok(());
        }
        self.shown.set(self.shown.get() + 1);
        answer(Ok(if self.folder_only {
            monochromatic_show_in_file_manager::Shown::FolderOpened
        } else {
            monochromatic_show_in_file_manager::Shown::Selected
        }));
        return Ok(());
    }
}

/// What:
/// `toast_texts` lists the texts of the toasts on screen.
/// What:
/// `package_duration` returns the package's Duration word for an app duration.
fn package_duration(secs: Option<f64>) -> String {
    let known = monochromatic_audio_file_facts::KnownByTheApp {
        size_bytes: None,
        modified: None,
        created: None,
        duration_secs: secs,
        true_peak: String::new(),
        playback_level: String::new(),
    };
    return monochromatic_audio_file_facts::ordered_groups(None, &known)
        .into_iter()
        .flat_map(|group| return group.rows)
        .find(|row| return row.label == "Duration")
        .map(|row| return row.value)
        .unwrap_or_default();
}

fn toast_texts(app: &AppWindow) -> Vec<String> {
    return app
        .get_feedback_items()
        .iter()
        .map(|item| return item.text.to_string())
        .collect();
}

/// What:
/// `run_menu_action` opens the menu on the first track row and runs one action with the fake effects.
fn run_menu_action(
    fail: bool,
    action: music_player::track_menu::TrackMenuAction,
) -> (AppWindow, std::rc::Rc<RecordingHost>, FakeEffects) {
    return run_menu_action_with_outcome(fail, false, action);
}

/// What:
/// `run_menu_action_with_outcome` is `run_menu_action` with a folder-only file manager answer too.
fn run_menu_action_with_outcome(
    fail: bool,
    folder_only: bool,
    action: music_player::track_menu::TrackMenuAction,
) -> (AppWindow, std::rc::Rc<RecordingHost>, FakeEffects) {
    let (app, host) = library_window(1200.0, 800.0);
    let (_x, y) = row_point(&app, true);
    click(&app, 700.0, y, PointerEventButton::Right);
    advance(32);
    let effects = FakeEffects {
        fail,
        folder_only,
        copied: std::cell::RefCell::new(Vec::new()),
        shown: std::cell::Cell::new(0),
    };
    host.clear();
    crate::ui_menu::run_action_with(&app, host.as_ref(), &effects, action);
    settle();
    return (app, host, effects);
}

#[test]
fn the_menu_play_item_selects_and_starts_the_row_at_once() {
    let (_app, host, _effects) =
        run_menu_action(false, music_player::track_menu::TrackMenuAction::Play);
    assert_eq!(
        host.sent_texts(),
        ["select 0", "play"],
        "the explicit Play item keeps starting the row (D124)"
    );
}

#[test]
fn copy_filename_says_what_it_copied() {
    let (app, _host, effects) = run_menu_action(
        false,
        music_player::track_menu::TrackMenuAction::CopyFilename,
    );
    assert_eq!(*effects.copied.borrow(), ["01 Waterloo.mp3"]);
    assert_eq!(
        toast_texts(&app),
        ["Copied 01 Waterloo.mp3 to the clipboard"]
    );
}

#[test]
fn show_in_file_manager_says_it_showed_the_song() {
    let (app, _host, effects) = run_menu_action(
        false,
        music_player::track_menu::TrackMenuAction::ShowInFileManager,
    );
    assert_eq!(effects.shown.get(), 1);
    assert_eq!(
        toast_texts(&app),
        ["Shown 01 Waterloo.mp3 in your file manager"]
    );
}

#[test]
fn show_in_file_manager_says_the_folder_opened_when_only_the_folder_did() {
    let (app, _host, effects) = run_menu_action_with_outcome(
        false,
        true,
        music_player::track_menu::TrackMenuAction::ShowInFileManager,
    );
    assert_eq!(effects.shown.get(), 1);
    assert_eq!(
        toast_texts(&app),
        ["Opened the folder of 01 Waterloo.mp3 in your file manager"]
    );
}

#[test]
fn a_failed_copy_or_show_gives_the_error_and_no_confirmation() {
    let (app, _host, _effects) = run_menu_action(
        true,
        music_player::track_menu::TrackMenuAction::CopyFilename,
    );
    assert_eq!(
        toast_texts(&app),
        ["The clipboard could not be written: no clipboard here"]
    );
    let (shown_app, _shown_host, _shown_effects) = run_menu_action(
        true,
        music_player::track_menu::TrackMenuAction::ShowInFileManager,
    );
    assert_eq!(
        toast_texts(&shown_app),
        ["The file manager could not be started: no file manager here"]
    );
}

#[test]
fn file_details_stay_open_on_the_requested_row_and_follow_its_measurements() {
    let (app, _host, _effects) =
        run_menu_action(false, music_player::track_menu::TrackMenuAction::Details);
    // The window closes the context menu after dispatching its action.
    app.invoke_close_menu();
    wait_for_details(&app);
    assert!(app.get_details_open());
    assert!(toast_texts(&app).is_empty());
    // A centered header would draw over the duration row instead of preceding the file name.
    let header = elements(&app, "FileDetailsDialog::header")
        .pop()
        .expect("heading");
    let name = elements(&app, "FactLine::file-name").pop().expect("name");
    let (_, top, _, height) = box_of(&header);
    let (_, name_top, _, _) = box_of(&name);
    assert!(
        top + height <= name_top,
        "the heading overlaps the file details"
    );
    // The playing track is Fernando. The menu belongs to Waterloo.
    let path = read_state(|state| return state.paths[0].clone());
    let details = app.get_file_details();
    assert_eq!(details.name, "01 Waterloo.mp3");
    assert_eq!(
        details.folder,
        path.parent().expect("a folder").display().to_string()
    );
    assert_eq!(
        file_details_value(&app, "Duration").as_deref(),
        Some(package_duration(None).as_str())
    );
    assert_eq!(
        file_details_value(&app, "True peak").as_deref(),
        Some("Not measured yet")
    );
    // Feed the same updates as the background analysis, first estimated and then exact.
    for exact in [false, true] {
        let measure = music_player::track_measure::TrackMeasure {
            duration_secs: Some(125.0),
            peak_dbtp: Some(-1.5),
            peak_exact: exact,
        };
        crate::ui_screen::apply_update(
            &app,
            &music_player::command::Update::Measures(vec![(path.clone(), measure)]),
        );
        assert_eq!(
            file_details_value(&app, "Duration").as_deref(),
            Some(package_duration(Some(125.0)).as_str())
        );
        let suffix = if exact { "" } else { " (sampled)" };
        assert_eq!(
            file_details_value(&app, "True peak").as_deref(),
            Some(format!("−1.5 dBTP{suffix}").as_str())
        );
    }
    // Keyboard dismissal is confined to the dialog.
    tap(&app, "Escape");
    assert!(!app.get_details_open());
}

// ---- MN3: how long a toast stays ----

/// What:
/// `stays_about` asserts the first toast has about `low` to `high` milliseconds left.
fn stays_about(
    low: i64,
    high: i64,
) {
    let left = crate::ui_overlays::first_message_expires_in_ms().expect("a toast is showing");
    assert!(
        (low..=high).contains(&left),
        "the toast has {left} ms left, expected {low} to {high}"
    );
}

#[test]
fn a_confirmation_stays_about_four_seconds() {
    let (app, _host) = library_window(443.0, 900.0);
    crate::ui_overlays::show_notice(&app, "Copied 01 Waterloo.mp3 to the clipboard");
    stays_about(3_800, 5_200);
}

/// The crate's answer is played:
/// the file moved,
/// and no way back is known.
#[test]
fn a_move_without_a_way_back_says_it_moved_and_offers_no_undo() {
    let (app, _host) = library_window(443.0, 900.0);
    let path = std::path::Path::new("/nonexistent-library/Abba/01 Waterloo.mp3");
    let way_back = crate::ui_files::record_moved(
        path,
        monochromatic_trash_and_put_back::Trashed::without_a_way_back(path.to_path_buf()),
    );
    crate::ui_menu::show_moved_to_trash(&app, "Abba/01 Waterloo.mp3", path, way_back);
    let items: Vec<(String, String)> = app
        .get_feedback_items()
        .iter()
        .map(|item| return (item.text.to_string(), item.action_label.to_string()))
        .collect();
    let word =
        music_player::system_trash_name::trash_name(music_player::system_trash_name::THIS_SYSTEM);
    assert_eq!(
        items,
        [(
            format!("Moved 01 Waterloo.mp3 to the {word}"),
            String::new()
        )]
    );
    let undone =
        crate::ui_files::restore_from_trash(path).map_err(|error| return error.to_string());
    assert_eq!(
        undone,
        Err(format!(
            "01 Waterloo.mp3 could not be put back from the {word}."
        ))
    );
}

#[test]
fn a_message_with_undo_stays_longer() {
    let (undo_app, _undo_host) = library_window(443.0, 900.0);
    crate::ui_overlays::show_undo(
        &undo_app,
        "Moved 01 Waterloo.mp3 to the trash",
        std::path::PathBuf::from("/nonexistent-library/Abba/01 Waterloo.mp3"),
    );
    stays_about(7_800, 15_000);
}

#[test]
fn a_plain_notice_does_not_replace_the_undo_pill() {
    let notice_functions: [(&str, fn(&AppWindow, &str)); 2] = [
        ("notice", crate::ui_overlays::show_notice),
        ("notice", crate::ui_overlays::show_notice),
    ];
    for (what, show) in notice_functions {
        let (app, _host) = library_window(443.0, 900.0);
        crate::ui_overlays::show_undo(
            &app,
            "Moved 01 Waterloo.mp3 to the trash",
            std::path::PathBuf::from("/nonexistent-library/Abba/01 Waterloo.mp3"),
        );
        show(&app, "Copied 01 Waterloo.mp3 to the clipboard");
        assert_eq!(
            toast_texts(&app),
            [
                "Moved 01 Waterloo.mp3 to the trash".to_string(),
                "Copied 01 Waterloo.mp3 to the clipboard".to_string()
            ],
            "the {what} must leave the Undo pill visible too"
        );
    }
}

#[test]
fn file_details_close_button_and_backdrop_dismiss_without_playing_a_track() {
    for backdrop in [false, true] {
        let (app, host, _effects) =
            run_menu_action(false, music_player::track_menu::TrackMenuAction::Details);
        app.invoke_close_menu();
        wait_for_details(&app);
        // A click within the card must leave it open.
        left_click(&app, 600.0, 400.0);
        assert!(app.get_details_open());
        let close = elements(&app, "FileDetailsDialog::close-touch")
            .pop()
            .expect("Close");
        let (x, y, width, height) = box_of(&close);
        assert!(width >= 48.0 && height >= 48.0);
        if backdrop {
            left_click(&app, 16.0, 16.0);
        } else {
            left_click(&app, x + width / 2.0, y + height / 2.0);
        }
        assert!(!app.get_details_open());
        let path = read_state(|state| return state.paths[0].clone());
        assert_eq!(
            host.sent_texts(),
            [
                format!("watch-details {}", path.display()),
                "watch-details none".to_owned()
            ],
            "the dialog watches its file and stops when it closes"
        );
    }
}

// ---- D8 as amended on 2026-12-04: the pill's time stops while the user is on it ----

/// What:
/// `pill_point` gives the window position inside the drawn pill's card.
/// Why:
/// the pointer has to be over the card itself,
/// not over the place where the card would be if a message were showing.
fn pill_point(app: &AppWindow) -> LogicalPosition {
    let card = elements(app, "FeedbackOverlay::card")
        .pop()
        .expect("the pill is drawn");
    let (x, y, width, height) = box_of(&card);
    return LogicalPosition::new(x + width / 2.0, y + height / 2.0);
}

/// What:
/// `move_pointer` moves the pointer to a window position and lets the window handle it.
/// Why:
/// a hover is what `TouchArea.has-hover` reports,
/// and only the window's own event path sets it.
fn move_pointer(
    app: &AppWindow,
    position: LogicalPosition,
) {
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    settle();
}

/// What:
/// `leave_the_pill` moves the pointer off the pill's card into the top-left corner.
/// Why:
/// the corner holds no toast,
/// so the pointer has left the pill as a user does when they move away.
fn leave_the_pill(app: &AppWindow) {
    move_pointer(app, LogicalPosition::new(1.0, 1.0));
}

/// What:
/// `project_the_screen` runs the whole-window projection the app runs while the analysis sweep reports its measures.
/// Why:
/// the sweep projects up to four times a second (`src/ui_screen_throttle.rs`),
/// and every projection rewrites the overlay's list,
/// so the pill has to keep its stop through a redraw a real sweep causes.
fn project_the_screen(app: &AppWindow) {
    crate::ui_screen::project(app);
    settle();
}

#[test]
fn a_pill_under_the_pointer_keeps_its_time_and_starts_it_over_when_the_pointer_leaves() {
    let (app, _host) = library_window(443.0, 900.0);
    crate::ui_overlays::wire_pill_hold(&app);
    crate::ui_overlays::show_notice(&app, "Copied 01 Waterloo.mp3 to the clipboard");
    advance(16);
    move_pointer(&app, pill_point(&app));
    assert_eq!(
        crate::ui_overlays::first_message_expires_in_ms(),
        None,
        "a pill under the pointer asks for no expiry"
    );
    assert_eq!(
        toast_texts(&app),
        ["Copied 01 Waterloo.mp3 to the clipboard"],
        "a pill under the pointer is still drawn"
    );
    leave_the_pill(&app);
    // The notice's own visible time is 2 s plus 60 ms for each of its 39 characters, which is 4340 ms.
    stays_about(4_000, 4_400);
}

#[test]
fn a_pill_whose_undo_control_holds_focus_keeps_its_time_and_starts_it_over_when_focus_leaves() {
    let (app, _host) = library_window(443.0, 900.0);
    crate::ui_overlays::wire_pill_hold(&app);
    crate::ui_overlays::show_undo(
        &app,
        "Moved 01 Waterloo.mp3 to the trash",
        std::path::PathBuf::from("/nonexistent-library/Abba/01 Waterloo.mp3"),
    );
    advance(16);
    let mut reached = false;
    for _ in 0..40 {
        tap(&app, "Tab");
        if focus_label(&app) == "feedback-action" {
            reached = true;
            break;
        }
    }
    assert!(reached, "Tab reaches the pill's Undo control");
    assert_eq!(
        crate::ui_overlays::first_message_expires_in_ms(),
        None,
        "a pill whose Undo control holds focus asks for no expiry"
    );
    tap(&app, "Tab");
    assert_eq!(
        focus_label(&app),
        "feedback-dismiss",
        "the next stop is inside the same pill"
    );
    assert_eq!(
        crate::ui_overlays::first_message_expires_in_ms(),
        None,
        "focus anywhere inside the pill keeps its whole time"
    );
    tap(&app, "Tab");
    assert_ne!(
        focus_label(&app),
        "feedback-dismiss",
        "another Tab leaves the pill"
    );
    let left = crate::ui_overlays::first_message_expires_in_ms().expect("the pill is timed again");
    assert!(
        (7_800..=8_200).contains(&left),
        "the whole visible time starts again once focus left, but it has {left} ms left"
    );
}

#[test]
fn a_pill_under_the_pointer_on_its_own_controls_keeps_its_time() {
    let (app, _host) = library_window(443.0, 900.0);
    crate::ui_overlays::wire_pill_hold(&app);
    crate::ui_overlays::show_undo(
        &app,
        "Moved 01 Waterloo.mp3 to the trash",
        std::path::PathBuf::from("/nonexistent-library/Abba/01 Waterloo.mp3"),
    );
    advance(16);
    // The pointer over a control of the pill is the pointer over the pill, so the time stops there too. The Undo label
    // and the close glyph sit above the card's shield, so each of their own touch areas is asked.
    for (id, what) in [
        ("FeedbackOverlay::action-target", "the Undo control"),
        ("FeedbackOverlay::dismiss-target", "the dismiss control"),
    ] {
        let control = elements(&app, id).pop().expect("the control is drawn");
        let (x, y, width, height) = box_of(&control);
        move_pointer(
            &app,
            LogicalPosition::new(x + width / 2.0, y + height / 2.0),
        );
        assert_eq!(
            crate::ui_overlays::first_message_expires_in_ms(),
            None,
            "a pill under the pointer on {what} asks for no expiry"
        );
        leave_the_pill(&app);
        stays_about(7_800, 8_200);
    }
}

#[test]
fn a_pill_under_the_pointer_is_held_through_a_projection_and_starts_over_when_the_pointer_leaves() {
    let (app, _host) = library_window(443.0, 900.0);
    crate::ui_overlays::wire_pill_hold(&app);
    crate::ui_overlays::show_notice(&app, "Copied 01 Waterloo.mp3 to the clipboard");
    advance(16);
    move_pointer(&app, pill_point(&app));
    project_the_screen(&app);
    assert_eq!(
        crate::ui_overlays::first_message_expires_in_ms(),
        None,
        "the pill keeps the stop the pointer gave it through a projection"
    );
    leave_the_pill(&app);
    assert!(
        crate::ui_overlays::first_message_expires_in_ms().is_some(),
        "the pointer left the pill, so its whole visible time has to start over"
    );
    // The notice's own visible time is 2 s plus 60 ms for each of its 39 characters, which is 4340 ms.
    stays_about(4_000, 4_400);
}

#[test]
fn a_projection_does_not_release_a_pill_the_pointer_stays_on() {
    let (app, _host) = library_window(443.0, 900.0);
    crate::ui_overlays::wire_pill_hold(&app);
    crate::ui_overlays::show_notice(&app, "Copied 01 Waterloo.mp3 to the clipboard");
    advance(16);
    move_pointer(&app, pill_point(&app));
    // A release at every projection would restart the pill's time at every one of them, which a sweep would do four
    // times a second for as long as it runs, so the stop has to survive each projection rather than be given again.
    for round in 0..3 {
        project_the_screen(&app);
        assert_eq!(
            crate::ui_overlays::first_message_expires_in_ms(),
            None,
            "projection {round} left the pill under the pointer held"
        );
    }
    assert_eq!(
        toast_texts(&app),
        ["Copied 01 Waterloo.mp3 to the clipboard"],
        "the pill under the pointer is still drawn after the projections"
    );
}

#[test]
fn a_pill_whose_undo_control_holds_focus_is_held_through_a_projection_and_starts_over_when_focus_leaves()
 {
    let (app, _host) = library_window(443.0, 900.0);
    crate::ui_overlays::wire_pill_hold(&app);
    crate::ui_overlays::show_undo(
        &app,
        "Moved 01 Waterloo.mp3 to the trash",
        std::path::PathBuf::from("/nonexistent-library/Abba/01 Waterloo.mp3"),
    );
    advance(16);
    let mut reached = false;
    for _ in 0..40 {
        tap(&app, "Tab");
        if focus_label(&app) == "feedback-action" {
            reached = true;
            break;
        }
    }
    assert!(reached, "Tab reaches the pill's Undo control");
    project_the_screen(&app);
    assert_eq!(
        focus_label(&app),
        "feedback-action",
        "the projection leaves focus on the pill's Undo control"
    );
    assert_eq!(
        crate::ui_overlays::first_message_expires_in_ms(),
        None,
        "the pill keeps the stop focus gave it through a projection"
    );
    tap(&app, "Tab");
    assert_eq!(
        focus_label(&app),
        "feedback-dismiss",
        "the next stop is still inside the same pill after a projection"
    );
    assert_eq!(
        crate::ui_overlays::first_message_expires_in_ms(),
        None,
        "focus anywhere inside the pill keeps its whole time"
    );
    tap(&app, "Tab");
    assert_ne!(
        focus_label(&app),
        "feedback-dismiss",
        "another Tab leaves the pill"
    );
    let left = crate::ui_overlays::first_message_expires_in_ms()
        .expect("the pill is timed again once focus has left it");
    assert!(
        (7_800..=8_200).contains(&left),
        "the whole visible time starts again once focus left, but it has {left} ms left"
    );
}

#[test]
fn a_notice_that_replaces_the_pill_under_the_pointer_is_held_too() {
    let (app, _host) = library_window(443.0, 900.0);
    crate::ui_overlays::wire_pill_hold(&app);
    crate::ui_overlays::show_notice(&app, "Copied 01 Waterloo.mp3 to the clipboard");
    advance(16);
    move_pointer(&app, pill_point(&app));
    // A second confirmation replaces the message the pointer is still on: the card stays where it is, and the message
    // behind it is a new one that the user has not been told about yet.
    crate::ui_overlays::show_notice(&app, "Copied 02 Waterloo.mp3 to the clipboard");
    advance(16);
    assert_eq!(
        crate::ui_overlays::first_message_expires_in_ms(),
        None,
        "the message that replaced the pill under the pointer is held too"
    );
    leave_the_pill(&app);
    assert!(
        crate::ui_overlays::first_message_expires_in_ms().is_some(),
        "the pointer left the replaced pill, so its whole visible time has to start over"
    );
    stays_about(4_000, 4_400);
}
