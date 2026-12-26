//! Controller side of the end of a track:
//! the natural end,
//! the staged next track,
//! the drain hold and the playback tick.
//!
//! What:
//!  `impl Controller` methods that decide what happens when the audible track runs out:
//!  advance the queue,
//!  stage the next track behind the one still sounding,
//!  cross the boundary when its frames have been heard,
//!  and hold the drain until the ring buffer is empty.
//! Why:
//!  These methods are the second half of the audio flow of `controller_audio.rs`;
//!  they are split off so that neither file grows past the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Controller { onTrackEnd() {} stageNextTrack() {} crossTrackBoundary() {} tickPlayback() {} }
//! ```

/// Imports the duration and instant types that time the drain hold and the idle park.
use std::time::{
    Duration,
    Instant,
};

/// Imports the ring buffer trait that reads how many samples the output has not taken yet.
use ringbuf::traits::Observer;

/// Imports the update that the controller sends to the window.
use crate::command::Update;

/// Imports the controller whose end-of-track behavior this file extends.
use crate::controller::Controller;

/// Imports the staged track that waits behind the sounding one.
use crate::controller_audio::StagedTrack;

/// Imports the audio format of the audible track.
use crate::decode::AudioSpec;
/// Imports the decoder trait so the staged return can hand a reopened source back to the controller.
use crate::decode::Source;

/// Imports the conversion from frames to seconds from the sound engine crate (`package/sound-engine/core-rust`).
use monochromatic_sound_engine::frames_to_secs;

/// Imports the conversion from samples to frames from the sound engine crate (`package/sound-engine/core-rust`).
use monochromatic_sound_engine::frames_of_samples;

/// What:
///      `impl Controller { ... }`.
///  The end-of-track half of the audio behaviour (a THIRD inherent `impl` block for `Controller`,
///  whose first halves are in `controller.rs` and `controller_audio.rs`).
/// Why:
///       Keep the handoff between tracks apart from loading and pumping without one huge file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Controller { /* on_track_end, begin_track_end, stage_next_track, cross_track_boundary, install_audible_after_staging, drain_hold, idle_park_timeout, tick_playback */ }
/// ```
impl Controller {
    /// What:
    ///      `fn on_track_end(&mut self)`.
    ///  Natural end of the current track:
    ///  advance the queue (natural end,
    ///  so repeat-one replays) and load,
    ///  or stop.
    /// Why:
    ///       Auto-advance between tracks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// onTrackEnd(): void { const moved = this.queue.advance(true); this.afterMove(moved); }
    /// ```
    pub(crate) fn on_track_end(&mut self) {
        // What:     `let moved = self.queue.advance(true);`. `true` = natural end, letting
        //           repeat-one replay the same track.
        // Why:      Honour the repeat mode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const moved = this.queue.advance(true);
        // ```
        // A pressed row whose list is still being made has nothing to go on in yet.
        if self.a_press_waits_for_its_list() {
            self.hold_the_end_of_the_track();
            return;
        }
        let before = self.queue.current_index();
        let moved = self.queue.advance(true);
        // Nobody asked for the next track: should the folder be why it does not open, nobody is answered.
        self.waiting_failures.moved_from = before;
        self.waiting_failures.moved_by_person = false;
        // With the folder away and the next track not in memory, playback stops on the finished one.
        // `match` takes the selected path out; `Some(path)` binds it when something is selected.
        let next_is_away: bool = match self.queue.current_path() {
            Some(path) => !self.can_be_read(path),
            None => false,
        };
        if moved.is_some() && next_is_away {
            self.select_again(before);
            self.set_playing(false);
            if !self.load_current() {
                self.emit_no_track();
            }
            return;
        }
        // What:     `self.after_move(moved);`. Load the next or stop. `after_move` lives in
        //           the command-handling half but is the same type's method.
        // Why:      Shared follow-up logic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.afterMove(moved);
        // ```
        self.after_move(moved);
    }

