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
use std::collections::HashSet;
/// What:
/// imports `` so controller music folder can reach the shared types and helpers it names.
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// imports `std::sync::mpsc` so controller music folder can reach the shared types and helpers it names.
use std::sync::mpsc;
/// `Arc` and `Mutex` share the measured-list sink between the sweep and the controller.
use std::sync::{
    Arc,
    Mutex,
};
/// What:
/// imports `` so controller music folder can reach the shared types and helpers it names.
use std::thread::{
    self,
    Thread,
};

/// Import the notifier handle the controller tells about write failures.
use crate::folder_write_notification::FolderWriteNotifier;
/// Import the decision a measured track carries.
use truepeak_core::Decision;
/// Import the keystore notice event the cached start emits.
use truepeak_core::KeystoreNoticeEvent;

/// Maximum looks started at one opened folder after a look was dropped as stale.
/// Why:
/// changes can keep arriving during the first look;
/// a few retries let the look settle without restarting forever.
const MAX_LOOK_RETRIES: u32 = 3;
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
use crate::walk_order::locate;
/// What:
/// imports `` so controller music folder can reach the shared types and helpers it names.
use truepeak_core::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};

/// Seconds in one day for the gone-day rule.
const SECONDS_PER_DAY: u64 = 86_400;

/// A track that is to be chosen and has to be looked for in a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AwaitedTrack = { path: string } | { hash: string };
/// ```
pub(crate) enum AwaitedTrack {
    /// Known by its path.
    Path(
        /// The path,
        /// whole or below the folder.
        PathBuf,
    ),
    /// Known by the hash of its path below the folder,
    /// as the session keeps it.
    Hash(
        /// The hash,
        /// as hexadecimal digits.
        String,
    ),
}

/// The session file's saved place and the library and track it belongs to.
#[derive(Clone)]
pub(crate) struct SessionPlace {
    /// The newest place the session knows,
    /// by the track's hash.
    pub last_place: Option<crate::session::PlaceByHash>,
    /// Library the saved place belongs to.
    pub source_root: Option<PathBuf>,
    /// Whether the session holds its track sealed,
    /// so that only the keystore can tell which one it is.
    pub holds_sealed_track: bool,
    /// Saved position in seconds.
    pub position_secs: f64,
    /// Writing time of the saved position.
    pub written_at_nanos: Option<u64>,
    /// Whether a visit may have written a newer place than this into a shared record (D171).
    pub visited_since: bool,
}

/// Methods of the session place.
impl SessionPlace {
    /// Read the place and the library and track it belongs to.
    pub(crate) fn load() -> SessionPlace {
        let session = crate::session::Session::load();
        return SessionPlace {
            source_root: session.source_root,
            last_place: session.last_place,
            holds_sealed_track: session.selected_sealed.is_some(),
            position_secs: session.position_secs,
            written_at_nanos: session.position_written_at_nanos,
            visited_since: session.visited_since_the_place,
        };
    }
}

/// The methods of a pending open.
impl PendingOpenKind {
    /// Whether no name,
    /// plain or sealed,
    /// says which track to choose and only the hash of the last place does.
    pub(crate) fn knows_its_track_by_hash_alone(&self) -> bool {
        // `match` takes the two kinds apart and hands out the name each would choose by, with its place.
        let (named, place): (bool, &SessionPlace) = match self {
            PendingOpenKind::Restore {
                selected,
                place,
                ..
            } => (selected.is_some(), place),
            PendingOpenKind::OpenRoot {
                select,
                place,
                ..
            } => (select.is_some(), place),
        };
        return !named && !place.holds_sealed_track && place.last_place.is_some();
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
        /// Whether a song named from outside is loaded before the walk starts,
        /// as a visit does (D171).
        load_at_once: bool,
    },
}

/// One open waiting for the worker's opening message.
pub(crate) struct PendingOpen {
    /// The opened folder.
    pub(crate) root: PathBuf,
    /// What to do with the answer.
    pub(crate) kind: PendingOpenKind,
}

