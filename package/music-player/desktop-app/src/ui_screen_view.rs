//! Pure library screen state and its projection into the window's view model.
//!
//! What:
//! `ScreenState` holds the facts the engine has reported,
//! and `view` turns them into the rows,
//! picker and deck values the window shows.
//! Why:
//! the page rules (which folder is selected,
//! which tracks the engine scopes to) are decided here without a Slint window,
//! so they can be tested directly.
//! The projection itself lives in `ui_screen_view/projection.rs`,
//! which this module re-exports.

/// What:
/// `mod projection;` the `view` that turns the state into the window's models
/// (`src/ui_screen_view/projection.rs`).
/// Why:
/// the state and the rules that decide it are one role,
/// and building models from it is another,
/// so each can be read on its own.
mod projection;

/// Re-exports the projection,
/// which the screen and the tests still call as `ui_screen_view::view`.
pub use self::projection::view;

/// Imports the playback mode that the view shows.
use music_player::command::PlaybackMode;
/// Imports the page index that the state caches.
use music_player::page_index::PageIndex;
/// Imports the menu actions the open track menu offers,
/// which may leave out the trash entry.
use music_player::track_menu::TrackMenuAction;
/// Imports the shared ownership type of the name list that the state shares.
use std::sync::Arc;

/// Imports the row and picker name types that the state caches.
use crate::ui_screen_rows::ListRow;
/// Imports the scroll request that a view may carry.
use crate::ui_screen_scroll::ScrollRequest;
/// Imports the template editor state that the settings pages keep.
use music_player::template_editor_state::TemplateEditorState;

/// What:
/// `Route` names the screen the window shows over the player.
/// Why:
/// the window's `route` property is an integer,
/// and the Rust side keeps the names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Route = "player" | "search" | "settings" | "templateEditor" | "licenses";
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Route {
    /// The player:
    /// folder list,
    /// track list and transport deck.
    #[default]
    Player,
    /// The search page drawn over the player.
    Search,
    /// The settings page.
    Settings,
    /// The template editor drawn over the settings page.
    TemplateEditor,
    /// The licenses page,
    /// opened by the Licenses row of Settings.
    Licenses,
    /// The Text size page,
    /// opened by the Text size row of Settings (D146).
    TextSize,
    /// The Memory page,
    /// opened by the Memory for track levels row of Settings (D144).
    Memory,
    /// The Permissions page,
    /// opened by the Permissions row of Settings (D152).
    Permissions,
}

/// Methods of `Route`.
impl Route {
    /// What:
    /// `to_int` gives the integer the window's `route` property uses.
    /// Why:
    /// Slint has no enum binding in this crate,
    /// so routes cross as small integers.
    pub fn to_int(self) -> i32 {
        return match self {
            Route::Player => 0,
            Route::Search => 1,
            Route::Settings => 2,
            Route::TemplateEditor => 3,
            Route::Licenses => 4,
            Route::TextSize => 5,
            Route::Memory => 6,
            Route::Permissions => 7,
        };
    }
}

