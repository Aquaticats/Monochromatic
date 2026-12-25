//! Controller restore methods for page updates and walk completion.

/// Imports the owned path type used by the finish methods.
use std::path::PathBuf;
/// Imports the channel end and receive errors for a late keystore answer.
use std::sync::mpsc::{
    Receiver,
    TryRecvError,
};

/// Imports the restore worker event type the late answer belongs to.
/// What:
///     `RestoreEvent` is one message a restore worker sends to the controller.
/// Why:
///     the wait receiver drains a late `Keystore` event after the walk finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RestoreEvent } from "./controller_restore";
/// ```
use super::RestoreEvent;
/// Imports the engine-to-window message enum these methods emit.
use crate::command::Update;
/// Imports the controller state struct these methods extend.
use crate::controller::Controller;
/// What:
///     `PreparedList` is a list with its pages,
///     made on the restore walk's thread.
/// Why:
///     the list is prepared on the thread that read it,
///     not by the controller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedList } from './prepared_track_list';
/// ```
use crate::prepared_track_list::PreparedList;
/// Imports the shared keystore notice event type the late answer reports.
/// What:
///     `KeystoreNoticeEvent` is `truepeak_core`'s description of one notice fact.
/// Why:
///     the late keystore answer emits `FirstAlbumListed` after the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeystoreNoticeEvent } from "truepeak-core";
/// ```
use truepeak_core::KeystoreNoticeEvent;

/// State kept after the walk finished while the first-album notice waits for the late keystore answer.
/// What:
///     `RestoreNoticeWait` holds the restore attempt's identifier and the receiver of its worker events.
/// Why:
///     the walk can finish before the keystore answer event reaches the controller,
///     and the notice must still follow that answer without delaying the restore's finished queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RestoreNoticeWait = { id: number; events: Receiver<RestoreEvent> };
/// ```
pub(crate) struct RestoreNoticeWait {
    /// Attempt identifier carried on the late keystore answer.
    pub(crate) id: u64,
    /// Channel receiving the late keystore answer after the walk finished.
    pub(crate) events: Receiver<RestoreEvent>,
}

/// Restore finish methods added to `Controller`.
impl Controller {
    /// Replaces the early one-track queue with the selected track's page in walk order.
    pub(crate) fn on_restore_page(
        &mut self,
        id: u64,
        list: PreparedList,
    ) {
        if !self.restore_matches(id) {
            // A page of thousands of tracks and their names is freed on another thread, not on this one.
            crate::prepared_track_list::free_elsewhere(list);
            return;
        }
        let (early, selected_path): (bool, Option<PathBuf>) = match self.restore_run.as_ref() {
            Some(run) => (run.early, run.selected_for_restore.clone()),
            None => return,
        };
        // A row the person pressed stands; the page was planned around the saved track.
        if !early || self.folder_questions.pressed.is_some() {
            crate::prepared_track_list::free_elsewhere(list);
            return;
        }
        // The track the person moved to meanwhile is the one to keep.
        let kept: Option<PathBuf> = self.queue.current_path().cloned().or(selected_path);
        self.queue.install(list);
        let root: PathBuf = match self.source_root.as_ref() {
            Some(root) => root.clone(),
            None => PathBuf::new(),
        };
        let found: Option<usize> = match kept.as_ref() {
            Some(path) => match crate::walk_order::locate(self.queue.tracks(), &root, path) {
                Ok(index) => Some(index),
                Err(_) => self.queue.position_of_path(path),
            },
            None => None,
        };
        match found {
            Some(index) => {
                self.queue.restore_index_preserving_page(index);
            }
            None => {
                self.queue.clear_selection();
            }
        }
        self.emit_reconciled();
    }

    /// Forwards one walk batch to the Search index.
    pub(crate) fn on_restore_batch(
        &mut self,
        id: u64,
        first_index: usize,
        names: Vec<String>,
        paths: Vec<PathBuf>,
        walk_waits: bool,
    ) {
        if !self.restore_matches(id) {
            return;
        }
        self.take_walked_batch(first_index, names, paths, walk_waits);
    }