/// The restore that waits for the walk of a folder whose list is not known yet.
pub(crate) struct FirstRestore {
    /// Track the session names readably.
    pub(crate) selected: Option<PathBuf>,
    /// Position in that track.
    pub(crate) position: f64,
    /// Restored playback mode.
    pub(crate) playback_mode: PlaybackMode,
    /// Whether the track is named only by its sealed name,
    /// which takes the keystore to read.
    pub(crate) sealed: bool,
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
        /// The list the walk was compared with,
        /// lent by the queue without a copy.
        listed: Arc<Vec<PathBuf>>,
        /// What has to change in that list.
        plan: crate::change_plan::Plan,
        /// The list after those changes,
        /// with its pages;
        /// `None` when nothing changes.
        list: Option<crate::prepared_track_list::PreparedList>,
        /// Every audio file's relative path,
        /// size and time.
        observed: Vec<ObservedFile>,
        /// The paths that gave no answer,
        /// below which nothing is known.
        unanswered: Vec<PathBuf>,
        /// What the walk could not read,
        /// for the music-folder look.
        gaps: crate::drive_answer::Gaps,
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
    /// Set when the folder is left behind,
    /// so its look stops asking for folders and feeding the private cache.
    pub(crate) look_abandoned: Arc<std::sync::atomic::AtomicBool>,
    /// Set when the folder is left behind,
    /// so its waking walk stops asking for folders and feeding the private cache.
    pub(crate) wake_abandoned: Arc<std::sync::atomic::AtomicBool>,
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
    /// Count of rows of answers the controller has gone through,
    /// so a test can keep it from following the size of the library.
    pub(crate) entries_visited: u64,
    /// Whether a sweep over the queue was started for the opened library.
    pub(crate) sweep_started: bool,
    /// Known facts from the library file,
    /// by absolute path.
    pub(crate) known_facts: Arc<Mutex<crate::sweep_report::KnownFacts>>,
    /// Files the sweep measured that wait to be recorded in the library facts,
    /// each with the size and time its measuring thread read.
    pub(crate) measured: Arc<Mutex<Vec<(PathBuf, crate::sweep_report::FileStamp, Decision)>>>,
    /// Shared callback the sweep calls with each newly measured track.
    pub(crate) measure_notify: Option<crate::sweep_report::MeasureNotify>,
    /// Whether a facts write was asked for and not sent yet.
    pub(crate) flush_wanted: bool,
    /// Whether the opened folder is away.
    /// Nothing is written to it then:
    /// at a mount point its drive has left,
    /// a write would make files on the wrong disk.
    pub(crate) folder_gone: bool,
    /// Whether the last facts write said the folder can be written;
    /// None until the first answer.
    pub(crate) folder_writable: Option<bool>,
    /// Whether the warning on screen was raised by a listening write,
    /// so that only such a warning is taken back by the next listening write that works.
    pub(crate) warned_by_listening: bool,
    /// Shared flag telling measuring threads whether levels belong in the private cache.
    pub(crate) private_levels: Arc<std::sync::atomic::AtomicBool>,
    /// Whether a measurement start waits for the first facts write answer.
    pub(crate) measurement_wanted: bool,
    /// The current track whose measurement waits for the first facts write answer.
    pub(crate) deferred_peak_path: Option<PathBuf>,
    /// Paths whose kept record already went into the private cache after a failed write.
    pub(crate) kept_in_private: HashSet<PathBuf>,
    /// Files observed by the last completed look,
    /// in opened-folder paths.
    pub(crate) last_observed: Vec<ObservedFile>,
    /// The cache folder of the open library,
    /// for the failure notice.
    pub(crate) cache_folder: Option<PathBuf>,
    /// The opened folder whose library is open.
    pub(crate) root: Option<PathBuf>,
    /// The notifier told about failed and working writes,
    /// when one is set.
    pub(crate) notifier: Option<FolderWriteNotifier>,
    /// A dropped look's folder waiting for the changes to settle before its retry.
    pub(crate) look_retry: Option<(PathBuf, u64)>,
    /// Looks started again after a stale drop for this opened folder.
    pub(crate) look_retries: u32,
    /// Whether the last look after bounded retries was already planned on a thread once.
    /// The second time the list changed under it,
    /// the plan is made on the controller as before,
    /// so a pressed song's list and the saved place do not wait for the changes to stop.
    pub(crate) look_planned_off_thread: bool,
    /// Hears once that the walk which wakes the private cache has ended.
    pub(crate) wake_feed: Option<mpsc::Receiver<()>>,
    /// The walk's list was answered before the private cache had the listing;
    /// a measuring sweep waits until this tells that it has it.
    /// Apart from `wake_feed`,
    /// which also says that a refusal to seal a name is not final yet.
    pub(crate) listing_settling: Option<mpsc::Receiver<()>>,
    /// The session's place while a folder that was never opened before is being walked.
    pub(crate) first_restore: Option<FirstRestore>,
    /// The track,
    /// the place in it and whether to play it,
    /// that were to be chosen and that the list kept in the folder did not hold.
    /// Chosen once the walk has listed the track.
    pub(crate) place_awaiting_the_walk: Option<(AwaitedTrack, f64, bool)>,
    /// What:
    ///     `bool` is true or false.
    /// Why:
    ///     During a visit (D171) the folder shown is not the one the person chose,
    ///     so the session keeps the chosen folder and the place in it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// awayFromTheChosenFolder: boolean;
    /// ```
    pub(crate) away_from_the_chosen_folder: bool,
    /// Test-only gate called before the look walks.
    #[cfg(test)]
    pub(crate) look_gate: Option<Arc<dyn Fn() + Send + Sync>>,
    /// Test-only channel told when a look thread ends.
    #[cfg(test)]
    pub(crate) look_finished: Option<mpsc::Sender<u64>>,
}

