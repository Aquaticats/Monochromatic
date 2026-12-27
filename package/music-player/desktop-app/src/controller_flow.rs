//! Controller side of the playback flow around the edges:
//! starting from nothing,
//! stopping at the end of a folder,
//! and reporting files that could not be played.
//!
//! What:
//! `impl Controller` methods for Play with nothing selected,
//! the stop that In order makes at the end of its folder,
//! and the list of files that failed to open.
//! Why:
//! the polish review found Play flipping to Pause with nothing playing (EM2),
//! In order looping forever (PB4) and unreadable files skipped without a word (PB1).
//! Each is a small decision the controller owns,
//! kept apart from the large command handler.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Controller { startPlaying() {} togglePlaying() {} stopAtScopeEnd() {} reportUnplayable(paths) {} }
//! ```

/// Imports the path type that names a file the player could not play.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the update that the controller sends to the window.
use crate::command::Update;
/// Imports the controller whose playback flow this module extends.
use crate::controller::Controller;

/// Methods of `Controller` for the playback flow around the edges:
/// starting from nothing,
/// stopping at the end of a folder and reporting unplayable files.
impl Controller {
    /// What:
    ///      `pub(crate) fn start_playing(&mut self)`.
    ///  Play:
    /// resume the loaded track,
    /// or,
    /// with nothing loaded,
    /// select the first track of the displayed page,
    /// load it
    ///  and play it.
    /// An empty queue stays paused.
    /// Why:
    ///       With a library open and no track selected the Play button used to flip to Pause while nothing played
    ///  (`playing` true,
    /// no current track,
    /// length zero).
    /// The button now starts the folder from its first track,
    /// and tells the window the truth when there is nothing to play.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startPlaying(): void {
    ///   if (this.source) return this.setPlaying(true);
    ///   const first = this.queue.currentIndex() ?? this.queue.firstInScope();
    ///   if (first === null) return this.setPlaying(false);
    ///   this.queue.playIndex(first); this.setPlaying(this.loadCurrent());
    /// }
    /// ```
    pub(crate) fn start_playing(&mut self) {
        if self.source.is_some() {
            // A move in the song that was ended before the drive answered is made up for.
            self.go_to_the_place_to_reach();
            self.set_playing(true);
            return;
        }
        // Loading the song forgets the place, so it is put back for the song once that is open.
        let place: Option<(PathBuf, f64)> = self.place_to_reach.clone();
        let selected: Option<usize> = self.queue.current_index();
        let first: Option<usize> = match selected {
            Some(index) => Some(index),
            None => self.queue.first_in_scope(),
        };
        let Some(index) = first else {
            tracing::info!("Play was asked with nothing queued; staying paused");
            self.set_playing(false);
            return;
        };
        // D128: a selected row that is not loaded (restored, or its open failed) is tried again where it stands; only
        // a Play with nothing selected walks past unreadable files to the first playable one.
        let loaded: bool = if selected.is_some() {
            tracing::info!(
                index,
                "Play was asked with a selected row that is not loaded; loading that row"
            );
            self.load_selected()
        } else {
            tracing::info!(
                index,
                "Play was asked with nothing loaded; starting the first track of the page"
            );
            self.queue.play_index(index);
            self.load_current()
        };
        if self.open_given_up {
            return;
        }
        if loaded {
            self.place_to_reach = place;
            self.go_to_the_place_to_reach();
        }
        self.set_playing(loaded);
    }

    /// What:
    ///      `pub(crate) fn load_selected(&mut self) -> bool`.
    ///  Open the selected row's file and nothing else:
    /// on success install it paused at its start;
    /// on failure keep the row selected with nothing loaded,
    /// report the file,
    /// and tell the window the row is current with no length.
    /// Why:
    ///       D128:
    /// a click,
    /// Enter or Search activation chooses a row,
    /// so an unreadable row stays the current row (as on Android) and the next click retries it.
    /// Playback-driven moves (Next,
    /// Previous,
    /// the end of a track) keep using `load_current`,
    /// which walks past unreadable files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// loadSelected(): boolean {
    ///   const path = this.queue.currentPath(); if (!path) return false;
    ///   try { this.installSource(this.openHeard(path), path); return true; }
    ///   catch { this.unloadTrack(); this.reportUnplayable([path]); this.emitNowPlaying(path, 0); return false; }
    /// }
    /// ```
    pub(crate) fn load_selected(&mut self) -> bool {
        self.open_given_up = false;
        let Some(path) = self.queue.current_path().cloned() else {
            tracing::info!("a row was selected but the queue has no current path");
            return false;
        };
        // A file in the folder that is away is not broken: the window says where it is, and no row is marked.
        if !self.can_be_read(&path) {
            self.unload_track();
            self.answer_folder_gone();
            self.emit_now_playing(&path, 0.0);
            return false;
        }
        match self.open_heard(&path) {
            Ok(source) => {
                self.install_source(source, &path);
                return true;
            }
            Err(error) if crate::drive_wait::is_wait_ended(&error) => {
                self.open_given_up = true;
                return false;
            }
            Err(error) => {
                tracing::warn!(path = %path.display(), error = %error, "cannot open the selected file; the row stays selected");
                // A denial is the person's own setting: it is answered in the app and nothing is kept about it.
                // Unless the system denies the file, the folder is looked at before anything is said.
                if !crate::drive_answer::is_denial(&error) && self.look_at_the_folder() {
                    self.waiting_failures.chosen_no_sound =
                        error.cause() == crate::error::PlayerErrorCause::NoSound;
                    self.waiting_failures.chosen = Some(path);
                    return false;
                }
                self.unload_track();
                if crate::drive_answer::is_denial(&error) {
                    self.emit(Update::TapDenied(path.clone()));
                } else if error.cause() == crate::error::PlayerErrorCause::NoSound {
                    self.answer_no_sound_choice(&path);
                } else {
                    self.answer_unplayable_choice(&path);
                }
                self.emit_now_playing(&path, 0.0);
                return false;
            }
        }
    }

