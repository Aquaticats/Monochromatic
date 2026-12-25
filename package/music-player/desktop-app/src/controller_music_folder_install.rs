//! Install the saved library list into the controller's queue.

/// What:
/// imports the controller module's names for the install methods.
use super::*;
/// What:
///     `PreparedList` is a list with its pages,
///     made on the thread that read it.
/// Why:
///     the list is prepared on the thread that read it,
///     not by the controller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedList } from './prepared_track_list';
/// ```
use crate::prepared_track_list::PreparedList;

/// Methods the controller gains for installing cached rows.
/// Where in `tracks` the track with this hash of its path below `root` stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const indexOfTheHashedTrack = (tracks: string[], root: string, hash: string): number | undefined =>
///   tracks.findIndex((path) => hashOfATrack(below(root, path)) === hash);
/// ```
fn index_of_the_hashed_track(
    tracks: &[PathBuf],
    root: &Path,
    hash: &str,
) -> Option<usize> {
    // What:     `enumerate` walks the list with each entry's index.
    // Why:      The index is what the queue selects by.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, path] of tracks.entries()) { ... }
    // ```
    for (index, path) in tracks.iter().enumerate() {
        if let Some(below) = path_below_root(root, path)
            && crate::session::hash_of_a_track(&below) == hash
        {
            return Some(index);
        }
    }
    return None
}

/// The track of the last place,
/// by its path when the folder's own record names the same one.
/// Why:
/// mostly only the position moved on since that record was written,
/// and finding a track by its hash hashes the path of every track in the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trackOfTheLastPlace = (root: string, hash: string, inFolder?: ListeningState): AwaitedTrack =>
///   inFolder && hashOfATrack(inFolder.path) === hash ? { path: join(root, inFolder.path) } : { hash };
/// ```
fn track_of_the_last_place(
    root: &Path,
    hash: &str,
    in_the_folder: Option<&truepeak_core::appended_records::ListeningState>,
) -> AwaitedTrack {
    // `if let Some(state) = ... && ...` runs the block when there is a record and it names this track.
    if let Some(state) = in_the_folder
        && crate::session::hash_of_a_track(&state.path) == hash
    {
        return AwaitedTrack::Path(path_from_below_root(root, &state.path));
    }
    return AwaitedTrack::Hash(hash.to_owned())
}

/// The methods that restore a saved place.
impl Controller {
    /// Choose the track and position a restore takes from the music folder or the session.
    /// Why:
    /// the place that was written last counts,
    /// wherever it lies.
    /// After a normal end both places carry one time and the music folder's is taken,
    /// which needs no keystore.
    /// The session's is newer when the folder could not be written any more.
    /// `None` as the track means that it is sealed in the session and the keystore has to be asked.
    pub(crate) fn choose_restored_place(
        &self,
        root: &Path,
        answer: &OpenAnswer,
        selected: Option<PathBuf>,
        position: f64,
        place: &SessionPlace,
    ) -> (Option<PathBuf>, f64) {
        // After a visit that may have written the folder's record, the session's place is the person's own.
        let record = if place.visited_since && answer.saved_folder_is_opened {
            None
        } else {
            answer.last_listening_state.as_ref()
        };
        if let Some(state) = record {
            let in_folder: (Option<PathBuf>, f64) =
                (Some(path_from_below_root(root, &state.path)), state.position_secs);
            let session_is_newer: bool = answer.saved_folder_is_opened
                && i128::from(place.written_at_nanos.unwrap_or(0)) > state.written_at_nanos;
            if !session_is_newer {
                return in_folder;
            }
            if let Some(saved) = place.saved_track(root) {
                return (Some(saved), place.position_secs);
            }
            if place.holds_sealed_track {
                return (None, place.position_secs);
            }
            return in_folder;
        }
        if place.written_at_nanos.is_some() {
            let saved_matches: bool = answer.saved_folder_is_opened
                && match (place.saved_track(root), selected.as_ref()) {
                    (Some(saved), Some(chosen)) => {
                        let chosen_abs: PathBuf = if chosen.is_relative() {
                            root.join(chosen)
                        } else {
                            chosen.clone()
                        };
                        saved == chosen_abs
                    }
                    (_, None) => true,
                    _ => false,
                };
            if !saved_matches {
                return (selected, 0.0);
            }
        }
        return (selected, position);
    }

    /// A position that still lies inside the loaded track.
    /// Why:
    /// a saved position past the end starts the track from its beginning instead of failing to seek.
    pub(crate) fn restore_position(&self, position: f64) -> f64 {
        if !position.is_finite() || position <= 0.0 {
            return 0.0;
        }
        if let Some(spec) = self.spec.as_ref()
            && position >= spec.duration_secs
        {
            return 0.0;
        }
        return position;
    }

