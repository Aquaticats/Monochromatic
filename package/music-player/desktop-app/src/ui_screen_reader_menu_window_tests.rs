//! Window tests of what a screen reader is given in the song menu (D197).
//!
//! What:
//! the tests open the menu of a track with real keys and with the pointer,
//! ask the focused element for its role,
//! name and description,
//! and check that each move focuses the next entry and closing restores the element that had the keyboard before.
//! Why:
//! before this the menu kept the keyboard on a plain focus scope with no accessible role,
//! so a screen reader heard only a frame and nothing as the ring moved.
//! Only the focused element's own answers prove what a screen reader is given.

use i_slint_backend_testing::{
    AccessibleLiveness,
    AccessibleRole,
    ElementHandle,
    ElementQuery,
};
use i_slint_core::accessibility::{
    AccessibleStringProperty,
    accessible_descendents,
    accessible_focus_delegate_position,
    nearest_accessible_item,
};
use i_slint_core::window::WindowInner;
use slint::ComponentHandle;
use slint::Model;
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};

use crate::AppWindow;
use crate::ui_test_support::{
    advance,
    chord,
    focus_label,
    focused_accessible,
    fresh_window_at,
    load_library,
    settle,
    tap,
};

/// What:
/// `entry_label` gives the spoken name of the menu entry at `index`,
/// built from the menu's own model,
/// with the inline value after a comma when there is one.
/// Why:
/// a test compares the focused element's name with what the menu draws,
/// not with a hand-written copy that would drift from the menu rows.
fn entry_label(
    app: &AppWindow,
    index: usize,
) -> String {
    let items = app.get_menu_items();
    let item = items
        .row_data(index)
        .expect("the menu has an entry at this index");
    return if item.value.is_empty() {
        item.label.to_string()
    } else {
        format!("{}, {}", item.label, item.value)
    };
}

/// What:
/// `focused_entry_description` resolves the focus item to the accessible menu entry,
/// including the description the entry gives its shortcut.
/// Why:
/// the focused element's own description must still name the key that runs it.
fn focused_entry_description(app: &AppWindow) -> Option<String> {
    let inner = WindowInner::from_pub(app.window());
    let label = focus_label(app);
    let Some(focused) = inner.focus_item.borrow().upgrade() else {
        panic!("no focused item while the focus label is {label:?}");
    };
    let parent = nearest_accessible_item(focused);
    let delegated = accessible_focus_delegate_position(&parent)
        .and_then(|position| return accessible_descendents(&parent).nth(position));
    let entry = delegated.unwrap_or(parent);
    return entry
        .accessible_string_property(AccessibleStringProperty::Description)
        .map(|text| return text.to_string());
}

/// What:
/// `check_menu_stop` checks the menu's accessible container:
/// it groups the entries,
/// carries the song's name,
/// announces that name politely when the menu appears,
/// and delegates focus to the highlighted entry (or the first entry before any key).
/// Why:
/// Slint has no menu role;
/// the group named with the song title is what gives assistive technology what the menu belongs to.
fn check_menu_stop(app: &AppWindow) {
    let title = app.get_menu_title().to_string();
    assert!(!title.trim().is_empty(), "the menu names its song");
    let stop = ElementQuery::from_root(app)
        .match_descendants()
        .match_accessible_role(AccessibleRole::Groupbox)
        .match_accessible_label(title.as_str())
        .find_first()
        .expect("the menu's accessible group");
    assert_eq!(
        stop.accessible_role(),
        Some(AccessibleRole::Groupbox),
        "the menu container is a named group"
    );
    assert_eq!(
        stop.accessible_label().as_deref(),
        Some(title.as_str()),
        "the group carries the song's name"
    );
    assert_ne!(
        stop.accessible_live_region(),
        Some(AccessibleLiveness::Polite),
        "a live region passes on to every entry, and a screen reader then says entries that have no ring"
    );
    let named_in_menu = stop
        .query_descendants()
        .match_accessible_label(title.as_str())
        .find_all()
        .len();
    assert_eq!(
        named_in_menu, 0,
        "the song's name is given once, on the group and not on the drawn heading too"
    );
}

/// What:
/// `first_visible_row_center` returns a point inside the first visible track row of the two-pane layout.
/// Why:
/// the pointer path opens the menu at that point and must take the keyboard the same way.
fn first_visible_row_center(app: &AppWindow) -> (f32, f32) {
    let rows: Vec<ElementHandle> =
        ElementHandle::find_by_element_id(app, "TrackListPane::row-touch").collect();
    let pane_start = app.window().size().to_logical(1.0).width / 2.0;
    let row = rows
        .iter()
        .find(|row| {
            let position = row.absolute_position();
            let size = row.size();
            return position.x >= pane_start && size.width > 0.0;
        })
        .expect("a visible track row");
    let position = row.absolute_position();
    let size = row.size();
    return (
        position.x + size.width / 2.0,
        position.y + size.height / 2.0,
    );
}

