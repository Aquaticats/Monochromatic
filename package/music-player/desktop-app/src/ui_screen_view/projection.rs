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
//!  so the projection lives here and the owner module re-exports `view`.

/// Imports the page whose label the content builder is told.
use music_player::page_index::PageGroup;
/// What:
///      `use music_player::page_index::PageIndex;`.
///  The index that maps a queue position to its page.
/// Why:
///       The deck label and the title both ask which page holds a track.
///       The siblings are a bare `Vec<PageEntry>` (no lookup) and `ScreenState`'s own cache of pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PageIndex } from "music-player/page_index";
/// ```
use music_player::page_index::PageIndex;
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
///       One builder keeps the deck's wording identical wherever it is drawn,
///  and looking the playing track up in its own folder uses the same folder layout and place text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildPlayerContent, pageFolderFor, subtitleFor } from "music-player/player_content";
/// ```
use music_player::player_content::{
    PlayerContentInput,
    build_player_content,
    page_folder_for,
    subtitle_for,
};
/// What:
///      `use music_player::title_prefix::{display_title, shared_prefix_len};`.
///  The title shortening that drops the prefix a folder's files share.
/// Why:
///       A deck title that repeats its folder reads as noise (LS3).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { displayTitle, sharedPrefixLen } from "music-player/title_prefix";
/// ```
use music_player::title_prefix::{
    display_title,
    shared_prefix_len,
};
/// What:
///      `use music_player::track_entries::TrackListEntry;`.
///  One entry of a track list:
///      a playable row or a subfolder header.
/// Why:
///       The playing track's row place is counted over the selected page's row entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackListEntry } from "music-player/track_entries";
/// ```
use music_player::track_entries::TrackListEntry;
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
///      `use search_core::folder_index::FolderListItem;`.
///  One row of a folder's flat list:
///      a track row or a subfolder header.
/// Why:
///       Looking the playing track up in its own folder counts its track rows and skips the headers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderListItem } from "search_core/folder_index";
/// ```
use search_core::folder_index::FolderListItem;
/// What:
///      `use search_core::track_entries::track_title_for;`.
///  The shared title of one track's file name.
/// Why:
///       The deck heading and the title shortening read the same title Search shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { trackTitleFor } from "search_core/track_entries";
/// ```
use search_core::track_entries::track_title_for;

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
/// What:
/// `playing_page_label` gives the label of the page that holds queue index `index`,
/// or empty when none does.
/// Why:
/// a root-level track has no folder of its own,
/// so the deck falls back to the label of the page it is listed under.
fn playing_page_label(
    pages: &PageIndex,
    index: Option<usize>,
) -> String {
    let position: Option<usize> = match index {
        Some(position) => pages.page_of_index(position),
        None => None,
    };
    let group = match position {
        Some(page) => pages.page(page),
        None => None,
    };
    return match group {
        Some(page) => page.label.clone(),
        None => String::new(),
    };
}

/// What:
/// `parent_of` is the directory part of a display name,
/// or empty for a loose file.
/// Why:
/// tracks of one directory share it,
/// and only they can share a filename prefix.
fn parent_of(name: &str) -> &str {
    return match name.rsplit_once('/') {
        Some((parent, _file)) => parent,
        None => "",
    };
}

/// What:
/// `deck_title_of` is the title the deck and the window title show for the playing track:
/// its file name without the extension and without the prefix its directory's files share (D86),
/// or without the directory's own name.
/// Why:
/// the deck heading reads `folder / title`;
/// with the whole file name it repeated the folder
/// (`かめりあ(Camellia) / かめりあ(Camellia) - Aegis`,
/// the polish review finding LS3).
/// The directory is the playing track's own,
/// which need not be the folder on screen,
/// so its files are found through the page index.
/// In TS you'd write (pseudocode):
/// ```ts
/// const deckTitleOf = (s: ScreenState) => displayTitle(stem(s.trackName), sharedPrefixLen(siblingStems(s)), folderName(s));
/// ```
fn deck_title_of(
    state: &ScreenState,
    pages: &PageIndex,
) -> String {
    if state.track_name.is_empty() {
        return String::new();
    }
    let stem: String = track_title_for(&state.track_name);
    let page_position: Option<usize> = match state.current_index {
        Some(index) => pages.page_of_index(index),
        None => None,
    };
    let playing_page = match page_position {
        Some(position) => pages.page(position),
        None => None,
    };
    let Some(page) = playing_page else {
        return stem;
    };
    let parent: &str = parent_of(&state.track_name);
    let mut siblings: Vec<String> = Vec::new();
    for index in page.indices() {
        if let Some(name) = state.names.get(*index as usize)
            && parent_of(name) == parent
        {
            siblings.push(track_title_for(name));
        }
    }
    let borrowed: Vec<&str> = siblings.iter().map(String::as_str).collect();
    let prefix: usize = shared_prefix_len(&borrowed);
    let folder: &str = if parent.is_empty() {
        ""
    } else {
        search_core::display_path::last_segment(parent)
    };
    return display_title(&stem, prefix, folder).to_string();
}

