//! What a person sees on the folder picker's letter rail while the folder names scroll.
//!
//! What:
//! each test builds the real window on the testing backend,
//! scrolls the names down and back up a wheel notch at a time in a short and in a tall window,
//! and reads where the rail cells and the name rows are drawn.
//! Why:
//! the rail must keep every letter whose folder names are in view whole,
//! move only when those letters change and no shorter move shows them all,
//! in a short and in a tall window alike (D206).
//! Note:
//! element lookup by id needs `SLINT_EMIT_DEBUG_INFO=1` at build time,
//! which the repo test task sets.

use std::collections::BTreeMap;

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
    ElementQuery,
};

/// Every element with this accessible role,
/// in tree order.
fn with_role(
    app: &AppWindow,
    role: AccessibleRole,
) -> Vec<ElementHandle> {
    return ElementQuery::from_root(app)
        .match_descendants()
        .match_accessible_role(role)
        .find_all();
}
use music_player::command::Update;
use slint::ComponentHandle;
use slint::LogicalPosition;
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};

use crate::AppWindow;
use crate::FolderLayout;
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    settle,
};

/// Side of one rail cell in logical pixels,
/// as `ui/folders.slint` draws it.
const CELL_PX: f32 = 48.0;

/// Width of the unfolded window,
/// so the picker is on screen and names hug the rail.
const WINDOW_WIDTH: f32 = 800.0;

/// Height of the short window,
/// whose rail shows only a few letters.
const SHORT_HEIGHT: f32 = 300.0;

/// Height of the tall window,
/// whose rail shows many letters.
const TALL_HEIGHT: f32 = 1200.0;

/// How far one wheel step moves the names list,
/// in logical pixels:
/// one rail cell.
const STEP_PX: f32 = 48.0;

/// Most wheel steps a scroll down or up may take.
const MOST_STEPS: usize = 400;

/// Pixels in which a measured edge may differ from a whole-pixel bound.
const TOLERANCE_PX: f32 = 1.5;

/// The letters of the invented library,
/// one folder name under each.
const LETTERS: [char; 26] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S',
    'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
];

/// A drawing of the rail and the letters the names list shows.
struct DrawnState {
    /// Letters whose heading or name overlaps the visible part of the names list.
    letters_in_view: Vec<char>,
    /// Drawn bounds of every rail cell that was found,
    /// in window pixels.
    cells: BTreeMap<char, (f32, f32, f32, f32)>,
    /// Top edge of the rail viewport,
    /// in window pixels.
    rail_top: f32,
    /// Bottom edge of the rail viewport,
    /// in window pixels.
    rail_bottom: f32,
    /// Scroll offset of the rail in pixels,
    /// from a whole drawn cell.
    rail_offset_px: i32,
}

/// The folder name the invented library gives a letter.
fn folder_name(letter: char) -> String {
    return format!("{letter} folder");
}

/// The queue of the invented library:
/// one folder name under every letter.
fn invented_library() -> Vec<String> {
    return LETTERS
        .iter()
        .map(|letter| return format!("{}/01 Song.mp3", folder_name(*letter)))
        .collect();
}

/// Builds a window of the given height with the invented library and `playing` as the playing folder.
fn window_with_letters_playing(
    height: f32,
    playing: usize,
) -> AppWindow {
    let (app, _host) = fresh_window_at(WINDOW_WIDTH, height);
    let names: Vec<String> = invented_library();
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/invented-library").join(name))
        .collect();
    crate::ui_screen::apply_update(&app, &Update::Library(paths.into()));
    crate::ui_screen::apply_update(&app, &Update::Queue(names.clone().into()));
    crate::ui_screen::apply_update(
        &app,
        &Update::NowPlaying {
            index: Some(playing),
            name: names[playing].clone(),
            duration: 200.0,
        },
    );
    settle();
    return app;
}