#[test]
fn the_song_menu_gives_the_song_and_first_entry_and_each_move_makes_the_new_entry_focused() {
    let (app, _host) = fresh_window_at(1200.0, 800.0);
    load_library(&app);
    advance(64);
    chord(&app, &["Alt"], "2");
    advance(64);
    tap(&app, "Down");
    advance(64);
    let before_label = focus_label(&app);
    let before_spoken = focused_accessible(&app);
    tap(&app, "Menu");
    advance(32);
    assert!(app.get_menu_open(), "the Menu key opened the menu");
    check_menu_stop(&app);
    let first = entry_label(&app, 0);
    let (role, spoken) = focused_accessible(&app);
    assert_eq!(role, AccessibleRole::Button, "the first entry is a button");
    assert_eq!(
        spoken.as_deref(),
        Some(first.as_str()),
        "the first entry is the focused element"
    );
    assert_eq!(
        spoken
            .as_deref()
            .unwrap_or_default()
            .matches(first.as_str())
            .count(),
        1,
        "the first entry is said once"
    );
    let first_entry = app.get_menu_items().row_data(0).expect("the first entry");
    assert_eq!(
        focused_entry_description(&app).as_deref(),
        Some(first_entry.shortcut.as_str()),
        "the first entry keeps its shortcut as its description"
    );
    // Down moves the focused element to the next entry, once.
    tap(&app, "Down");
    advance(32);
    let second = entry_label(&app, 1);
    let (second_role, second_spoken) = focused_accessible(&app);
    assert_eq!(second_role, AccessibleRole::Button);
    assert_eq!(
        second_spoken.as_deref(),
        Some(second.as_str()),
        "Down focuses the second entry"
    );
    assert_eq!(
        second_spoken
            .as_deref()
            .unwrap_or_default()
            .matches(second.as_str())
            .count(),
        1,
        "the second entry is said once"
    );
    // A second Down moves to the third entry, the same move that gave Orca nothing.
    tap(&app, "Down");
    advance(32);
    let third = entry_label(&app, 2);
    let (third_role, third_spoken) = focused_accessible(&app);
    assert_eq!(third_role, AccessibleRole::Button);
    assert_eq!(
        third_spoken.as_deref(),
        Some(third.as_str()),
        "Down focuses the third entry"
    );
    assert!(
        third.starts_with("File details"),
        "the third entry is File details with its value, said {third}"
    );
    assert_eq!(
        third_spoken
            .as_deref()
            .unwrap_or_default()
            .matches(third.as_str())
            .count(),
        1,
        "the third entry is said once"
    );
    // Up returns to the second entry and makes it the focused element again.
    tap(&app, "Up");
    advance(32);
    let (returned_role, returned_spoken) = focused_accessible(&app);
    assert_eq!(returned_role, AccessibleRole::Button);
    assert_eq!(
        returned_spoken.as_deref(),
        Some(second.as_str()),
        "Up focuses the second entry again"
    );
    // Escape closes the menu, and the track row that had the keyboard before has it again and is said.
    tap(&app, "Escape");
    advance(32);
    assert!(!app.get_menu_open(), "Escape closed the menu");
    assert_eq!(
        focus_label(&app),
        before_label,
        "the track list holds the keyboard again"
    );
    assert_eq!(
        focused_accessible(&app),
        before_spoken,
        "the track row that had the keyboard before is spoken again"
    );
}

#[test]
fn choosing_a_menu_entry_returns_the_keyboard_and_the_spoken_element_to_where_it_was() {
    let (app, _host) = fresh_window_at(1200.0, 800.0);
    load_library(&app);
    advance(64);
    chord(&app, &["Alt"], "2");
    advance(64);
    tap(&app, "Down");
    advance(64);
    let before_label = focus_label(&app);
    let before_spoken = focused_accessible(&app);
    tap(&app, "Menu");
    advance(32);
    assert!(app.get_menu_open());
    let first = entry_label(&app, 0);
    assert_eq!(
        focused_accessible(&app),
        (AccessibleRole::Button, Some(first)),
        "the menu opens on its first entry"
    );
    tap(&app, "Down");
    advance(32);
    tap(&app, "Enter");
    advance(32);
    assert!(
        !app.get_menu_open(),
        "Enter chose a row and closed the menu"
    );
    assert_eq!(
        focus_label(&app),
        before_label,
        "the track list holds the keyboard again"
    );
    assert_eq!(
        focused_accessible(&app),
        before_spoken,
        "the track row that had the keyboard before is spoken again"
    );
}

#[test]
fn a_menu_opened_by_the_pointer_gives_the_song_and_its_first_entry_while_the_ring_waits_for_a_key()
{
    let (app, _host) = fresh_window_at(1200.0, 800.0);
    load_library(&app);
    advance(64);
    let (x, y) = first_visible_row_center(&app);
    let position = slint::LogicalPosition::new(x, y);
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Right,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position,
        button: PointerEventButton::Right,
    });
    settle();
    advance(32);
    assert!(app.get_menu_open(), "a right click opened the menu");
    assert_eq!(
        app.get_menu_ring(),
        -1,
        "no row is highlighted after a pointer open"
    );
    check_menu_stop(&app);
    let first = entry_label(&app, 0);
    assert_eq!(
        focused_accessible(&app),
        (AccessibleRole::Button, Some(first)),
        "the first entry is given even before a key highlights it"
    );
    tap(&app, "Down");
    advance(32);
    assert_eq!(
        app.get_menu_ring(),
        0,
        "a key then highlights the first row"
    );
    let second = entry_label(&app, 1);
    tap(&app, "Down");
    advance(32);
    assert_eq!(
        focused_accessible(&app),
        (AccessibleRole::Button, Some(second)),
        "the ring moves to the second entry and it is the focused element"
    );
}
