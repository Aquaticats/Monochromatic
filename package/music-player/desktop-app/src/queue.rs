//! The desktop play queue:
//!  the track paths and display names,
//!  around the shared `play_queue::PlayQueue` that owns the mode,
//!  the displayed page scope,
//!  the play order and the cursor.
//!
//! What:
//!  this wrapper keeps only what names desktop files:
//!  the shared track list,
//!  its prepared page/name index,
//!  the display root and the current path lookup.
//!  All playback order and shuffle behavior comes from the shared crate.
//! Why:
//!  the desktop and Android players kept the queue twice and their answers drifted;
//!  one shared crate owns the queue,
//!  and this file hands the desktop paths to it.

/// What:
///      `use std::path::PathBuf;` imports the OWNED filesystem-path type
///           (heap-allocated,
///  growable).
///  Sibling:
///  `&Path`,
///  a borrowed view.
/// Why:
///       The queue stores the actual file paths it will hand to the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// What:
///     `Arc<T>` is a shared pointer that counts its owners,
///     safe to pass between threads;
///     `Rc<T>` counts too but must stay on one thread.
/// Why:
///     the list and its index are read by other threads without copying them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;

/// What:
///     `ListIndex` holds the pages of a list,
///     and `PreparedList` a list with its index.
/// Why:
///     the queue takes lists that were already gone through on another thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ListIndex, PreparedList } from './prepared_track_list';
/// ```
use crate::prepared_track_list::{
    ListIndex,
    PreparedList,
};
/// What:
///     `Pages`,
///     `PlayQueue` and `Scope` are the shared queue model.
/// Why:
///     desktop and Android answer page,
///     order and shuffle questions from one crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pages, PlayQueue, Scope } from 'play-queue';
/// ```
use play_queue::{
    Pages,
    PlayQueue,
};

/// What:
///      `use crate::command::PlaybackMode;` imports the shared mode enum re-exported by the command module.
/// Why:
///       The queue's scope and ordering depend on the shuffle mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlaybackMode } from "./command";
/// ```
use crate::command::PlaybackMode;

/// What:
///      `pub struct Queue { ... }` declares the desktop queue record.
///  Its fields are private,
///  so only this module can touch them directly.
/// Why:
///       Bundles the track paths with the shared queue behind methods that keep them consistent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Queue {
///   private tracks: string[];
///   private index: ListIndex;
///   private displayRoot: string | null;
///   private core: PlayQueue;
/// }
/// ```
pub struct Queue {
    /// The track paths in the order the user loaded them.
    tracks: Arc<Vec<PathBuf>>,
    /// The pages of `tracks`,
    /// made by the thread that made the list.
    index: Arc<ListIndex>,
    /// The opened folder that display names and pages are relative to,
    /// or `None` to strip the shared directory.
    display_root: Option<PathBuf>,
    /// The shared queue that owns mode,
    /// page scope,
    /// play order and cursor.
    core: PlayQueue,
}

/// What:
///      `impl Queue { ... }`.
///  The desktop wrapper's methods.
/// Why:
///       Group the queue's operations with its state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Queue { /* methods */ }
/// ```
impl Queue {
    /// Create an empty queue seeded from the clock so first-run shuffles differ between launches.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): Queue { return new Queue(seedFromClock()); }
    /// ```
    pub fn new() -> Queue {
        return Queue {
            tracks: Arc::default(),
            index: Arc::default(),
            display_root: None,
            core: PlayQueue::new(),
        };
    }

    /// Build a queue with a caller-chosen random seed for deterministic tests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static withRngSeed(seed: bigint): Queue { ... }
    /// ```
    pub fn with_rng_seed(seed: u64) -> Queue {
        return Queue {
            tracks: Arc::default(),
            index: Arc::default(),
            display_root: None,
            core: PlayQueue::with_rng_seed(seed),
        };
    }

    /// Number of tracks in the queue.
    pub fn len(&self) -> usize {
        return self.tracks.len();
    }

    /// Tracks in load order (as opened),
    /// regardless of shuffle.
    pub fn tracks(&self) -> &[PathBuf] {
        return &self.tracks;
    }

    /// The list itself,
    /// lent to another thread without a copy.
    pub fn shared_tracks(&self) -> Arc<Vec<PathBuf>> {
        return Arc::clone(&self.tracks);
    }

