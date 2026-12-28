//! The app in a short window (D162):
//! when the deck stands for itself and when a round button stands for it,
//! what a press,
//! a wheel turn and the keyboard do while it is open,
//! and what stays reachable.

/// What:
///     `ElementHandle` finds elements of a running window by their accessible label or markup id.
/// Why:
///     The tests read where things stand and press them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { screen } from '@testing-library/dom';
/// ```
use i_slint_backend_testing::{
    ElementHandle,
    ElementQuery,
};
/// What:
///     `ComponentHandle` gives a window its `window` and `global` methods.
/// Why:
///     The tests size the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use slint::ComponentHandle;
/// What:
///     `WindowEvent` is what a window system tells a window.
/// Why:
///     The tests press and scroll as a pointer does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WindowEvent = PointerEvent | WheelEvent;
/// ```
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
/// What:
///     `LogicalPosition` and `LogicalSize` are a point and a size in the window's own units.
/// Why:
///     Presses and window sizes are given in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Point = { x: number; y: number };
/// ```
use slint::{
    LogicalPosition,
    LogicalSize,
};

/// The window under test.
use crate::AppWindow;
/// The test support that builds it with a recording host.
use crate::ui_test_support::{
    RecordingHost,
    advance,
    focus_label,
    fresh_window_at,
    load_library,
    tap,
};

/// The window of the owner's report,
/// which is short.
const SHORT: (f32, f32) = (370.0, 427.0);
/// A window with room for the deck and the list.
const TALL: (f32, f32) = (370.0, 760.0);
/// Longer than the longest motion with its delay.
const SETTLED_MS: u64 = 600;
/// The height of the top row of the narrow window and of the headers of the wide one.
const TOP_ROW: f32 = 56.0;
/// Two track rows of a title and its line.
const TWO_ROWS: f32 = 144.0;
/// How much more room a short window has to gain before the deck comes back.
const SLACK: f32 = 8.0;
/// The button's name begins so.
const BUTTON_NAME: &str = "Playback controls.";

/// The window with a library at a size,
/// settled.
fn app_at((width, height): (f32, f32)) -> (AppWindow, std::rc::Rc<RecordingHost>) {
    let (app, host) = fresh_window_at(width, height);
    load_library(&app);
    advance(SETTLED_MS);
    host.clear();
    return (app, host);
}

/// Sizes the window and lets the change and the motion finish.
fn size(
    app: &AppWindow,
    (width, height): (f32, f32),
) {
    app.window().set_size(LogicalSize::new(width, height));
    advance(1);
    advance(SETTLED_MS);
}

/// The shown elements whose accessible label begins with `start`.
fn named(
    app: &AppWindow,
    start: &str,
) -> Vec<ElementHandle> {
    let wanted = start.to_owned();
    return ElementQuery::from_root(app)
        .match_descendants()
        .match_predicate(move |element| {
            return element
                .accessible_label()
                .is_some_and(|label| return label.starts_with(&wanted));
        })
        .find_all();
}

/// The button,
/// where it is shown.
fn button(app: &AppWindow) -> Option<ElementHandle> {
    return named(app, BUTTON_NAME).into_iter().next();
}

/// Left,
/// top,
/// width and height of an element.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// Every shown deck's top and height:
/// the laid-out ones and the one in the card.
fn decks(app: &AppWindow) -> Vec<(f32, f32, f32, f32)> {
    return ElementHandle::find_by_element_type_name(app, "TransportDeck")
        .map(|deck| return box_of(&deck))
        .collect();
}

/// Presses at a point as a pointer does,
/// the window system telling the deck first.
fn press(
    app: &AppWindow,
    x: f32,
    y: f32,
) {
    let position = LogicalPosition::new(x, y);
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    app.invoke_deck_pointer(x, y);
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position,
        button: PointerEventButton::Left,
    });
    advance(1);
}

/// Opens the deck by pressing the button and waits for it to arrive.
fn open(app: &AppWindow) {
    let (x, y, width, height) = box_of(&button(app).expect("the button is shown"));
    press(app, x + width / 2.0, y + height / 2.0);
    advance(SETTLED_MS);
    assert!(app.get_deck_open(), "the press opens the deck");
}

