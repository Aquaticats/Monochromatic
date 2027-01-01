//! The keyboard ring inside the folder picker and the track list (D106).
//!
//! What:
//! `apply` runs a list key (Up,
//! Down,
//! Home,
//! End,
//! the page keys,
//! Enter,
//! a letter) on the list that holds focus;
//! `sync_rings` keeps the ring on a row that still exists after a projection;
//! `list_focused` starts the ring when a list gains focus.
//! Why:
//! the ring position is state the row chords act on (Delete,
//! copy,
//! details),
//! so the Rust side owns it and pushes it to the window;
//! the movement rules themselves are the pure functions of `list_focus`.
//! The row layout the window's pane asks back lives in `ui_lists/track_layout.rs`.

/// What:
/// `mod track_layout;` the published row tops and the window's two layout questions,
/// with the callbacks that answer them (`src/ui_lists/track_layout.rs`).
/// Why:
/// the pane builds only the rows on screen,
/// so the geometry of the whole list crosses to the window as plain numbers,
/// apart from the ring keys below.
mod track_layout;
/// `mod track_layout_fold;` the fold's text insets and lying band in the track list (`src/ui_lists/track_layout_fold.rs`).
mod track_layout_fold;
/// `mod track_layout_geometry;` the stored row offsets and the pane width change (`src/ui_lists/track_layout_geometry.rs`).
mod track_layout_geometry;
/// `mod track_layout_refresh;` the wrapped markers and tooltip cut flags of rows in view (`src/ui_lists/track_layout_refresh.rs`).
mod track_layout_refresh;
/// `mod track_layout_state;` the kept widths,
/// row heights and refinement state (`src/ui_lists/track_layout_state.rs`).
mod track_layout_state;
/// `mod track_layout_visible;` measuring visible rows and refining a large list's exact widths (`src/ui_lists/track_layout_visible.rs`).
mod track_layout_visible;
/// What:
/// `mod track_line_measurer;` shapes track-list texts and breaks their lines with Slint's fonts
/// (`src/ui_lists/track_line_measurer.rs`).
/// Why:
/// the kept one-line widths and the tooltip cut flags come from the window's own fonts.
mod track_line_measurer;
/// What:
/// `mod track_lines;` holds the one-line widths,
/// text sizes and the line comparison
/// (`src/ui_lists/track_lines.rs`).
/// Why:
/// a row's height now follows its wrapped lines,
/// so the layout compares stored widths with the pane width before a row is drawn.
mod track_lines;

/// Re-exports the layout publication,
/// which the screen calls after each projection through this module's path,
/// along with the stored geometry the scroll and ring code ask for.
pub(crate) use self::track_layout::{
    active_pane_width,
    publish_track_layout,
};
/// Re-exports the published row heights,
/// which the window tests read.
#[cfg(test)]
pub(crate) use self::track_layout_geometry::published_heights;
/// Re-exports the stored geometry and resize entry points.
pub(crate) use self::track_layout_geometry::{
    pane_width_changed,
    published_tops,
    row_height_at,
    row_offset_at,
    scroll_offset_for_published,
};
/// Re-exports the visible-row refresh.
pub(crate) use self::track_layout_refresh::{
    refresh_rows_in_view,
    refresh_visible_rows,
};
/// Re-exports the top-row anchor that keeps a reader's place.
pub(crate) use self::track_layout_state::top_row_and_delta;
/// Re-exports the exact sensible row measurement for a large list.
pub(crate) use self::track_layout_visible::measure_visible_rows_exact;

/// Imports the focus zone and the shortcut action that list keys carry.
use music_player::keymap::{
    FocusZone,
    ShortcutAction,
};
/// Imports the focus movement rules and the letter jump.
use music_player::list_focus::{
    ListMove,
    move_among,
    move_focus,
    start_focus,
};
/// Imports the component handle that reaches the window's globals.
use slint::ComponentHandle;

