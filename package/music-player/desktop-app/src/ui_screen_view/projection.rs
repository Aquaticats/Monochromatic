//! The projection of the library screen's state into the window's view model:
//!  one `view` call per redraw,
//!  and the deck title it derives from the playing track's siblings.
//!
//! What:
//! `view` builds the rows and the deck values from one `ScreenState`,
//!  through the shared `build_player_content` result.
//! Why:
//! the state and the rules that decide it are one role (in `ui_screen_view.rs`),
//!  and turning that state into models is another,
//!  so the projection lives here,
//!  the deck values it reads from the playing track's folder live in `ui_screen_view/projection_deck_values.rs`,
//!  and the owner module re-exports `view`.

/// Imports the page whose label the content builder is told.
use music_player::page_index::PageGroup;
/// What:
///      `use music_player::pagination::PageEntry;`.
///  One queue entry as a page sees it:
///  its library index and its display name.
/// Why:
///       The projection hands the page's entries to the shared content builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PageEntry } from "music-player/pagination";
/// ```
use music_player::pagination::PageEntry;
/// What:
///      `use music_player::player_content::{PlayerContentInput, build_player_content, page_folder_for, subtitle_for};`.
///  The deck and row builder the player,
///  the search page and this projection share,
///  with the folder layout and the place line it builds.
/// Why:
///       One builder keeps the deck's wording identical wherever it is drawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildPlayerContent, subtitleFor } from "music-player/player_content";
/// ```
use music_player::player_content::{
    PlayerContentInput,
    build_player_content,
    subtitle_for,
};
/// What:
///      `use music_player::track_entries::deck_folder_label;`.
///  The deck's folder label for one track.
/// Why:
///       The deck heading reads it from the desktop's track-row module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deckFolderLabel } from "music-player/track_entries";
/// ```
use music_player::track_entries::deck_folder_label;
/// What:
///      `use music_player::track_measure::lookup_for_positions;`.
///  The length and peak of each path on the page.
/// Why:
///       The rows show them and the deck subtitle may read one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lookupForPositions } from "music-player/track_measure";
/// ```
use music_player::track_measure::lookup_for_positions;
/// Import the supporting-line trait so the folder prefix wrapper can wrap the template's maker.
use music_player::track_supporting_line::SupportingLine;
/// What:
///      `use row_templates::template_model::DEFAULT_PLAYING_TEMPLATE;`.
///  The playing-track template used when the saved text says nothing.
/// Why:
///       The deck subtitle is evaluated from that template.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_PLAYING_TEMPLATE } from "music-player/template_model";
/// ```
use row_templates::template_model::DEFAULT_PLAYING_TEMPLATE;
/// Import the fields one row's supporting line reads.
use row_templates::template_model::TrackFields;

/// What:
///      `use super::{ScreenState, ScreenView};`.
///  The state this module projects,
///  and the view it produces.
/// Why:
///       One projection of one record into one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScreenState, ScreenView } from "./ui_screen_view";
/// ```
use super::{
    ScreenState,
    ScreenView,
};
/// What:
///      `use crate::ui_screen_rows::{list_rows, mark_unplayable, strip_shared_prefixes};`.
///  The row builders,
///  the unplayable marking and the shared-prefix stripping.
/// Why:
///       Rows come from the content builder's output through these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listRows, markUnplayable, stripSharedPrefixes } from "./ui_screen_rows";
/// ```
use crate::ui_screen_rows::{
    list_rows,
    mark_unplayable,
    strip_shared_prefixes,
};
/// What:
///      `use crate::ui_templates::{playing_subtitle, playing_track};`.
///  The subtitle evaluation over the playing track.
/// Why:
///       The deck subtitle is a template's answer,
///  not a hard-coded string (D112).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { playingSubtitle, playingTrack } from "./ui_templates";
/// ```
use crate::ui_templates::{
    playing_subtitle,
    playing_track,
};