#[test]
fn a_tall_window_has_the_deck_in_its_place_and_no_button() {
    for window in [TALL, (900.0, 600.0), (480.0, 600.0)] {
        let (app, _host) = app_at(window);
        assert!(!app.get_deck_short(), "{window:?}");
        assert!(button(&app).is_none(), "{window:?}");
        assert_eq!(
            decks(&app).len(),
            1,
            "{window:?}: the laid-out deck alone is shown"
        );
        let (_, top, _, height) = decks(&app)[0];
        assert!(
            (top + height - window.1).abs() < 0.5,
            "{window:?} {top} {height}"
        );
    }
}

#[test]
fn a_window_is_short_when_the_deck_would_leave_less_than_two_rows_and_keeps_its_form_at_the_limit()
{
    for width in [370.0, 480.0, 900.0] {
        let (app, _host) = app_at((width, 800.0));
        let (_, _, _, deck_height) = decks(&app)[0];
        let limit = TOP_ROW + deck_height + TWO_ROWS;
        size(&app, (width, limit));
        assert!(!app.get_deck_short(), "{width}: two rows fit at {limit}");
        size(&app, (width, limit - 1.0));
        assert!(
            app.get_deck_short(),
            "{width}: less than two rows at {}",
            limit - 1.0
        );
        assert!(button(&app).is_some(), "{width}: the button is shown");
        assert_eq!(
            decks(&app).len(),
            0,
            "{width}: no deck is shown beside the button"
        );
        for back in [limit, limit - 1.0, limit + SLACK - 1.0] {
            size(&app, (width, back));
            assert!(app.get_deck_short(), "{width}: stays short at {back}");
        }
        size(&app, (width, limit + SLACK));
        assert!(!app.get_deck_short(), "{width}: the deck comes back");
        size(&app, (width, limit));
        assert!(!app.get_deck_short(), "{width}: and stays");
        assert_eq!(decks(&app).len(), 1);
        assert!(button(&app).is_none());
    }
}

#[test]
fn a_window_resized_across_the_limit_takes_the_deck_over_by_the_motion() {
    for width in [370.0, 900.0] {
        let (app, _host) = app_at((width, 760.0));
        let laid_out = decks(&app)[0];
        app.window().set_size(LogicalSize::new(width, 400.0));
        advance(1);
        advance(150);
        let shrinking = decks(&app);
        assert_eq!(
            shrinking.len(),
            1,
            "{width}: the card travels {shrinking:?}"
        );
        advance(SETTLED_MS);
        assert!(decks(&app).is_empty(), "{width}: it arrives at the button");
        app.window().set_size(LogicalSize::new(width, 760.0));
        advance(1);
        advance(150);
        let growing = decks(&app);
        assert_eq!(growing.len(), 1, "{width}");
        assert!(
            !app.get_deck_in_place(),
            "{width}: still on the way {growing:?}"
        );
        advance(SETTLED_MS);
        assert!(app.get_deck_in_place(), "{width}: arrived");
        let settled = decks(&app)[0];
        for (one, other) in [
            (settled.0, laid_out.0),
            (settled.1, laid_out.1),
            (settled.2, laid_out.2),
            (settled.3, laid_out.3),
        ] {
            assert!(
                (one - other).abs() < 1.0,
                "{width}: it ends where the deck stands {settled:?} {laid_out:?}"
            );
        }
    }
}

#[test]
fn a_press_beside_the_open_deck_closes_it_and_plays_the_row_it_hits() {
    let (app, host) = app_at(SHORT);
    open(&app);
    // The first row, above the card.
    let card = decks(&app)[0];
    let row_middle = TOP_ROW + 30.0;
    assert!(
        card.1 > row_middle,
        "the card leaves the first row in view {card:?}"
    );
    press(&app, 100.0, row_middle);
    assert!(!app.get_deck_open(), "the press closes the deck");
    assert!(
        host.sent_texts()
            .iter()
            .any(|sent| return sent.starts_with("select")),
        "{:?}",
        host.sent_texts()
    );
}

