//! Window tests of the rows a screen reader hears while the keyboard moves over the lists (D197).
//!
//! What:
//! the tests focus the track list and the folder names with the real list chords,
//! and move the ring with the real keys;
//! they ask the item that holds keyboard focus for its role,
//! name,
//! state and place,
//! resolving delegated focus the way AccessKit does;
//! the Search tests check that the result row the ring is on is the focused accessible element while the query
//! field keeps the keyboard for typing;
//! and one test scrolls the ring row out of view to check what a screen reader is given then.
//! Why:
//! a list can hold a million rows and draws only those in view,
//! so the list's stop delegates its focus to the drawn row that has the ring;
//! only the focused row's own role and name prove that the row is what a screen reader is told.

use std::path::PathBuf;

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
use music_player::command::Update;
use music_player::keymap::ShortcutAction;
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
};

use crate::AppWindow;
use crate::Focus;
use crate::ui_test_shortcuts::press;
use crate::ui_test_support::{
    advance,
    focus_label,
    focused_accessible,
    fresh_window_at,
    settle,
    tap,
};

/// What:
/// `SpokenRow` holds what a screen reader is given for the focused element when delegated focus is resolved.
/// Why:
/// each list test checks the row's role,
/// its name,
/// its description and its state together,
/// as AccessKit finds them,
/// and that no row is a toggle button.
struct SpokenRow {
    role: AccessibleRole,
    name: String,
    description: Option<String>,
    checkable: Option<bool>,
    checked: Option<bool>,
    item_selectable: Option<bool>,
    item_selected: Option<bool>,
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
/// `focused_row` asks the element that has keyboard focus for its accessible role and name through the shared
/// `focused_accessible` helper,
/// and for its state and place,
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
    let description = row
        .accessible_string_property(AccessibleStringProperty::Description)
        .map(|text| return text.to_string())
        .filter(|text| return !text.is_empty());
    let item_index = row
        .accessible_string_property(AccessibleStringProperty::ItemIndex)
        .and_then(|text| return text.parse::<usize>().ok());
    let item_count = row
        .accessible_string_property(AccessibleStringProperty::ItemCount)
        .and_then(|text| return text.parse::<usize>().ok());
    return SpokenRow {
        role,
        name,
        description,
        checkable: read_bool(&row, AccessibleStringProperty::Checkable),
        checked: read_bool(&row, AccessibleStringProperty::Checked),
        item_selectable: read_bool(&row, AccessibleStringProperty::ItemSelectable),
        item_selected: read_bool(&row, AccessibleStringProperty::ItemSelected),
        item_index,
        item_count,
    };
}

/// What:
/// `load_names` gives the window a queue of the given display names,
/// with the track at `playing` loaded.
/// Why:
/// the lists show whatever the engine reports,
/// so the tests report their own queues the way the app does.
fn load_names(
    app: &AppWindow,
    names: &[String],
    playing: Option<usize>,
) {
    let paths: Vec<PathBuf> = names
        .iter()
        .map(|name| return PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(app, &Update::Library(paths.into()));
    crate::ui_screen::apply_update(app, &Update::Queue(names.to_vec().into()));
    if let Some(index) = playing {
        crate::ui_screen::apply_update(
            app,
            &Update::NowPlaying {
                index: Some(index),
                name: names[index].clone(),
                duration: 200.0,
            },
        );
    }
    settle();
}

/// What:
/// `one_folder` names `count` tracks of one folder,
/// numbered from zero.
/// Why:
/// the track list tests need a long enough page to scroll when the ring moves by a page or to the end.
fn one_folder(count: usize) -> Vec<String> {
    return (0..count)
        .map(|number| return format!("Big/Track {number:05}.mp3"))
        .collect();
}

/// What:
/// `many_folders` names `count` folders in letter order,
/// each with one track.
/// Why:
/// the folder picker tests move the ring by keys and by a typed letter through several letters.
fn many_folders(count: usize) -> Vec<String> {
    let letters: [char; 3] = ['A', 'B', 'C'];
    return (0..count)
        .map(|number| {
            return format!(
                "{}band {number:03}/01 Song.mp3",
                letters[number * letters.len() / count]
            );
        })
        .collect();
}

/// What:
/// `search_view` builds `count` track results with spoken names of their own,
/// with the first one current and playing or paused as `playing` says.
/// Why:
/// the Search service answers on a worker thread;
/// the tests need the rows and their names at once.
fn search_view(
    count: usize,
    playing: bool,
) -> crate::ui_search_model::SearchView {
    use search_core::search_results::{
        SearchResult,
        SearchResultKind,
    };
    let results: Vec<SearchResult> = (0..count)
        .map(|position| {
            return SearchResult {
                kind: SearchResultKind::Track,
                name: format!("Lied {position:03}"),
                parent_context: None,
                index_in_library: Some(position),
                name_in_library: format!("Abba/Lied {position:03}.mp3"),
                folder_name: "Abba".to_owned(),
                tier: 0,
                name_highlights: Vec::new(),
                parent_highlights: Vec::new(),
            };
        })
        .collect();
    let rows: Vec<crate::ui_search_model::SearchRowView> = (0..count)
        .map(|position| {
            return crate::ui_search_model::SearchRowView {
                kind: 1,
                title: Vec::new(),
                parent: Vec::new(),
                has_parent: false,
                current: position == 0,
                playing: position == 0 && playing,
                spoken: format!("Lied {position:03}, Track, Abba"),
                index: i32::try_from(position).unwrap_or(0),
            };
        })
        .collect();
    return crate::ui_search_model::SearchView {
        rows,
        results,
        status_title: String::new(),
        status_detail: String::new(),
    };
}

/// What:
/// `seed_search_rows` gives the Search page `count` paused track results with spoken names of their own,
/// and opens Search.
/// Why:
/// the page is opened with its real chord so the query field takes the keyboard the way it does for a person.
fn seed_search_rows(
    app: &AppWindow,
    count: usize,
) {
    press(app, ShortcutAction::Search);
    advance(32);
    crate::ui_search_apply::install_rows_model(app);
    crate::ui_search_apply::show_view(app, search_view(count, false), "lied", false);
    settle();
    advance(200);
}

/// What:
/// `wheel_at` turns the mouse wheel at a window position by `delta_y` logical pixels (negative scrolls down).
/// Why:
/// the out-of-view test scrolls the list away from the row that has the ring without moving the keyboard.
fn wheel_at(
    app: &AppWindow,
    x: f32,
    y: f32,
    delta_y: f32,
) {
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: LogicalPosition::new(x, y),
    });
    app.window().dispatch_event(WindowEvent::PointerScrolled {
        position: LogicalPosition::new(x, y),
        delta_x: 0.0,
        delta_y,
    });
    advance(400);
}

