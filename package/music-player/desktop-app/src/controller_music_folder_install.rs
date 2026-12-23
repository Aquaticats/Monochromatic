//! Install the saved library list into the controller's queue.

/// What:
/// imports the controller module's names for the install methods.
use super::*;

/// Methods the controller gains for installing cached rows.
impl Controller {
    /// Show a cached restore's list and restore its track before any walk.
    pub(crate) fn install_cached_restore(
        &mut self,
        root: &Path,
        answer: &OpenAnswer,
        selected: Option<PathBuf>,
        position: f64,
        volume: f32,
        playback_mode: PlaybackMode,
    ) {
        self.remember_levels(root, &answer.levels);
        let mut paths: Vec<PathBuf> = absolute_paths(root, &answer.launch_list);
        sort_in_walk_order(root, &mut paths);
        self.queue.set_tracks(paths);
        let saved_path: Option<PathBuf> = match selected {
            Some(path) if path.is_relative() => Some(root.join(path)),
            Some(path) => Some(path),
            None => None,
        };
        let found: Option<usize> = match saved_path.as_ref() {
            Some(path) => match locate(self.queue.tracks(), root, path) {
                Ok(index) => Some(index),
                Err(_) => self.queue.position_of_path(path),
            },
            None => None,
        };
        self.emit(Update::Library(self.queue.tracks().to_vec()));
        self.emit(Update::Queue(self.queue.display_paths()));
        self.emit_source_root();
        self.emit(Update::Volume(volume));
        self.emit(Update::PlaybackMode(playback_mode));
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
            }
            None => {
                self.queue.clear_selection();
                self.emit_no_track();
                self.playing = false;
                self.emit(Update::Playing(false));
            }
        }
        // What:     The sweep starts after the look integrated, once another device's levels are known.
        // Why:      measuring before that would decode a track another device already measured.
    }

    /// Show a cached folder open's list before any walk.
    pub(crate) fn install_cached_open(
        &mut self,
        root: &Path,
        answer: &OpenAnswer,
        select: Option<PathBuf>,
        play: bool,
    ) {
        self.remember_levels(root, &answer.levels);
        let mut paths: Vec<PathBuf> = absolute_paths(root, &answer.launch_list);
        sort_in_walk_order(root, &mut paths);
        self.queue.set_tracks(paths);
        self.emit(Update::Library(self.queue.tracks().to_vec()));
        self.emit(Update::Queue(self.queue.display_paths()));
        self.emit_source_root();
        match select {
            Some(sel) => match self.queue.position_of_path(&sel) {
                Some(idx) => {
                    self.queue.play_index(idx);
                    let ok = self.load_current();
                    self.set_playing(play && ok);
                }
                None => {
                    self.queue.clear_selection();
                    self.emit_no_track();
                    self.set_playing(false);
                }
            },
            None => {
                if play && self.queue.current_path().is_some() {
                    let ok = self.load_current();
                    self.set_playing(ok);
                } else {
                    self.queue.clear_selection();
                    self.emit_no_track();
                    self.set_playing(false);
                }
            }
        }
    }
}