/// The deck values the projection derives for the playing track,
/// kept in a file of their own.
#[path = "projection_deck_values.rs"]
mod deck_values;
/// Import the deck's title,
/// page label and row-place lookups.
/// What:
///     Each answers one value the deck or the window title shows for the playing track.
/// Why:
///     `view` hands them the screen state and the page index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deckTitleOf, playingPageLabel, playingRowPositionInEntries, playingRowPositionInPage } from "./projection_deck_values";
/// ```
use deck_values::{
    deck_title_of,
    playing_page_label,
    playing_row_position_in_entries,
    playing_row_position_in_page,
};

/// A supporting-line maker that gives a repeated song's row its folder.
/// What:
///     `inner` is the template's own maker and `folders` answers each queue index's folder override.
/// Why:
///     the template still draws the line,
/// and only rows of a repeated name gain their folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderSupportingLine implements SupportingLine { constructor(private inner, private folders) {} }
/// ```
struct FolderSupportingLine<'a> {
    /// The template's own maker.
    inner: &'a dyn SupportingLine,
    /// Folder override for each queue index,
    /// when its shown name repeats.
    folders: &'a [Option<String>],
}

/// How a repeated song's folder joins its supporting line.
impl SupportingLine for FolderSupportingLine<'_> {
    /// What:
    /// `evaluate` answers an ordinary row with the template's own line.
    /// Why:
    /// the trait's plain evaluation has no queue index to look a folder up by.
    fn evaluate(
        &self,
        track: &TrackFields,
    ) -> Option<String> {
        return self.inner.evaluate(track);
    }

    /// What:
    /// `evaluate_at` names the folder for a row whose name repeats,
    /// and nothing where the folder has no name.
    /// Why:
    /// D171 tells two opened songs of one name apart,
    /// and a template that already shows its folder gains no second one.
    fn evaluate_at(
        &self,
        track: &TrackFields,
        index_in_library: usize,
    ) -> Option<String> {
        let Some(Some(folder)) = self.folders.get(index_in_library) else {
            return self.inner.evaluate(track);
        };
        let mut with_folder: TrackFields = track.clone();
        with_folder.folder = folder.clone();
        let mut without_folder: TrackFields = track.clone();
        without_folder.folder = String::new();
        let line_with: Option<String> = self.inner.evaluate(&with_folder);
        let line_without: Option<String> = self.inner.evaluate(&without_folder);
        if line_with != line_without {
            return line_with;
        }
        let trimmed: String = line_with.unwrap_or_default().trim().to_string();
        if trimmed.is_empty() {
            return Some(folder.clone());
        }
        return Some(format!("{folder} \u{00b7} {trimmed}"));
    }
}

/// What:
/// `label_of` is the label of a page.
/// Why:
/// the content builder is told the shown page's label alone.
fn label_of(page: &PageGroup) -> String {
    return page.label.clone();
}