#[test]
fn a_scroll_beside_the_open_deck_closes_it_and_moves_the_list() {
    let (app, _host) = app_at((370.0, 360.0));
    load_many(&app);
    open(&app);
    let before = app.global::<crate::TrackLayout>().get_scroll_y();
    app.invoke_deck_pointer(100.0, TOP_ROW + 4.0);
    app.window().dispatch_event(WindowEvent::PointerScrolled {
        position: LogicalPosition::new(100.0, TOP_ROW + 4.0),
        delta_x: 0.0,
        delta_y: -120.0,
    });
    advance(SETTLED_MS);
    assert!(!app.get_deck_open(), "the scroll closes the deck");
    assert!(
        app.global::<crate::TrackLayout>().get_scroll_y() < before,
        "and moves the list"
    );
}

/// Fills the list with more rows than a short window shows.
fn load_many(app: &AppWindow) {
    let names: Vec<String> = (0..40)
        .map(|index| return format!("{index:02} Song.flac"))
        .collect();
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(app, &music_player::command::Update::Library(paths.into()));
    crate::ui_screen::apply_update(app, &music_player::command::Update::Queue(names.into()));
    advance(SETTLED_MS);
}

#[test]
fn the_keyboard_opens_the_button_stays_in_the_deck_and_escape_closes() {
    let (app, host) = app_at(SHORT);
    let deck_stops = ["seek", "previous", "play", "next", "mode-group"];
    // Closed, Tab goes round every stop of the window and meets none of the hidden deck's.
    let mut seen: Vec<String> = Vec::new();
    for _ in 0..20 {
        tap(&app, "Tab");
        seen.push(focus_label(&app));
    }
    assert!(
        seen.iter().any(|label| return label == "deck-button"),
        "{seen:?}"
    );
    assert!(
        !seen
            .iter()
            .any(|label| return deck_stops.contains(&label.as_str())),
        "{seen:?}"
    );
    while focus_label(&app) != "deck-button" {
        tap(&app, "Tab");
    }
    tap(&app, "Enter");
    advance(SETTLED_MS);
    assert!(app.get_deck_open());
    assert_eq!(focus_label(&app), "play", "the focus is in the deck");
    let round: Vec<String> = (0..5)
        .map(|_| {
            tap(&app, "Tab");
            return focus_label(&app);
        })
        .collect();
    assert_eq!(
        round,
        ["next", "mode-group", "seek", "previous", "play"],
        "Tab goes round the deck"
    );
    tap(&app, "Backtab");
    tap(&app, "Backtab");
    tap(&app, "Backtab");
    assert_eq!(focus_label(&app), "mode-group", "and back round it");
    tap(&app, "Escape");
    advance(SETTLED_MS);
    assert!(!app.get_deck_open(), "Escape closes");
    assert_eq!(
        focus_label(&app),
        "deck-button",
        "and the button has the focus"
    );
    host.clear();
    tap(&app, " ");
    advance(1);
    assert!(app.get_deck_open(), "Space on the button presses it");
}

#[test]
fn a_shortcut_works_without_opening() {
    let (app, host) = app_at(SHORT);
    tap(&app, " ");
    assert!(!app.get_deck_open());
    assert!(!host.sent_texts().is_empty(), "Space plays or pauses");
}

#[test]
fn the_button_tells_a_screen_reader_what_plays_and_an_open_deck_is_told_as_ever() {
    let (app, _host) = app_at(SHORT);
    let label = button(&app)
        .and_then(|element| return element.accessible_label())
        .expect("a name");
    assert!(
        label.contains("Paused: ") && label.contains("Play in order."),
        "{label}"
    );
    assert_eq!(
        button(&app)
            .and_then(|element| return element.accessible_description())
            .as_deref(),
        Some("Opens the playback controls")
    );
    assert!(
        named(&app, "Play in order").is_empty(),
        "no hidden control is told"
    );
    app.set_playing(true);
    advance(1);
    let playing = button(&app)
        .and_then(|element| return element.accessible_label())
        .expect("a name");
    assert!(playing.contains("Playing: "), "{playing}");
    open(&app);
    assert!(
        !named(&app, "Play in order").is_empty(),
        "the open deck's controls are told"
    );
    assert!(button(&app).is_none());
}

