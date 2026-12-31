//! What a person meets in the folder picker when only the rows in view are built.

use std::collections::BTreeSet;
use std::path::PathBuf;

use i_slint_backend_testing::ElementHandle;
use music_player::command::Update;
use music_player::keymap::{
    FocusZone,
    ShortcutAction,
};
use slint::ComponentHandle;

use crate::ui_host::Host;
use crate::ui_screen::apply_update;
use crate::ui_test_support::{
    RecordingHost,
    advance,
    fresh_window_at,
    settle,
};
use crate::{
    AppWindow,
    FolderLayout,
};

/// A list of `folders` artists with one track each,
/// their names in rail order.
fn list(folders: usize) -> [Update; 2] {
    let letters: [char; 26] = std::array::from_fn(|at| return char::from(b'A' + at as u8));
    let names: Vec<String> = (0..folders)
        .map(|folder| {
            return format!(
                "{} artist {folder:06}/track.flac",
                letters[folder * 26 / folders]
            );
        })
        .collect();
    let paths: Vec<PathBuf> = names
        .iter()
        .map(|name| return PathBuf::from("/library").join(name))
        .collect();
    return [Update::Library(paths.into()), Update::Queue(names.into())];
}

/// Shows a list without waiting for a picker made on another thread.
fn send(
    app: &AppWindow,
    updates: &[Update; 2],
) {
    apply_update(app, &updates[0]);
    apply_update(app, &updates[1]);
    settle();
}

/// Lets the window's own timers run until no picker is being made,
/// as the event loop does.
fn wait(app: &AppWindow) {
    // Only a picker that hangs ends this wait: beside other tests on two processors one took over a minute.
    let deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while crate::ui_picker::building() {
        assert!(
            std::time::Instant::now() < deadline,
            "the picker was never made"
        );
        std::thread::sleep(std::time::Duration::from_millis(2));
        advance(16);
    }
    let _still = app;
    advance(64);
}

/// The names built,
/// each with its top,
/// its place among all names and how many there are.
fn built(app: &AppWindow) -> Vec<(String, f32, Option<usize>, Option<usize>)> {
    return ElementHandle::find_by_element_id(app, "FolderPickerPane::name-touch")
        .map(|name| {
            return (
                name.accessible_label().unwrap_or_default().to_string(),
                name.absolute_position().y,
                name.accessible_item_index(),
                name.accessible_item_count(),
            );
        })
        .collect();
}

/// Sends a list key to the folder list and lets the window answer it.
fn key(
    app: &AppWindow,
    host: &RecordingHost,
    action: ShortcutAction,
) {
    let _taken: bool =
        crate::ui_lists::apply(app, host as &dyn Host, FocusZone::FolderList, action);
    advance(64);
}

#[test]
fn a_large_library_builds_a_screenful_and_says_each_name_s_place_in_the_whole() {
    let (app, _host) = fresh_window_at(1280.0, 800.0);
    send(&app, &list(2_000));
    wait(&app);
    let names = built(&app);
    assert!(
        !names.is_empty() && names.len() < 200,
        "a screenful of names is built, not {}",
        names.len()
    );
    for (label, _top, place, count) in &names {
        let number: usize = label[label.len() - 6..].parse().expect("the folder number");
        assert_eq!((*place, *count), (Some(number), Some(2_000)), "{label}");
    }
}

#[test]
fn a_picker_opened_while_its_list_is_made_opens_at_the_current_folder_when_it_arrives() {
    let (app, _host) = fresh_window_at(400.0, 800.0);
    send(&app, &list(20_000));
    apply_update(
        &app,
        &Update::NowPlaying {
            index: Some(19_999),
            name: "Z artist 019999/track.flac".to_string(),
            duration: 100.0,
        },
    );
    advance(64);
    assert_eq!(
        app.get_current_folder(),
        "Z artist 019999",
        "the restored track's folder is shown"
    );
    app.invoke_toggle_picker(false);
    // A frame makes the pane, which the testing backend does only when asked about it;
    // then its open timer runs while the list is still being made.
    settle();
    let _none = built(&app);
    advance(500);
    assert!(
        crate::ui_picker::building(),
        "a list this large is still being made"
    );
    wait(&app);
    let current: String = app.get_current_folder().to_string();
    assert_eq!(
        current, "Z artist 019999",
        "the folder shown is the last one"
    );
    // It opens as a small library does: with the heading of the current folder's rail cell at the top.
    let pane: f32 = ElementHandle::find_by_element_id(&app, "FolderPickerPane::names-flick")
        .next()
        .expect("the names pane")
        .absolute_position()
        .y;
    let heading: Option<f32> =
        ElementHandle::find_by_element_id(&app, "FolderPickerPane::heading-label")
            .find(|label| return label.accessible_label().as_deref() == Some("Z"))
            .map(|label| return label.absolute_position().y - pane);
    assert!(
        heading.is_some_and(|below| return (0.0..20.0).contains(&below)),
        "the heading of the cell of {current} is at the top, at {heading:?}, scrolled {}",
        app.global::<FolderLayout>().get_scroll_y()
    );
}