    /// What:
    ///      `pub(crate) fn unload_track(&mut self)`.
    ///  Drop the decoder and everything tied to it:
    /// the track queued behind it,
    /// the samples waiting to be written,
    /// the file fingerprint,
    /// the pending peak measurement,
    /// the clock and the ring producer.
    ///  `pub(crate)` so a selected file that leaves the folder can drop its decoder too.
    /// Why:
    ///       D128:
    /// after a failed open of the selected row nothing may stay loaded,
    /// or the next toggle would resume the
    ///  previous track under the new row instead of trying to open the new row's file.
    /// A removed selected file has the same need:
    ///      its old decoder and clock must not report or resume.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unloadTrack(): void { this.source = null; this.spec = null; this.staged = null; this.pending = []; this.loadedFile = null; }
    /// ```
    pub(crate) fn unload_track(&mut self) {
        // Nothing is heard any more, so nothing has to stay in memory.
        self.waiting_for_next = false;
        self.read_ahead.clear();
        self.source = None;
        self.audio.clear_track();
        self.staged_path = None;
        // An output that opens later must not get the unloaded track's samples.
        self.keeper.forget_ring();
        self.loaded_file = None;
        self.retire_pending_peak();
        self.peak_generation = self.peak_generation.wrapping_add(1);
        self.clock.restart(0);
    }

    /// What:
    ///      `pub(crate) fn toggle_playing(&mut self)`.
    ///  The play/pause button:
    /// pause when playing,
    /// otherwise `start_playing`.
    /// Why:
    ///       The same rule must hold for the button,
    /// the keyboard and the menu,
    /// so every toggle goes through here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// togglePlaying(): void { if (this.playing) this.setPlaying(false); else this.startPlaying(); }
    /// ```
    pub(crate) fn toggle_playing(&mut self) {
        if self.audio.is_playing() || (self.open_given_up && self.source.is_none()) {
            self.open_given_up = false;
            self.set_playing(false);
            return;
        }
        self.start_playing();
    }

    /// What:
    ///      `pub(crate) fn stop_at_scope_end(&mut self)`.
    ///  Playback ran out of tracks:
    /// stop,
    /// put the cursor on the first track of the scope,
    /// and load it paused.
    /// Why:
    ///       D2:
    /// In order plays to the end of the folder and stops (PB4).
    /// The first track is loaded so the next Play starts the folder over,
    /// as a disc player does;
    /// a decoder left at the end of the last file would end again at once and Play would look broken.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stopAtScopeEnd(): void { this.setPlaying(false); if (this.queue.rewindScope() !== null) this.loadCurrent(); }
    /// ```
    pub(crate) fn stop_at_scope_end(&mut self) {
        tracing::info!("nothing follows in the scope; playback stops");
        self.set_playing(false);
        if self.queue.rewind_scope().is_none() {
            return;
        }
        if !self.load_current() && !self.open_given_up {
            self.emit_no_track();
        }
    }

    /// What:
    ///      `pub(crate) fn report_unplayable(&self, failed: Vec<PathBuf>)`.
    ///  Tell the window which files could not be opened,
    /// if any,
    /// and has not been told about already.
    /// Why:
    ///       D83:
    /// a failure is explained,
    /// not silent (PB1).
    /// One update carries every file of one load,
    /// so the report is one notification with a count (D9,
    /// D122) and not one per file;
    /// D113:
    /// each file is told once,
    /// however often it is tried.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportUnplayable(failed: string[]): void { this.reportUnplayableOnce(failed); }
    /// ```
    pub(crate) fn report_unplayable(
        &self,
        failed: Vec<PathBuf>,
    ) {
        self.report_unplayable_once(failed);
    }

