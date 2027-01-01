//! The deck values the projection derives for the playing track:
//! its page label,
//! its shortened title,
//! and its place among the track rows.
//!
//! What:
//! these helpers answer the title,
//! folder label and row position the deck and the window title show.
//! Why:
//! one projection of the screen state reads the playing track's own folder,
//! and keeping those lookups in a file of their own keeps the projection readable.

/// What:
///     `use crate::ui_screen_view::ScreenState;`.
///  The library and playback facts this projection reads.
/// Why:
///     the deck title reads the playing track's own name and queue position from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScreenState } from "./ui_screen_view";
/// ```
use crate::ui_screen_view::ScreenState;
/// What:
///     `use music_player::page_index::{PageGroup, PageIndex};`.
///  The page group and the index that maps a queue position to its page.
/// Why:
///     the deck label and the title both ask which page holds a track,
///     and the row place rebuilds the playing page's folder list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PageGroup, PageIndex } from "music-player/page_index";
/// ```
use music_player::page_index::{
    PageGroup,
    PageIndex,
};
/// What:
///     `use music_player::pagination::PageEntry;`.
///  One queue entry as a page sees it:
///  its library index and its display name.
/// Why:
///     the row place rebuilds the playing page's folder list from those entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PageEntry } from "music-player/pagination";
/// ```
use music_player::pagination::PageEntry;
/// What:
///     `use music_player::player_content::page_folder_for;`.
///  The shared folder layout for one page.
/// Why:
///     the playing track's row place counts the same folder list the rows use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pageFolderFor } from "music-player/player_content";
/// ```
use music_player::player_content::page_folder_for;
/// What:
///     `use music_player::title_prefix::{display_title, shared_prefix_len};`.
///  The title shortening that drops the prefix a folder's files share.
/// Why:
///     a deck title that repeats its folder reads as noise (LS3).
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
///     `use music_player::track_entries::TrackListEntry;`.
///  One entry of a track list:
///      a playable row or a subfolder header.
/// Why:
///     the playing track's row place is counted over the selected page's row entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackListEntry } from "music-player/track_entries";
/// ```
use music_player::track_entries::TrackListEntry;
/// What:
///     `use search_core::folder_index::FolderListItem;`.
///  One row of a folder's flat list:
///      a track row or a subfolder header.
/// Why:
///     looking the playing track up in its own folder counts its track rows and skips the headers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderListItem } from "search_core/folder_index";
/// ```
use search_core::folder_index::FolderListItem;
/// What:
///     `use search_core::track_entries::track_title_for;`.
///  The shared title of one track's file name.
/// Why:
///     the deck heading and the title shortening read the same title Search shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { trackTitleFor } from "search_core/track_entries";
/// ```
use search_core::track_entries::track_title_for;

/// What:
/// `playing_page_label` gives the label of the page that holds queue index `index`,
/// or empty when none does.
/// Why:
/// a root-level track has no folder of its own,
/// so the deck falls back to the label of the page it is listed under.
pub(super) fn playing_page_label(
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
pub(super) fn deck_title_of(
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
pub(super) fn playing_row_position_in_entries(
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
pub(super) fn playing_row_position_in_page(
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
