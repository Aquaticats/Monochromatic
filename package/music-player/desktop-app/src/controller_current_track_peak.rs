//! The controller's side of the current track's true-peak measurement:
//! starting the worker on a table miss,
//! applying a result that belongs to the track that plays,
//! and polling its channel.

/// Imports the borrowed path type that names the starting track.
use std::path::Path;

/// Imports the thread handle that wakes the controller when a measurement ends.
use std::thread;

/// Imports shared ownership for the field that says where levels belong.
use std::sync::Arc;

/// Imports the audio format that starts at the measured or fallback gain.
use crate::decode::AudioSpec;

/// Imports the controller whose state these methods change.
use crate::controller::Controller;

/// What:
///     `PeakGainResult`,
///     `PendingPeakStatus`,
///     `fallback_track_gain` and `prepare_track_gain_from` are the peak-swap
///     result,
///     its poll states,
///     its unknown-level gain and its worker starter.
/// Why:
///     The start and poll methods use the four names together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PeakGainResult, PendingPeakStatus, fallbackTrackGain, prepareTrackGainFrom } from "./peak_swap";
/// ```
use crate::peak_swap::{
    PeakGainResult,
    PendingPeakStatus,
    fallback_track_gain,
    prepare_track_gain_from,
};

/// The current-track peak swap methods of `Controller`.
impl Controller {
    /// What:
    ///      `pub(crate) fn prepare_peak_for_path(&mut self, path: &Path, spec: AudioSpec)`.
    ///  Start the loaded track's gain from the cache's in-memory table on this thread.
    /// Why:
    ///       A start must never wait for the cache actor;
    ///  a table hit starts at its saved gain and asks nothing more,
    ///  while a miss starts at the unknown-level start gain and starts the measuring worker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preparePeakForPath(path: string, spec: AudioSpec): void { ... }
    /// ```
    pub(crate) fn prepare_peak_for_path(
        &mut self,
        path: &Path,
        spec: AudioSpec,
    ) {
        self.peak_generation = self.peak_generation.wrapping_add(1);
        let generation = self.peak_generation;
        self.peak_measurements.begin(generation);
        self.retire_pending_peak();
        self.pending_start_decision = None;
        // What:     Read the saved gain from the lock-free table on the controller's own thread.
        // Why:      A start reads memory instead of sending a cache request that could wait behind a busy actor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const savedGain = this.peaks.gainOfPath(path);
        // ```
        let saved_gain: Option<f32> = self.known_gain(path);
        match saved_gain {
            Some(gain) => {
                // What:     Start the track at the saved gain with no later change.
                // Why:      A start that found its gain asks nothing more, so its level stays where it is.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.gainChange.startTrack(spec.rate, spec.channels, gain); this.pendingPeak = null;
                // ```
                self.audio.start_track(spec.rate, spec.channels, gain);
                self.pending_peak = None;
                // What:     Ask the actor for the cached decision by message without waiting.
                // Why:      The table holds only the gain, so the deck line still needs the cached peak.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.requestStartDecision(path, generation);
                // ```
                self.request_start_decision(path, generation);
            }
            None => {
                // What:     Start at the unknown-level start gain and spawn the measuring worker for the miss.
                // Why:      The track plays at once at -3 dB, and the worker asks the cache before measuring.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.gainChange.startTrack(spec.rate, spec.channels, fallbackTrackGain());
                // this.pendingPeak = prepareTrackGain(path, this.peaks, generation, Worker.current);
                // ```
                self.audio
                    .start_track(spec.rate, spec.channels, fallback_track_gain());
                if self.music_folder_start.library.is_some()
                    && self.music_folder_start.folder_writable.is_none()
                {
                    self.music_folder_start.deferred_peak_path = Some(path.to_path_buf());
                    self.tell_startable_tracks();
                    return;
                }
                let fingerprint = self.fingerprint_of_held_or_file(path);
                let pending = prepare_track_gain_from(
                    path,
                    &self.peaks,
                    generation,
                    thread::current(),
                    Arc::clone(&self.music_folder_start.private_levels),
                    self.music_folder_start.measure_notify.clone(),
                    fingerprint,
                    &self.peak_measurements,
                );
                self.pending_peak = Some(pending);
            }
        }
        // What:     Tell the actor which tracks can start next after this start changed the current track.
        // Why:      The table keeps and fills those tracks before the rest of the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.tellStartableTracks();
        // ```
        self.tell_startable_tracks();
    }