    /// The folder the installed list was prepared for.
    pub(crate) fn list_root(&self) -> Option<&std::path::Path> {
        return self.index.root.as_deref();
    }

    /// The display names of the list.
    pub fn names(&self) -> crate::queue_names::QueueNames {
        return match &self.index.shown {
            Some(shown) => crate::queue_names::QueueNames::prepared(
                Arc::clone(&shown.names),
                Arc::clone(&shown.pages),
            ),
            None => {
                crate::queue_names::QueueNames::of(self.shared_tracks(), self.display_root.clone())
            }
        };
    }

    /// Whether the queue has no tracks.
    pub fn is_empty(&self) -> bool {
        return self.tracks.is_empty();
    }

    /// Current completion and transport mode.
    pub fn playback_mode(&self) -> PlaybackMode {
        return self.core.playback_mode();
    }

    /// Name the opened folder that display names and pages are relative to.
    pub fn set_display_root(
        &mut self,
        root: Option<PathBuf>,
    ) {
        tracing::debug!(root = ?root, "the queue's display root is set");
        self.display_root = root;
    }

    /// The load-order index of the track with this path,
    /// or nothing when absent.
    pub fn position_of_path(
        &self,
        wanted: &std::path::Path,
    ) -> Option<usize> {
        if self.index.walk_ordered
            && let Some(root) = self.index.root.as_deref()
        {
            return match crate::walk_order::locate(&self.tracks, root, wanted) {
                Ok(at) if self.tracks[at].as_path() == wanted => Some(at),
                _ => None,
            };
        }
        crate::walked::note(self.tracks.len());
        for (index, track) in self.tracks.iter().enumerate() {
            if track.as_path() == wanted {
                return Some(index);
            }
        }
        return None;
    }

    /// The load-order index of the current track,
    /// or nothing.
    pub fn current_index(&self) -> Option<usize> {
        return self.core.current_index();
    }

    /// The display name of the track at `position`,
    /// or `None` outside the list.
    pub(crate) fn display_name_at(
        &self,
        position: usize,
    ) -> Option<String> {
        let path: &PathBuf = self.tracks.get(position)?;
        if self.index.names_are_file_names {
            return Some(crate::relpath::song_file_name(path));
        }
        return Some(crate::relpath::display_name_below(
            path,
            self.index.prefix_len,
        ));
    }

    /// The current track's path,
    /// or nothing.
    pub fn current_path(&self) -> Option<&PathBuf> {
        return match self.core.current_index() {
            Some(index) => Some(&self.tracks[index]),
            None => None,
        };
    }

    /// Replace the tracks with a freshly prepared list.
    pub fn set_tracks(
        &mut self,
        tracks: Vec<PathBuf>,
    ) {
        let list: PreparedList = PreparedList::prepare(tracks, self.display_root.as_deref());
        self.install(list);
    }

    /// Replace the list with one prepared elsewhere,
    /// keeping the chosen page.
    pub(crate) fn install(
        &mut self,
        list: PreparedList,
    ) {
        let fitting: PreparedList = if list.index.root.as_deref() != self.display_root.as_deref() {
            tracing::debug!(
                tracks = list.tracks.len(),
                "the list was prepared for another folder; preparing it again"
            );
            let tracks: Vec<PathBuf> = list.tracks.to_vec();
            crate::prepared_track_list::free_elsewhere(list);
            PreparedList::prepare_unnamed(tracks, self.display_root.as_deref())
        } else {
            list
        };
        let pages: Pages = fitting.index.pages.clone();
        let old_tracks: Arc<Vec<PathBuf>> = std::mem::replace(&mut self.tracks, fitting.tracks);
        let old_index: Arc<ListIndex> = std::mem::replace(&mut self.index, Arc::new(fitting.index));
        drop_elsewhere(old_tracks, old_index);
        self.core.install(pages);
    }

    /// Empty the queue and free its list on another thread;
    /// for a controller that is closing.
    pub(crate) fn let_go_of_the_list(&mut self) {
        let tracks: Arc<Vec<PathBuf>> = std::mem::take(&mut self.tracks);
        let index: Arc<ListIndex> = std::mem::take(&mut self.index);
        self.core.install(Pages::default());
        drop_elsewhere(tracks, index);
    }

