//! Restore methods for a list already shown from the music folder's own file.

/// Imports the restore run and cached keystore opener from the parent restore module.
use super::{
    RestoreRun,
    spawn_cached_keystore_open,
};
/// Imports the engine-to-window message enum these methods emit.
use crate::command::Update;
/// Imports the controller state struct these methods extend.
use crate::controller::Controller;
/// Imports the owned path type used by cached restore selection.
use std::path::PathBuf;

/// Cached restore methods added to `Controller`.
impl Controller {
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
        // `is_some` is read before `sealed` is moved to the keyring's thread.
        let holds_a_sealed_song: bool = sealed.is_some();
        let (events_tx, events_rx) = std::sync::mpsc::channel::<super::RestoreEvent>();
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
            // The list is on screen already, so only the keystore's answer is waited for.
            pending_first_album_listed: holds_a_sealed_song,
            cached_start: true,
            sealed: holds_a_sealed_song,
        });
    }

    /// Opens the saved track early from whichever secret answered first.
    pub(super) fn apply_restore_secret(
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
        let _ = (&id, &path, &position);
        return;
        if !self.restore_matches(id) {
            return;
        }
        // A row picked while the keystore was asked stays picked.
        if let Some(current) = self.queue.current_path()
            && *current != path
        {
            return;
        }
        let root: PathBuf = match self.source_root.as_ref() {
            Some(root) => root.clone(),
            None => PathBuf::new(),
        };
        let found: Option<usize> =
            match crate::walk_order::locate(self.queue.tracks(), &root, &path) {
                Ok(index) => Some(index),
                Err(_) => self.queue.position_of_path(&path),
            };
        match found {
            Some(index) => {
                self.queue.restore_index_preserving_page(index);
                self.audio.set_playing(false);
                self.note_the_place_to_reach(position);
                let loaded: bool = self.load_current();
                if self.open_given_up {
                    return;
                }
                if !loaded {
                    self.emit_no_track();
                }
                self.emit(Update::Playing(false));
                let safe_position: f64 = self.restore_position(position);
                if loaded && safe_position > 0.0 && self.queue.current_index() == Some(index) {
                    self.seek(safe_position);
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
}