/// Imports the window that shows the lists.
use crate::AppWindow;
/// Imports the generated focus type.
use crate::Focus;
/// Imports the host through which actions leave the window.
use crate::ui_host::Host;
/// The data of the folder picker's list.
use crate::ui_picker::PickerData;
/// Imports the projection and the state accessors of the screen.
use crate::ui_screen::{
    project,
    read_screen,
    write_screen,
};
/// Imports the row types of the track list and the folder picker.
use crate::ui_screen_rows::ListRow;
// The ring's row offset and height come from the published layout of the whole list.

/// What:
/// `track_position_of` finds the list position of the track row with library index `ring`.
/// Why:
/// the ring is stored by library index,
/// which survives a re-projection,
/// while movement works on list positions.
fn track_position_of(
    rows: &[ListRow],
    ring: Option<i32>,
) -> Option<usize> {
    let wanted = ring?;
    for (position, row) in rows.iter().enumerate() {
        if row.kind == 0 && row.index == wanted {
            return Some(position);
        }
    }
    return None;
}

/// What:
/// `track_selectable` marks the rows that can hold the ring:
/// tracks,
/// not subfolder headers.
/// Why:
/// `move_focus` skips the rest.
fn track_selectable(rows: &[ListRow]) -> Vec<bool> {
    let mut selectable: Vec<bool> = Vec::with_capacity(rows.len());
    for row in rows {
        selectable.push(row.kind == 0);
    }
    return selectable;
}

/// What:
/// `place_as_int` turns a row's place in a list into the window's integer place,
/// or -1 when it has none.
/// Why:
/// the window's Slint properties take integers,
/// and assistive technology's delegated focus reads -1 as no row.
fn place_as_int(place: Option<usize>) -> i32 {
    return match place {
        Some(found) => place_index_as_int(found),
        None => -1,
    };
}

/// What:
/// `place_index_as_int` widens a row's place to the integer the window property takes.
/// Why:
/// a list of a million rows fits an integer,
/// and a larger place stops at the largest integer.
fn place_index_as_int(place: usize) -> i32 {
    return i32::try_from(place).unwrap_or(i32::MAX);
}

/// What:
/// `place_track_ring` puts the track ring on the row at `position` and asks the list to scroll it into view.
/// Why:
/// the window needs the library index to draw the ring,
/// the row's place in the rows for assistive technology's delegated focus,
/// and the row's offset and height to scroll to it.
fn place_track_ring(
    window: &AppWindow,
    rows: &[ListRow],
    position: usize,
) {
    let Some(row) = rows.get(position) else {
        return;
    };
    {
        let mut state = write_screen();
        state.ring_track = Some(row.index);
    }
    window.set_ring_track(row.index);
    window.set_track_ring_place(place_index_as_int(position));
    window.set_track_ring_offset(row_offset_at(position));
    window.set_track_ring_height(row_height_at(position));
    window.set_track_ring_tick(window.get_track_ring_tick() + 1);
    tracing::debug!(index = row.index, position, "the track ring moved");
}

/// The ordinal of the folder under the ring,
/// which is kept by name.
fn ordinal_of_ring(
    names: &PickerData,
    ring: Option<&str>,
) -> Option<usize> {
    return names.ordinal_of(ring?);
}

/// What:
/// `place_folder_ring` puts the folder ring on the name with this ordinal and asks the picker to scroll to it.
/// Why:
/// the picker needs the name for the ring,
/// the ordinal for assistive technology's delegated focus,
/// and a tick to scroll the row into view.
fn place_folder_ring(
    window: &AppWindow,
    names: &PickerData,
    ordinal: usize,
) {
    let Some(name) = names.name_at(ordinal) else {
        return;
    };
    {
        let mut state = write_screen();
        state.ring_folder = Some(name.to_string());
    }
    window.set_ring_folder(name.into());
    window.set_folder_ring_place(place_index_as_int(ordinal));
    window.set_folder_ring_tick(window.get_folder_ring_tick() + 1);
    tracing::debug!(folder = %name, ordinal, "the folder ring moved");
}