    /// Finishes a restore when the whole opened folder has been walked.
    pub(crate) fn on_restore_walk_done(
        &mut self,
        id: u64,
        mut list: PreparedList,
        observed: Vec<truepeak_core::facts_of_a_library::ObservedFile>,
        unanswered: std::collections::HashSet<PathBuf>,
        gaps: crate::drive_answer::Gaps,
    ) {
        if !self.restore_matches(id) {
            // A walk nobody waits for brought a whole library: it is freed on another thread.
            crate::prepared_track_list::free_elsewhere((list, observed));
            return;
        }
        let Some(run) = self.restore_run.take() else {
            return;
        };
        if let Some(root) = self.source_root.clone() {
            // The saved track stays in the list when the walk could not ask about it, so it is not stopped.
            // Only such a walk looks for the saved path, which may not have reached `selected_for_restore` yet:
            // a walk of a folder that is gone ends before the keystore answers.
            if !unanswered.is_empty() {
                // What:     `match (&a, &b) { (Some(path), _) => ..., ... }` looks at both at once; `&` lends them,
                //           `_` is "anything" and `.clone()` copies the path found.
                // Why:      Either place that knows the saved track names it. A sealed name that is not open yet
                //           is put into the list when its answer comes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const saved = run.selectedForRestore ?? run.selectedPlain;
                // ```
                let saved: Option<PathBuf> = match (&run.selected_for_restore, &run.selected_plain)
                {
                    (Some(path), _) | (None, Some(path)) => Some(path.clone()),
                    (None, None) => None,
                };
                // The list is copied only when the saved track is missing from it and lies where nothing could be
                // asked: asking that costs the depth of the path, however long the list is.
                if let Some(path) = saved
                    && crate::walk_order::locate(&list.tracks, &root, &path).is_err()
                    && monochromatic_drive_answer::lies_at_or_below(&path, &unanswered)
                {
                    let mut tracks: Vec<PathBuf> = list.tracks.to_vec();
                    tracks.push(path);
                    crate::walk_order::sort_in_walk_order(&root, &mut tracks);
                    // This thread feeds the sound, so the names are left to whoever reads them, and the list this one
                    // takes the place of is freed elsewhere.
                    let unfinished: PreparedList = std::mem::replace(
                        &mut list,
                        PreparedList::prepare_unnamed(tracks, Some(&root)),
                    );
                    crate::prepared_track_list::free_elsewhere(unfinished);
                }
            }
            self.submit_plain_look(&root, observed, gaps);
        }
        // What:     Keep the run's event receiver when its first-album notice still waits for the keystore answer.
        // Why:      the walk's end may arrive first, and the notice must still follow the answer without delaying this finish.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (run.pendingFirstAlbumListed && !run.keystoreAnswered) this.restoreNoticeWait = { id: run.id, events: run.events };
        // ```
        let notice_waits_for_keystore: bool =
            run.sealed && run.pending_first_album_listed && !run.keystore_answered;
        if notice_waits_for_keystore {
            let notice_events = run.events;
            self.restore_notice_wait = Some(RestoreNoticeWait {
                id: run.id,
                events: notice_events,
            });
        }
        // The track the person moved to meanwhile, by a press or by Next, is the one to keep.
        let current: Option<PathBuf> = self.queue.current_path().cloned();
        // A pressed row stays chosen also when its file would not open (D128).
        let pressed: bool = self.folder_questions.pressed.take().is_some();
        self.forget_walked_rows();
        // Taken before the whole list takes the stand-in's place, and answered once it has.
        let held = self.take_what_was_held();
        self.queue.install(list);
        if run.early {
            if run.loaded || pressed {
                let root: PathBuf = match self.source_root.as_ref() {
                    Some(root) => root.clone(),
                    None => PathBuf::new(),
                };
                let found: Option<usize> =
                    match current.as_ref().or(run.selected_for_restore.as_ref()) {
                        Some(path) => {
                            match crate::walk_order::locate(self.queue.tracks(), &root, path) {
                                Ok(index) => Some(index),
                                Err(_) => self.queue.position_of_path(path),
                            }
                        }
                        None => None,
                    };
                match found {
                    Some(index) => {
                        self.queue.restore_index_preserving_page(index);
                    }
                    None => {
                        self.queue.clear_selection();
                        self.unload_track();
                    }
                }
                self.emit_reconciled();
                self.start_queue_measurement();
                self.answer_what_was_held(held);
                return;
            }
            self.finish_restore_from_full_queue(run.position, run.selected_for_restore);
            return;
        }
        let opening: bool = run.selected_plain.is_none();
        self.finish_restore_from_full_queue(run.position, run.selected_plain);
        // A sealed track is selected when the cache has opened its name.
        if opening {
            // The cache can open the name once it has the listing, which the walk's end does not wait for.
            if self.music_folder_start.listing_settling.is_some() {
                self.folder_questions.sealed_ask = Some((run.position, unanswered));
            } else {
                self.ask_for_sealed_selection(run.position, unanswered);
            }
        }
    }

