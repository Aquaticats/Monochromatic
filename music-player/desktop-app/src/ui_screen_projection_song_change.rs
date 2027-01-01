//! Updating a shown song list for one now-playing change without rebuilding its page.
//!
//! What:
//! `project_song_change` rewrites the row that stops playing,
//! the row that starts playing,
//! and the deck's title,
//! folder and place line when the page on screen stays the same.
//! Why:
//! a title's bold grade changes no width and no row height (D218),
//! so a song change touches two rows and nothing that grows with the list.

/// Import the screen-state writer.
/// What:
///     `write_screen` borrows the screen state to change it.
/// Why:
///     the shown rows and the new playing index are updated before the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { write_screen } from "./ui_screen";
/// ```
use crate::ui_screen::write_screen;
/// Import the playing-template helpers.
/// What:
///     `playing_track` fills the playing track's fields;
///     `playing_subtitle` evaluates the playing template over them.
/// Why:
///     the deck's place line is one template's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { playing_subtitle, playing_track } from "./ui_templates";
/// ```
use crate::ui_templates::{
    playing_subtitle,
    playing_track,
};
/// Import the window and its deck-state global.
/// What:
///     `AppWindow` is the generated window;
///     `DeckState` is the global that switches the transport deck off.
/// Why:
///     a song change updates both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppWindow, DeckState } from "./app_window";
/// ```
use crate::{
    AppWindow,
    DeckState,
};
/// Import the plain player-content place formatter.
/// What:
///     `subtitle_for` turns a track's place and count into the deck's `N of M` line.
/// Why:
///     the deck subtitle falls back to that line when the playing template shows nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { subtitle_for } from "music-player/player_content";
/// ```
use music_player::player_content::subtitle_for;
/// Import the folder label helper for the deck.
/// What:
///     `deck_folder_label` names the folder that directly holds the playing track.
/// Why:
///     the deck heading shows it beside the title.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deck_folder_label } from "music-player/track_entries";
/// ```
use music_player::track_entries::deck_folder_label;
/// Import the default playing template.
/// What:
///     `DEFAULT_PLAYING_TEMPLATE` is the playing template used when the saved text is empty.
/// Why:
///     the deck subtitle evaluates it when the user saved none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_PLAYING_TEMPLATE } from "row-templates/template_model";
/// ```
use row_templates::template_model::DEFAULT_PLAYING_TEMPLATE;
/// Import the shared title helper.
/// What:
///     `track_title_for` gives the file name without its last extension.
/// Why:
///     a deck with no playing row still shows the track's stem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { track_title_for } from "search_core/track_entries";
/// ```
use search_core::track_entries::track_title_for;
/// Import the window handle trait and model trait.
/// What:
///     `ComponentHandle` reaches the window's globals and properties;
///     `Model` reads and writes one row data value of a list model.
/// Why:
///     this file updates the window's two changed rows and its deck.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentHandle, Model } from "slint";
/// ```
use slint::{
    ComponentHandle,
    Model,
};