/// What:
/// `view` projects the state into the window's models using the supporting-line function.
/// Why:
/// rows and deck all come from the one shared `build_player_content` result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const view = (state: ScreenState, supportingLine: (t: TrackFields) => string | null): ScreenView => { ... };
/// ```
pub fn view(
    state: &ScreenState,
    supporting_line: &dyn music_player::track_supporting_line::SupportingLine,
) -> ScreenView {
    let stage_on = std::env::var_os("MUSIC_PLAYER_STAGE_TIMING").is_some();
    let stage = |label: &str, at: std::time::Instant| {
        if stage_on {
            eprintln!("[stage] view.{label} micros={}", at.elapsed().as_micros());
        }
    };
    let mut stage_at = std::time::Instant::now();
    let all_pages = state.current_pages();
    let selected = state.selected_page_position();
    let page_items: Vec<PageEntry> = match all_pages.page(selected) {
        Some(page) => {
            let mut items: Vec<PageEntry> = Vec::with_capacity(page.indices().len());
            for index in page.indices() {
                items.push(PageEntry {
                    index: *index as usize,
                    name: state
                        .names
                        .get(*index as usize)
                        .cloned()
                        .unwrap_or_default(),
                });
            }
            items
        }
        None => Vec::new(),
    };
    stage("page_items", stage_at);
    stage_at = std::time::Instant::now();
    let playing_page_position: Option<usize> = match state.current_index {
        Some(index) => all_pages.page_of_index(index),
        None => None,
    };
    let playing_count: usize = match playing_page_position {
        Some(position) => match all_pages.page(position) {
            Some(page) => page.indices().len(),
            None => 0,
        },
        None => 0,
    };
    let mut positions: Vec<usize> = Vec::with_capacity(page_items.len());
    for item in &page_items {
        positions.push(item.index);
    }
    let measures = lookup_for_positions(&positions, &state.names, &state.paths, &state.measures);
    stage("lookup_measures", stage_at);
    stage_at = std::time::Instant::now();
    let input = PlayerContentInput {
        current_folder: all_pages.page(selected).map(label_of),
        page_items,
        current_index: state.current_index,
        playing: state.playing,
        mode: state.mode,
        position_sec: state.position,
        duration_sec: state.duration,
        measures,
    };
    let content = if state.opened_songs {
        let folder_lines = FolderSupportingLine {
            inner: supporting_line,
            folders: &state.opened_song_folders,
        };
        build_player_content(&input, &folder_lines)
    } else {
        build_player_content(&input, supporting_line)
    };
    stage("build_player_content", stage_at);
    stage_at = std::time::Instant::now();
    // A virtual letter folder (loose files) is not a directory, so its name is never stripped from a title.
    let strip_folder: &str = if matches!(all_pages.page(selected), Some(page) if page.identity.starts_with("root:"))
    {
        ""
    } else {
        content.folder_title.as_str()
    };
    let mut rows = list_rows(&content.entries);
    stage("list_rows", stage_at);
    stage_at = std::time::Instant::now();
    strip_shared_prefixes(&mut rows, strip_folder);
    stage("strip_shared_prefixes", stage_at);
    stage_at = std::time::Instant::now();
    mark_unplayable(&mut rows, &state.paths, &state.unplayable);
    stage("mark_unplayable", stage_at);
    stage_at = std::time::Instant::now();
    let page_key = match all_pages.page(selected) {
        Some(page) => page.identity.clone(),
        None => String::new(),
    };
    let playing_position: Option<usize> = match (state.current_index, playing_page_position) {
        (Some(index), Some(page_position)) => {
            if page_position == selected {
                playing_row_position_in_entries(&content.entries, index)
            } else {
                match all_pages.page(page_position) {
                    Some(page) => playing_row_position_in_page(page, &state.names, index),
                    None => None,
                }
            }
        }
        _ => None,
    };
    stage("playing_position", stage_at);
    stage_at = std::time::Instant::now();
    let playing_name: Option<String> = match state.current_index {
        Some(index) => state.names.get(index).cloned(),
        None => None,
    };
    let playing_measure = match state.current_index {
        Some(index) => match state.paths.get(index) {
            Some(path) => state.measures.get(path),
            None => None,
        },
        None => None,
    };
    let place_line: String = subtitle_for(playing_position, playing_count);
    let deck_subtitle = match (playing_position, playing_name) {
        (Some(position), Some(name)) => {
            let template = state
                .playing_template
                .as_deref()
                .unwrap_or(DEFAULT_PLAYING_TEMPLATE);
            match playing_subtitle(
                template,
                &playing_track(&name, position + 1, playing_count, playing_measure.as_ref()),
            ) {
                Some(subtitle) => subtitle,
                None => place_line,
            }
        }
        _ => place_line,
    };
    stage("deck_subtitle", stage_at);
    stage_at = std::time::Instant::now();
    let deck_title = deck_title_of(state, &all_pages);
    stage("deck_title", stage_at);
    stage_at = std::time::Instant::now();
    let deck_folder = deck_folder_label(
        &state.track_name,
        &playing_page_label(&all_pages, state.current_index),
    );
    stage("deck_folder", stage_at);
    return ScreenView {
        folder_title: content.folder_title,
        rows,
        page_key,
        deck_title,
        deck_subtitle,
        shuffle_folder_label: content.deck.shuffle_folder_label,
        deck_folder,
    };
}