/// What:
/// `ScreenState` is the library and playback facts reported by the engine.
/// Why:
/// one value holds everything the view needs,
/// so a projection never reads the window back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScreenState = {
///   paths: string[]; names: string[]; currentIndex: number | null;
///   selectedKey: string; pickerOpen: boolean; trackName: string; mode: PlaybackMode;
///   playing: boolean; position: number; duration: number;
/// };
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScreenState {
    /// Absolute file paths of the queue,
    /// in queue order,
    /// shared with the engine that sent them.
    pub paths: Arc<Vec<std::path::PathBuf>>,
    /// Display names of the queue,
    /// in queue order.
    /// Shared with the Search feeder;
    /// assign through `set_names`.
    pub names: Arc<Vec<String>>,
    /// Pages of `names`,
    /// made with the list and shared with the engine.
    pub page_index: Arc<PageIndex>,
    /// Number of queues received;
    /// the page index and the watched page are valid for one value of it.
    pub queue_generation: u64,
    /// Paths of the selected page,
    /// for deciding whether a measure report changes what is shown.
    pub watched_page: Option<crate::ui_screen_pages::WatchedPage>,
    /// Queue index of the playing track.
    pub current_index: Option<usize>,
    /// Identity of the selected folder page;
    /// empty selects the first page.
    pub selected_key: String,
    /// Whether the folder picker replaces the track list on the folded layout.
    pub picker_open: bool,
    /// Display name of the playing track,
    /// or empty when none is loaded.
    pub track_name: String,
    /// Playback mode from the engine.
    pub mode: PlaybackMode,
    /// Whether audio is playing.
    pub playing: bool,
    /// Playback position in seconds.
    pub position: f64,
    /// Duration of the playing track in seconds.
    pub duration: f64,
    /// Screen shown over the player.
    pub route: Route,
    /// Search query of the current Search visit;
    /// a new visit starts empty (D66).
    pub search_query: String,
    /// What the Search page shows and the newest query sequence,
    /// kept between answers.
    pub search_ui: crate::ui_search_apply::SearchUi,
    /// Row,
    /// display name and path of the song whose track menu is open,
    /// or None.
    /// Taken when the menu is asked for,
    /// so a list that arrives while it is open cannot move another song under it.
    pub menu_song: Option<(usize, String, std::path::PathBuf)>,
    /// Paths of a list whose names have not arrived yet.
    /// `set_names` installs them with the names,
    /// so a row never shows one song's name beside another's path.
    pub paths_to_come: Option<Arc<Vec<std::path::PathBuf>>>,
    /// Whether the engine has reported the library at least once.
    pub loaded: bool,
    /// Whether the source is a list of opened songs in place of a folder (D171).
    pub opened_songs: bool,
    /// The folder each opened song lies in when its shown name repeats,
    /// by queue index;
    /// empty for a folder.
    /// Why:
    /// counted once when the list arrives,
    /// never when the screen is drawn.
    pub opened_song_folders: Vec<Option<String>>,
    /// Whether each folder holding an opened song may be written,
    /// as the engine's drive thread answered;
    /// absent until it has.
    pub opened_folder_writable: std::collections::HashMap<std::path::PathBuf, bool>,
    /// The actions the open track menu offers,
    /// in the order shown.
    pub menu_actions: Vec<TrackMenuAction>,
    /// Whether the engine is reading a folder right now:
    /// set when the walk starts,
    /// cleared when its queue arrives.
    pub reading: bool,
    /// Whether the list is the rows of a walk that still runs.
    pub walked: bool,
    /// Set while the folder to open is away:
    /// `true` when its drive answered that it is not there,
    /// `false` when it has not answered.
    pub folder_away: Option<bool>,
    /// Set while the folder to open is one the system does not let the player read.
    pub folder_denied: bool,
    /// Set while two mounted folders fit the one to open equally.
    pub folder_two_fit: bool,
    /// Library paths that could not be opened for playback,
    /// which their rows mark.
    pub unplayable: std::collections::HashSet<std::path::PathBuf>,
    /// Saved track rows template text,
    /// or None for the default.
    pub track_rows_template: Option<String>,
    /// Saved playing track template text,
    /// or None for the default.
    pub playing_template: Option<String>,
    /// Auto-play on select (D129):
    /// whether a click,
    /// Enter or Search result on another track also starts it.
    pub auto_play_on_select: bool,
    /// Text size setting:
    /// the pixel size of each of four texts,
    /// which the window draws them at.
    pub text_sizes: music_player::text_size::TextSizes,
    /// What:
    /// `memory_limit_mb` is the chosen whole-MB limit for saved track levels,
    /// or `None` for Automatic.
    /// Why:
    /// the Settings row and the Memory page show it,
    /// and the cache actor takes a change of it at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// memoryLimitMb: number | null;
    /// ```
    pub memory_limit_mb: Option<usize>,
    /// What:
    /// `app_volume_percent` is the app's own volume in whole percent,
    /// or `None` before Settings loaded a kept value (full volume).
    /// Why:
    /// the Settings row shows it and the engine is given each change while the slider moves (D194).
    pub app_volume_percent: Option<u8>,
    /// Template editor value while Settings or the editor is open.
    pub editor: Option<TemplateEditorState>,
    /// Length and peak of each library path,
    /// as the engine has reported them.
    pub measures: music_player::track_measure::Measures,
    /// What:
    /// A shared reference to the path of the inspected file,
    /// separate from playback and selection.
    /// Why:
    /// The worker and the window share one identity per opening,
    /// even on a second visit to the same path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// detailsTarget?: { path: string };
    /// ```
    pub details_target: Option<Arc<std::path::Path>>,
    /// Linear attenuation gain of the inspected file's newest decision,
    /// or `None` before one exists.
    pub details_playback_level: Option<f32>,
    /// Whether the engine has reported the opened folder,
    /// even when it reported that none is open.
    pub root_known: bool,
    /// Display name of the opened folder,
    /// or `None` when no folder is open.
    pub source_root_name: Option<String>,
    /// Scroll request set by a reveal action,
    /// used by the next projection and then cleared.
    pub scroll_request: Option<ScrollRequest>,
    /// Identity of the page shown by the last projection that had rows,
    /// or `None` before any such projection.
    pub last_page_key: Option<String>,
    /// Whether the one-time reveal of the restored playing track has happened or the user has already acted,
    /// so a later change of the playing track never scrolls the list.
    pub startup_reveal_done: bool,
    /// Rows of the track list as the last projection showed them,
    /// for the list keys.
    pub shown_rows: Vec<ListRow>,
    /// List position and track ordinal of each track row on the shown page,
    /// keyed by its library index.
    /// Why:
    /// a song change,
    /// the ring and the state line find one row without walking the shown rows.
    pub shown_row_of_index: std::collections::HashMap<i32, (usize, usize)>,
    /// Name rows of the folder picker as it was last built,
    /// for the list keys.
    pub shown_names: Arc<crate::ui_picker::PickerData>,
    /// Which list the folder picker was last built from.
    pub picker_built: crate::ui_picker::PickerBuilt,
    /// Title of the folder the last projection showed,
    /// which the folder ring starts on.
    pub shown_folder: String,
    /// Library index of the track row with the keyboard ring.
    pub ring_track: Option<i32>,
    /// Name of the folder with the keyboard ring.
    pub ring_folder: Option<String>,
    /// Highlighted row of the open track menu,
    /// which the keyboard moves.
    pub menu_ring: Option<usize>,
    /// True when the next track menu was asked for from the keyboard,
    /// so it opens with its first row highlighted.
    pub menu_by_key: bool,
    /// Highlighted result of the Search page,
    /// which the keyboard moves.
    pub search_ring: Option<usize>,
}