#[test]
fn reduced_motion_shows_and_hides_the_deck_at_once() {
    let (app, _host) = app_at(SHORT);
    app.set_reduced_motion(true);
    let (x, y, width, height) = box_of(&button(&app).expect("the button"));
    press(&app, x + width / 2.0, y + height / 2.0);
    let at_once = decks(&app)[0];
    advance(SETTLED_MS);
    assert_eq!(decks(&app)[0], at_once);
    tap(&app, "Escape");
    advance(1);
    assert!(decks(&app).is_empty());
}

/// D172 on every system:
/// the system asks for less motion,
/// which on Windows also tells Slint to drop animations,
/// and the deck is there at once while the Settings pane's fade still takes its time.
#[test]
fn with_less_motion_a_small_animation_takes_its_time_and_the_deck_does_not() {
    let (app, _host) = app_at(SHORT);
    let _keeper = crate::system_motion::keep_small_animations();
    i_slint_backend_testing::set_motion_preference(
        i_slint_backend_testing::MotionPreference::Reduced,
    );
    crate::system_motion::answered(&app, true);
    advance(1);

    app.set_settings_selected(1);
    advance(75);
    let half_way = app.get_settings_pane_opacity();
    assert!(
        half_way > 0.0 && half_way < 1.0,
        "the fade is under way: {half_way}"
    );

    // The button's face stands on the card for as long as the deck is on its way.
    let faces = || return ElementHandle::find_by_element_type_name(&app, "RoundButtonFace").count();
    assert_eq!(faces(), 1, "the closed button's face");
    let (x, y, width, height) = box_of(&button(&app).expect("the button"));
    press(&app, x + width / 2.0, y + height / 2.0);
    assert!(app.get_deck_open(), "the press opens the deck");
    assert_eq!(faces(), 0, "the deck is there at once");
}

#[test]
fn a_message_stands_above_the_button_and_above_the_open_card() {
    let (app, _host) = app_at(SHORT);
    crate::ui_overlays::show_error(&app, "A message.");
    advance(SETTLED_MS);
    let message = |window: &AppWindow| {
        return box_of(
            &ElementHandle::find_by_element_id(window, "FeedbackOverlay::card")
                .next()
                .expect("a message"),
        );
    };
    let (_, button_top, _, _) = box_of(&button(&app).expect("the button"));
    let closed = message(&app);
    assert!(closed.1 + closed.3 <= button_top, "{closed:?} {button_top}");
    open(&app);
    let card = decks(&app)[0];
    let opened = message(&app);
    assert!(
        opened.1 + opened.3 <= card.1 || opened.1 <= 8.5,
        "{opened:?} {card:?}"
    );
}

#[test]
fn the_last_row_scrolls_clear_of_the_button() {
    for window in [SHORT, (900.0, 360.0)] {
        let (app, _host) = app_at(window);
        load_many(&app);
        let (_, button_top, _, _) = box_of(&button(&app).expect("the button"));
        for _ in 0..100 {
            app.window().dispatch_event(WindowEvent::PointerScrolled {
                position: LogicalPosition::new(window.0 - 100.0, TOP_ROW + 40.0),
                delta_x: 0.0,
                delta_y: -200.0,
            });
            advance(100);
        }
        if window.0 < 600.0 {
            let last = named(&app, "39 Song")
                .into_iter()
                .next()
                .expect("the last row is shown");
            let (_, top, _, height) = box_of(&last);
            assert!(
                top + height <= button_top + 0.5,
                "{window:?} {top} {height} {button_top}"
            );
        }
    }
}

