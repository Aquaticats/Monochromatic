//! Controller side of keeping a sound output:
//! the ring the player builds,
//! the notices the keeper returns,
//! and what the window is told.
//! The keeper itself is `OutputKeeper` in the sound engine crate
//! (`package/sound-engine/core-rust/src/output_keeper.rs`).

/// The handle that wakes the controller's thread.
use std::thread::Thread;
/// Points in time.
use std::time::Instant;

/// What the window is told.
use crate::command::Update;
/// The controller these methods extend.
use crate::controller::Controller;
/// The format of the loaded track.
use crate::decode::AudioSpec;
/// What the keeper tells the player,
/// how it opens an output,
/// and how a paused player retries.
use monochromatic_sound_engine::{
    OpenSoundOutput,
    OutputNotice,
    PausedOutput,
};

/// Keeping the output:
/// the Player's side.
impl Controller {
    /// Look for the first output of this run;
    /// `worker` is the thread to wake.
    pub(crate) fn find_sound_output(
        &mut self,
        open: OpenSoundOutput,
        worker: Thread,
        now: Instant,
    ) {
        self.keeper.start_finding(open, worker, now);
        // A track loaded before this point has no ring yet.
        if let Some(spec) = self.audio.spec()
            && !self.keeper.has_ring()
        {
            let unheard_frames = self.unheard_frames_for_current_track();
            self.new_ring(spec);
            self.audio.rewind_frames(unheard_frames);
        }
        self.tend_sound_output(now);
    }

    /// Replace the ring,
    /// discarding what it held,
    /// and remember its read end's home.
    fn new_ring(
        &mut self,
        spec: AudioSpec,
    ) {
        // What:     `spec.rate as usize * spec.channels as usize` is one second of interleaved samples.
        //           `as usize` widens the counts for the ring's capacity.
        // Why:      The desktop player sizes its ring to one second of the track's format.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const capacitySamples = spec.rate * spec.channels;
        // ```
        let capacity_samples: usize = spec.rate as usize * spec.channels as usize;
        // What:     `self.audio.new_ring(capacity_samples)` builds the ring and returns its read end's home.
        // Why:      One helper serves a normal load, a seek and an output attached after a load.
        let home = self.audio.new_ring(capacity_samples);
        self.keeper.replace_ring(home, spec.rate, spec.channels);
    }

    /// A new ring for a load or a seek,
    /// and the open output moved onto it.
    pub(crate) fn configure_output(
        &mut self,
        spec: AudioSpec,
    ) {
        if !self.keeper.has_output_or_opener() {
            return;
        }
        self.new_ring(spec);
        let notices = self
            .keeper
            .open_on_current_ring(Instant::now(), self.audio.is_playing());
        self.apply_output_notices(notices);
    }

    /// A play,
    /// a seek or a load asks for the output at once.
    pub(crate) fn ask_for_sound_output(
        &mut self,
        now: Instant,
    ) {
        let notices = self
            .keeper
            .ask_for_sound_output(now, self.audio.is_playing());
        self.apply_output_notices(notices);
    }

    /// One turn of the engine's loop:
    /// notice a loss,
    /// take an attempt's answer,
    /// tell what is due,
    /// and start the attempt that is due.
    pub(crate) fn tend_sound_output(
        &mut self,
        now: Instant,
    ) {
        let notices = self.keeper.tend_output(
            now,
            self.audio.is_playing(),
            self.clock.is_draining(),
            PausedOutput::KeepTrying,
        );
        self.apply_output_notices(notices);
        // A paused output stops being called once its last sound has left it.
        if let Some(output) = self.keeper.output() {
            output.rest_when_quiet();
        }
    }

    /// Do and tell what the keeper asked for after one call,
    /// in the order the keeper returned.
    fn apply_output_notices(
        &mut self,
        notices: Vec<OutputNotice>,
    ) {
        for notice in notices {
            match notice {
                OutputNotice::PauseForPulledOut => self.set_playing(false),
                OutputNotice::Lost => self.emit(Update::AudioOutputLost),
                OutputNotice::Back => {
                    self.no_sound_output = false;
                    self.emit(Update::AudioOutputBack);
                }
                OutputNotice::Told {
                    asked,
                    reason,
                } => {
                    if asked {
                        self.no_sound_output = true;
                        self.emit(Update::PlayUnheard);
                    } else {
                        self.report_no_sound_output(reason);
                    }
                }
                OutputNotice::RingProducerGone => self.audio.drop_producer(),
            }
        }
    }
}

/// An output played by the test,
/// for each way an output goes away.
#[cfg(test)]
#[path = "controller_lost_output_tests.rs"]
mod tests;