/// Methods of `ScreenState`.
impl ScreenState {
    /// What:
    /// `library_heading` names the opened folder for the heading above the unfolded folder pane.
    /// Why:
    /// the pane is headed by the folder it lists;
    /// before any folder is open,
    /// or when the engine reports none,
    /// the generic word "Folders" stands in so the heading is never blank.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const libraryHeading = (s: ScreenState): string => s.sourceRootName?.trim() || "Folders";
    /// ```
    pub fn library_heading(&self) -> String {
        return match self.source_root_name.as_deref().map(str::trim) {
            Some(name) if !name.is_empty() => name.to_string(),
            _ => "Folders".to_string(),
        };
    }

    /// What:
    /// `deck_disabled` tells whether the transport deck is switched off.
    /// Why:
    /// with no track to play (a folder being read,
    /// or a library without audio) the seek bar,
    /// the transport and the mode group would look live and do nothing (the polish review finding EM2).
    pub fn deck_disabled(&self) -> bool {
        // Rows of a running walk have nothing for the transport until one of them is loaded.
        return self.reading
            || self.names.is_empty()
            || (self.walked && self.track_name.is_empty());
    }

    /// What:
    /// `aim_menu` notes the song row `index` shows as the track menu's.
    /// Why:
    /// a menu action runs on the song the menu was opened for,
    /// which the row number stops naming once another list arrives.
    pub fn aim_menu(
        &mut self,
        index: Option<usize>,
    ) {
        self.menu_song = match index {
            Some(row) => match (self.names.get(row), self.paths.get(row)) {
                (Some(name), Some(path)) => Some((row, name.clone(), path.clone())),
                _ => None,
            },
            None => None,
        };
    }