#[test]
fn the_ring_the_rail_and_a_letter_each_land_on_their_name() {
    let (app, host) = fresh_window_at(1280.0, 800.0);
    send(&app, &list(2_000));
    wait(&app);
    app.invoke_list_focused(1);
    app.set_focus_request(1);
    app.set_focus_tick(app.get_focus_tick() + 1);
    advance(64);
    key(&app, &host, ShortcutAction::ListEnd);
    let last: &str = "Z artist 001999";
    let shown = built(&app);
    let row = shown
        .iter()
        .find(|name| return name.0 == last)
        .expect("the last name is built");
    assert!(
        row.1 > 0.0 && row.1 < 800.0,
        "End scrolls to the last name, at {}",
        row.1
    );
    // The rail followed the names to the end, so scroll the rail back to its top by hand before tapping A.
    let rail = ElementHandle::find_by_element_id(&app, "FolderPickerPane::rail")
        .next()
        .expect("the rail");
    let rail_at = rail.absolute_position();
    let rail_size = rail.size();
    let rail_position = slint::LogicalPosition::new(
        rail_at.x + rail_size.width / 2.0,
        rail_at.y + rail_size.height / 2.0,
    );
    app.window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved {
            position: rail_position,
        });
    app.window()
        .dispatch_event(slint::platform::WindowEvent::PointerScrolled {
            position: rail_position,
            delta_x: 0.0,
            delta_y: 100_000.0,
        });
    advance(500);
    // A letter of the rail takes the list back to the top.
    let cell = ElementHandle::find_by_element_id(&app, "FolderPickerPane::cell-touch")
        .find(|cell| return cell.accessible_label().as_deref() == Some("A"))
        .expect("the rail cell A");
    let at = cell.absolute_position();
    let position = slint::LogicalPosition::new(at.x + 24.0, at.y + 24.0);
    let button = slint::platform::PointerEventButton::Left;
    app.window()
        .dispatch_event(slint::platform::WindowEvent::PointerPressed {
            position,
            button,
        });
    app.window()
        .dispatch_event(slint::platform::WindowEvent::PointerReleased {
            position,
            button,
        });
    advance(500);
    assert!(
        app.global::<FolderLayout>().get_scroll_y() > -100.0,
        "the rail took the list to the top"
    );
    assert!(
        built(&app).iter().all(|name| return name.0 != last),
        "a name far out of view is not built"
    );
    key(&app, &host, ShortcutAction::ListLetter('m'));
    assert_eq!(app.get_ring_folder().chars().next(), Some('M'));
    let ringed: String = app.get_ring_folder().to_string();
    assert!(
        built(&app)
            .iter()
            .any(|name| return name.0 == ringed && name.1 > 0.0 && name.1 < 800.0)
    );
}

#[test]
fn a_small_list_that_arrives_while_a_large_one_is_made_is_not_overwritten_by_it() {
    let (app, _host) = fresh_window_at(1280.0, 800.0);
    send(&app, &list(20_000));
    assert!(
        crate::ui_picker::building(),
        "a list this large is still being made"
    );
    send(&app, &list(26));
    wait(&app);
    advance(500);
    let names = built(&app);
    assert_eq!(
        names.first().and_then(|name| return name.3),
        Some(26),
        "the newest list is shown"
    );
}

#[test]
fn the_newest_of_several_large_lists_is_the_one_shown() {
    let (app, _host) = fresh_window_at(1280.0, 800.0);
    send(&app, &list(20_000));
    send(&app, &list(3_000));
    send(&app, &list(1_000));
    wait(&app);
    assert_eq!(
        built(&app).first().and_then(|name| return name.3),
        Some(1_000)
    );
}

/// Lets the window rest past the wait before a picker is made ahead,
/// and finishes what that started.
fn rest(app: &AppWindow) {
    advance(1_000);
    wait(app);
}

/// Opens the folded picker and says whether it had its names in the same frame,
/// with no other thread making them,
/// and how many folders they are of.
fn opened_at_once(app: &AppWindow) -> (bool, Option<usize>) {
    app.invoke_toggle_picker(false);
    settle();
    let count: Option<usize> = built(app).first().and_then(|name| return name.3);
    return (!crate::ui_picker::building(), count);
}

#[test]
fn a_large_list_is_made_ready_while_the_picker_is_closed_and_opens_with_its_names() {
    let (app, _host) = fresh_window_at(400.0, 800.0);
    send(&app, &list(3_000));
    assert!(
        !crate::ui_picker::building(),
        "nothing is made before the window rests"
    );
    rest(&app);
    assert_eq!(opened_at_once(&app), (true, Some(3_000)));
}

#[test]
fn nothing_is_made_ahead_for_a_list_that_is_replaced_before_the_window_rests() {
    let (app, _host) = fresh_window_at(400.0, 800.0);
    send(&app, &list(20_000));
    advance(300);
    send(&app, &list(30_000));
    // Past the first list's wait, short of the second's.
    advance(300);
    assert!(
        !crate::ui_picker::building(),
        "the replaced list is not made and the new one waits its turn"
    );
    advance(300);
    assert!(
        crate::ui_picker::building(),
        "the newest list is made once the window has rested"
    );
    wait(&app);
    assert_eq!(opened_at_once(&app), (true, Some(30_000)));
}