    /// Drop the current-track selection.
    pub fn clear_selection(&mut self) {
        self.core.clear_selection();
    }

    /// Change the playback mode while keeping the currently playing track current.
    pub fn set_playback_mode(
        &mut self,
        mode: PlaybackMode,
    ) {
        self.core.set_playback_mode(mode);
    }

    /// Update the displayed page's load-order scope while retaining current audio.
    pub fn set_page_scope(
        &mut self,
        indices: Vec<usize>,
    ) {
        self.core.set_page_scope(indices);
    }

    /// Take the page of this identity as the displayed one.
    pub(crate) fn set_page(
        &mut self,
        identity: &str,
    ) {
        if self.core.pages().page_with_identity(identity).is_none() {
            tracing::debug!(identity, "the list has no such page; the page scope stays");
            return;
        }
        self.core.set_page(identity);
    }

    /// One track path on the displayed page,
    /// or nothing.
    pub(crate) fn page_scope_anchor_path(&self) -> Option<&PathBuf> {
        let first: usize = self.core.page_scope_first()?;
        return self.tracks.get(first);
    }

    /// Select a track as current,
    /// switching the playback scope when it is on another page.
    pub fn play_index(
        &mut self,
        track: usize,
    ) -> Option<usize> {
        return self.core.play_index(track);
    }

    /// Restore a relocated selected track without replacing the displayed-page scope.
    pub fn restore_index_preserving_page(
        &mut self,
        track: usize,
    ) -> Option<usize> {
        return self.core.restore_index_preserving_page(track);
    }

    /// Step to the next track after a natural end or a manual Next.
    pub fn advance(
        &mut self,
        natural: bool,
    ) -> Option<usize> {
        let next: Option<usize> = self.core.advance(natural);
        if next.is_none() && natural && self.core.playback_mode() == PlaybackMode::InOrder {
            tracing::info!(
                slot = ?self.core.cursor_position(),
                "In order reached the end of the scope; nothing follows"
            );
        }
        return next;
    }

    /// The load-order index that `advance` with the same `natural` will return next,
    /// without moving.
    pub fn peek_next(
        &mut self,
        natural: bool,
    ) -> Option<usize> {
        return self.core.peek_next(natural);
    }

    /// The one track worth reading into memory ahead of playback.
    pub fn peek_worth_reading_ahead(&mut self) -> Option<usize> {
        return self.core.peek_worth_reading_ahead();
    }

    /// The first track of the displayed page,
    /// or the first track of the queue when none is shown.
    pub fn first_in_scope(&self) -> Option<usize> {
        return self.core.first_in_scope();
    }

    /// Put the cursor on the first track of the scope and return it.
    pub fn rewind_scope(&mut self) -> Option<usize> {
        let first: Option<usize> = self.core.rewind_scope();
        if let Some(track) = first {
            tracing::info!(
                slot = ?self.core.cursor_position(),
                track,
                "the cursor is back on the first track of the scope"
            );
        }
        return first;
    }

    /// Step backward through the scope or the shuffle history.
    pub fn prev(&mut self) -> Option<usize> {
        return self.core.prev();
    }
}

/// Free a list and its index on a thread of their own,
/// when there is anything to free.
fn drop_elsewhere(
    tracks: Arc<Vec<PathBuf>>,
    index: Arc<ListIndex>,
) {
    if tracks.is_empty() {
        return;
    }
    crate::prepared_track_list::free_elsewhere((tracks, index));
}

/// Lets `Queue::default()` work and matches the seeded constructor.
impl Default for Queue {
    /// What:
    /// `fn default() -> Queue` gives the queue that stands there before any folder was opened.
    /// Why:
    /// a type that holds a queue can be made with `Default` only when the queue can,
    /// and both ways of making an empty one have to give the same.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static default(): Queue { return new Queue(); }
    /// ```
    fn default() -> Queue {
        return Queue::new();
    }
}

/// The display paths of the queue's tracks.
#[path = "queue_display_paths.rs"]
mod display_paths;

/// Tests of the desktop queue wrapper and the shared queue behavior it exposes.
#[cfg(test)]
#[path = "queue_tests.rs"]
mod tests;
