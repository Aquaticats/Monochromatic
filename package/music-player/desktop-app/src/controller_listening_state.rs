//! Writing the last track and position when playback pauses,
//! stops,
//! changes track,
//! when the window loses the front,
//! when another library opens,
//! and when the app quits.

/// Imports the controller state these methods extend.
use crate::controller::Controller;
/// Import what the cache said about a sealed name.
/// What:
///     `Sealing` is "sealed",
/// "refused" or "not yet".
/// Why:
///     A state is stored differently for each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sealing } from './controller_sealed_selection';
/// ```
use crate::controller_sealed_selection::Sealing;
/// Imports the path conversion helpers.
use crate::music_folder_library_service::path_below_root;
/// Imports the time span type only for the conversion helper.
use std::time::Duration;
/// Imports the shared listening state type.
use truepeak_core::appended_records::ListeningState;

/// How long a row of skips settles before its one write,
/// in nanoseconds.
/// Why:
/// skipping several tracks in quick succession writes only the last track once.
pub(crate) const LISTENING_DEBOUNCE_NANOS: u64 = 500_000_000;

/// Current wall-clock time in nanoseconds since the Unix epoch,
/// clamped to `u64`.
/// Why:
/// records carry a `u64` reading for the moment of writing.
pub(crate) fn now_ns_u64() -> u64 {
    let elapsed = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => duration,
        Err(_) => Duration::ZERO,
    };
    return elapsed.as_nanos().min(u128::from(u64::MAX)) as u64;
}

/// Put a listening state's place into the stored session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepThePlace(session: Session, [root, sealedName, lastPlace]: [string, string?, PlaceByHash]): void
/// ```
fn keep_the_place(
    session: &mut crate::session::Session,
    (root, sealed_name, last_place): (
        std::path::PathBuf,
        Option<String>,
        crate::session::PlaceByHash,
    ),
) {
    session.source_root = Some(root);
    session.selected_sealed = sealed_name;
    session.position_secs = last_place.position_secs;
    session.position_written_at_nanos = Some(last_place.written_at_nanos);
    session.last_place = Some(last_place);
    session.visited_since_the_place = false;
}

/// Methods of `Controller` that keep the app-folder and music-folder listening state.
impl Controller {
    /// The timestamp a new listening record carries.
    /// Why:
    /// tests can move the clock and the record still orders after an earlier one.
    pub(crate) fn listening_now_nanos(&self) -> u64 {
        #[cfg(test)]
        {
            if let Some(now) = self.listening_test_now_ns {
                return now;
            }
        }
        return now_ns_u64();
    }

    /// Build the current track's listening state at `position_secs`.
    /// Why:
    /// path below the opened root and whole-second position are what the record stores.
    pub(crate) fn listening_state_at(
        &self,
        position_secs: f64,
    ) -> Option<ListeningState> {
        let root = self.source_root.as_ref()?;
        let path = self.queue.current_path()?;
        let below = path_below_root(root, path)?;
        let position = position_secs.max(0.0).floor();
        return Some(ListeningState {
            path: below,
            position_secs: position,
            written_at_nanos: i128::from(self.listening_now_nanos()),
        });
    }

    /// Write the current track and position now when it changed since the last send.
    /// Why:
    /// pause,
    /// stop,
    /// a lost front,
    /// another library and quitting need the place at once.
    pub(crate) fn flush_listening_state_now(&mut self) {
        let position = self.place_to_save();
        let state = match self.listening_state_at(position) {
            Some(state) => state,
            None => return,
        };
        self.send_listening_state(state);
        self.listening_pending = None;
        self.listening_due_nanos = None;
    }

    /// Queue the current track and position,
    /// after the debounce when `debounced` is true.
    /// Why:
    /// a track change settles first so a quick row of skips is one write.
    pub(crate) fn schedule_listening_state_write(
        &mut self,
        debounced: bool,
    ) {
        let position = self.place_to_save();
        let state = match self.listening_state_at(position) {
            Some(state) => state,
            None => return,
        };
        if !debounced {
            self.send_listening_state(state.clone());
            self.listening_pending = Some(state);
            self.listening_due_nanos = None;
            return;
        }
        self.listening_pending = Some(state);
        self.listening_due_nanos = Some(
            self.listening_now_nanos()
                .saturating_add(LISTENING_DEBOUNCE_NANOS),
        );
    }

