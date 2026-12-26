//! Applying selection and loading on a full queue after a restore.

/// Import the parent module's names,
/// including the controller state and updates.
use super::*;

/// Applying selection and loading on a full queue.
impl Controller {
    /// Applies selection and loading on a full queue.
    /// It handles gain lookup and pause and saved position.
    pub(super) fn finish_restore_from_full_queue(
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
        self.emit(Update::PlaybackMode(self.queue.playback_mode()));
        self.audio.set_playing(false);
        // Without the saved track another one may be loaded, and the place is not its own.
        if saved_position.is_some() {
            self.note_the_place_to_reach(position);
        }
        let loaded: bool = self.load_current();
        if self.open_given_up {
            return;
        }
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
