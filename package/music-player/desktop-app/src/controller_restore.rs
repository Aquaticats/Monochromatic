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

/// Imports the saved playback mode restored with position.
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
/// Declares the cached-restore methods in the sibling file.
#[path = "controller_restore_cached.rs"]
mod restore_cached;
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
    /// Whether the saved song is known only by its sealed name,
    /// which the keyring has to open.
    pub(crate) sealed: bool,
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

    /// Starts a restore.
    /// It sets the Source Root and lists the folder while asking the keystore.
    pub(crate) fn start_restore(
        &mut self,
        root: PathBuf,
        selected: Option<PathBuf>,
        position: f64,
        playback_mode: PlaybackMode,
    ) {
        if self.start_restore_with_cache(
            root.clone(),
            selected.clone(),
            position,
            playback_mode,
        ) {
            return;
        }
        self.begin_restore_now(root, selected, position, playback_mode);
    }

    /// Starts the old restore walk and keystore path directly.
    pub(crate) fn begin_restore_now(
        &mut self,
        root: PathBuf,
        selected: Option<PathBuf>,
        position: f64,
        playback_mode: PlaybackMode,
    ) {
        // This path keeps the levels in the private cache, so the cache must be awake.
        self.peaks.wake_up();
        self.tell_whether_levels_need_the_keyring();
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
        self.source_is_opened_songs = false;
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
        // A place known only by hash comes back after the walk when no sealed name is preferred over it.
        if selected.is_none() {
            let place: crate::controller_music_folder::SessionPlace =
                crate::controller_music_folder::SessionPlace::load();
            if !place.holds_sealed_track
                && let Some(last) = place.last_place.as_ref()
            {
                self.music_folder_start.place_awaiting_the_walk = Some((
                    crate::controller_music_folder::AwaitedTrack::Hash(last.track.clone()),
                    last.position_secs,
                    false,
                ));
            }
        }
        let (events_tx, events_rx) = std::sync::mpsc::channel::<RestoreEvent>();
        let wake = std::thread::current();
        self.peaks.begin_listing();
        // The walk's end is answered before the private cache has the listing;
        // a measuring sweep waits for this.
        let (settled_in, settled) = std::sync::mpsc::channel::<()>();
        self.music_folder_start.listing_settling = Some(settled);
        // A saved track named in clear needs neither the keyring nor the walk.
        let saved: Option<PathBuf> = match selected.as_ref() {
            Some(path) if path.starts_with(&root) => Some(path.clone()),
            _ => None,
        };
        spawn_restore_walk(
            id,
            root,
            selected.clone(),
            self.peaks.clone(),
            events_tx.clone(),
            wake.clone(),
            settled_in,
            self.known_folders.clone(),
        );
        // `is_some` is read before `sealed` is moved to the keyring's thread.
        let holds_a_sealed_song: bool = sealed.is_some();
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
            sealed: holds_a_sealed_song,
        });
        if let Some(path) = saved {
            self.apply_restore_secret(id, true, Some(path));
        }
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
                list,
            } => self.on_restore_page(id, list),
            RestoreEvent::FirstAlbumListed {
                id,
            } => self.on_restore_first_album_listed(id),
            RestoreEvent::Batch {
                id,
                first_index,
                names,
                paths,
                walk_waits,
            } => self.on_restore_batch(id, first_index, names, paths, walk_waits),
            RestoreEvent::WalkDone {
                id,
                list,
                observed,
                unanswered,
                gaps,
            } => self.on_restore_walk_done(id, list, observed, unanswered, gaps),
        }
    }

    /// Reports the first album folder the restore walk listed to the notice decision.
    /// What:
    ///     `on_restore_first_album_listed` settles the last-track notice when the event belongs to the active restore,
    ///     or leaves that to the keystore's answer.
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
            self.tell_a_last_track_that_stayed_sealed();
            return;
        }
        if let Some(run) = self.restore_run.as_mut() {
            run.pending_first_album_listed = true;
        }
    }

    /// Says that the launch's last track did not come back.
    ///
    /// What:
    ///     `tell_a_last_track_that_stayed_sealed` sends `LastTrackStayedSealed` when the restore relied on a sealed
    ///     name,
    ///     the keystore's answer opened no name,
    ///     and nothing else has a track chosen.
    /// Why:
    ///     A track that came back by the folder's own record or by its hash,
    ///     one the person chose meanwhile,
    ///     and a folder the person opened are no lost track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (run?.sealed && !run.early && !queue.current) emit({ kind: "lastTrackStayedSealed" });
    /// ```
    fn tell_a_last_track_that_stayed_sealed(&mut self) {
        // `as_ref` lends the run without taking it; `None` means no restore is going on.
        let stayed_sealed: bool = match self.restore_run.as_ref() {
            Some(run) => run.sealed && !run.early,
            None => false,
        };
        if stayed_sealed && self.queue.current_path().is_none() {
            self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::LastTrackStayedSealed));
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
            self.restore_notice_answered(id, selected.is_some());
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
            self.tell_a_last_track_that_stayed_sealed();
        }
        // A sealed song the keyring did not open leaves the walk's rows to be listed now.
        self.list_the_walked_rows();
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
        self.emit(Update::Library(self.queue.shared_tracks()));
        self.emit(Update::Queue(self.queue.names()));
        self.emit_source_root();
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
        let safe_position: f64 = self.restore_position(position);
        if loaded && safe_position > 0.0 && still_selected {
            self.seek(safe_position);
        }
        if let Some(run) = self.restore_run.as_mut() {
            run.loaded = loaded;
        }
    }
}