    /// Send the waiting debounced state when its time has come.
    /// Why:
    /// the engine loop calls this each pass so a track change reaches the file after the skips ended.
    pub(crate) fn poll_listening_state_write(&mut self) -> bool {
        let Some(due) = self.listening_due_nanos else {
            return false;
        };
        if self.listening_now_nanos() < due {
            return false;
        }
        let Some(state) = self.listening_pending.take() else {
            self.listening_due_nanos = None;
            return false;
        };
        self.listening_due_nanos = None;
        self.send_listening_state(state);
        return true;
    }

    /// When the place that plays now was written.
    /// Why:
    /// the session file is saved a moment after the music folder's file.
    /// With a time of its own it would always look newer,
    /// and each start would ask the keystore for the track it holds sealed.
    pub(crate) fn time_of_the_present_place(&self) -> u64 {
        let present: Option<(Vec<u8>, u64)> = match self.listening_state_at(self.place_to_save()) {
            Some(state) => Some((state.path, state.position_secs.to_bits())),
            None => None,
        };
        if present.is_some()
            && present == self.listening_last_sent
            && let Some(sent_at) = self.listening_last_sent_at_nanos
        {
            return sent_at;
        }
        return self.listening_now_nanos();
    }

    /// Send one state to the open library worker or keep it in the session file.
    /// Why:
    /// a missing library or a failed folder write keeps the place in the app's own folder.
    fn send_listening_state(
        &mut self,
        state: ListeningState,
    ) {
        let key = (state.path.clone(), state.position_secs.to_bits());
        if self.listening_last_sent.as_ref() == Some(&key) {
            return;
        }
        self.listening_last_sent = Some(key);
        self.listening_last_sent_at_nanos = u64::try_from(state.written_at_nanos).ok();
        // With the folder away the state is kept on this computer and written when the folder is back.
        if self.music_folder_start.folder_gone {
            self.store_listening_state_in_session(&state);
            self.listening_owed = Some(state);
            return;
        }
        if let Some(library) = self.music_folder_start.library.as_ref()
            && library.write_listening_state(state.clone()).is_ok()
        {
            return;
        }
        // Nobody writes the music folder's file, so the session's sealed name is what remains.
        self.wake_private_cache();
        self.store_listening_state_in_session(&state);
    }

    /// Keep one listening state in the session file of this device.
    /// Why:
    /// a folder that cannot be written keeps the place in the app's own folder,
    /// sealed when a cache secret is open,
    /// and counts only for its library and track.
    pub(crate) fn store_listening_state_in_session(
        &mut self,
        state: &ListeningState,
    ) {
        let _ = self.peaks.get_path(std::path::Path::new("a.flac"));
        // `.clone()` copies the root, so that the sealed name below may change the controller.
        let Some(root) = self.source_root.clone() else {
            return;
        };
        // During a visit (D171) the session keeps the chosen folder and the place in it.
        if self.music_folder_start.away_from_the_chosen_folder {
            return;
        }
        let relative = crate::music_folder_library_service::path_from_below_root(
            std::path::Path::new(""),
            &state.path,
        );
        // `Duration::ZERO` only looks: the cache's thread may be held by a slow drive.
        // While the folder holds the place, the session names no track: nothing is sealed, nothing stays readable.
        // A cache still being given its listing is not unlocked yet and would refuse,
        // which would leave the name readable: its answer is waited for instead.
        let waking: bool = self.music_folder_start.wake_feed.is_some();
        let asked: Sealing = if self.peaks.is_asleep() {
            Sealing::NotYet
        } else {
            self.sealed_selection
                .take(&self.peaks, &relative, Duration::ZERO)
        };
        let sealing: Sealing = match asked {
            Sealing::Refused if waking => Sealing::NotYet,
            other => other,
        };
        let sealed_name: Option<String> = match sealing {
            Sealing::Sealed(sealed) => {
                self.listening_unsealed = None;
                Some(sealed)
            }
            // No name is written readable, whatever stops the sealing: `last_place` below brings the track back.
            Sealing::Refused => {
                self.listening_unsealed = None;
                None
            }
            // Neither the plain name nor another track's sealed one goes to disk;
            // the state is stored again when the name has come.
            Sealing::NotYet => {
                // A sleeping cache never answers, so there is nothing to wait for.
                self.listening_unsealed = if self.peaks.is_asleep() {
                    None
                } else {
                    Some(state.clone())
                };
                None
            }
        };
        // Also by hash, which brings the track back should the folder's own record never arrive.
        let last_place = crate::session::PlaceByHash {
            track: crate::session::hash_of_a_track(&state.path),
            position_secs: state.position_secs,
            written_at_nanos: u64::try_from(state.written_at_nanos).unwrap_or(u64::MAX),
        };
        // What:     `update` changes the session file with no other writer in between, giving the named
        //           function the record and, as one tuple, the fields this writer owns.
        // Why:      A setting the window saves meanwhile stays.
        // In TS you'd write (pseudocode):
        // ```ts
        // Session.update([root, sealedName, lastPlace], keepThePlace);
        // ```
        let saved =
            crate::session::Session::update((root, sealed_name, last_place), keep_the_place);
        if let Err(error) = saved {
            tracing::warn!(
                ?error,
                "could not keep the listening state in the session file"
            );
        }
    }