    /// What:
    /// `menu_target` gives the open track menu's row,
    /// display name and absolute path,
    /// as they were when it opened.
    /// Why:
    /// the menu's actions read it.
    pub fn menu_target(&self) -> Option<(usize, String, std::path::PathBuf)> {
        return self.menu_song.clone();
    }

    /// The measure of the path the File details dialog inspects,
    /// or `None` when it has none.
    /// Why:
    /// the window compares the inspected measure before and after new ones arrive.
    pub fn details_measure(&self) -> Option<music_player::track_measure::TrackMeasure> {
        let path = self.details_target.as_deref()?;
        return self.measures.get(path);
    }

    /// What:
    /// `shown_track_position` finds the list position of the track row with library index `library_index`
    /// on the shown page.
    /// Why:
    /// the ring and the state line ask for one row without walking the shown rows;
    /// a state built without the index falls back to the walk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function shownTrackPosition(state: ScreenState, libraryIndex: number | null): number | null {
    ///   if (libraryIndex === null) return null;
    ///   const entry = state.shownRowOfIndex.get(libraryIndex);
    ///   if (entry) return entry.position;
    ///   return state.shownRows.findIndex((row) => row.kind === 0 && row.index === libraryIndex);
    /// }
    /// ```
    pub fn shown_track_position(
        &self,
        library_index: Option<i32>,
    ) -> Option<usize> {
        let wanted: i32 = library_index?;
        if let Some((position, _ordinal)) = self.shown_row_of_index.get(&wanted) {
            return Some(*position);
        }
        for (position, row) in self.shown_rows.iter().enumerate() {
            if row.kind == 0 && row.index == wanted {
                return Some(position);
            }
        }
        return None;
    }
}

/// What:
/// `ScreenView` is every value the window's folder,
/// list and deck views show.
/// Why:
/// the window receives one value per projection,
/// so its models are set together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScreenView = { folderTitle: string; rows: ListRow[]; pageKey: string; picker: Picker; ... };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenView {
    /// Title of the selected folder page.
    pub folder_title: String,
    /// Rows of the selected folder page,
    /// headers included.
    pub rows: Vec<ListRow>,
    /// Identity of the selected folder page,
    /// or empty when the queue has no pages.
    pub page_key: String,
    /// Title of the playing track on the deck,
    /// or empty.
    pub deck_title: String,
    /// Deck subtitle,
    /// such as "3 of 12",
    /// or empty.
    pub deck_subtitle: String,
    /// Folder label the shuffle-from-folder choice names.
    pub shuffle_folder_label: String,
    /// Folder that directly holds the playing track,
    /// or empty when nothing plays.
    pub deck_folder: String,
}

/// Page selection helpers live in `ui_screen_pages.rs` and keep their old paths here.
pub use crate::ui_screen_pages::select_folder_label;

/// Unit tests of `ui_screen_view`,
/// in the sidecar file `ui_screen_view_tests.rs`.
/// Role of the module:
/// pure library screen state and its projection into the window's view model.
#[cfg(test)]
#[path = "ui_screen_view_tests.rs"]
mod tests;