/// What:
/// `list_move_of` maps a list action to the movement it asks for.
/// Why:
/// the classifier names actions and `list_focus` names movements.
fn list_move_of(action: ShortcutAction) -> Option<ListMove> {
    return match action {
        ShortcutAction::ListUp => Some(ListMove::Up),
        ShortcutAction::ListDown => Some(ListMove::Down),
        ShortcutAction::ListHome => Some(ListMove::Home),
        ShortcutAction::ListEnd => Some(ListMove::End),
        ShortcutAction::ListPageUp => Some(ListMove::PageUp),
        ShortcutAction::ListPageDown => Some(ListMove::PageDown),
        _ => None,
    };
}

/// What:
/// `move_track_ring` moves the track ring and reports that the key was used.
/// Why:
/// a list key that finds no row (an empty list) is still used,
/// so it does not fall through to the list's scroll.
fn move_track_ring(
    window: &AppWindow,
    movement: ListMove,
) -> bool {
    let (rows, ring) = {
        let state = read_screen();
        (state.shown_rows.clone(), state.ring_track)
    };
    let page = usize::try_from(window.get_track_page_rows()).unwrap_or(1);
    let position = track_position_of(&rows, ring);
    if let Some(target) = move_focus(&track_selectable(&rows), position, movement, page) {
        place_track_ring(window, &rows, target);
    }
    return true;
}

/// What:
/// `move_folder_ring` moves the folder ring and reports that the key was used.
/// Why:
/// the same reasons as `move_track_ring`.
fn move_folder_ring(
    window: &AppWindow,
    movement: ListMove,
) -> bool {
    let (names, ring) = {
        let state = read_screen();
        (state.shown_names.clone(), state.ring_folder.clone())
    };
    let page = usize::try_from(window.get_folder_page_rows()).unwrap_or(1);
    let position = ordinal_of_ring(&names, ring.as_deref());
    if let Some(target) = move_among(names.name_count(), position, movement, page) {
        place_folder_ring(window, &names, target);
    }
    return true;
}

/// What:
/// `jump_to_letter` moves the folder ring to the first folder that starts with `letter`.
/// Why:
/// D106 gives the folder list a type-to-jump key;
/// a letter with no folder changes nothing.
fn jump_to_letter(
    window: &AppWindow,
    letter: char,
) -> bool {
    let names = read_screen().shown_names.clone();
    match names.first_starting_with(letter) {
        Some(ordinal) => place_folder_ring(window, &names, ordinal),
        None => tracing::debug!(%letter, "no folder starts with the typed letter"),
    }
    return true;
}

/// What:
/// `activate_track` selects the row under the track ring,
/// or toggles play and pause when it is the selected row.
/// Why:
/// Enter on a list does what a click does (D124,
/// D129):
/// selecting starts playback only with Auto-play on select on,
/// and otherwise the second Enter does.
fn activate_track(
    window: &AppWindow,
    host: &dyn Host,
) -> bool {
    let ring_track = read_screen().ring_track;
    let ring_index: Option<usize> = match ring_track {
        Some(ring) => usize::try_from(ring).ok(),
        None => None,
    };
    let Some(index) = ring_index else {
        return true;
    };
    crate::ui_wire::mark_user_acted();
    crate::ui_wire::play_row(host, index);
    project(window);
    return true;
}

/// What:
/// `activate_folder` shows the folder under the folder ring.
/// Why:
/// Enter on the picker opens the folder like a click;
/// on the folded layout the picker closes,
/// so focus moves to the track list it uncovers.
fn activate_folder(
    window: &AppWindow,
    host: &dyn Host,
) -> bool {
    let Some(name) = read_screen().ring_folder.clone() else {
        return true;
    };
    crate::ui_wire::mark_user_acted();
    crate::ui_wire::select_folder(host, &name);
    if !window.get_unfolded() {
        crate::ui_keys_focus::request_focus(window, crate::ui_keys_focus::FocusTarget::Tracks);
    }
    project(window);
    return true;
}