    /// Write the state the music folder could not take while it was away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeOwedListeningState(): void
    /// ```
    pub(crate) fn write_owed_listening_state(&mut self) {
        // What:     `take()` moves the value out and leaves `None`; `let ... else` leaves when there was none.
        // Why:      It is written once.
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = this.listeningOwed; if (!state) return; this.listeningOwed = undefined;
        // ```
        let Some(state) = self.listening_owed.take() else {
            return;
        };
        if let Some(library) = self.music_folder_start.library.as_ref()
            && let Err(error) = library.write_listening_state(state)
        {
            tracing::warn!(
                ?error,
                "could not write the listening state of the folder that is back"
            );
        }
    }

    /// Apply one finished listening write's result.
    /// Why:
    /// a failed write keeps the state in the app folder and allows a later retry of the same place.
    pub(crate) fn on_listening_written(
        &mut self,
        result: crate::music_folder_library_service::ListeningFlushResult,
    ) {
        if let Some(failure) = result.failure.as_ref() {
            tracing::warn!(
                ?failure,
                "the listening state could not be written to the music folder"
            );
            // A folder that left, or a drive being ejected, refuses nothing.
            if !self.music_folder_start.folder_gone && !self.an_eject_was_announced() {
                if self.music_folder_start.folder_writable != Some(false) {
                    self.music_folder_start.warned_by_listening = true;
                }
                self.note_a_refused_write(failure);
            }
        }
        if result.failure.is_some() || !result.kept.is_empty() {
            // A write that failed may be the drive leaving.
            self.look_at_the_folder();
            self.wake_private_cache();
            self.remember_refusal(true);
            if let Some(state) = result.kept.last() {
                self.store_listening_state_in_session(state);
                // `.clone()` copies the state, to be written again after an absence.
                self.listening_owed = Some(state.clone());
            }
            self.listening_last_sent = None;
        } else if let Some(state) = result.written.last() {
            if !self.music_folder_start.folder_gone {
                self.listening_owed = None;
            }
            self.remember_refusal(false);
            self.store_listening_state_in_session(state);
            if self.music_folder_start.warned_by_listening {
                self.note_a_write_that_worked();
            }
        }
    }

    /// Remember a loaded track and schedule a write when it differs from the previous one.
    /// Why:
    /// a track change is written once after skips settle,
    /// while the first load of a library writes nothing.
    pub(crate) fn note_loaded_track(
        &mut self,
        path: &std::path::Path,
    ) {
        // Ask for the sealed name now, so that a pause and a quit find it.
        if let Some(root) = self.source_root.as_ref()
            && let Ok(relative) = path.strip_prefix(root)
        {
            self.sealed_selection.ask(&self.peaks, relative);
        }
        let last_loaded = self.listening_loaded_path.replace(path.to_path_buf());
        if let Some(old_path) = last_loaded
            && old_path != path
        {
            self.schedule_listening_state_write(true);
        }
    }

    /// Start a new library's listening tracking without writing one for it.
    /// Why:
    /// opening another library writes the old one's place,
    /// and the new one's place comes from its own files.
    pub(crate) fn reset_listening_for_library(&mut self) {
        self.listening_pending = None;
        self.listening_due_nanos = None;
        self.listening_last_sent = None;
        self.listening_last_sent_at_nanos = None;
        self.listening_loaded_path = None;
        self.listening_owed = None;
        // A place still waiting for its sealed name belongs to the folder that was left.
        self.listening_unsealed = None;
    }
}

/// Unit tests of the listening-state writes.
#[cfg(test)]
#[path = "controller_listening_state_tests.rs"]
mod tests;
