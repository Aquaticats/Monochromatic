//! Page selection on the screen state:
//! the cached page index,
//! the selected page,
//! and the pages' measures.
//!
//! What:
//! `impl ScreenState` methods that set the queue names and take their page index,
//! find the selected page,
//! and watch which library paths belong to it.
//! Why:
//! every projection used to regroup the whole queue by name to find one page,
//! and every sweep chunk used to redo the projection;
//! with the index made along with the list,
//! a projection reads the selected page only,
//! and a measure report is checked against that page's paths instead of repainting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! state.setNames(names);                    // takes the names' page index
//! const page = state.currentPages().page(state.selectedPagePosition());
//! ```

/// Imports the clone-on-write type that lets the current page index be borrowed from the cache or built fresh.
use std::borrow::Cow;
/// Imports the set type that holds the paths of a page.
use std::collections::HashSet;
/// Imports the path type that names a track.
use std::path::PathBuf;
/// Imports the shared ownership type of the name list that the state hands out.
use std::sync::Arc;

/// Imports the page index that the state caches.
use music_player::page_index::PageIndex;
/// Imports the names a list arrives with and the pages of them.
use music_player::queue_names::QueueNames;
/// Imports the thread that frees what a new list replaces.
use music_player::prepared_track_list::free_elsewhere;
/// Imports the measure of each track.
use music_player::track_measure::TrackMeasure;

/// Imports the screen state that these methods extend.
use crate::ui_screen_view::ScreenState;

