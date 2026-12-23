//! Controller side of the music folder cache:
//! open,
//! show the saved list,
//! one look,
//! takeover and flush.
//!
//! What:
//! `MusicFolderStart` holds the async worker handle,
//! the running look and the pending open.
//! The methods here answer the worker's messages on the controller thread,
//! install the saved list and levels before any walk,
//! run one look on its own thread,
//! edit the shown list in place,
//! and hand the look to the worker for apply_look,
//! takeover and one flush.
//! Why:
//! no controller call waits for the cached folder,
//! a launch shows its list from the device file at once,
//! and the single walk's names,
//! sizes and times serve the list,
//! the private cache relock and the facts file.

/// What:
/// imports `` so controller music folder can reach the shared types and helpers it names.
use std::collections::{
    HashSet,
};
/// What:
/// imports `` so controller music folder can reach the shared types and helpers it names.
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// imports `std::sync::mpsc` so controller music folder can reach the shared types and helpers it names.
use std::sync::mpsc;
/// What:
/// `#[cfg(test)]` holds state for controller music folder.
#[cfg(test)]
use std::sync::Arc;
/// What:
/// imports `` so controller music folder can reach the shared types and helpers it names.
use std::thread::{
    self,
    Thread,
};

/// What:
/// imports `truepeak_core::KeystoreNoticeEvent` so controller music folder can reach the shared types and helpers it names.
use truepeak_core::KeystoreNoticeEvent;
/// What:
/// imports `` so controller music folder can reach the shared types and helpers it names.
use truepeak_core::facts_of_a_library::{
    FolderLook,
    LaunchEntry,
    Level,
    ObservedFile,
};
/// What:
/// imports `` so controller music folder can reach the shared types and helpers it names.
use crate::command::{
    PlaybackMode,
    Update,
};
/// What:
/// imports `crate::controller::Controller` so controller music folder can reach the shared types and helpers it names.
use crate::controller::Controller;
/// What:
/// imports `crate::folder_write_failure::FolderWriteFailureNotice` so controller music folder can reach the shared types and helpers it names.
use crate::folder_write_failure::FolderWriteFailureNotice;
/// What:
/// imports `` so controller music folder can reach the shared types and helpers it names.
use crate::music_folder_library_service::{
    LookIntegration,
    MusicFolderEvent,
    MusicFolderLibrary,
    OpenAnswer,
    OpenRequest,
};
/// What:
/// imports `` so controller music folder can reach the shared types and helpers it names.
use crate::music_folder_library_service::{
    path_below_root,
    path_from_below_root,
};
/// What:
/// imports `` so controller music folder can reach the shared types and helpers it names.
use crate::walk_order::{
    locate,
    sort_in_walk_order,
};

/// Seconds in one day for the gone-day rule.
const SECONDS_PER_DAY: u64 = 86_400;

/// The session file's saved place and the library and track it belongs to.
#[derive(Clone)]
pub(crate) struct SessionPlace {
    /// Library the saved place belongs to.
    pub source_root: Option<PathBuf>,
    /// Plain saved track path when one was stored.
    pub selected: Option<PathBuf>,
    /// Whether the session holds its track sealed,
    /// so that only the keystore can tell which one it is.
    pub holds_sealed_track: bool,
    /// Saved position in seconds.
    pub position_secs: f64,
    /// Writing time of the saved position.
    pub written_at_nanos: Option<u64>,
}

/// Methods of the session place.
impl SessionPlace {
    /// Read the place and the library and track it belongs to.
    pub(crate) fn load() -> SessionPlace {
        let session = crate::session::Session::load();
        return SessionPlace {
            source_root: session.source_root,
            selected: session.selected,
            holds_sealed_track: session.selected_sealed.is_some(),
            position_secs: session.position_secs,
            written_at_nanos: session.position_written_at_nanos,
        };
    }

    /// Whether the saved library is this opened library.
    fn same_library(
        &self,
        root: &Path,
    ) -> bool {
        let Some(saved) = self.source_root.as_ref() else {
            return false;
        };
        let saved_real: PathBuf = match std::fs::canonicalize(saved) {
            Ok(path) => path,
            Err(_) => saved.clone(),
        };
        let root_real: PathBuf = match std::fs::canonicalize(root) {
            Ok(path) => path,
            Err(_) => root.to_path_buf(),
        };
        return saved_real == root_real;
    }

    /// The saved track made absolute below `root`.
    fn saved_track(
        &self,
        root: &Path,
    ) -> Option<PathBuf> {
        let selected = self.selected.as_ref()?;
        if selected.is_relative() {
            return Some(root.join(selected));
        }
        return Some(selected.clone());
    }
}