/// What:
/// `apply` runs one list action on the list that holds focus;
/// returns true when the key was used.
/// Why:
/// the classifier already decided the action and the zone,
/// so this only dispatches by zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function apply(win: AppWindow, host: Host, zone: FocusZone, action: ShortcutAction): boolean { ... }
/// ```
pub(crate) fn apply(
    window: &AppWindow,
    host: &dyn Host,
    zone: FocusZone,
    action: ShortcutAction,
) -> bool {
    let tracks = zone == FocusZone::TrackList;
    if let Some(movement) = list_move_of(action) {
        return if tracks {
            move_track_ring(window, movement)
        } else {
            move_folder_ring(window, movement)
        };
    }
    return match action {
        ShortcutAction::ListActivate if tracks => activate_track(window, host),
        ShortcutAction::ListActivate => activate_folder(window, host),
        ShortcutAction::ListLetter(letter) => jump_to_letter(window, letter),
        _ => false,
    };
}

/// What:
/// `list_focused` starts the ring when a list gains focus and has none that is still on a row.
/// Why:
/// Tab onto a list must show where the keys will act:
/// the playing track,
/// or the current folder,
/// or the first entry.
pub(crate) fn list_focused(
    window: &AppWindow,
    zone: FocusZone,
) {
    if zone == FocusZone::TrackList {
        let (rows, ring, playing) = {
            let state = read_screen();
            (
                state.shown_rows.clone(),
                state.ring_track,
                state.current_index,
            )
        };
        // A ring that is already on a row is placed again, which scrolls the row into view: Tab back onto a list whose ring
        // was left out of view must show the ring (LS2).
        if let Some(position) = track_position_of(&rows, ring) {
            place_track_ring(window, &rows, position);
            return;
        }
        let preferred = match playing {
            Some(current) => match i32::try_from(current) {
                Ok(ring_value) => track_position_of(&rows, Some(ring_value)),
                Err(_error) => None,
            },
            None => None,
        };
        if let Some(position) = start_focus(&track_selectable(&rows), preferred) {
            place_track_ring(window, &rows, position);
        }
    } else {
        let (names, ring, folder) = {
            let state = read_screen();
            (
                state.shown_names.clone(),
                state.ring_folder.clone(),
                state.shown_folder.clone(),
            )
        };
        if let Some(ordinal) = ordinal_of_ring(&names, ring.as_deref()) {
            place_folder_ring(window, &names, ordinal);
            return;
        }
        // The current folder, or the first name.
        let preferred = names.ordinal_of(&folder).unwrap_or(0);
        if preferred < names.name_count() {
            place_folder_ring(window, &names, preferred);
        }
    }
}

/// What:
/// `sync_rings` drops a ring whose row left the list,
/// pushes the rings to the window,
/// and starts a ring on a list
/// that holds focus without one.
/// Why:
/// a projection replaces the rows;
/// the ring is kept by library index and folder name,
/// and must not point at a row that no longer exists.
pub(crate) fn sync_rings(window: &AppWindow) {
    let picker_shown: bool = crate::ui_picker::on_screen(window);
    let (track, folder, track_place, folder_place) = {
        let mut state = write_screen();
        let track_place = track_position_of(&state.shown_rows, state.ring_track);
        if track_place.is_none() {
            state.ring_track = None;
        }
        // A closed picker keeps its ring: its names are those of when it was last built.
        let folder_place = ordinal_of_ring(&state.shown_names, state.ring_folder.as_deref());
        if picker_shown && folder_place.is_none() {
            state.ring_folder = None;
        }
        (
            state.ring_track,
            state.ring_folder.clone(),
            track_place,
            folder_place,
        )
    };
    window.set_ring_track(track.unwrap_or(-1));
    window.set_track_ring_place(place_as_int(track_place));
    window.set_ring_folder(folder.clone().unwrap_or_default().as_str().into());
    window.set_folder_ring_place(place_as_int(folder_place));
    let zone = FocusZone::from_int(window.global::<Focus>().get_zone());
    if (zone == FocusZone::TrackList && track.is_none())
        || (zone == FocusZone::FolderList && folder.is_none())
    {
        list_focused(window, zone);
    }
}
