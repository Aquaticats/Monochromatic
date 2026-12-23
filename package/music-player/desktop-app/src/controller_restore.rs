//! Controller side of session restore before the whole folder is walked.
//!
//! What:
//! `start_restore` sets the Source Root and starts the walk and keystore workers.
//! `poll_restore_events` applies their events on the engine thread.
//! Why:
//! the saved track must load before the rest of a large library is listed.
//! A launch without a usable keystore keeps the previous restore path.

/// Imports the owned path type used by the restore methods.
use std::path::PathBuf;
/// Imports the channel end and empty-or-closed error carried by a running restore.
use std::sync::mpsc::{
    Receiver,
    TryRecvError,
};

/// Imports the saved playback mode restored with volume and position.
use crate::command::PlaybackMode;
/// Imports the engine-to-window message enum these methods emit.
use crate::command::Update;
/// Imports the shared keystore notice event type these methods emit.
use truepeak_core::KeystoreNoticeEvent;
/// Imports the controller state struct these methods extend.
use crate::controller::Controller;
/// Declares the restore walk worker module in the sibling file `restore_walk.rs`.
#[path = "restore_walk.rs"]
mod restore_walk;
/// Declares the finish methods and late-notice state in the sibling file.
#[path = "controller_restore_finish.rs"]
mod restore_finish;
/// Re-exports the late-notice wait state kept by the controller between restore polls.
/// What:
///     `RestoreNoticeWait` holds a finished restore's identifier and worker-event receiver.
/// Why:
///     the controller struct names it for the pending first-album notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { RestoreNoticeWait } from "./controller_restore_finish";
/// ```
pub(crate) use self::restore_finish::RestoreNoticeWait;
/// Re-exports the restore worker event type shared with the restore order tests.
/// What:
///     `RestoreEvent` is one message a restore worker sends to the controller.
/// Why:
///     the restore order tests replay real worker events through the controller in a chosen order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type RestoreEvent = { kind: "keystore"; ... } | { kind: "walkDone"; ... };
/// ```
pub(crate) use self::restore_walk::RestoreEvent;
/// Imports the background restore worker functions.
/// What:
///     `spawn_keystore_open` starts the keystore and lock waiter threads,
///     and `spawn_restore_walk` starts the folder walk thread.
/// Why:
///     `start_restore` starts both workers and receives the events they send.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnKeystoreOpen, spawnRestoreWalk } from "./restore_walk";
/// ```
use self::restore_walk::{
    spawn_keystore_open,
    spawn_restore_walk,
};
/// Re-export the background keystore opener for the cached start.
pub(crate) use self::restore_walk::spawn_keystore_open as spawn_cached_keystore_open;

/// State of one running restore attempt.
pub(crate) struct RestoreRun {
    /// Attempt identifier carried on every event.
    pub(crate) id: u64,
    /// Channel receiving the walk's and keystore's events.
    pub(crate) events: Receiver<RestoreEvent>,
    /// Selected track path passed by the restore command if any.
    pub(crate) selected_plain: Option<PathBuf>,
    /// Saved position in seconds.
    pub(crate) position: f64,
    /// Whether the keystore opened and a selected path was resolved.
    pub(crate) early: bool,
    /// Whether the saved track was loaded early.
    pub(crate) loaded: bool,
    /// Selected path resolved by the keystore open.
    pub(crate) selected_for_restore: Option<PathBuf>,
    /// Whether the keystore answer event has been reported for this restore.
    pub(crate) keystore_answered: bool,
    /// Whether the first album listing waits for the keystore answer event before it is reported.
    pub(crate) pending_first_album_listed: bool,
    /// Whether the list came from the music folder file and is already shown.
    pub(crate) cached_start: bool,
}

/// Restore methods added to `Controller`.
impl Controller {
    /// Checks whether the newest restore attempt has this identifier.
    fn restore_matches(&self, id: u64) -> bool {
        return match self.restore_run.as_ref() {
            Some(run) => run.id == id,
            None => false,
        };
    }

    /// Starts the keystore wait of a restore whose list came from the music folder file.
    pub(crate) fn start_cached_restore_wait(
        &mut self,
        _root: &PathBuf,
        selected: Option<PathBuf>,
        position: f64,
    ) {
        self.restore_notice_wait = None;
        self.restore_generation = self.restore_generation.wrapping_add(1);
        let id: u64 = self.restore_generation;
        let sealed: Option<String> = if selected.is_none() {
            crate::session::Session::load().selected_sealed
        } else {
            None
        };
        let (events_tx, events_rx) = std::sync::mpsc::channel::<RestoreEvent>();
        let wake = std::thread::current();
        spawn_cached_keystore_open(
            id,
            self.peaks.clone(),
            sealed,
            selected.clone(),
            events_tx,
            wake,
        );
        self.restore_run = Some(RestoreRun {
            id,
            events: events_rx,
            selected_plain: selected,
            position,
            early: false,
            loaded: false,
            selected_for_restore: None,
            keystore_answered: false,
            pending_first_album_listed: false,
            cached_start: true,
        });
    }

