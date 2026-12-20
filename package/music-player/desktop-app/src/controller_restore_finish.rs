//! Controller restore methods for page updates and walk completion.

/// Imports the owned path type used by the finish methods.
use std::path::PathBuf;

/// Imports the engine-to-window message enum these methods emit.
use crate::command::Update;
/// Imports the controller state struct these methods extend.
use crate::controller::Controller;
/// Imports the notice wait state kept when the walk finishes before the keystore answers.
/// What:
///     `RestoreNoticeWait` holds the finished restore's identifier and worker-event receiver for its pending first-album notice.
/// Why:
///     the walk's end may be handled before the keystore answer event arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RestoreNoticeWait } from "./controller_restore";
/// ```
use super::RestoreNoticeWait;

/// Restore finish methods added to `Controller`.
impl Controller {
    /// Replaces the early one-track queue with the selected track's page in walk order.
    pub(crate) fn on_restore_page(
        &mut self,
        id: u64,
        tracks: Vec<PathBuf>,
    ) {
        if !self.restore_matches(id) {
            return;
        }
        let (early, selected_path): (bool, Option<PathBuf>) = match self.restore_run.as_ref() {
            Some(run) => (run.early, run.selected_for_restore.clone()),
            None => return,
        };
        if !early {
            return;
        }
        self.queue.set_tracks(tracks);
        let root: PathBuf = match self.source_root.as_ref() {
            Some(root) => root.clone(),
            None => PathBuf::new(),
        };
        let found: Option<usize> = match selected_path.as_ref() {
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
    ) {
        if !self.restore_matches(id) {
            return;
        }
        self.emit(Update::ScanBatch {
            first_index,
            names,
        });
    }

    /// Finishes a restore when the whole opened folder has been walked.
    pub(crate) fn on_restore_walk_done(
        &mut self,
        id: u64,
        tracks: Vec<PathBuf>,
    ) {
        if !self.restore_matches(id) {
            return;
        }
        let Some(run) = self.restore_run.take() else {
            return;
        };
        // What:     Keep the run's event receiver when its first-album notice still waits for the keystore answer.
        // Why:      the walk's end may arrive first, and the notice must still follow the answer without delaying this finish.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (run.pendingFirstAlbumListed && !run.keystoreAnswered) this.restoreNoticeWait = { id: run.id, events: run.events };
        // ```
        let notice_waits_for_keystore: bool =
            run.pending_first_album_listed && !run.keystore_answered;
        if notice_waits_for_keystore {
            let notice_events = run.events;
            self.restore_notice_wait = Some(RestoreNoticeWait {
                id: run.id,
                events: notice_events,
            });
        }
        self.queue.set_tracks(tracks);
        if run.early {
            if run.loaded {
                let root: PathBuf = match self.source_root.as_ref() {
                    Some(root) => root.clone(),
                    None => PathBuf::new(),
                };
                let found: Option<usize> = match run.selected_for_restore.as_ref() {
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
                        self.unload_track();
                    }
                }
                self.emit_reconciled();
                self.start_queue_measurement();
                return;
            }
            self.finish_restore_from_full_queue(run.position, run.selected_for_restore);
            return;
        }
        let effective_selected: Option<PathBuf> = match run.selected_plain {
            Some(selected) => Some(selected),
            None => self.resolve_sealed_selection(),
        };
        self.finish_restore_from_full_queue(run.position, effective_selected);
    }

    /// Resolves the saved sealed track using the secret the listing unlock already found.
    fn resolve_sealed_selection(&mut self) -> Option<PathBuf> {
        let stored = crate::session::Session::load();
        let sealed_hex = stored.selected_sealed.as_ref()?;
        // What:     Open the sealed path with whichever generation the listing already unlocked.
        // Why:      The whole-queue unlock was removed: the listing tried every folder's locks and fallback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = this.peaks.openSelected(sealedHex) ?? return null;
        // ```
        let relative: PathBuf = self.peaks.open_selected(sealed_hex)?;
        if relative.is_relative()
            && let Some(root) = self.source_root.as_ref()
        {
            return Some(root.join(relative));
        }
        return Some(relative);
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
        if loaded
            && position > 0.0
            && saved_position.is_some()
            && self.queue.current_index() == saved_position
        {
            self.seek(position);
        }
    }
}
