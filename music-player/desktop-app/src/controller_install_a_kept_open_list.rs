//! Showing a cached folder open's list before any walk.

/// Import the names of the parent module,
/// the controller and the types a cached open carries.
use super::*;
/// Import the prepared list the worker made for the kept folder.
/// What:
///     `PreparedList` is a list with its names and pages made off the controller's thread.
/// Why:
///     The cached open installs it as the queue's list.
use crate::prepared_track_list::PreparedList;

/// The cached open method of `Controller`.
impl Controller {
    /// Show a cached folder open's list before any walk.
    pub(crate) fn install_cached_open(
        &mut self,
        root: &Path,
        answer: &OpenAnswer,
        list: PreparedList,
        select: Option<PathBuf>,
        play: bool,
        place: &SessionPlace,
        load_at_once: bool,
    ) {
        // The worker made the list, in walk order.
        self.queue.install(list);
        self.emit(Update::Library(self.queue.shared_tracks()));
        self.emit(Update::Queue(self.queue.names()));
        self.emit_source_root();
        match select {
            Some(sel) => match self.queue.position_of_path(&sel) {
                Some(idx) => {
                    self.queue.play_index(idx);
                    if load_at_once {
                        // A visit's song that cannot be read keeps its row, as a press does.
                        let loaded: bool = self.load_selected();
                        if !self.open_given_up && self.waiting_failures.chosen.is_none() {
                            self.set_playing(play && loaded);
                        }
                    } else {
                        let ok = self.load_current();
                        if !self.open_given_up {
                            self.set_playing(play && ok);
                        }
                    }
                }
                None => {
                    if load_at_once {
                        // A visit's song sounds before the walk has listed it.
                        self.press_the_song_while_the_list_comes(&sel, play);
                    } else {
                        // The named file may be newer than the kept list; the walk may still find it.
                        self.music_folder_start.place_awaiting_the_walk =
                            Some((AwaitedTrack::Path(sel), 0.0, play));
                        self.queue.clear_selection();
                        self.emit_no_track();
                        self.set_playing(false);
                    }
                }
            },
            None => {
                if self
                    .await_the_last_place(root, answer, place, play)
                    .is_some()
                {
                    self.queue.clear_selection();
                    self.emit_no_track();
                    self.set_playing(false);
                    self.choose_the_place_that_awaited_the_walk(root, false);
                } else if let Some(state) = answer.last_listening_state.as_ref() {
                    let listening_track: PathBuf = path_from_below_root(root, &state.path);
                    // What:     Take the track that was chosen, or the folder's own when the newer one is sealed.
                    // Why:      Opening a folder by hand shows its list at once and asks no keystore for a track.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const [track, position] = chosen.track ? [chosen.track, chosen.position] : [inFolder, state.positionSecs];
                    // ```
                    let (track, position): (PathBuf, f64) = match self.choose_restored_place(
                        root,
                        answer,
                        Some(listening_track.clone()),
                        state.position_secs,
                        place,
                    ) {
                        (Some(chosen), chosen_position) => (chosen, chosen_position),
                        (None, _) => (listening_track, state.position_secs),
                    };
                    let found: Option<usize> =
                        match crate::walk_order::locate(self.queue.tracks(), root, &track) {
                            Ok(index) => Some(index),
                            Err(_) => self.queue.position_of_path(&track),
                        };
                    match found {
                        Some(index) => {
                            self.queue.restore_index_preserving_page(index);
                            self.note_the_place_to_reach(position);
                            let loaded: bool = self.load_current();
                            if self.open_given_up {
                                return;
                            }
                            if !loaded {
                                self.emit_no_track();
                            }
                            let safe_position: f64 = self.restore_position(position);
                            if loaded
                                && safe_position > 0.0
                                && self.queue.current_index() == Some(index)
                            {
                                self.seek(safe_position);
                            }
                            self.emit(Update::Playing(play && loaded));
                            self.audio.set_playing(play && loaded);
                        }
                        None => {
                            // As at a restore: the kept list can be behind the folder.
                            self.music_folder_start.place_awaiting_the_walk =
                                Some((AwaitedTrack::Path(track), position, play));
                            self.queue.clear_selection();
                            self.emit_no_track();
                            self.set_playing(false);
                        }
                    }
                } else if play && self.queue.current_path().is_some() {
                    let ok = self.load_current();
                    if !self.open_given_up {
                        self.set_playing(ok);
                    }
                } else {
                    self.queue.clear_selection();
                    self.emit_no_track();
                    self.set_playing(false);
                }
            }
        }
    }
}