    /// Starts a restore.
    /// It sets the Source Root and lists the folder while asking the keystore.
    pub(crate) fn start_restore(
        &mut self,
        root: PathBuf,
        selected: Option<PathBuf>,
        position: f64,
        volume: f32,
        playback_mode: PlaybackMode,
    ) {
        if self.start_restore_with_cache(
            root.clone(),
            selected.clone(),
            position,
            volume,
            playback_mode,
        ) {
            return;
        }
        self.begin_restore_now(root, selected, position, volume, playback_mode);
    }

    /// Starts the old restore walk and keystore path directly.
    pub(crate) fn begin_restore_now(
        &mut self,
        root: PathBuf,
        selected: Option<PathBuf>,
        position: f64,
        volume: f32,
        playback_mode: PlaybackMode,
    ) {
        self.volume = volume;
        self.restore_run = None;
        // What:     Drop any notice wait kept from an older restore attempt.
        // Why:      A new restore replaces the notice timeline of the previous folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.restoreNoticeWait = null;
        // ```
        self.restore_notice_wait = None;
        self.restore_generation = self.restore_generation.wrapping_add(1);
        let id: u64 = self.restore_generation;
        self.emit(Update::Reading {
            name: crate::controller_measures::display_name_of(&root),
        });
        self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FolderOpened));
        self.source_root = Some(root.clone());
        {
            let mut reported =
                crate::mutex_poison_recovery::lock_recovering_from_poison(&self.reported_unplayable);
            reported.clear();
        }
        self.queue.set_display_root(Some(root.clone()));
        self.queue.set_playback_mode(playback_mode);
        self.rewatch_source_root();
        let sealed: Option<String> = if selected.is_none() {
            crate::session::Session::load().selected_sealed
        } else {
            None
        };
        let (events_tx, events_rx) = std::sync::mpsc::channel::<RestoreEvent>();
        let wake = std::thread::current();
        self.peaks.begin_listing();
        spawn_restore_walk(
            id,
            root,
            selected.clone(),
            self.peaks.clone(),
            events_tx.clone(),
            wake.clone(),
        );
        spawn_keystore_open(
            id,
            self.peaks.clone(),
            sealed,
            selected.clone(),
            events_tx,
            wake,
        );
        self.restore_run = Some(RestoreRun {
            id,
            events: events_rx,
            selected_plain: selected,
            position,
            early: false,
            loaded: false,
            selected_for_restore: None,
            keystore_answered: false,
            pending_first_album_listed: false,
            cached_start: false,
        });
    }

    /// Applies every restore event waiting on the channel.
    /// It returns whether any event arrived.
    pub(crate) fn poll_restore_events(&mut self) -> bool {
        let mut pending: Vec<RestoreEvent> = Vec::new();
        if let Some(run) = self.restore_run.as_ref() {
            loop {
                match run.events.try_recv() {
                    Ok(event) => pending.push(event),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => break,
                }
            }
        }
        let handled: bool = !pending.is_empty();
        for event in pending {
            self.handle_restore_event(event);
        }
        // What:     Apply a late keystore answer for a finished walk's pending notice.
        // Why:      the walk's end may already have removed the restore run before that answer arrives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lateHandled = this.pollRestoreNoticeWait();
        // return handled || lateHandled;
        // ```
        let late_handled: bool = self.poll_restore_notice_wait();
        let music_folder_handled: bool = self.poll_music_folder_events();
        return handled || late_handled || music_folder_handled;
    }

    /// Routes one restore event to its handler.
    fn handle_restore_event(
        &mut self,
        event: RestoreEvent,
    ) {
        match event {
            RestoreEvent::Keystore {
                id,
                opened,
                selected,
            } => self.on_restore_keystore(id, opened, selected),
            RestoreEvent::Lock {
                id,
                selected,
            } => self.on_restore_lock(id, selected),
            RestoreEvent::Page {
                id,
                tracks,
            } => self.on_restore_page(id, tracks),
            RestoreEvent::FirstAlbumListed {
                id,
            } => self.on_restore_first_album_listed(id),
            RestoreEvent::Batch {
                id,
                first_index,
                names,
            } => self.on_restore_batch(id, first_index, names),
            RestoreEvent::WalkDone {
                id,
                tracks,
                observed,
                ended_without_error,
            } => self.on_restore_walk_done(id, tracks, observed, ended_without_error),
        }
    }

    /// Reports the first album folder the restore walk listed to the notice decision.
    /// What:
    ///     `on_restore_first_album_listed` emits `FirstAlbumListed` when the event belongs to the active restore.
    /// Why:
    ///     the last-track notice is timed against the first album listing of the launch's reopened folder.
    ///
    fn on_restore_first_album_listed(&mut self, id: u64) {
        if !self.restore_matches(id) {
            return;
        }
        let ready: bool = match self.restore_run.as_ref() {
            Some(run) => run.keystore_answered,
            None => false,
        };
        if ready {
            self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FirstAlbumListed));
            return;
        }
        if let Some(run) = self.restore_run.as_mut() {
            run.pending_first_album_listed = true;
        }
    }

    /// Applies the keystore answer.
    /// It opens the saved track early or starts the old full-walk path.
    fn on_restore_keystore(
        &mut self,
        id: u64,
        opened: bool,
        selected: Option<PathBuf>,
    ) {
        if !self.restore_matches(id) {
            // What:     Report the pending first-album notice for a restore whose walk already finished.
            // Why:      the late keystore answer can still settle the notice after the restore run was taken.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!this.restoreMatches(id)) { this.restoreNoticeAnswered(id); return; }
            // ```
            self.restore_notice_answered(id);
            return;
        }
        self.apply_restore_secret(id, opened, selected);
        let pending: bool = match self.restore_run.as_mut() {
            Some(run) => {
                run.keystore_answered = true;
                let waiting: bool = run.pending_first_album_listed;
                run.pending_first_album_listed = false;
                waiting
            }
            None => false,
        };
        if pending {
            self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FirstAlbumListed));
        }
        let cached_started: bool = match self.restore_run.as_ref() {
            Some(run) => run.cached_start,
            None => false,
        };
        if cached_started {
            self.restore_run = None;
        }
    }

    /// Applies a lock answer that opened the store during listing.
    fn on_restore_lock(
        &mut self,
        id: u64,
        selected: Option<PathBuf>,
    ) {
        if !self.restore_matches(id) {
            return;
        }
        self.apply_restore_secret(id, true, selected);
    }

    /// Opens the saved track early from whichever secret answered first.
    fn apply_restore_secret(
        &mut self,
        id: u64,
        opened: bool,
        selected: Option<PathBuf>,
    ) {
        let already_early: bool = match self.restore_run.as_ref() {
            Some(run) => run.early,
            None => false,
        };
        let from_plain: bool = match self.restore_run.as_ref() {
            Some(run) => run.selected_plain.is_some(),
            None => false,
        };
        let resolved: Option<PathBuf> = match selected {
            Some(path) if opened => {
                if !from_plain && path.is_relative() {
                    match self.source_root.as_ref() {
                        Some(root) => Some(root.join(path)),
                        None => Some(path),
                    }
                } else {
                    Some(path)
                }
            }
            _ => None,
        };
        let position: f64 = match self.restore_run.as_ref() {
            Some(run) => run.position,
            None => 0.0,
        };
        let early: bool = opened && resolved.is_some();
        if already_early {
            return;
        }
        if !early {
            return;
        }
        if let Some(run) = self.restore_run.as_mut() {
            run.early = true;
            run.selected_for_restore = resolved.clone();
        }
        if let Some(path) = resolved {
            let cached_start: bool = match self.restore_run.as_ref() {
                Some(run) => run.cached_start,
                None => false,
            };
            if cached_start {
                self.load_cached_restored(id, path, position);
            } else {
                self.load_restored_early(id, path, position);
            }
        }
    }

    /// Selects and loads the saved track in the list already shown from the music folder file.
    fn load_cached_restored(
        &mut self,
        id: u64,
        path: PathBuf,
        position: f64,
    ) {
        if !self.restore_matches(id) {
            return;
        }
        let root: PathBuf = match self.source_root.as_ref() {
            Some(root) => root.clone(),
            None => PathBuf::new(),
        };
        let found: Option<usize> = match crate::walk_order::locate(self.queue.tracks(), &root, &path) {
            Ok(index) => Some(index),
            Err(_) => self.queue.position_of_path(&path),
        };
        match found {
            Some(index) => {
                self.queue.restore_index_preserving_page(index);
                self.playing = false;
                let loaded: bool = self.load_current();
                if !loaded {
                    self.emit_no_track();
                }
                self.emit(Update::Playing(false));
                if loaded && position > 0.0 && self.queue.current_index() == Some(index) {
                    self.seek(position);
                }
                self.emit_reconciled();
                if let Some(run) = self.restore_run.as_mut() {
                    run.loaded = loaded;
                }
            }
            None => {
                self.queue.clear_selection();
                self.emit_no_track();
                self.set_playing(false);
            }
        }
    }

    /// Loads the saved track at its saved position.
    /// The track waits paused before the rest walk finishes.
    fn load_restored_early(
        &mut self,
        id: u64,
        path: PathBuf,
        position: f64,
    ) {
        if !self.restore_matches(id) {
            return;
        }
        self.queue.set_tracks(vec![path.clone()]);
        self.queue.play_index(0);
        self.emit(Update::Library(self.queue.tracks().to_vec()));
        self.emit(Update::Queue(self.queue.display_paths()));
        self.emit_source_root();
        self.emit(Update::Volume(self.volume));
        self.emit(Update::PlaybackMode(self.queue.playback_mode()));
        self.playing = false;
        let loaded: bool = self.load_current();
        if !loaded {
            self.emit_no_track();
        }
        self.emit(Update::Playing(false));
        let still_selected: bool = match self.queue.current_path() {
            Some(current) => current == &path,
            None => false,
        };
        if loaded && position > 0.0 && still_selected {
            self.seek(position);
        }
        if let Some(run) = self.restore_run.as_mut() {
            run.loaded = loaded;
        }
    }
}