#[test]
fn a_card_taller_than_the_window_brings_every_control_into_view() {
    let (app, _host) = app_at((360.0, 240.0));
    let (x, y, width, height) = box_of(&button(&app).expect("the button"));
    press(&app, x + width / 2.0, y + height / 2.0);
    advance(SETTLED_MS);
    // Each control the keyboard goes to scrolls into the window.
    // The mode control is higher than this card, so it shows the segment that is selected, which the arrows move.
    for (stop, mode, control, segment) in [
        ("next", 1, "Next", None),
        (
            "mode-group",
            3,
            "Shuffle all folders",
            Some("TransportDeck::seg-3"),
        ),
        (
            "mode-group",
            0,
            "Repeat track",
            Some("TransportDeck::seg-0"),
        ),
        ("mode-group", 2, "Shuffle ", Some("TransportDeck::seg-2")),
        (
            "mode-group",
            1,
            "Play in order",
            Some("TransportDeck::seg-1"),
        ),
        ("previous", 1, "Previous", None),
        ("play", 1, "Play", None),
    ] {
        while focus_label(&app) != stop {
            tap(&app, "Tab");
        }
        app.set_playback_mode(mode);
        advance(SETTLED_MS);
        let drawn = match segment {
            Some(id) => ElementHandle::find_by_element_id(&app, id)
                .next()
                .unwrap_or_else(|| panic!("{control} is drawn")),
            None => named(&app, control)
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("{control} is drawn")),
        };
        let (_, top, _, tall) = box_of(&drawn);
        assert!(
            top >= -0.5 && top + tall <= 240.5,
            "{control}: {top} {tall}"
        );
    }
}

#[test]
fn the_open_deck_leaves_the_top_row_uncovered_where_it_would_fill_the_window() {
    // The smallest window, where the whole deck is taller than what the top row leaves, and a low wide one.
    for window in [(360.0, 360.0), (900.0, 300.0)] {
        let (app, _host) = app_at(window);
        open(&app);
        let (_, top, _, _) = decks(&app)[0];
        assert!(
            top >= TOP_ROW - 0.5,
            "{window:?}: the card begins under the top row {top}"
        );
    }
    let (app, _host) = app_at((360.0, 360.0));
    open(&app);
    // The keyboard goes round the five stops, and each control scrolls into the card.
    // Here the whole mode control fits the card, so every segment of it shows at once.
    for (stop, control, segment) in [
        ("next", "Next", None),
        ("mode-group", "Repeat track", Some("TransportDeck::seg-0")),
        (
            "mode-group",
            "Shuffle all folders",
            Some("TransportDeck::seg-3"),
        ),
        ("seek", "Track position", None),
        ("previous", "Previous", None),
        ("play", "Play", None),
    ] {
        while focus_label(&app) != stop {
            tap(&app, "Tab");
        }
        advance(SETTLED_MS);
        let drawn = match segment {
            Some(id) => ElementHandle::find_by_element_id(&app, id)
                .next()
                .unwrap_or_else(|| panic!("{control} is drawn")),
            None => named(&app, control)
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("{control} is drawn")),
        };
        let (_, top, _, tall) = box_of(&drawn);
        assert!(
            top >= TOP_ROW - 0.5 && top + tall <= 360.5,
            "{control}: {top} {tall}"
        );
    }
    let (x, y, width, height) = box_of(
        &named(&app, "Settings")
            .into_iter()
            .next()
            .expect("the header's button"),
    );
    assert!(
        y + height <= TOP_ROW + 0.5,
        "it stands in the top row {y} {height}"
    );
    press(&app, x + width / 2.0, y + height / 2.0);
    advance(SETTLED_MS);
    assert!(
        !app.get_deck_open(),
        "a press on the top row closes the deck"
    );
    assert_eq!(app.get_route(), 2, "and opens Settings, as it always does");
}

#[test]
fn a_press_where_the_button_will_stand_while_the_deck_still_travels_back_is_the_lists() {
    let (app, _host) = app_at(SHORT);
    let (x, y, width, height) = box_of(&button(&app).expect("the button"));
    open(&app);
    tap(&app, "Escape");
    advance(10);
    press(&app, x + width / 2.0, y + height / 2.0);
    advance(SETTLED_MS);
    assert!(!app.get_deck_open(), "it does not open again");
}