/// Builds a window of the given height with the invented library and the first folder playing.
fn window_with_letters(height: f32) -> AppWindow {
    let app = window_with_letters_playing(height, 0);
    // The open timer runs one frame after the pane is made, and the picker shows its first list inline.
    advance(300);
    return app;
}

/// An element's window position and size as `(left, top, width, height)`.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// Returns whether `rect` overlaps the vertical span of `viewport`.
fn overlaps_vertically(
    rect: (f32, f32, f32, f32),
    viewport: (f32, f32, f32, f32),
) -> bool {
    return rect.3 > 0.0 && rect.1 < viewport.1 + viewport.3 && rect.1 + rect.3 > viewport.1;
}

/// Finds the element with this id that is drawn on screen.
fn on_screen(
    app: &AppWindow,
    id: &str,
) -> ElementHandle {
    return ElementHandle::find_by_element_id(app, id)
        .find(|element| {
            let (_left, _top, width, height) = box_of(element);
            return width > 0.0 && height > 0.0;
        })
        .unwrap_or_else(|| panic!("no drawn element with id {id}"));
}

/// Reads the visible letter set and every rail cell's drawn bounds from the rendered tree.
fn drawn_state(app: &AppWindow) -> DrawnState {
    let names_box = box_of(&on_screen(app, "FolderPickerPane::names-flick"));
    let rail_box = box_of(&on_screen(app, "FolderPickerPane::rail"));
    let headings: Vec<(String, (f32, f32, f32, f32))> =
        ElementHandle::find_by_element_id(app, "FolderPickerPane::heading-label")
            .map(|element| {
                return (
                    element.accessible_label().unwrap_or_default().to_string(),
                    box_of(&element),
                );
            })
            .collect();
    let names: Vec<(String, (f32, f32, f32, f32))> =
        ElementHandle::find_by_element_id(app, "FolderPickerPane::name-touch")
            .map(|element| {
                return (
                    element.accessible_label().unwrap_or_default().to_string(),
                    box_of(&element),
                );
            })
            .collect();
    let letters_in_view: Vec<char> = LETTERS
        .iter()
        .copied()
        .filter(|letter| {
            let heading_label = letter.to_string();
            let name_label = folder_name(*letter);
            let heading_seen = headings.iter().any(|(label, rect)| {
                return *label == heading_label && overlaps_vertically(*rect, names_box);
            });
            let name_seen = names.iter().any(|(label, rect)| {
                return *label == name_label && overlaps_vertically(*rect, names_box);
            });
            return heading_seen || name_seen;
        })
        .collect();
    let cells: BTreeMap<char, (f32, f32, f32, f32)> =
        ElementHandle::find_by_element_id(app, "FolderPickerPane::cell-label")
            .filter_map(|element| {
                let label = element.accessible_label()?;
                let mut letters = label.chars();
                let letter = letters.next()?;
                if letters.next().is_some() || !LETTERS.contains(&letter) {
                    return None;
                }
                let label_rect = box_of(&element);
                if label_rect.2 <= 0.0 || label_rect.3 <= 0.0 {
                    return None;
                }
                // The letter box keeps its line height for a lying fold; the cell centers around it.
                let cell_height = label_rect.3.max(CELL_PX);
                let top = label_rect.1 + label_rect.3 / 2.0 - cell_height / 2.0;
                return Some((letter, (label_rect.0, top, label_rect.2, cell_height)));
            })
            .collect();
    let rail_top = rail_box.1;
    let rail_bottom = rail_box.1 + rail_box.3;
    let whole = cells
        .iter()
        .find(|(_letter, rect)| {
            return rect.3 >= CELL_PX - TOLERANCE_PX
                && rect.1 >= rail_top - TOLERANCE_PX
                && rect.1 + rect.3 <= rail_bottom + TOLERANCE_PX;
        })
        .unwrap_or_else(|| panic!("no whole rail cell in {cells:?} inside the rail"));
    let (&whole_letter, &whole_rect) = whole;
    let at = LETTERS
        .iter()
        .position(|letter| return *letter == whole_letter)
        .expect("a rail cell letter of the invented library");
    let offset_px = (at as f32 * CELL_PX - (whole_rect.1 - rail_top)).round() as i32;
    return DrawnState {
        letters_in_view,
        cells,
        rail_top,
        rail_bottom,
        rail_offset_px: offset_px,
    };
}