    /// Tell the window which files have no sound,
    /// once per unchanged file.
    pub(crate) fn report_no_sound(
        &self,
        failed: Vec<PathBuf>,
    ) {
        if failed.is_empty() {
            return;
        }
        let _whole_report_open =
            match crate::files_on_the_drive::OpenOnTheDrive::unless_the_drive_leaves_for_a_stamp() {
                Ok(guard) => guard,
                Err(_) => {
                    tracing::debug!(
                        files = failed.len(),
                        "files without sound are not recorded while the drive is leaving"
                    );
                    return;
                }
            };
        let mut versions = Vec::with_capacity(failed.len());
        for file in failed {
            let version = crate::peakcache::fingerprint_while_the_drive_is_counted(&file);
            versions.push((file, version));
        }
        self.report_no_sound_versions(versions);
    }

    /// What:
    ///      `report_no_sound_output` remembers that no output could be opened and tells the window.
    ///  `&mut self` may change the controller;
    ///      `String` is the backend's own description,
    ///      owned.
    /// Why:
    ///       The engine calls it once,
    ///      when the audio setup failed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportNoSoundOutput(reason: string): void { this.noSoundOutput = true; this.emit({ kind: "audioUnavailable", reason }); }
    /// ```
    pub(crate) fn report_no_sound_output(
        &mut self,
        reason: String,
    ) {
        self.no_sound_output = true;
        self.emit(Update::AudioUnavailable {
            reason,
        });
    }

    /// What:
    ///      `answer_play_without_sound_output` says so when a Play just started and nothing can be heard.
    /// Why:
    ///       D148:
    ///      what the person just did is answered in the app.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answerPlayWithoutSoundOutput(): void { if (this.noSoundOutput && this.playing) this.emit({ kind: "playUnheard" }); }
    /// ```
    pub(crate) fn answer_play_without_sound_output(&mut self) {
        // A press asks for a missing output at once.
        if self.audio.is_playing() {
            self.ask_for_sound_output(std::time::Instant::now());
        }
        if self.no_sound_output && self.audio.is_playing() {
            self.emit(Update::PlayUnheard);
        }
    }

    /// What:
    ///      `answer_unplayable_choice` answers a chosen file that could not be opened,
    ///  each time it is chosen,
    ///      and remembers its version as told.
    /// Why:
    ///       The person waits for an answer (D148),
    ///      and a later sweep must not post a notification
    ///  about a file the person was already told about.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answerUnplayableChoice(path: string): void { this.reported.set(path, fingerprint(path)); this.emit({ kind: "tapUnplayable", path }); }
    /// ```
    pub(crate) fn answer_unplayable_choice(
        &self,
        // `&std::path::Path` borrows the path.
        path: &std::path::Path,
    ) {
        let version = self.fingerprint_of_held_or_file(path);
        // The lock guard is dropped at the end of this statement, before the update is sent.
        crate::mutex_poison_recovery::lock_recovering_from_poison(&self.reported_unplayable)
            // `.to_path_buf()` copies the borrowed path into an owned one.
            .insert(path.to_path_buf(), version);
        self.emit(Update::TapUnplayable(path.to_path_buf()));
    }

    /// Answers a chosen file that opened and has no sound.
    pub(crate) fn answer_no_sound_choice(
        &self,
        path: &std::path::Path,
    ) {
        let version = self.fingerprint_of_held_or_file(path);
        crate::mutex_poison_recovery::lock_recovering_from_poison(&self.reported_unplayable)
            .insert(path.to_path_buf(), version);
        self.emit(Update::TapNoSound(path.to_path_buf()));
    }

    /// The version token of a held file from its stamp,
    /// or of the file on disk otherwise.
    pub(crate) fn fingerprint_of_held_or_file(
        &self,
        path: &Path,
    ) -> Option<u64> {
        let Some(stamp) = self.read_ahead.stamp_of(path) else {
            return crate::peakcache::fingerprint(path);
        };
        return Some(crate::peakcache::fingerprint_from_stamp(path, stamp));
    }

    /// What:
    ///      `pub(crate) fn emit_unplayable(&self, failed: Vec<PathBuf>)`.
    ///  Sends one update that names the files that could not be played.
    /// Why:
    ///       The window marks the rows and the desktop gets one notification for the whole list (D122);
    /// callers have already left out the files the person was told about.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitUnplayable(failed: string[]): void { if (failed.length) this.emit({ kind: "unplayable", paths: failed }); }
    /// ```
    pub(crate) fn emit_unplayable(
        &self,
        failed: Vec<PathBuf>,
    ) {
        if failed.is_empty() {
            return;
        }
        tracing::warn!(
            files = failed.len(),
            "files that could not be opened are reported to the window"
        );
        self.emit(Update::Unplayable(std::sync::Arc::new(failed)));
    }
}

/// Unit tests of `controller_flow`,
/// in the sidecar file `controller_flow_tests.rs`.
/// Role of the module:
/// controller side of the playback flow around the edges:
/// starting from nothing,
/// stopping at the end of a folder,
/// and reporting files that could not be played.
#[cfg(test)]
#[path = "controller_flow_tests.rs"]
mod tests;