#[test]
fn showing_the_same_list_again_does_not_put_off_making_it() {
    let (app, _host) = fresh_window_at(400.0, 800.0);
    send(&app, &list(20_000));
    advance(300);
    crate::ui_screen::project(&app);
    advance(300);
    assert!(
        crate::ui_picker::building(),
        "a projection of the same list does not start the wait again"
    );
    wait(&app);
}

/// A list of invented folders whose names begin with accented Latin letters,
/// their plain twins and a distinct Latin letter with a stroke.
fn accented_latin_library() -> [Update; 2] {
    let folders = [
        "Echo",
        "Émilie Simon",
        "Ếmilie",
        "Oscar",
        "Örjan",
        "Øystein",
        "Zebra",
    ];
    let names: Vec<String> = folders
        .iter()
        .map(|folder| return format!("{folder}/01 Song.flac"))
        .collect();
    let paths: Vec<PathBuf> = names
        .iter()
        .map(|name| return PathBuf::from("/invented-library").join(name))
        .collect();
    return [Update::Library(paths.into()), Update::Queue(names.into())];
}

#[test]
fn accented_latin_folder_names_stand_under_their_plain_letters() {
    let (app, _host) = fresh_window_at(1280.0, 800.0);
    send(&app, &accented_latin_library());
    wait(&app);
    let cells: BTreeSet<String> =
        ElementHandle::find_by_element_id(&app, "FolderPickerPane::cell-touch")
            .filter_map(|cell| {
                return cell
                    .accessible_label()
                    .map(|label| return label.to_string());
            })
            .collect();
    assert_eq!(
        cells,
        BTreeSet::from([
            "E".to_string(),
            "O".to_string(),
            "Ø".to_string(),
            "Z".to_string()
        ]),
        "the rail shows one cell for E, one for O, Ø for a distinct letter and Z",
    );
    let headings: Vec<(String, f32)> =
        ElementHandle::find_by_element_id(&app, "FolderPickerPane::heading-label")
            .filter_map(|heading| {
                return heading
                    .accessible_label()
                    .map(|label| return (label.to_string(), heading.absolute_position().y));
            })
            .collect();
    let heading_labels: BTreeSet<String> = headings
        .iter()
        .map(|(label, _top)| return label.clone())
        .collect();
    assert_eq!(
        heading_labels,
        BTreeSet::from([
            "E".to_string(),
            "O".to_string(),
            "Ø".to_string(),
            "Z".to_string()
        ]),
        "each letter heads its folder names once",
    );
    let e_headings: Vec<f32> = headings
        .iter()
        .filter(|(label, _top)| return label == "E")
        .map(|(_label, top)| return *top)
        .collect();
    assert_eq!(e_headings.len(), 1, "the E heading appears once");
    let e_top: f32 = e_headings[0];
    let next_top: f32 = headings
        .iter()
        .map(|(_label, top)| return *top)
        .filter(|top| return *top > e_top)
        .fold(f32::INFINITY, f32::min);
    let names = built(&app);
    let e_names: Vec<String> = names
        .iter()
        .filter(|name| return name.1 > e_top && name.1 < next_top)
        .map(|name| return name.0.clone())
        .collect();
    assert_eq!(
        e_names,
        vec![
            "Echo".to_string(),
            "Émilie Simon".to_string(),
            "Ếmilie".to_string()
        ],
        "the accented and composed Vietnamese E names sit under E once in their order",
    );
    let o_top: f32 = headings
        .iter()
        .find(|(label, _top)| return label == "O")
        .map(|(_label, top)| return *top)
        .expect("the O heading");
    let o_next_top: f32 = headings
        .iter()
        .map(|(_label, top)| return *top)
        .filter(|top| return *top > o_top)
        .fold(f32::INFINITY, f32::min);
    let o_names: Vec<String> = names_under_from(&names, o_top, o_next_top);
    assert_eq!(
        o_names,
        vec!["Oscar".to_string(), "Örjan".to_string()],
        "an accented O sits under O",
    );
    let stroke_top: f32 = headings
        .iter()
        .find(|(label, _top)| return label == "Ø")
        .map(|(_label, top)| return *top)
        .expect("the Ø heading");
    let stroke_next_top: f32 = headings
        .iter()
        .map(|(_label, top)| return *top)
        .filter(|top| return *top > stroke_top)
        .fold(f32::INFINITY, f32::min);
    assert_eq!(
        names_under_from(&names, stroke_top, stroke_next_top),
        vec!["Øystein".to_string()],
        "Ø is a distinct letter and keeps its own cell",
    );
}

/// The names from `names` drawn between two heading tops,
/// in screen order.
fn names_under_from(
    names: &[(String, f32, Option<usize>, Option<usize>)],
    top: f32,
    next_top: f32,
) -> Vec<String> {
    return names
        .iter()
        .filter(|name| return name.1 > top && name.1 < next_top)
        .map(|name| return name.0.clone())
        .collect();
}