/// Whether a rail cell is drawn whole inside the rail viewport.
fn cell_is_whole(
    state: &DrawnState,
    letter: char,
) -> bool {
    let Some(rect) = state.cells.get(&letter) else {
        return false;
    };
    return rect.3 >= CELL_PX - TOLERANCE_PX
        && rect.1 >= state.rail_top - TOLERANCE_PX
        && rect.1 + rect.3 <= state.rail_bottom + TOLERANCE_PX;
}

/// Asserts every letter whose heading or name is in view stands whole on the rail.
fn assert_letters_whole(state: &DrawnState) {
    for letter in &state.letters_in_view {
        assert!(
            cell_is_whole(state, *letter),
            "letter {letter} is cut on the rail: {:?} in [{}, {}]",
            state.cells.get(letter),
            state.rail_top,
            state.rail_bottom
        );
    }
}

/// The offset the rule asks for,
/// from rail offsets and the visible letters' drawn places.
fn expected_offset(
    previous: &DrawnState,
    current_letters: &[char],
) -> i32 {
    let Some(first_letter) = current_letters.first() else {
        return previous.rail_offset_px;
    };
    let Some(last_letter) = current_letters.last() else {
        return previous.rail_offset_px;
    };
    let first = LETTERS
        .iter()
        .position(|letter| return *letter == *first_letter)
        .expect("first visible letter");
    let last = LETTERS
        .iter()
        .position(|letter| return *letter == *last_letter)
        .expect("last visible letter");
    let cell_px: i32 = CELL_PX as i32;
    let content_px: i32 = LETTERS.len() as i32 * cell_px;
    let height_px: i32 = (previous.rail_bottom - previous.rail_top).round() as i32;
    let max_offset: i32 = (content_px - height_px).max(0);
    let low: i32 = ((last as i32 + 1) * cell_px - height_px).max(0);
    let high: i32 = max_offset.min(first as i32 * cell_px);
    if low <= high {
        return previous.rail_offset_px.clamp(low, high);
    }
    return high;
}

/// Asserts the rail did not move unless the new set of letters was not already whole on it.
fn assert_moves_only_when_needed(
    previous: &DrawnState,
    current: &DrawnState,
) {
    if current.letters_in_view == previous.letters_in_view {
        assert_eq!(
            previous.rail_offset_px, current.rail_offset_px,
            "rail moved although the letters in view did not change"
        );
        return;
    }
    let already_whole: bool = current
        .letters_in_view
        .iter()
        .all(|letter| return cell_is_whole(previous, *letter));
    if already_whole {
        assert_eq!(
            previous.rail_offset_px, current.rail_offset_px,
            "rail moved although every letter in view was already whole"
        );
    } else {
        assert_eq!(
            expected_offset(previous, &current.letters_in_view),
            current.rail_offset_px,
            "rail did not move to the shortest offset showing the letters in view"
        );
    }
}

/// Turns the mouse wheel at `position` once and lets the scroll and rail settle.
fn wheel_at(
    app: &AppWindow,
    position: LogicalPosition,
    delta_y: f32,
) {
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    app.window().dispatch_event(WindowEvent::PointerScrolled {
        position,
        delta_x: 0.0,
        delta_y,
    });
    settle();
    advance(400);
}

/// Turns the mouse wheel over the names list once and lets the names and rail settle.
fn wheel_over_names(
    app: &AppWindow,
    delta_y: f32,
) -> f32 {
    let names_box = box_of(&on_screen(app, "FolderPickerPane::names-flick"));
    let position = LogicalPosition::new(
        names_box.0 + names_box.2 / 2.0,
        names_box.1 + names_box.3 / 2.0,
    );
    wheel_at(app, position, delta_y);
    return app.global::<FolderLayout>().get_scroll_y();
}