/// What:
/// `project_song_change` updates the two rows whose playing flag changed and the deck's values,
/// and answers `false` when the page or rows need a full projection.
/// Why:
/// a song change in a long folder list then touches only the two rows that differ.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function projectSongChange(app: AppWindow, previousIndex: number | null): boolean {
///   if (pageChanged || rowsChanged || scrollRequested) return false;
///   updateRow(previousIndex, false);
///   updateRow(newIndex, true);
///   app.deckTitle = rows[newIndex].title;
///   app.deckSubtitle = subtitle(...);
///   return true;
/// }
/// ```
pub(crate) fn project_song_change(
    app: &AppWindow,
    previous_index: Option<usize>,
) -> bool {
    let mut state = write_screen();
    if state.shown_rows.is_empty() {
        return false;
    }
    let (page_key, page_label, page_track_count): (String, String, usize) = {
        let pages = state.current_pages();
        let selected: usize = state.selected_page_position();
        let Some(page) = pages.page(selected) else {
            return false;
        };
        (
            page.identity.clone(),
            page.label.clone(),
            page.indices().len(),
        )
    };
    if state.last_page_key.as_deref() != Some(page_key.as_str()) {
        return false;
    }
    let new_index: Option<usize> = state.current_index;
    let old_key: Option<i32> = match previous_index {
        Some(value) => match i32::try_from(value) {
            Ok(wide) => Some(wide),
            Err(_error) => return false,
        },
        None => None,
    };
    let new_key: Option<i32> = match new_index {
        Some(value) => match i32::try_from(value) {
            Ok(wide) => Some(wide),
            Err(_error) => return false,
        },
        None => None,
    };
    let old_row: Option<(usize, usize)> = match old_key {
        Some(key) => match state.shown_row_of_index.get(&key) {
            Some(entry) => Some(*entry),
            None => return false,
        },
        None => None,
    };
    let new_row: Option<(usize, usize)> = match new_key {
        Some(key) => match state.shown_row_of_index.get(&key) {
            Some(entry) => Some(*entry),
            None => return false,
        },
        None => None,
    };
    if let Some(index) = new_index {
        let expected_name: &str = state.names.get(index).map(String::as_str).unwrap_or("");
        if expected_name != state.track_name.as_str() {
            return false;
        }
    }
    let model = app.get_track_rows();
    if model.row_count() != state.shown_rows.len() {
        return false;
    }
    let (deck_title, deck_subtitle, deck_folder): (String, String, String) = match new_index {
        Some(index) => {
            let Some((position, track_ordinal)) = new_row else {
                return false;
            };
            let title: String = state.shown_rows[position].title.clone();
            let template: &str = state
                .playing_template
                .as_deref()
                .unwrap_or(DEFAULT_PLAYING_TEMPLATE);
            let name: &str = state.names.get(index).map(String::as_str).unwrap_or("");
            let measure = match state.paths.get(index) {
                Some(path) => state.measures.get(path),
                None => None,
            };
            let place_line: String = subtitle_for(Some(track_ordinal), page_track_count);
            let subtitle: String = match playing_subtitle(
                template,
                &playing_track(name, track_ordinal + 1, page_track_count, measure.as_ref()),
            ) {
                Some(line) => line,
                None => place_line,
            };
            let folder: String = deck_folder_label(&state.track_name, page_label.as_str());
            (title, subtitle, folder)
        }
        None => {
            let title: String = if state.track_name.is_empty() {
                String::new()
            } else {
                track_title_for(state.track_name.as_str())
            };
            let folder: String = deck_folder_label(&state.track_name, page_label.as_str());
            (title, subtitle_for(None, 0), folder)
        }
    };
    let mut changed_rows: Vec<(usize, bool)> = Vec::with_capacity(2);
    if old_key != new_key {
        if let Some((position, _ordinal)) = old_row
            && state.shown_rows[position].current
        {
            state.shown_rows[position].current = false;
            changed_rows.push((position, false));
        }
        if let Some((position, _ordinal)) = new_row
            && !state.shown_rows[position].current
        {
            state.shown_rows[position].current = true;
            changed_rows.push((position, true));
        }
    }
    let deck_disabled: bool = state.deck_disabled();
    let mut scroll_offset: Option<f32> = None;
    if let Some(request) = state.scroll_request.take() {
        scroll_offset = Some(match request {
            crate::ui_screen_scroll::ScrollRequest::Top => 0.0,
            crate::ui_screen_scroll::ScrollRequest::PlayingRow => match new_row {
                Some((position, _ordinal)) => crate::ui_lists::row_offset_at(position),
                None => 0.0,
            },
            crate::ui_screen_scroll::ScrollRequest::PlayingFolder => {
                crate::ui_lists::scroll_offset_for_published(request, &state.shown_rows)
            }
        });
        if request == crate::ui_screen_scroll::ScrollRequest::PlayingRow && new_row.is_some() {
            state.startup_reveal_done = true;
        }
    } else if !state.startup_reveal_done
        && let Some((position, _ordinal)) = new_row
    {
        scroll_offset = Some(crate::ui_lists::row_offset_at(position));
        state.startup_reveal_done = true;
    }
    drop(state);
    for (position, current) in changed_rows {
        let Some(mut row) = model.row_data(position) else {
            return false;
        };
        if row.current == current {
            continue;
        }
        row.current = current;
        model.set_row_data(position, row);
    }
    if let Some(offset) = scroll_offset {
        app.set_scroll_offset(offset);
        app.set_scroll_tick(app.get_scroll_tick() + 1);
    }
    app.set_deck_title(deck_title.as_str().into());
    app.set_deck_folder(deck_folder.as_str().into());
    app.set_deck_subtitle(deck_subtitle.as_str().into());
    app.global::<DeckState>().set_disabled(deck_disabled);
    crate::ui_lists::sync_rings(app);
    return true;
}