#[test]
fn the_deck_opens_in_the_place_and_at_the_size_of_a_tall_windows_deck() {
    for (width, short, tall) in [(370.0, 427.0, 800.0), (900.0, 360.0, 800.0)] {
        let (app, host) = app_at((width, tall));
        let laid_out = decks(&app)[0];
        size(&app, (width, short));
        let column = if app.get_unfolded() {
            width / 2.0
        } else {
            width
        };
        let (x, y, button_width, button_height) = box_of(&button(&app).expect("the button"));
        assert!(
            (x + button_width + 16.0 - column).abs() < 0.5
                && (y + button_height + 16.0 - short).abs() < 0.5,
            "{width}: lower right of the deck's area {x} {y}"
        );
        open(&app);
        let opened = decks(&app)[0];
        assert!(
            (opened.0 - laid_out.0).abs() < 0.5
                && (opened.2 - laid_out.2).abs() < 0.5
                && (opened.3 - laid_out.3).abs() < 0.5,
            "{width}: {opened:?} {laid_out:?}"
        );
        assert!(
            (opened.1 + opened.3 - short).abs() < 0.5,
            "{width}: at the foot {opened:?}"
        );
        host.clear();
        if app.get_unfolded() {
            // The right column is beside the deck.
            press(&app, width - 100.0, TOP_ROW + 30.0);
            assert!(!app.get_deck_open(), "a press in the right column closes");
            assert!(
                host.sent_texts()
                    .iter()
                    .any(|sent| return sent.starts_with("select")),
                "{:?}",
                host.sent_texts()
            );
        }
    }
}

#[test]
fn only_the_list_under_the_button_keeps_room_at_its_end() {
    let (app, _host) = app_at((900.0, 360.0));
    load_many(&app);
    for _ in 0..100 {
        app.window().dispatch_event(WindowEvent::PointerScrolled {
            position: LogicalPosition::new(800.0, TOP_ROW + 40.0),
            delta_x: 0.0,
            delta_y: -200.0,
        });
        advance(100);
    }
    let (_, top, _, height) = box_of(
        &named(&app, "39 Song")
            .into_iter()
            .next()
            .expect("the last row is shown"),
    );
    assert!(
        (top + height - 360.0).abs() < 0.5,
        "the track list keeps its whole height {top} {height}"
    );
}

#[test]
fn search_hides_the_button_where_it_covers_the_deck_and_nowhere_else() {
    for (window, shown) in [(SHORT, false), ((900.0, 360.0), true)] {
        let (app, _host) = app_at(window);
        open(&app);
        crate::ui_search::open_search_route(&app);
        advance(SETTLED_MS);
        assert!(
            !app.get_deck_open(),
            "{window:?}: leaving the player page closes the deck"
        );
        assert_eq!(button(&app).is_some(), shown, "{window:?}");
    }
}

#[test]
fn a_ringed_row_stays_clear_of_the_button() {
    let (app, _host) = app_at(SHORT);
    load_many(&app);
    let (_, button_top, _, _) = box_of(&button(&app).expect("the button"));
    while focus_label(&app) != "track-list" {
        tap(&app, "Tab");
    }
    tap(&app, "End");
    advance(SETTLED_MS);
    let last = named(&app, "39 Song")
        .into_iter()
        .next()
        .expect("the last row is shown");
    let (_, top, _, height) = box_of(&last);
    assert!(
        top + height <= button_top + 0.5,
        "{top} {height} {button_top}"
    );
}

#[test]
fn the_last_folder_scrolls_clear_of_the_button_in_the_wide_form() {
    let (app, _host) = app_at((900.0, 360.0));
    let paths: Vec<std::path::PathBuf> = (0..30)
        .map(|index| {
            return std::path::PathBuf::from(format!(
                "/nonexistent-library/Folder {index:02}/a.flac"
            ));
        })
        .collect();
    let names: Vec<String> = (0..30)
        .map(|index| return format!("Folder {index:02}/a.flac"))
        .collect();
    crate::ui_screen::apply_update(&app, &music_player::command::Update::Library(paths.into()));
    crate::ui_screen::apply_update(&app, &music_player::command::Update::Queue(names.into()));
    advance(SETTLED_MS);
    let (_, button_top, _, _) = box_of(&button(&app).expect("the button"));
    for _ in 0..100 {
        app.window().dispatch_event(WindowEvent::PointerScrolled {
            position: LogicalPosition::new(200.0, TOP_ROW + 40.0),
            delta_x: 0.0,
            delta_y: -200.0,
        });
        advance(100);
    }
    let last = named(&app, "Folder 29")
        .into_iter()
        .next()
        .expect("the last folder is shown");
    let (_, top, _, height) = box_of(&last);
    assert!(
        top + height <= button_top + 0.5,
        "{top} {height} {button_top}"
    );
}