/// Scrolls the names all the way down and back up,
/// checking the rail at every step.
fn check_full_scroll(height: f32) {
    let app = window_with_letters(height);
    let mut current = drawn_state(&app);
    assert_letters_whole(&current);
    let mut steps: usize = 0;
    while steps < MOST_STEPS {
        let before = app.global::<FolderLayout>().get_scroll_y();
        let after = wheel_over_names(&app, -STEP_PX);
        let next = drawn_state(&app);
        assert_letters_whole(&next);
        assert_moves_only_when_needed(&current, &next);
        current = next;
        steps += 1;
        if (after - before).abs() <= 0.01 {
            break;
        }
    }
    assert!(
        steps < MOST_STEPS,
        "the names list did not reach its end in {steps} steps"
    );
    assert!(
        current.letters_in_view.last() == Some(&'Z'),
        "the names list reached the last letter, saw {:?}",
        current.letters_in_view
    );
    while steps < MOST_STEPS {
        let before = app.global::<FolderLayout>().get_scroll_y();
        let after = wheel_over_names(&app, STEP_PX);
        let next = drawn_state(&app);
        assert_letters_whole(&next);
        assert_moves_only_when_needed(&current, &next);
        current = next;
        steps += 1;
        if (after - before).abs() <= 0.01 {
            break;
        }
    }
    assert!(
        steps < MOST_STEPS,
        "the names list did not return to its start in {steps} steps"
    );
    assert!(
        current.letters_in_view.first() == Some(&'A'),
        "the names list returned to the first letter, saw {:?}",
        current.letters_in_view
    );
    assert!(!current.letters_in_view.is_empty());
}

/// In a short window the rail follows the names down and up,
/// every visible letter whole.
#[test]
fn a_short_window_follows_the_names_down_and_up() {
    check_full_scroll(SHORT_HEIGHT);
}

/// In a tall window the rail follows the names down and up,
/// every visible letter whole.
#[test]
fn a_tall_window_follows_the_names_down_and_up() {
    check_full_scroll(TALL_HEIGHT);
}

/// A press held on the rail keeps the rail still while the names move,
/// and release lets it catch up.
#[test]
fn the_rail_waits_while_pressed_and_catches_up_after_release() {
    let app = window_with_letters(TALL_HEIGHT);
    let cell = ElementHandle::find_by_element_id(&app, "FolderPickerPane::cell-label")
        .find(|cell| return cell.accessible_label().as_deref() == Some("A"))
        .expect("the rail cell A");
    let (left, top, width, height) = box_of(&cell);
    let hold = LogicalPosition::new(left + width / 2.0, top + height / 2.0);
    let held = drawn_state(&app);
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: hold,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position: hold,
        button: PointerEventButton::Left,
    });
    settle();
    advance(120);
    // A Search result or a shuffle shows the last folder while the pointer still rests on the rail.
    let names: Vec<String> = invented_library();
    let last = names.len() - 1;
    crate::ui_screen::apply_update(
        &app,
        &Update::NowPlaying {
            index: Some(last),
            name: names[last].clone(),
            duration: 200.0,
        },
    );
    settle();
    advance(400);
    let during = drawn_state(&app);
    assert_ne!(
        held.letters_in_view, during.letters_in_view,
        "the names moved to the last letter while the pointer was held"
    );
    assert_eq!(
        held.rail_offset_px, during.rail_offset_px,
        "the rail stayed still while the pointer was down on it"
    );
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position: hold,
        button: PointerEventButton::Left,
    });
    settle();
    advance(400);
    let after = drawn_state(&app);
    assert_letters_whole(&after);
    assert_moves_only_when_needed(&held, &after);
}