/// What:
/// `playing_row_position_in_entries` gives the zero-based place of queue index `current_index`
/// among the track rows of `entries`,
/// headers left out.
/// Why:
/// when the playing track's folder is the selected page its rows are already built,
/// so its place costs no second folder index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const playingRowPositionInEntries = (entries: TrackListEntry[], currentIndex: number): number | null => {
///   let rowsSeen = 0;
///   for (const entry of entries) {
///     if (entry.kind !== "row") continue;
///     if (entry.row.indexInLibrary === currentIndex) return rowsSeen;
///     rowsSeen += 1;
///   }
///   return null;
/// };
/// ```
fn playing_row_position_in_entries(
    entries: &[TrackListEntry],
    current_index: usize,
) -> Option<usize> {
    let mut row_position: Option<usize> = None;
    let mut rows_seen: usize = 0;
    for entry in entries {
        // What: `if let TrackListEntry::RowEntry(row) = entry` takes the row out of a track-row entry.
        // Why:  headers are not track rows, so only a row can be the playing track.
        if let TrackListEntry::RowEntry(row) = entry {
            if row.index_in_library == current_index {
                row_position = Some(rows_seen);
                break;
            }
            rows_seen += 1;
        }
    }
    return row_position;
}

/// What:
/// `playing_row_position_in_page` gives the zero-based place of queue index `current_index`
/// among the track rows of `page`'s folder,
/// headers left out.
/// Why:
/// Android's `playingPlaceOf` reads the playing track's own folder,
/// so the line under the title keeps its place while another folder is shown (D6).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const playingRowPositionInPage = (page: PageGroup, names: string[], currentIndex: number): number | null => {
///   const items = page.indices.map((index) => ({ index, name: names[index] ?? "" }));
///   const folder = pageFolderFor(page.label, items);
///   let rowsSeen = 0;
///   for (const item of folder.items) {
///     if (item.kind !== "track") continue;
///     if (item.row.indexInLibrary === currentIndex) return rowsSeen;
///     rowsSeen += 1;
///   }
///   return null;
/// };
/// ```
fn playing_row_position_in_page(
    page: &PageGroup,
    names: &[String],
    current_index: usize,
) -> Option<usize> {
    let mut page_items: Vec<PageEntry> = Vec::with_capacity(page.indices().len());
    for position in page.indices() {
        // What: `PageEntry { index, name }` is one page track with its queue position and display path.
        // Why:  `page_folder_for` builds the same flat folder list the playing folder's rows use.
        page_items.push(PageEntry {
            index: *position as usize,
            name: names.get(*position as usize).cloned().unwrap_or_default(),
        });
    }
    let folder = page_folder_for(&page.label, &page_items);
    let mut row_position: Option<usize> = None;
    let mut rows_seen: usize = 0;
    for item in &folder.items {
        // What: `if let FolderListItem::TrackItem(row) = item` takes a track row out of a folder list item.
        // Why:  subfolder headers are skipped so the count matches the rows the list shows.
        if let FolderListItem::TrackItem(row) = item {
            if row.index_in_library == current_index {
                row_position = Some(rows_seen);
                break;
            }
            rows_seen += 1;
        }
    }
    return row_position;
}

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
    // A virtual letter folder (loose files) is not a directory, so its name is never stripped from a title.
    let strip_folder: &str = if matches!(all_pages.page(selected), Some(page) if page.identity.starts_with("root:"))
    {
        ""
    } else {
        content.folder_title.as_str()
    };
    let mut rows = list_rows(&content.entries);
    strip_shared_prefixes(&mut rows, strip_folder);
    mark_unplayable(&mut rows, &state.paths, &state.unplayable);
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
    let deck_title = deck_title_of(state, &all_pages);
    let deck_folder = deck_folder_label(
        &state.track_name,
        &playing_page_label(&all_pages, state.current_index),
    );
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