    /// Fetches the track that can come next,
    /// once the playing one is in memory whole,
    /// so that a change of track waits for no drive.
    pub(crate) fn fetch_next_ahead(&mut self) {
        // A folder that is away is not asked for what follows at every turn.
        if self.music_folder_start.folder_gone || self.a_drive_is_leaving() || self.a_press_waits_for_its_list() {
            return;
        }
        // `let ... else` leaves when there is no next track.
        let Some(index) = self.queue.peek_worth_reading_ahead() else {
            return;
        };
        // `.get(index)` answers `None` past the end.
        if let Some(path) = self.queue.tracks().get(index) {
            self.read_ahead.fetch_next(path);
        }
    }

    /// What:
    ///      `fn ring_queued_frames(&self) -> u64`.
    ///  Frames the decoder pushed that the output has not taken from the ring yet.
    ///  Reads the producer's view of the ring (an atomic load of the two indices),
    ///  so it takes no lock and never touches the output callback.
    /// Why:
    ///       The ring's read index is advanced only by the output callback,
    ///  so what remains is exactly the audio that is still to be heard.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ringQueuedFrames(): number { return framesOfSamples(this.producer?.length ?? 0, this.spec?.channels ?? 0); }
    /// ```
    pub(crate) fn ring_queued_frames(&self) -> u64 {
        let channels = match self.spec.as_ref() {
            Some(spec) => spec.channels,
            None => 0,
        };
        let queued_samples = match self.producer.as_ref() {
            Some(producer) => producer.occupied_len(),
            None => 0,
        };
        return frames_of_samples(queued_samples, channels);
    }

    /// What:
    ///      `fn pending_unpushed_frames(&self) -> u64`.
    ///  Whole frames decoded into the carryover chunk that have not been pushed into the ring yet.
    ///  `u64` matches the clock's frame counts;
    ///  the sample tail `pending_pos` already pushed into the ring is not counted twice.
    /// Why:
    ///       `pump_audio` gains the whole decoded chunk before pushing it,
    ///  so the carryover tail's frames have advanced the level though nobody heard them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pendingUnpushedFrames(): number {
    ///   const channels = this.spec?.channels ?? 0;
    ///   return framesOfSamples(this.pending.length - this.pendingPos, channels);
    /// }
    /// ```
    pub(crate) fn pending_unpushed_frames(&self) -> u64 {
        let channels = match self.spec.as_ref() {
            Some(spec) => spec.channels,
            None => 0,
        };
        let remaining_samples = self.pending.len().saturating_sub(self.pending_pos);
        return frames_of_samples(remaining_samples, channels);
    }

    /// What:
    ///      `fn unheard_frames_for_current_track(&self) -> u64`.
    ///  Frames the decoder already gained and buffered for the loaded track that the output has not taken yet:
    ///  the ring's queued frames plus the pending chunk's unpushed frames.
    ///  `u64` matches both frame counts.
    /// Why:
    ///       A seek discards both buffers,
    ///  so the gain change must go back by their sum to continue from what was heard.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unheardFramesForCurrentTrack(): number {
    ///   return this.ringQueuedFrames() + this.pendingUnpushedFrames();
    /// }
    /// ```
    pub(crate) fn unheard_frames_for_current_track(&self) -> u64 {
        return self.ring_queued_frames() + self.pending_unpushed_frames();
    }

    /// What:
    ///      `fn staged_unheard_frames(&self) -> u64`.
    ///  The audible old track's frames still queued in the shared ring while a staged next track waits behind it.
    ///  Reads the clock's boundary so the next track's already-pushed frames are left out.
    /// Why:
    ///       The restored gain change belongs to the old track,
    ///  whose cloned state was taken after its decoder reached the end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stagedUnheardFrames(): number {
    ///   return this.clock.queuedFramesBeforeBoundary(this.ringQueuedFrames()) ?? 0;
    /// }
    /// ```
    fn staged_unheard_frames(&self) -> u64 {
        return self.clock
            .queued_frames_before_boundary(self.ring_queued_frames())
            .unwrap_or(0);
    }