/// Opening on a folder far down the alphabet puts its letter on the rail at once.
#[test]
fn opens_with_the_current_folders_letter_on_the_rail() {
    let middle = LETTERS
        .iter()
        .position(|letter| return *letter == 'M')
        .expect("M in alphabet");
    let app = window_with_letters_playing(SHORT_HEIGHT, middle);
    // Two frames: the open timer runs on the first and the rail must stand at its place without a glide.
    advance(32);
    let state = drawn_state(&app);
    assert!(
        state.letters_in_view.contains(&'M'),
        "folders under M are in view: {:?}",
        state.letters_in_view
    );
    assert!(
        state.rail_offset_px > 0,
        "the rail moved from the top: {}",
        state.rail_offset_px
    );
    assert_letters_whole(&state);
}

/// A tap on a rail letter scrolls the names there and the rail follows.
#[test]
fn a_rail_tap_moves_the_rail_to_the_tapped_letter() {
    let app = window_with_letters(SHORT_HEIGHT);
    let cell = ElementHandle::find_by_element_id(&app, "FolderPickerPane::cell-label")
        .find(|cell| return cell.accessible_label().as_deref() == Some("C"))
        .expect("the rail cell C");
    let (left, top, width, height) = box_of(&cell);
    let position = LogicalPosition::new(left + width / 2.0, top + height / 2.0);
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
    advance(400);
    let state = drawn_state(&app);
    assert!(
        state.letters_in_view.contains(&'C'),
        "folders under C are in view: {:?}",
        state.letters_in_view
    );
    assert_letters_whole(&state);
}

/// A screen reader chooses a letter without a pointer,
/// one that stands on the rail while its folders are out of view,
/// and lands where a tap would.
#[test]
fn a_screen_reader_moves_the_names_to_a_letter_it_chooses() {
    let app = window_with_letters(SHORT_HEIGHT);
    let before = drawn_state(&app);
    let chosen = before
        .cells
        .keys()
        .copied()
        .find(|letter| return !before.letters_in_view.contains(letter))
        .expect("a letter on the rail whose folders are out of view");
    let chosen_label = chosen.to_string();
    ElementHandle::find_by_element_id(&app, "FolderPickerPane::cell-label")
        .find(|cell| return cell.accessible_label().as_deref() == Some(chosen_label.as_str()))
        .expect("the rail cell of the chosen letter")
        .invoke_accessible_default_action();
    settle();
    advance(400);
    let state = drawn_state(&app);
    assert!(
        state.letters_in_view.contains(&chosen),
        "folders under {chosen} are in view: {:?}",
        state.letters_in_view
    );
    assert_letters_whole(&state);
}

/// Scrolling the rail by hand moves neither the names nor the rail back.
#[test]
fn scrolling_the_rail_by_hand_works_and_leaves_the_names_alone() {
    let app = window_with_letters(TALL_HEIGHT);
    let before_names = app.global::<FolderLayout>().get_scroll_y();
    let before_rail = drawn_state(&app);
    let rail_box = box_of(&on_screen(&app, "FolderPickerPane::rail"));
    let position =
        LogicalPosition::new(rail_box.0 + rail_box.2 / 2.0, rail_box.1 + rail_box.3 / 2.0);
    wheel_at(&app, position, -240.0);
    let after = drawn_state(&app);
    assert!(
        after.rail_offset_px > before_rail.rail_offset_px,
        "the wheel over the rail scrolled it from {} to {}",
        before_rail.rail_offset_px,
        after.rail_offset_px
    );
    assert_eq!(
        app.global::<FolderLayout>().get_scroll_y(),
        before_names,
        "scrolling the rail left the names where they were"
    );
}