/// What:
/// `click_at` presses and releases the left pointer button at a window position.
/// Why:
/// a click on a folder name is the pointer path that selects a folder.
fn click_at(
    app: &AppWindow,
    x: f32,
    y: f32,
) {
    let position = LogicalPosition::new(x, y);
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

#[test]
fn the_keyboard_row_of_the_track_list_is_the_focused_accessible_element_as_the_ring_moves() {
    let names = one_folder(80);
    let (app, _host) = fresh_window_at(850.0, 600.0);
    load_names(&app, &names, Some(0));
    advance(64);
    press(&app, ShortcutAction::FocusTracks);
    advance(64);
    assert_eq!(focus_label(&app), "track-list");
    let first = focused_row(&app);
    assert_eq!(
        first.role,
        AccessibleRole::ListItem,
        "the focused element is the row, not the list"
    );
    assert!(
        first.name.starts_with("00000"),
        "the first row is spoken, said {}",
        first.name
    );
    assert_eq!(
        first.name.matches("00000").count(),
        1,
        "the row is said once: {}",
        first.name
    );
    assert_eq!(first.description.as_deref(), Some("Current track"));
    assert_eq!(first.checkable, None, "a track row is no toggle button");
    assert_eq!(first.checked, None);
    assert_eq!(first.item_selectable, Some(true));
    assert_eq!(first.item_selected, Some(true));
    assert_eq!(first.item_index, Some(0));
    assert_eq!(first.item_count, Some(80));
    // Down moves the ring one row down: the new row is the focused element.
    tap(&app, "Down");
    advance(64);
    let down = focused_row(&app);
    assert_eq!(down.role, AccessibleRole::ListItem);
    assert!(
        down.name.starts_with("00001"),
        "Down moves to the next row, said {}",
        down.name
    );
    assert_eq!(
        down.description, None,
        "only the current track is named as such"
    );
    assert_eq!(down.checkable, None);
    assert_eq!(down.item_selectable, Some(false));
    assert_eq!(down.item_selected, Some(false));
    assert_eq!(down.item_index, Some(1));
    // Up moves back.
    tap(&app, "Up");
    advance(64);
    assert!(
        focused_row(&app).name.starts_with("00000"),
        "Up moves back to the first row"
    );
    // Page Down moves by a page and scrolls the new row into view.
    tap(&app, "PageDown");
    advance(64);
    let page = focused_row(&app);
    assert_eq!(page.role, AccessibleRole::ListItem);
    assert_ne!(page.item_index, Some(0), "Page Down moved the ring");
    assert!(
        page.name
            .starts_with(&format!("{:05}", page.item_index.unwrap_or(usize::MAX))),
        "the row the page key landed on is the focused element, said {} at {:?}",
        page.name,
        page.item_index
    );
    // End moves to the last row and scrolls it into view.
    tap(&app, "End");
    advance(64);
    let last = focused_row(&app);
    assert_eq!(last.role, AccessibleRole::ListItem);
    assert!(
        last.name.starts_with("00079"),
        "End lands on the last row, said {}",
        last.name
    );
    assert_eq!(last.item_index, Some(79));
    // Home moves back to the first row.
    tap(&app, "Home");
    advance(64);
    let home = focused_row(&app);
    assert!(
        home.name.starts_with("00000"),
        "Home lands on the first row, said {}",
        home.name
    );
    assert_eq!(home.item_index, Some(0));
}

#[test]
fn the_keyboard_row_of_the_folder_names_is_the_focused_accessible_element_as_the_ring_moves() {
    let names = many_folders(60);
    let (app, host) = fresh_window_at(1200.0, 600.0);
    load_names(&app, &names, Some(0));
    advance(100);
    press(&app, ShortcutAction::FocusFolders);
    advance(64);
    assert_eq!(focus_label(&app), "folder-list");
    let first = focused_row(&app);
    assert_eq!(
        first.role,
        AccessibleRole::ListItem,
        "the focused element is the folder name, not the list"
    );
    assert_eq!(first.name, "Aband 000");
    assert_eq!(first.description.as_deref(), Some("Current folder"));
    assert_eq!(first.checkable, None, "a folder name is no toggle button");
    assert_eq!(first.checked, None);
    assert_eq!(first.item_selectable, Some(true));
    assert_eq!(first.item_selected, Some(true));
    assert_eq!(first.item_index, Some(0));
    assert_eq!(first.item_count, Some(60));
    // Down moves to the next folder name.
    tap(&app, "Down");
    advance(64);
    let down = focused_row(&app);
    assert_eq!(down.role, AccessibleRole::ListItem);
    assert_eq!(down.name, "Aband 001");
    assert_eq!(down.description, None);
    assert_eq!(down.checkable, None);
    assert_eq!(down.item_selectable, Some(false));
    assert_eq!(down.item_selected, Some(false));
    assert_eq!(down.item_index, Some(1));
    // Page Down moves by a page; the name it lands on is the focused element.
    tap(&app, "PageDown");
    advance(64);
    let page = focused_row(&app);
    assert_eq!(page.role, AccessibleRole::ListItem);
    assert_ne!(page.item_index, Some(1));
    assert_eq!(page.item_count, Some(60));
    // End lands on the last folder name.
    tap(&app, "End");
    advance(64);
    let last = focused_row(&app);
    assert_eq!(last.role, AccessibleRole::ListItem);
    assert_eq!(last.name, "Cband 059");
    assert_eq!(last.item_index, Some(59));
    // Home lands on the first.
    tap(&app, "Home");
    advance(64);
    assert_eq!(focused_row(&app).name, "Aband 000");
    // A typed letter jumps to the first folder starting with it.
    tap(&app, "b");
    advance(64);
    let letter = focused_row(&app);
    assert_eq!(letter.role, AccessibleRole::ListItem);
    assert_eq!(letter.name, "Bband 020");
    assert_eq!(letter.item_index, Some(20));
    // The folder name stays reachable with its default action for the screen reader's own keys.
    host.clear();
    let row = ElementHandle::find_by_element_id(&app, "FolderPickerPane::name-touch")
        .find(|element| {
            return element
                .accessible_label()
                .is_some_and(|label| return label.as_str() == "Bband 020");
        })
        .expect("the ringed folder name is an accessible element");
    assert_eq!(row.accessible_role(), Some(AccessibleRole::ListItem));
    row.invoke_accessible_default_action();
    settle();
    advance(64);
    assert_eq!(
        app.get_current_folder().as_str(),
        "Bband 020",
        "the row's default action opened the folder"
    );
}

#[test]
fn the_search_result_row_the_ring_is_on_is_the_focused_accessible_element_while_the_field_keeps_typing()
 {
    let (app, _host) = fresh_window_at(850.0, 900.0);
    load_names(&app, &one_folder(4), Some(0));
    seed_search_rows(&app, 30);
    assert_eq!(focus_label(&app), "search-field");
    assert_eq!(
        app.global::<Focus>().get_zone(),
        7,
        "the query field keeps the keyboard for typing"
    );
    let first = focused_row(&app);
    assert_eq!(
        first.role,
        AccessibleRole::ListItem,
        "the screen reader is given the result row, not the field"
    );
    assert_eq!(first.name, "Lied 000, Track, Abba");
    assert_eq!(first.description.as_deref(), Some("Current track, paused"));
    assert_eq!(first.checkable, None, "a result row is no toggle button");
    assert_eq!(first.checked, None);
    assert_eq!(first.item_selectable, Some(true));
    assert_eq!(first.item_selected, Some(true));
    assert_eq!(first.item_index, Some(0));
    assert_eq!(first.item_count, Some(30));
    // Down moves the ring to the next result row, which becomes the focused element.
    tap(&app, "Down");
    advance(64);
    let down = focused_row(&app);
    assert_eq!(down.role, AccessibleRole::ListItem);
    assert_eq!(down.name, "Lied 001, Track, Abba");
    assert_eq!(down.description, None);
    assert_eq!(down.checkable, None);
    assert_eq!(down.item_selectable, Some(false));
    assert_eq!(down.item_selected, Some(false));
    assert_eq!(down.item_index, Some(1));
    // The field still has the keyboard for typing, and typed letters still go into it.
    assert_eq!(focus_label(&app), "search-field");
    tap(&app, "x");
    advance(32);
    assert_eq!(
        focus_label(&app),
        "search-field",
        "typing keeps the keyboard in the field"
    );
    let field_area = ElementHandle::find_by_element_id(&app, "SearchPage::field-area")
        .next()
        .expect("the field's accessible element");
    assert_eq!(
        field_area.accessible_value().unwrap_or_default().as_str(),
        "x",
        "the typed letter reached the field"
    );
    // Up returns to the first result row.
    tap(&app, "Up");
    advance(64);
    let up = focused_row(&app);
    assert_eq!(up.role, AccessibleRole::ListItem);
    assert_eq!(up.name, "Lied 000, Track, Abba");
    assert_eq!(up.item_index, Some(0));
    // The same current result, now playing, says so in its description.
    crate::ui_search_apply::show_view(&app, search_view(30, true), "lied", true);
    settle();
    advance(64);
    let playing_row = focused_row(&app);
    assert_eq!(
        playing_row.description.as_deref(),
        Some("Current track, playing")
    );
    assert_eq!(playing_row.item_selected, Some(true));
}

#[test]
fn a_ring_row_scrolled_out_of_view_leaves_the_focus_on_the_named_list_until_it_comes_back() {
    let names = many_folders(60);
    let (app, _host) = fresh_window_at(1200.0, 600.0);
    load_names(&app, &names, Some(0));
    advance(100);
    press(&app, ShortcutAction::FocusFolders);
    advance(64);
    tap(&app, "End");
    advance(64);
    assert_eq!(focused_row(&app).name, "Cband 059");
    // Scroll the names to the top with the wheel; the ring stays on the last row, which is no longer built.
    wheel_at(&app, 300.0, 300.0, 100_000.0);
    let scrolled = focused_row(&app);
    assert_eq!(
        scrolled.role,
        AccessibleRole::List,
        "with no element for the ringed row, Slint keeps focus on the list"
    );
    assert_eq!(scrolled.name, "Folders");
    // Moving the ring with Down scrolls the ring row back into view and makes it the focused element.
    tap(&app, "Down");
    advance(64);
    let back = focused_row(&app);
    assert_eq!(back.role, AccessibleRole::ListItem);
    assert_eq!(back.name, "Cband 059");
    assert_eq!(back.item_index, Some(59));
}

#[test]
fn the_folder_list_keeps_the_keyboard_and_the_rows_stay_clickable() {
    let names = many_folders(20);
    let (app, _host) = fresh_window_at(1200.0, 600.0);
    load_names(&app, &names, Some(0));
    advance(100);
    press(&app, ShortcutAction::FocusFolders);
    advance(64);
    let rows = ElementHandle::find_by_element_id(&app, "FolderPickerPane::name-touch");
    let mut found = 0;
    for row in rows {
        if row.accessible_role() == Some(AccessibleRole::ListItem)
            && row.accessible_label().is_some()
        {
            found += 1;
        }
    }
    assert!(
        found > 0,
        "the names in view are named list items for the screen reader"
    );
    // Clicking a name still selects the folder.
    let target = ElementHandle::find_by_element_id(&app, "FolderPickerPane::name-touch")
        .find(|element| {
            return element
                .accessible_label()
                .is_some_and(|label| return label.as_str() == "Aband 001");
        })
        .expect("a name on screen");
    let position = target.absolute_position();
    let size = target.size();
    click_at(
        &app,
        position.x + size.width / 2.0,
        position.y + size.height / 2.0,
    );
    advance(64);
    let selected = ElementHandle::find_by_element_id(&app, "FolderPickerPane::name-touch")
        .find(|element| return element.accessible_item_selected() == Some(true))
        .expect("a selected name");
    assert_eq!(
        selected.accessible_label().unwrap_or_default().as_str(),
        "Aband 001"
    );
}