    /// What:
    ///      `fn audible_secs(&self) -> f64`.
    ///  The position (seconds) of the sound the listener hears now:
    ///  frames the output consumed from the ring,
    /// at the loaded track's rate (zero with no track).
    /// Why:
    ///       Shared by the saved session and the `Position` updates.
    ///  No device latency is subtracted:
    ///  the output hands audio to the system mixer as soon as it takes it from the ring.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// audibleSecs(): number { return this.clock.audibleSecs(this.ringQueuedFrames(), this.spec?.rate ?? 0); }
    /// ```
    pub(crate) fn audible_secs(&self) -> f64 {
        let rate = match self.spec.as_ref() {
            Some(spec) => spec.rate,
            None => 0,
        };
        return self.clock.audible_secs(self.ring_queued_frames(), rate);
    }

    /// What:
    ///      `fn record_pushed(&mut self, samples_pushed: usize)`.
    ///  Count the frames just written into the ring.
    /// Why:
    ///       Pushed frames minus queued frames is what the output consumed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordPushed(samplesPushed: number): void { this.clock.recordPushed(framesOfSamples(samplesPushed, channels)); }
    /// ```
    pub(crate) fn record_pushed(
        &mut self,
        samples_pushed: usize,
    ) {
        let channels = match self.spec.as_ref() {
            Some(spec) => spec.channels,
            None => 0,
        };
        self.clock
            .record_pushed(frames_of_samples(samples_pushed, channels));
    }

    /// What:
    ///      `fn begin_track_end(&mut self)`.
    ///  The decoder reached the end of the track.
    ///  When the next track can follow in the same output stream,
    /// open it now and keep pushing its frames behind the old track's;
    ///  otherwise stop decoding and let the ring play out,
    /// and `tick_playback` starts the next track after the last frame was consumed.
    /// Why:
    ///       Starting the next track by rebuilding the output now discards up to one second of the old track's
    ///  unplayed tail,
    /// and the rebuilt stream starts silent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beginTrackEnd(): void { if (!this.stageNextTrack() && this.clock.beginDrain()) { this.output?.setDraining(true); } }
    /// ```
    pub(crate) fn begin_track_end(&mut self) {
        if self.stage_next_track() {
            return;
        }
        if self.clock.begin_drain() {
            if let Some(output) = self.keeper.output() {
                output.set_draining(true);
            }
            tracing::info!(
                queued_frames = self.ring_queued_frames(),
                "decoder reached the end of the track; playing out the ring"
            );
        }
    }