/// How many times the window counted repeated song names in tests.
/// Why:
/// a drawing test proves the count happens when the list arrives,
/// not on each projection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let duplicateSongFolderCalls = 0;
/// ```
/// How many times the window counted repeated song names in tests.
/// Why:
/// a drawing test proves the count happens when the list arrives,
/// not on each projection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let duplicateSongFolderCalls = 0;
/// ```
#[cfg(test)]
static DUPLICATE_SONG_FOLDER_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Count one call to `duplicate_song_folders` in tests.
/// Why:
/// the drawing test compares the count before and after projecting the same state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countDuplicateSongFolders(): void { calls += 1; }
/// ```
#[cfg(test)]
fn count_duplicate_song_folders() {
    DUPLICATE_SONG_FOLDER_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// Reset the test count of `duplicate_song_folders` calls.
/// Why:
/// each test starts from no calls of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resetDuplicateSongFolderCalls(): void { calls = 0; }
/// ```
#[cfg(test)]
pub(crate) fn reset_duplicate_song_folder_calls() {
    DUPLICATE_SONG_FOLDER_CALLS.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// How many times `duplicate_song_folders` ran in tests so far.
/// Why:
/// the drawing test reads this count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// duplicateSongFolderCalls(): number { return calls; }
/// ```
#[cfg(test)]
pub(crate) fn duplicate_song_folder_calls() -> usize {
    return DUPLICATE_SONG_FOLDER_CALLS.load(std::sync::atomic::Ordering::Relaxed);
}

/// The folder of each opened song whose shown name repeats,
/// by queue index.
/// What:
///     one entry per name:
/// the innermost folder name when another shown name equals it,
/// and `None` otherwise.
/// Why:
///     two songs of one name are told apart by their folder,
/// and no folder is invented where the path has none;
///     this runs once when an opened-songs list arrives,
/// not when the screen is drawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function duplicateSongFolders(names: string[], paths: string[]): Array<string | null> { /* count names, read parent */ }
/// ```
fn duplicate_song_folders(
    names: &[String],
    paths: &[PathBuf],
) -> Vec<Option<String>> {
    #[cfg(test)]
    count_duplicate_song_folders();
    let mut counts: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for name in names.iter() {
        let count: &mut usize = counts.entry(name.as_str()).or_default();
        *count += 1;
    }
    let mut folders: Vec<Option<String>> = Vec::with_capacity(names.len());
    for (index, name) in names.iter().enumerate() {
        let repeated: bool = counts.get(name.as_str()).copied().unwrap_or(0) > 1;
        if !repeated {
            folders.push(None);
            continue;
        }
        let folder: Option<String> = match paths.get(index) {
            Some(path) => match path.parent() {
                Some(parent) => match parent.file_name() {
                    Some(file_name) => {
                        let text: String = file_name.to_string_lossy().into_owned();
                        if text.is_empty() { None } else { Some(text) }
                    }
                    None => None,
                },
                None => None,
            },
            None => None,
        };
        folders.push(folder);
    }
    return folders;
}

/// What:
///      `pub struct WatchedPage { generation, page, paths }`.
///  The absolute paths of the selected page,
/// remembered for the library and page they were taken from.
/// Why:
///       A measure report repaints the window only when one of its paths is on the shown page;
/// the set is built once per page,
/// not once per report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WatchedPage {
    /// Queue generation the set was taken from.
    generation: u64,
    /// Display position of the page.
    page: usize,
    /// Paths of the page's tracks.
    paths: HashSet<PathBuf>,
}

/// Methods of `ScreenState` about pages.
impl ScreenState {
    /// What:
    /// `set_names` replaces the queue names and their page index and starts a new queue generation.
    /// What is replaced is freed on another thread.
    /// Why:
    /// the engine's lists arrive with their names and pages made,
    /// so this costs the window the same in a library of any size.
    /// Returns the shared names so the Search index can be fed from them without another copy.
    pub fn set_names(
        &mut self,
        names: impl Into<QueueNames>,
    ) -> Arc<Vec<String>> {
        if let Some(paths) = self.paths_to_come.take() {
            free_elsewhere(std::mem::replace(&mut self.paths, paths));
        }
        let queue: QueueNames = names.into();
        let shared: Arc<Vec<String>> = queue.shared();
        let pages: Arc<PageIndex> = queue.pages();
        // What:     `std::mem::replace` puts the new value in and hands back the old one.
        // Why:      freeing a million names takes long enough to be seen.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.names = shared; // the garbage collector frees the old ones
        // ```
        let old_names: Arc<Vec<String>> = std::mem::replace(&mut self.names, Arc::clone(&shared));
        let old_pages: Arc<PageIndex> = std::mem::replace(&mut self.page_index, pages);
        free_elsewhere((old_names, old_pages));
        if self.opened_songs {
            self.opened_song_folders = duplicate_song_folders(shared.as_slice(), self.paths.as_slice());
        } else {
            self.opened_song_folders.clear();
        }
        self.queue_generation += 1;
        self.watched_page = None;
        return shared;
    }

    /// Record whether the source is an opened-songs list.
    /// Why:
    /// the flag arrives before the list's names,
    /// which `set_names` counts once;
    /// leaving the list clears its folder answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setOpenedSongs(opened: boolean): void { this.openedSongs = opened; if (!opened) { this.openedSongFolders = []; this.openedFolderWritable.clear(); } }
    /// ```
    pub fn set_opened_songs(&mut self, opened: bool) {
        self.opened_songs = opened;
        if !opened {
            self.opened_song_folders.clear();
            self.opened_folder_writable.clear();
        }
    }

    /// What:
    /// `set_names_keeping_place` replaces the queue names after a rescan and,
    /// when the selected folder is gone,
    /// selects the folder now at the same place in the list.
    /// Why:
    /// deleting the last file of the folder on screen used to switch the view to the first folder with no word
    /// (the polish review finding PB2).
    /// The nearest folder keeps the user in the same part of the list.
    pub fn set_names_keeping_place(
        &mut self,
        names: impl Into<QueueNames>,
    ) -> Arc<Vec<String>> {
        let previous_position: usize = self.selected_page_position();
        let had_selection: bool = !self.selected_key.is_empty();
        let shared: Arc<Vec<String>> = self.set_names(names);
        if !had_selection
            || self
                .page_index
                .position_of_identity(&self.selected_key)
                .is_some()
        {
            return shared;
        }
        let count: usize = self.page_index.page_count();
        if count == 0 {
            return shared;
        }
        let nearest: usize = previous_position.min(count - 1);
        if let Some(page) = self.page_index.page(nearest) {
            tracing::info!(from = %self.selected_key, to = %page.identity, "the selected folder is gone; its neighbor is shown");
            self.selected_key = page.identity.clone();
        }
        return shared;
    }

    /// What:
    /// `set_source_root_name` records the opened folder's name.
    /// Why:
    /// the first-run copy and the header name the folder;
    /// the pages are built from the names alone (loose files sit in the virtual folders of their letters,
    /// as in Search),
    /// so the name does not touch them.
    pub fn set_source_root_name(
        &mut self,
        name: Option<String>,
    ) {
        self.root_known = true;
        self.source_root_name = name;
        // What:     `None` is the absent value of an `Option`.
        // Why:      A folder that is named for any other reason is no longer the one waited for.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.folderAway = undefined;
        // ```
        self.folder_away = None;
        self.folder_denied = false;
        self.folder_two_fit = false;
    }

    /// What:
    /// `current_pages` is the page index of the current names.
    /// Why:
    /// a state whose names were assigned without `set_names` (a test fixture) still gets correct pages:
    /// the index is rebuilt for that call only,
    /// which is slow but never wrong.
    pub fn current_pages(&self) -> Cow<'_, PageIndex> {
        if self.page_index.covered() == self.names.len() {
            return Cow::Borrowed(&self.page_index);
        }
        return Cow::Owned(PageIndex::build(&self.names));
    }

    /// What:
    /// `selected_page_position` is the display position of the selected page,
    /// or the first page.
    /// Why:
    /// a queue rebuild keeps the same folder selected when its identity survives.
    pub fn selected_page_position(&self) -> usize {
        return self
            .current_pages()
            .position_of_identity(&self.selected_key)
            .unwrap_or(0);
    }

    /// What:
    /// `page_key_of_index` gives the identity of the page holding queue index `index`.
    /// Why:
    /// a track that starts playing moves the picker to its folder,
    /// and finding that page must not scan the queue.
    pub fn page_key_of_index(
        &self,
        index: usize,
    ) -> Option<String> {
        let pages: Cow<'_, PageIndex> = self.current_pages();
        let position: usize = pages.page_of_index(index)?;
        return pages.identity_at(position);
    }

    /// What:
    /// `selected_page_scope_indices` lists the queue indices of the selected page,
    /// in page order.
    /// Why:
    /// the engine plays shuffle-this-page and in-order from the page the user is looking at.
    pub fn selected_page_scope_indices(&self) -> Vec<usize> {
        let pages: Cow<'_, PageIndex> = self.current_pages();
        let position: usize = pages.position_of_identity(&self.selected_key).unwrap_or(0);
        return match pages.page(position) {
            Some(page) => {
                let mut scope: Vec<usize> = Vec::with_capacity(page.indices().len());
                for index in page.indices() {
                    scope.push(*index as usize);
                }
                scope
            }
            None => Vec::new(),
        };
    }

    /// What:
    /// `row_of_song` gives the row that shows the song of this name,
    /// looking at `row` first,
    /// or nothing when the list no longer holds it.
    /// Why:
    /// a Search result was made from a list the window may have replaced;
    /// only then is the list read through,
    /// once for one press.
    pub fn row_of_song(&self, row: usize, name: &str) -> Option<usize> {
        if self.names.get(row).map(String::as_str) == Some(name) {
            return Some(row);
        }
        for (other, shown) in self.names.iter().enumerate() {
            if shown == name {
                return Some(other);
            }
        }
        return None;
    }

    /// What:
    /// `shown_page_identity` names the page on screen,
    /// or nothing while there is no page.
    /// Why:
    /// the engine is told the page by its identity,
    /// which means the same page in a list the window does not show yet.
    pub fn shown_page_identity(&self) -> Option<String> {
        let pages: Cow<'_, PageIndex> = self.current_pages();
        let position: usize = pages.position_of_identity(&self.selected_key).unwrap_or(0);
        return pages.identity_at(position);
    }

    /// What:
    /// `measures_touch_selected_page` tells whether any reported path is on the selected page.
    /// Why:
    /// a sweep reports hundreds of thousands of tracks in chunks,
    /// and only a chunk that holds a shown row can change what the window draws.
    pub fn measures_touch_selected_page(
        &mut self,
        reported: &[(PathBuf, TrackMeasure)],
    ) -> bool {
        let position: usize = self.selected_page_position();
        let stale: bool = !matches!(&self.watched_page, Some(watched) if watched.generation == self.queue_generation && watched.page == position);
        if stale {
            let indices: Vec<usize> = self.selected_page_scope_indices();
            let mut paths: HashSet<PathBuf> = HashSet::new();
            for index in &indices {
                if let Some(path) = self.paths.get(*index) {
                    paths.insert(path.clone());
                }
            }
            self.watched_page = Some(WatchedPage {
                generation: self.queue_generation,
                page: position,
                paths,
            });
        }
        if let Some(watched) = self.watched_page.as_ref() {
            for (path, _measure) in reported {
                if watched.paths.contains(path) {
                    return true;
                }
            }
        }
        return false;
    }
}

/// What:
///      `pub fn select_folder_label(state: &mut ScreenState, label: &str) -> Option<Vec<usize>>`.
///  Selects the first page named `label`,
/// closes the picker,
/// and returns its scope.
/// Why:
///       A folder pick changes the selected page and the engine scope together;
/// an unknown label changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const selectFolderLabel = (state: ScreenState, label: string): number[] | null => { ... };
/// ```
pub fn select_folder_label(
    state: &mut ScreenState,
    label: &str,
) -> Option<Vec<usize>> {
    let identity: String = {
        let pages: Cow<'_, PageIndex> = state.current_pages();
        let position: usize = pages.position_of_label(label)?;
        pages.page(position)?.identity.clone()
    };
    state.selected_key = identity;
    state.picker_open = false;
    return Some(state.selected_page_scope_indices());
}