    /// What:
    ///      `fn apply_peak_result(&mut self, result: PeakGainResult) -> bool`.
    ///           Apply a measured gain only when its generation matches the current track.
    /// Why:
    ///       Old measurement workers may finish after the user changes tracks;
    ///  their cache writes are useful,
    ///  but their playback result is stale.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyPeakResult(result: PeakGainResult): boolean { ... }
    /// ```
    fn apply_peak_result(
        &mut self,
        result: PeakGainResult,
    ) -> bool {
        // What:     `if result.generation != self.peak_generation { return false; }`.
        //           Compare worker generation to the current track generation.
        // Why:      Ignore stale results without disturbing the current fallback or gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (result.generation !== this.peakGeneration) return false;
        // ```
        if result.generation != self.peak_generation {
            return false;
        }
        // What:     `self.audio.set_measured_gain(result.gain);`. Hand over the late measured gain.
        // Why:      The level moves to it by at most 1 dB per second, or takes it at once while no sound of the
        //           track has been made, as with a restored track that waits paused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainChange.setMeasuredGain(result.gain);
        // ```
        self.audio.set_measured_gain(result.gain);
        // What:     `true`. Tail expression returns success.
        // Why:      Let callers know a live current-track result was applied.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }

    /// What:
    ///      `fn handle_peak_status(&mut self, status: PendingPeakStatus) -> bool`.
    ///           Convert a pending measurement status into controller state updates.
    /// Why:
    ///       Polling applies one ready/pending/closed handling for every status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handlePeakStatus(status: PendingPeakStatus): boolean { ... }
    /// ```
    fn handle_peak_status(
        &mut self,
        status: PendingPeakStatus,
    ) -> bool {
        // What:     `match status { ... }`. Branch on ready, still pending, or closed.
        // Why:      Each state affects `pending_peak` differently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (status.kind) { /* ready, pending, closed */ }
        // ```
        match status {
            // What:     `PendingPeakStatus::Ready(result) => { ... }`. A worker result
            //           is available.
            // Why:      Consume the pending handle and maybe apply the gain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.pendingPeak = null;
            // return this.applyPeakResult(result);
            // ```
            PendingPeakStatus::Ready(result) => {
                self.pending_peak = None;
                self.publish_decision_measure(&result.path, &result.decision);
                return self.apply_peak_result(result);
            }
            // What:     `PendingPeakStatus::Pending => false`. No result yet.
            // Why:      Keep the pending handle and fallback gain unchanged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            PendingPeakStatus::Pending => return false,
            // What:     `PendingPeakStatus::Closed => { ... }`. Worker ended without
            //           a result.
            // Why:      Stop polling, and retain the fallback gain already in place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.pendingPeak = null;
            // return false;
            // ```
            PendingPeakStatus::Closed => {
                self.pending_peak = None;
                return false;
            }
        }
    }

    /// What:
    ///      `pub(crate) fn poll_pending_peak(&mut self) -> bool`.
    ///  Poll the current-track measurement once without blocking.
    /// Why:
    ///       The engine loop calls this before pumping audio so a newly landed
    ///           measurement affects the next decoded chunk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollPendingPeak(): boolean { ... }
    /// ```
    pub(crate) fn poll_pending_peak(&mut self) -> bool {
        self.collect_previous_peaks();
        let published_start_decision = self.poll_start_decision();
        // What:     `let status = match self.pending_peak.as_ref() { ... }`. Borrow the
        //           optional pending handle and poll it, or return if none exists.
        // Why:      Avoid moving the receiver unless a ready or closed status tells us to
        //           clear it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = this.pendingPeak?.tryResult(); if (!status) return false;
        // ```
        let status = match self.pending_peak.as_ref() {
            // What:     `Some(pending) => pending.try_result()`. Poll the receiver.
            // Why:      Check whether the worker has sent a gain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // status = pending.tryResult();
            // ```
            Some(pending) => pending.try_result(),
            // What:     `None => return false`. No in-flight current-track measurement.
            // Why:      Nothing to apply.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            None => return published_start_decision,
        };
        // What:     `self.handle_peak_status(status)`. Apply common status handling.
        //           Tail expression returns whether a current gain was applied.
        // Why:      Keeps the status handling in one place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.handlePeakStatus(status);
        // ```
        return self.handle_peak_status(status) || published_start_decision;
    }
}