    /// What:
    ///      `fn stage_next_track(&mut self) -> bool`.
    ///  Open the track the queue will play next and,
    /// when it has the same sample rate and channel count as the current one,
    /// make it the decoder's source so its frames follow the current track's in the same ring.
    ///  Returns whether the next track was staged.
    ///  The queue itself does not move until the output consumes the last frame of the current track.
    /// Why:
    ///       Same-format neighbours (an album) then play with no gap and no rebuilt stream.
    ///  A different format needs a new stream,
    /// so it falls back to playing the ring out.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stageNextTrack(): boolean { ... }
    /// ```
    pub(crate) fn stage_next_track(&mut self) -> bool {
        // The one file that stands in for a list still being made has no next.
        if self.clock.has_boundary() || self.producer.is_none() || self.a_press_waits_for_its_list() {
            return false;
        }
        let Some(previous_spec) = self.spec else {
            return false;
        };
        let Some(index) = self.queue.peek_next(true) else {
            return false;
        };
        let Some(path) = self.queue.tracks().get(index).cloned() else {
            return false;
        };
        if !self.can_be_read(&path) {
            return false;
        }
        // The next track is read into the room the playing one leaves; usually it is there already.
        let held = self.read_ahead.keep_next(&path);
        held.wake_on_news(std::thread::current());
        let source = match crate::decode::open_heard(&path, held) {
            Ok(source) => source,
            Err(e) => {
                tracing::warn!(path = %path.display(), error = %e, "cannot open the next track early; playing out the ring");
                self.look_at_the_folder();
                return false;
            }
        };
        let spec = source.spec();
        if spec.rate != previous_spec.rate || spec.channels != previous_spec.channels {
            tracing::info!(
                path = %path.display(),
                previous_rate = previous_spec.rate,
                previous_channels = previous_spec.channels,
                rate = spec.rate,
                channels = spec.channels,
                "the next track has another format; playing out the ring before the output is rebuilt"
            );
            return false;
        }
        // What:     Keep the audible track's gain movement state before preparing the staged track.
        // Why:      A seek back to the audible track restores this state so its level keeps moving at 1 dB/s.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const previousGainChange = this.gainChange.clone();
        // ```
        let previous_gain_change = self.gain_change.clone();
        self.prepare_peak_for_path(&path, spec);
        self.source = Some(source);
        self.spec = Some(spec);
        self.clock.mark_boundary();
        tracing::info!(
            path = %path.display(),
            queued_frames = self.ring_queued_frames(),
            "the next track follows in the same stream"
        );
        self.staged = Some(StagedTrack {
            path,
            spec,
            previous_spec,
            previous_gain_change,
        });
        return true;
    }

    /// What:
    ///      `fn cross_track_boundary(&mut self) -> bool`.
    ///  The output consumed the last frame of the old track and the staged track is audible now:
    ///  move the queue onto it and announce it.
    ///  If the queue no longer names the staged file (the play mode,
    /// the page or the folder changed in the last second),
    /// reload whatever the queue points at instead.
    ///  Returns whether it did anything.
    /// Why:
    ///       The listener hears the new track now,
    /// so the title,
    /// the row and the seek bar change now,
    ///  not a second earlier when the decoder moved on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// crossTrackBoundary(): boolean { ... }
    /// ```
    pub(crate) fn cross_track_boundary(&mut self) -> bool {
        let Some(staged) = self.staged.take() else {
            self.clock.cross_boundary();
            return false;
        };
        let moved = self.queue.advance(true);
        if self.queue.current_path() != Some(&staged.path) {
            tracing::warn!(
                staged = %staged.path.display(),
                "the queue changed while the next track was staged; reloading the current track"
            );
            self.after_move(moved);
            return true;
        }
        tracing::info!(path = %staged.path.display(), "the next track is audible now");
        self.clock.cross_boundary();
        // The next track is now the playing one: it gets the whole room. `drop` discards the extra pointer.
        drop(self.read_ahead.play(&staged.path));
        self.emit_now_playing(&staged.path, staged.spec.duration_secs);
        self.note_loaded_track(&staged.path);
        // What:     Tell the actor which tracks can now start next after the hand-over moved the current track.
        // Why:      The table keeps the newly playing folder and page ahead of the rest of the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.tellStartableTracks();
        // ```
        self.tell_startable_tracks();
        return true;
    }