    /// Show a cached restore's list and restore its track before any walk.
    pub(crate) fn install_cached_restore(
        &mut self,
        root: &Path,
        list: PreparedList,
        selected: Option<PathBuf>,
        position: f64,
        volume: f32,
        playback_mode: PlaybackMode,
    ) {
        // The worker made the list, in walk order.
        self.queue.install(list);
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
        self.emit(Update::Library(self.queue.shared_tracks()));
        self.emit(Update::Queue(self.queue.names()));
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
                let safe_position: f64 = self.restore_position(position);
                if loaded && safe_position > 0.0 && self.queue.current_index() == Some(index) {
                    self.seek(safe_position);
                }
            }
            None => {
                // A list kept in the folder can be behind the folder: not yet written when the player closed,
                // or without a file added since. The saved place waits for the walk that follows.
                if let Some(path) = saved_path {
                    self.music_folder_start.place_awaiting_the_walk = Some((AwaitedTrack::Path(path), position, false));
                }
                self.queue.clear_selection();
                self.emit_no_track();
                self.playing = false;
                self.emit(Update::Playing(false));
            }
        }
        // What:     The sweep starts after the look integrated, once another device's levels are known.
        // Why:      measuring before that would decode a track another device already measured.
    }

    /// Choose the track that was to be chosen,
    /// when the queue's list holds it.
    /// A track the person has chosen meanwhile stays chosen.
    /// With `last_chance`,
    /// a track the list does not hold is given up.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// chooseThePlaceThatAwaitedTheWalk(root: string, lastChance: boolean): void
    /// ```
    pub(crate) fn choose_the_place_that_awaited_the_walk(
        &mut self,
        root: &Path,
        last_chance: bool,
    ) {
        // What:     `take()` moves the value out; `let ... else` leaves when none awaits.
        // Why:      It is put back when the track is not there yet.
        // In TS you'd write (pseudocode):
        // ```ts
        // const awaited = this.placeAwaitingTheWalk; if (!awaited) return;
        // ```
        let Some((track, position, play)) = self.music_folder_start.place_awaiting_the_walk.take() else {
            return;
        };
        if self.queue.current_path().is_some() {
            return;
        }
        let found: Option<usize> = match &track {
            AwaitedTrack::Path(path) => match locate(self.queue.tracks(), root, path) {
                Ok(index) => Some(index),
                Err(_) => self.queue.position_of_path(path),
            },
            AwaitedTrack::Hash(hash) => index_of_the_hashed_track(self.queue.tracks(), root, hash),
        };
        let Some(index) = found else {
            if !last_chance {
                self.music_folder_start.place_awaiting_the_walk = Some((track, position, play));
            }
            return;
        };
        self.queue.restore_index_preserving_page(index);
        self.playing = false;
        if !self.load_current() {
            return;
        }
        let safe_position: f64 = self.restore_position(position);
        if safe_position > 0.0 && self.queue.current_index() == Some(index) {
            self.seek(safe_position);
        }
        self.set_playing(play);
    }

    /// Note the place the session knows only by hash,
    /// when it is newer than every place with a name:
    /// the folder's own record of it did not arrive.
    /// Answers its position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// awaitTheLastPlace(root: string, answer: OpenAnswer, place: SessionPlace, play: boolean): number | undefined
    /// ```
    pub(crate) fn await_the_last_place(
        &mut self,
        root: &Path,
        answer: &OpenAnswer,
        place: &SessionPlace,
        play: bool,
    ) -> Option<f64> {
        // Hashes are of paths below the saved folder.
        if !answer.saved_folder_is_opened {
            return None;
        }
        // `?` leaves with `None` when the session holds no such place.
        let last = place.last_place.as_ref()?;
        let in_the_folder: i128 = match answer.last_listening_state.as_ref() {
            // What a visit wrote there does not count against the place saved before it.
            Some(state) if !place.visited_since => state.written_at_nanos,
            _ => 0,
        };
        let with_a_name: u64 = if place.selected.is_some() || place.holds_sealed_track {
            place.written_at_nanos.unwrap_or(0)
        } else {
            0
        };
        if i128::from(last.written_at_nanos) <= in_the_folder || last.written_at_nanos <= with_a_name {
            return None;
        }
        let track: AwaitedTrack = track_of_the_last_place(root, &last.track, answer.last_listening_state.as_ref());
        self.music_folder_start.place_awaiting_the_walk = Some((track, last.position_secs, play));
        return Some(last.position_secs)
    }

    /// Show a cached folder open's list before any walk.
    pub(crate) fn install_cached_open(
        &mut self,
        root: &Path,
        answer: &OpenAnswer,
        list: PreparedList,
        select: Option<PathBuf>,
        play: bool,
        place: &SessionPlace,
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
                    let ok = self.load_current();
                    self.set_playing(play && ok);
                }
                None => {
                    // The named file may be newer than the kept list; the walk may still find it.
                    self.music_folder_start.place_awaiting_the_walk = Some((AwaitedTrack::Path(sel), 0.0, play));
                    self.queue.clear_selection();
                    self.emit_no_track();
                    self.set_playing(false);
                }
            },
            None => {
                if self.await_the_last_place(root, answer, place, play).is_some() {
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
                    let found: Option<usize> = match crate::walk_order::locate(self.queue.tracks(), root, &track) {
                        Ok(index) => Some(index),
                        Err(_) => self.queue.position_of_path(&track),
                    };
                    match found {
                        Some(index) => {
                            self.queue.restore_index_preserving_page(index);
                            let loaded: bool = self.load_current();
                            if !loaded {
                                self.emit_no_track();
                            }
                            let safe_position: f64 = self.restore_position(position);
                            if loaded && safe_position > 0.0 && self.queue.current_index() == Some(index) {
                                self.seek(safe_position);
                            }
                            self.emit(Update::Playing(play && loaded));
                            self.playing = play && loaded;
                        }
                        None => {
                            // As at a restore: the kept list can be behind the folder.
                            self.music_folder_start.place_awaiting_the_walk = Some((AwaitedTrack::Path(track), position, play));
                            self.queue.clear_selection();
                            self.emit_no_track();
                            self.set_playing(false);
                        }
                    }
                } else if play && self.queue.current_path().is_some() {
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

/// The tests of finding the last place without going through the library.
#[cfg(test)]
#[path = "controller_music_folder_install_tests.rs"]
mod tests;