/// What:
/// the methods of `impl MusicFolderStart` used while controller music folder runs.
impl MusicFolderStart {
    /// Build the empty state.
    pub(crate) fn new() -> MusicFolderStart {
        // What:     One shared list receives every track the sweep measures.
        // Why:      the sweep runs on other threads and the controller drains it on its own thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const measured = [];
        // ```
        let measured: Arc<Mutex<Vec<(PathBuf, crate::sweep_report::FileStamp, Decision)>>> =
            Arc::new(Mutex::new(Vec::new()));
        // What:     The callback pushes each measured path and decision into that list.
        // Why:      one batch of facts goes to the worker when measuring ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const notify = (path, decision) => measured.push([path, decision]);
        // ```
        let sink = Arc::clone(&measured);
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "Arc::new stores the callback past the call and the dyn Fn needs a static closure"
            )
        )]
        let notify: crate::sweep_report::MeasureNotify = Arc::new(
            move |path: &Path, stamp: crate::sweep_report::FileStamp, decision: &Decision| {
                if let Ok(mut list) = sink.lock() {
                    list.push((path.to_path_buf(), stamp, *decision));
                }
            },
        );
        return MusicFolderStart {
            library: None,
            pending_open: None,
            look: None,
            look_abandoned: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            wake_abandoned: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            look_id: 0,
            rescan_generation: 0,
            integrated_looks: 0,
            last_flush_failure: None,
            entries_visited: 0,
            sweep_started: false,
            known_facts: Arc::default(),
            measured,
            measure_notify: Some(notify),
            flush_wanted: false,
            folder_gone: false,
            folder_writable: None,
            warned_by_listening: false,
            private_levels: Arc::new(std::sync::atomic::AtomicBool::new(true)),
            measurement_wanted: false,
            deferred_peak_path: None,
            kept_in_private: HashSet::new(),
            last_observed: Vec::new(),
            cache_folder: None,
            root: None,
            notifier: None,
            look_retry: None,
            look_retries: 0,
            look_planned_off_thread: false,
            wake_feed: None,
            listing_settling: None,
            first_restore: None,
            place_awaiting_the_walk: None,
            away_from_the_chosen_folder: false,
            #[cfg(test)]
            look_gate: None,
            #[cfg(test)]
            look_finished: None,
        };
    }
}

/// What:
/// `impl Drop for MusicFolderStart` writes every held fact change when the app quits.
/// Why:
/// the owner's brief lets quitting wait only for the bounded drop wait the worker already has.
impl Drop for MusicFolderStart {
    /// What:
    /// `fn drop` sends the last measured levels and one facts write before the worker stops.
    /// Why:
    /// quitting must not lose what was measured since the last write.
    fn drop(&mut self) {
        // What:     Send the last measured levels and one facts write before the worker stops.
        // Why:      quitting must not lose what was measured since the last write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.recordMeasured(); this.library?.flushFacts();
        // ```
        self.record_measured();
        // A folder that is away takes no write.
        if let Some(library) = self.library.as_ref()
            && !self.folder_gone
        {
            let _ = library.flush_facts();
        }
    }
}

/// Return today's whole-day number for the gone marker.
fn current_day() -> u32 {
    let seconds: u64 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => duration.as_secs(),
        Err(_) => 0,
    };
    return (seconds / SECONDS_PER_DAY) as u32;
}

/// The known facts and gain table helpers.
#[path = "controller_music_folder_facts.rs"]
mod facts;
/// Opening a folder whose list is not known yet.
#[path = "controller_first_opening.rs"]
mod first_opening;
/// The cached list installation methods.
#[path = "controller_music_folder_install.rs"]
mod install;
/// Showing a cached folder open's list before any walk.
#[path = "controller_install_a_kept_open_list.rs"]
mod kept_open_list;
/// The look thread and its controller methods.
#[path = "controller_music_folder_look.rs"]
mod look;
/// What:
/// `start` holds the part of controller music folder that runs there.
#[path = "controller_music_folder_start.rs"]
mod start;
/// Waking the private cache for a folder that cannot hold its levels.
#[path = "controller_private_cache_wake.rs"]
mod wake;
/// The facts writes and carry-over methods.
#[path = "controller_music_folder_writes.rs"]
mod writes;

/// Unit tests of the cached start,
/// the one look,
/// takeover and flush.
#[cfg(test)]
#[path = "controller_music_folder_tests.rs"]
mod tests;

/// Tests of what touches the private cache.
#[cfg(test)]
#[path = "controller_private_cache_tests.rs"]
mod private_cache_tests;

/// Tests of what an answer costs the controller and that it waits for no thread.
#[cfg(test)]
#[path = "controller_answer_cost_tests.rs"]
mod answer_cost_tests;

/// What:
///     `#[path]` names the file of the test module beside this one,
///     and `#[cfg(test)]` builds it only for tests.
/// Why:
///     it drives one controller through the steps of a session and counts what each step walks through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './controller_turn_scale_tests';
/// ```
#[cfg(test)]
#[path = "controller_turn_scale_tests.rs"]
mod turn_scale_tests;

/// What:
///     `#[path]` names the file of the last long turns' measurement beside this one.
/// Why:
///     the four remaining situations are measured at two sizes on a rented machine.
#[cfg(test)]
#[path = "controller_last_turns_scale_tests.rs"]
mod last_turns_scale_tests;