/// One pending open that waits for the device's own cache answer.
pub(crate) enum PendingOpenKind {
    /// A session restore with its saved place and settings.
    Restore {
        /// Saved selected track.
        selected: Option<PathBuf>,
        /// Saved position in seconds.
        position: f64,
        /// Saved volume.
        volume: f32,
        /// Saved playback mode.
        playback_mode: PlaybackMode,
        /// Session place that may be newer for the same track.
        place: SessionPlace,
    },
    /// A folder open with its preselect and play flags.
    OpenRoot {
        /// Track to preselect.
        select: Option<PathBuf>,
        /// Whether to start playing.
        play: bool,
        /// Session place that may be newer for the same track.
        place: SessionPlace,
    },
}

/// One open waiting for the worker's opening message.
pub(crate) struct PendingOpen {
    /// The opened folder.
    pub(crate) root: PathBuf,
    /// What to do with the answer.
    pub(crate) kind: PendingOpenKind,
}

/// One message from the look thread.
pub(crate) enum LookEvent {
    /// The one walk finished.
    Done {
        /// Look attempt identifier.
        id: u64,
        /// The opened folder.
        root: PathBuf,
        /// Every audio path in walk order.
        tracks: Vec<PathBuf>,
        /// Every audio file's relative path,
        /// size and time.
        observed: Vec<ObservedFile>,
        /// Whether the first folder holding audio was listed.
        first_album_listed: bool,
        /// Whether every folder below the opened one was listed without an error.
        ended_without_error: bool,
    },
}

/// One running look and its event receiver.
pub(crate) struct LookRun {
    /// Look attempt identifier.
    pub(crate) id: u64,
    /// Watcher rescan count when this look started.
    pub(crate) generation: u64,
    /// Channel receiving the look's finish.
    pub(crate) events: mpsc::Receiver<LookEvent>,
}

/// State the controller keeps for the music folder cache.
pub(crate) struct MusicFolderStart {
    /// The open worker handle.
    pub(crate) library: Option<MusicFolderLibrary>,
    /// The open waiting for the worker's answer.
    pub(crate) pending_open: Option<PendingOpen>,
    /// The one look running after a cached start.
    pub(crate) look: Option<LookRun>,
    /// Identifier of the newest look.
    pub(crate) look_id: u64,
    /// Count of watcher changes and rescans that make a running look's snapshot stale.
    pub(crate) rescan_generation: u64,
    /// Count of look,
    /// takeover and flush answers handled,
    /// so tests wait for the whole follow-up.
    pub(crate) integrated_looks: u64,
    /// The last failed flush's notice kept for the next task.
    pub(crate) last_flush_failure: Option<FolderWriteFailureNotice>,
    /// Paths that already carry a usable level from the music folder,
    /// so a sweep does not measure them again.
    pub(crate) known_level_paths: HashSet<PathBuf>,
    /// Test-only gate called before the look walks.
    #[cfg(test)]
    pub(crate) look_gate: Option<Arc<dyn Fn() + Send + Sync>>,
}

/// What:
/// the methods of `impl MusicFolderStart` used while controller music folder runs.
impl MusicFolderStart {
    /// Build the empty state.
    pub(crate) fn new() -> MusicFolderStart {
        return MusicFolderStart {
            library: None,
            pending_open: None,
            look: None,
            look_id: 0,
            rescan_generation: 0,
            integrated_looks: 0,
            last_flush_failure: None,
            known_level_paths: HashSet::new(),
            #[cfg(test)]
            look_gate: None,
        };
    }
}

/// Return today's whole-day number for the gone marker.
fn current_day() -> u32 {
    let seconds: u64 = match std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => duration.as_secs(),
        Err(_) => 0,
    };
    return (seconds / SECONDS_PER_DAY) as u32;
}

/// Convert relative cache path bytes to an absolute path below `root`.
fn absolute_paths(
    root: &Path,
    entries: &[LaunchEntry],
) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::with_capacity(entries.len());
    for entry in entries {
        paths.push(path_from_below_root(root, &entry.path));
    }
    return paths;
}

/// Convert relative cache level paths to absolute paths with gains.
fn absolute_gains(
    root: &Path,
    levels: &[(Vec<u8>, Level)],
) -> Vec<(PathBuf, f32, truepeak_core::DecisionKind)> {
    let mut gains: Vec<(PathBuf, f32, truepeak_core::DecisionKind)> = Vec::with_capacity(levels.len());
    for (path, level) in levels {
        gains.push((path_from_below_root(root, path), level.gain, level.kind));
    }
    return gains;
}

/// What:
/// `start` holds the part of controller music folder that runs there.
#[path = "controller_music_folder_start.rs"]
mod start;
/// The look thread and its controller methods.
#[path = "controller_music_folder_look.rs"]
mod look;
/// The cached list installation methods.
#[path = "controller_music_folder_install.rs"]
mod install;

/// Unit tests of the cached start,
/// the one look,
/// takeover and flush.
#[cfg(test)]
#[path = "controller_music_folder_tests.rs"]
mod tests;
