//! What the keeper does with the answer of an attempt to open an output:
//! it takes the opened output,
//! or notes why none opened and when to try again.
//!
//! A file of its own because the keeper's file is at its length limit.

/// Points of time.
use std::time::Instant;

/// The keeper whose attempt answered,
/// the ring it feeds,
/// and how the next attempt starts.
use super::{
    OutputKeeper,
    Ring,
    attempt::same_ring,
    attempt_on_a_thread,
};
/// The output as the player sees it.
use crate::output::SoundOutput;
/// What a keeper call tells the player.
use crate::output_notice::OutputNotice;

/// The keeper's answers to an attempt's end.
impl OutputKeeper {
    /// An attempt succeeded.
    pub(super) fn take_opened_output(
        &mut self,
        output: Box<dyn SoundOutput>,
        opened_around: Option<&Ring>,
        playing: bool,
        draining: bool,
    ) -> Vec<OutputNotice> {
        if !same_ring(opened_around, self.ring.as_ref()) {
            // A load or a seek replaced the ring while the output was opening: move it over, off this thread.
            if let Some((open, worker)) = self.open.as_ref() {
                self.attempt = Some(attempt_on_a_thread(
                    open,
                    worker,
                    Some(output),
                    self.ring.clone(),
                ));
            }
            return Vec::new();
        }
        output.set_playing(playing);
        output.set_draining(draining);
        self.output = Some(output);
        return Vec::new();
    }

    /// An attempt was refused.
    pub(super) fn note_refused(
        &mut self,
        cause: String,
        now: Instant,
        playing: bool,
    ) -> Vec<OutputNotice> {
        tracing::warn!(cause = %cause, "the sound output did not open");
        self.cause = cause;
        let Some(recovery) = self.recovery.as_mut() else {
            return Vec::new();
        };
        if playing {
            recovery.refused(now);
        } else {
            recovery.refused_while_paused(now);
        }
        // A player that never had an output says so at once, as it always has.
        if self.starting {
            self.starting = false;
            recovery.mark_told();
            return vec![OutputNotice::Told {
                asked: false,
                reason: self.cause.clone(),
            }];
        }
        return Vec::new();
    }
}