/// The element a listener meets for a rail letter sits centered in its whole 48 px cell,
/// and its default action still scrolls the names there.
#[test]
fn a_listener_meets_the_letter_centered_in_its_whole_cell() {
    let app = window_with_letters(SHORT_HEIGHT);
    let before = drawn_state(&app);
    let chosen = before
        .cells
        .keys()
        .copied()
        .find(|letter| return !before.letters_in_view.contains(letter))
        .expect("a letter on the rail whose folders are out of view");
    let chosen_label = chosen.to_string();
    let cell = ElementHandle::find_by_element_id(&app, "FolderPickerPane::cell-label")
        .find(|element| {
            return element.accessible_label().as_deref() == Some(chosen_label.as_str());
        })
        .expect("the drawn letter of the chosen cell");
    assert_eq!(
        cell.accessible_role(),
        Some(AccessibleRole::RadioButton),
        "the letter a screen reader lands on for {chosen} is a radio button"
    );
    let cell_rect = before.cells[&chosen];
    let letter_rect = box_of(&cell);
    let letter_centre_y = letter_rect.1 + letter_rect.3 / 2.0;
    let cell_centre_y = cell_rect.1 + cell_rect.3 / 2.0;
    assert!(
        (letter_centre_y - cell_centre_y).abs() <= TOLERANCE_PX
            && letter_rect.2 >= CELL_PX - TOLERANCE_PX,
        "the letter for {chosen} sits centered across its whole cell, got letter {letter_rect:?} in cell {cell_rect:?}"
    );
    let touch = ElementHandle::find_by_element_id(&app, "FolderPickerPane::cell-touch")
        .map(|element| return box_of(&element))
        .find(|rect| {
            return (rect.1 + rect.3 / 2.0 - cell_centre_y).abs() <= TOLERANCE_PX;
        })
        .expect("the touch target of the chosen cell");
    assert!(
        touch.2 >= CELL_PX - TOLERANCE_PX && touch.3 >= CELL_PX - TOLERANCE_PX,
        "the whole cell for {chosen} still takes a press, got {touch:?}"
    );
    assert_eq!(
        cell.accessible_checked(),
        Some(app.get_current_cell() == chosen.to_string()),
        "the cell says whether it is shown"
    );
    cell.invoke_accessible_default_action();
    settle();
    advance(400);
    let names_box = box_of(&on_screen(&app, "FolderPickerPane::names-flick"));
    let heading_seen: bool = ElementHandle::find_by_element_id(&app, "FolderPickerPane::heading-label")
        .any(|element| {
            return element.accessible_label().as_deref() == Some(chosen_label.as_str())
                && overlaps_vertically(box_of(&element), names_box);
        });
    assert!(
        heading_seen,
        "the default action lands on {chosen}, its heading in view"
    );
}

/// The element a listener meets for a folder name is its row,
/// the whole drawn name with its place,
/// count and selected state.
#[test]
fn the_folder_name_a_listener_meets_is_the_row_it_draws() {
    let app = window_with_letters(SHORT_HEIGHT);
    let label = folder_name('A');
    let spoken: Vec<(String, (f32, f32, f32, f32))> = with_role(&app, AccessibleRole::ListItem)
        .iter()
        .map(|element| {
            return (
                element.accessible_label().unwrap_or_default().to_string(),
                box_of(element),
            );
        })
        .collect();
    let (_found, rect) = spoken
        .iter()
        .find(|(name, _rect)| return name == &label)
        .unwrap_or_else(|| panic!("no list item named {label} in {spoken:?}"));
    assert!(
        rect.2 > 0.0 && rect.3 > 0.0,
        "the row a screen reader lands on for {label} is drawn, got {rect:?}"
    );
    let row = with_role(&app, AccessibleRole::ListItem)
        .into_iter()
        .find(|element| return element.accessible_label().as_deref() == Some(label.as_str()))
        .expect("the list item of the folder name");
    assert_eq!(
        row.accessible_item_index(),
        Some(0),
        "the first name of the library is at place zero"
    );
    assert_eq!(
        row.accessible_item_count(),
        Some(26),
        "the count is every folder of the library"
    );
    assert!(
        row.accessible_description()
            .unwrap_or_default()
            .contains("Current folder"),
        "the playing folder says it is the current folder"
    );
}