    /// What:
    ///      `pub(crate) fn install_audible_after_staging(&mut self, staged: StagedTrack, source: Box<dyn Source>)`.
    ///  Commit the staged return once the audible track's reopened decoder is ready and,
    ///  in a seek,
    ///  already positioned:
    ///  retire the staged track's pending measurement and restore the audible track's gain state,
    ///  rewound by the old track's unheard queued frames.
    ///  `staged` is consumed because its saved state is moved back;
    ///  `source` is the reopened audible decoder.
    /// Why:
    ///       Both a plain staged return and a failed-safe seek need the same commit,
    ///  and the rewind must happen before the seek clears the ring and pending chunk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// installAudibleAfterStaging(staged: StagedTrack, source: Source): void {
    ///   const unheard = this.stagedUnheardFrames();
    ///   this.peakGeneration += 1; this.retirePendingPeak();
    ///   this.pendingPeak = null; this.pendingStartDecision = null;
    ///   this.gainChange = staged.previousGainChange;
    ///   this.gainChange.rewindFrames(unheard);
    ///   this.source = source; this.spec = staged.previousSpec;
    /// }
    /// ```
    pub(crate) fn install_audible_after_staging(
        &mut self,
        staged: StagedTrack,
        source: Box<dyn Source>,
    ) {
        // What:     `let unheard_frames = self.staged_unheard_frames();` reads how many old-track
        //           frames still sit queued in the shared ring before the boundary.
        // Why:      Only those frames were decoded by the audible track and not heard,
        //           so only they are taken back from its gain change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unheardFrames = this.stagedUnheardFrames();
        // ```
        let unheard_frames = self.staged_unheard_frames();
        // What:     Retire the staged track's pending measurement and invalidate its generation.
        // Why:      Its worker belongs to the cancelled next track and must not change the audible track's gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.peakGeneration += 1; this.retirePendingPeak(); this.pendingPeak = null;
        // ```
        self.peak_generation = self.peak_generation.wrapping_add(1);
        self.retire_pending_peak();
        self.pending_peak = None;
        self.pending_start_decision = None;
        // What:     Restore the audible track's gain movement state that was saved when staging started.
        // Why:      The level continues from where it was toward its late target instead of jumping to the table gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainChange = staged.previousGainChange;
        // ```
        self.gain_change = staged.previous_gain_change;
        // What:     `self.gain_change.rewind_frames(unheard_frames);` moves the restored level back
        //           along its change to the last old-track frame heard.
        // Why:      The cloned state had advanced through the old track's decoded tail,
        //           which the return is about to discard with the ring.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainChange.rewindFrames(unheardFrames);
        // ```
        self.gain_change.rewind_frames(unheard_frames);
        self.source = Some(source);
        self.spec = Some(staged.previous_spec);
        self.find_the_audible_tracks_gain_again();
    }

    /// What:
    ///      `fn find_the_audible_tracks_gain_again(&mut self)` looks the audible track's gain up in the table,
    ///      or asks for it again when the table has none.
    /// Why:
    ///      Staging the next track retired the audible track's own measurement.
    ///      Its result may have come in meanwhile and reached only the rows and the table,
    ///      or it is still on its way,
    ///      and without this the track would play at the ceiling gain to its end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// findTheAudibleTracksGainAgain(): void {
    ///   const path = this.queue.currentPath(); if (!path) return;
    ///   const saved = this.peaks.gainOfPath(path);
    ///   if (saved === undefined) this.pendingPeak = prepareTrackGain(path, this.peaks, this.peakGeneration, worker);
    ///   else if (saved !== this.gainChange.targetGain()) this.gainChange.setMeasuredGain(saved);
    /// }
    /// ```
    fn find_the_audible_tracks_gain_again(&mut self) {
        let Some(path) = self.queue.current_path().cloned() else {
            return;
        };
        match self.known_gain(&path) {
            Some(gain) => {
                // What:     Compare the exact bits of both gains before handing over the saved one.
                // Why:      The same target given again would forget where the change began, and the next seek
                //           could then not go back along it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (gain !== this.gainChange.targetGain()) this.gainChange.setMeasuredGain(gain);
                // ```
                if gain.to_bits() != self.gain_change.target_gain().to_bits() {
                    self.gain_change.set_measured_gain(gain);
                }
            }
            None => {
                self.pending_peak = Some(crate::peak_swap::prepare_track_gain(
                    &path,
                    &self.peaks,
                    self.peak_generation,
                    std::thread::current(),
                    std::sync::Arc::clone(&self.music_folder_start.private_levels),
                    self.music_folder_start.measure_notify.clone(),
                ));
            }
        }
    }