    /// Applies a late keystore answer for a finished walk's waiting first-album notice.
    /// What:
    ///     `poll_restore_notice_wait` drains the kept receiver and settles the notice
    ///     when the late keystore answer arrives.
    /// Why:
    ///     the walk may finish before the keystore answer,
    ///     and the notice still waits for that answer.
    pub(super) fn poll_restore_notice_wait(&mut self) -> bool {
        // What:     Read the wait state, or stop when no notice waits for a late answer.
        // Why:      only a finished walk whose first album is still pending keeps a receiver.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wait = this.restoreNoticeWait; if (!wait) return false;
        // ```
        let Some(wait) = self.restore_notice_wait.as_ref() else {
            return false;
        };
        let id: u64 = wait.id;
        let mut answered: bool = false;
        // Whether the answer opened a track's name.
        let mut opened_a_name: bool = false;
        let mut disconnected: bool = false;
        loop {
            match wait.events.try_recv() {
                // What:     Note a keystore answer that belongs to this waiting restore.
                // Why:      the answer event carries the restore identifier whose notice is pending.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case "keystore": if (event.id === id) answered = true;
                // ```
                Ok(RestoreEvent::Keystore {
                    id: event_id,
                    selected,
                    ..
                }) if event_id == id => {
                    answered = true;
                    opened_a_name = selected.is_some();
                }
                Ok(_) => {}
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
        if answered {
            self.restore_notice_answered(id, opened_a_name);
            return true;
        }
        if disconnected {
            self.restore_notice_wait = None;
        }
        return false;
    }

    /// Settles the pending last-track notice when its late keystore answer belongs to `id`.
    /// What:
    ///     `restore_notice_answered` matches the waiting restore identifier and,
    ///     when the answer opened no name and no track is chosen,
    /// emits `LastTrackStayedSealed` once.
    /// Why:
    ///     the first album listing waits for the keystore answer even when the walk already finished.
    pub(super) fn restore_notice_answered(
        &mut self,
        id: u64,
        opened_a_name: bool,
    ) {
        let matches: bool = match self.restore_notice_wait.as_ref() {
            Some(wait) => wait.id == id,
            None => false,
        };
        if !matches {
            return;
        }
        self.restore_notice_wait = None;
        if !opened_a_name && self.queue.current_path().is_none() {
            self.emit(Update::KeystoreEvent(
                KeystoreNoticeEvent::LastTrackStayedSealed,
            ));
        }
    }

    /// Ask the cache to open the saved sealed track,
    /// without waiting.
    /// Why:
    ///     The cache's thread may be held by a slow drive,
    /// and the list is shown meanwhile.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askForSealedSelection(position: number, unanswered: string[]): void
    /// ```
    pub(crate) fn ask_for_sealed_selection(
        &mut self,
        position: f64,
        unanswered: std::collections::HashSet<PathBuf>,
    ) {
        let stored = crate::session::Session::load();
        // `let ... else` leaves when the session holds no sealed name.
        let Some(sealed_hex) = stored.selected_sealed.as_ref() else {
            return;
        };
        // What:     `if let` builds the waiting record only when the request went out.
        //           `std::thread::current()` names this thread, so the answer wakes it.
        // Why:      The tick takes the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.selectionOpen = this.peaks.askToOpen(sealedHex) && { generation, position, opened };
        // ```
        if let Some(opened) = self.peaks.ask_to_open(sealed_hex, std::thread::current()) {
            self.selection_open = Some(crate::controller_sealed_selection::PendingSelection {
                generation: self.restore_generation,
                position,
                unanswered,
                opened,
            });
        }
    }

    /// Puts the restored track into the list when the walk got no answer about it.
    /// Why:
    ///     Its name was still sealed when the walk ended,
    ///     and a silent drive has not said that the track is gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// listTheRestoredTrackOfASilentDrive(path: string, unanswered: string[]): void
    /// ```
    pub(crate) fn list_the_restored_track_of_a_silent_drive(
        &mut self,
        path: &std::path::Path,
        unanswered: &std::collections::HashSet<PathBuf>,
    ) {
        // Nearly every walk is answered everywhere, and then the list is taken as it is.
        if self.queue.position_of_path(path).is_some()
            || !monochromatic_drive_answer::lies_at_or_below(path, unanswered)
        {
            return;
        }
        // `let ... else` leaves when no folder is open.
        let Some(root) = self.source_root.clone() else {
            return;
        };
        // `.to_vec()` copies the list, because the queue takes a new one whole.
        let mut tracks: Vec<PathBuf> = self.queue.tracks().to_vec();
        tracks.push(path.to_path_buf());
        crate::walk_order::sort_in_walk_order(&root, &mut tracks);
        // A whole library on the thread that feeds the sound, so it is not named here.
        self.queue
            .install(crate::prepared_track_list::PreparedList::prepare_unnamed(
                tracks,
                Some(&root),
            ));
        self.emit(Update::Library(self.queue.shared_tracks()));
        self.emit_reconciled();
    }

    /// Select,
    /// load and place the restored track once its name is known.
    /// Why:
    ///     The same steps as a restore that knew the track at once,
    /// without showing the list again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// selectRestoredTrack(path: string, position: number): void
    /// ```
    pub(crate) fn select_restored_track(
        &mut self,
        path: &std::path::Path,
        position: f64,
    ) {
        // `let ... else` leaves when the track is no longer in the queue.
        let Some(index) = self.queue.position_of_path(path) else {
            return;
        };
        self.queue.play_index(index);
        let loaded: bool = self.load_current();
        if !loaded {
            self.emit_no_track();
        }
        if loaded && position > 0.0 && self.queue.current_index() == Some(index) {
            self.seek(position);
        }
    }

    /// Applies selection and loading on a full queue.
    /// It handles gain lookup and pause and saved position.
    fn finish_restore_from_full_queue(
        &mut self,
        position: f64,
        effective_selected: Option<PathBuf>,
    ) {
        let saved_position: Option<usize> = match effective_selected.as_ref() {
            Some(selected) => self.queue.position_of_path(selected),
            None => None,
        };
        match saved_position {
            Some(index) => {
                self.queue.play_index(index);
            }
            None => {
                self.queue.clear_selection();
            }
        }
        self.start_queue_measurement();
        self.emit(Update::Library(self.queue.shared_tracks()));
        self.emit(Update::Queue(self.queue.names()));
        self.emit_source_root();
        self.emit(Update::Volume(self.volume));
        self.emit(Update::PlaybackMode(self.queue.playback_mode()));
        self.playing = false;
        let loaded: bool = self.load_current();
        if !loaded {
            self.emit_no_track();
        }
        self.emit(Update::Playing(false));
        if loaded
            && position > 0.0
            && saved_position.is_some()
            && self.queue.current_index() == saved_position
        {
            self.seek(position);
        }
    }
}