    /// What:
    ///      `fn audible_spec(&self) -> Option<AudioSpec>`.
    ///  The format and length of the track the listener hears:
    ///  the previous track while a staged one waits behind it,
    /// else the loaded one.
    /// Why:
    ///       The seek bar's length must belong to the track on screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// audibleSpec(): AudioSpec | null { return this.staged?.previousSpec ?? this.spec; }
    /// ```
    pub(crate) fn audible_spec(&self) -> Option<AudioSpec> {
        return match self.staged.as_ref() {
            Some(staged) => Some(staged.previous_spec),
            None => self.spec,
        };
    }

    /// What:
    ///      `fn drain_hold(&self) -> Duration`.
    ///  How long after the ring ran empty the old stream must live on:
    ///  the time the output needs to play the audio it already took from the ring
    ///  (`FILL_FRAMES_FLOOR` frames at the track's rate),
    /// or zero without an output.
    /// Why:
    ///       Rebuilding the stream drops what it still holds;
    ///  waiting this long keeps the last milliseconds of the track audible.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drainHold(): number { return this.keeper.output() ? framesToSecs(FILL_FRAMES_FLOOR, rate) : 0; }
    /// ```
    pub(crate) fn drain_hold(&self) -> Duration {
        if self.keeper.output().is_none() {
            return Duration::ZERO;
        }
        let rate = match self.audible_spec() {
            Some(spec) => spec.rate,
            None => 0,
        };
        return Duration::from_secs_f64(frames_to_secs(
            crate::output::FILL_FRAMES_FLOOR as u64,
            rate,
        ));
    }

    /// What:
    ///      `pub(crate) fn idle_park_timeout(&self, fallback: Duration) -> Duration`.
    ///  How long the engine thread may sleep:
    /// `fallback`,
    /// or less while an end-of-track hold is running.
    ///  `pub(crate)` so `engine::run` can call it before parking.
    /// Why:
    ///       The output does not wake the engine once the ring is empty,
    ///  so without this the hold would stretch to the idle timeout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// idleParkTimeout(fallback: number): number { ... }
    /// ```
    pub(crate) fn idle_park_timeout(
        &self,
        fallback: Duration,
    ) -> Duration {
        return match self.clock.drain_wait(Instant::now(), self.drain_hold()) {
            Some(left) => left.max(Duration::from_millis(1)).min(fallback),
            None => fallback,
        };
    }

    /// What:
    ///      `pub(crate) fn tick_playback(&mut self) -> bool`.
    ///  Emit the audible position when due,
    /// announce a staged track once it is audible,
    ///  and start the next track once the last frame of an old one was consumed.
    ///  Returns whether it changed the loaded track (work was done).
    ///  `pub(crate)` so `engine::run` can call it each loop iteration.
    /// Why:
    ///       Position follows the speakers,
    /// not the decoder,
    ///  and nothing is pushed while the tail plays out,
    ///  so this cannot live in `pump_audio`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tickPlayback(): boolean { ... }
    /// ```
    pub(crate) fn tick_playback(&mut self) -> bool {
        self.fetch_next_ahead();
        // No selected track means the deck owns no position to report.
        if self.queue.current_path().is_none() {
            return false;
        }
        // Silent mode (no stream) has nothing audible to report.
        if self.producer.is_none() {
            return false;
        }
        let Some(spec) = self.audible_spec() else {
            return false;
        };
        let queued = self.ring_queued_frames();
        if let Some(secs) = self.clock.position_to_emit(queued, spec.rate) {
            self.emit(Update::Position(secs));
        }
        if self.clock.boundary_reached(queued) {
            return self.cross_track_boundary();
        }
        // A paused player keeps its ring, so a drain that is still in progress resumes with play.
        let hold = self.drain_hold();
        if !self.playing || !self.clock.drain_finished(queued, Instant::now(), hold) {
            return false;
        }
        tracing::info!("the last frame of the track was consumed; starting the next track");
        self.clock.finish_drain();
        self.on_track_end();
        return true;
    }
}
