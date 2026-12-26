//! Keeping a sound output:
//! noticing that it was lost,
//! opening it again on a helper thread,
//! and telling the player what to do.
//! The waits and when a person is told are the package `sound-output-recovery`.
//!
//! The ring's read end outlives an output,
//! so the next one goes on with the next sample:
//! nothing is decoded again,
//! and the position,
//! which is counted from what the ring still holds,
//! stays true.

/// What:
///     `mpsc` carries an attempt's answer back.
/// Why:
///     An attempt runs on a thread of its own,
///     because opening an output may take long or hang.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a Promise from a worker
/// ```
use std::sync::mpsc;
/// The handle that wakes the controller's thread.
use std::thread::Thread;
/// Points and lengths of time.
use std::time::{
    Duration,
    Instant,
};

/// The rules shared with the Android player.
use sound_output_recovery::{
    Recovery,
    SETTLE_AFTER_LOSS,
};
/// Where the ring's read end is when no output holds it.
use sound_output_recovery::RingHome;

/// The output as the player sees it,
/// and how one is opened.
use crate::output::{
    Flow,
    OpenSoundOutput,
    SoundOutput,
};
/// What a keeper call tells the player,
/// and how a paused player retries.
use crate::output_notice::{
    OutputNotice,
    PausedOutput,
};

/// One attempt to open an output,
/// on a thread of its own.
#[path = "output_attempt.rs"]
mod attempt;

/// What an attempt is handed and answers with.
use attempt::{
    Ring,
    attempt_on_a_thread,
    same_ring,
};

/// What the player keeps to open an output again.
pub struct OutputKeeper {
    /// The output the player uses now,
    /// when one is open.
    output: Option<Box<dyn SoundOutput>>,
    /// Opens an output and wakes the player's thread;
    /// `None` where nothing can be opened (tests).
    open: Option<(OpenSoundOutput, Thread)>,
    /// The ring the producer feeds.
    ring: Option<Ring>,
    /// The stretch without an output,
    /// when there is one.
    recovery: Option<Recovery>,
    /// The attempt that is running.
    attempt: Option<mpsc::Receiver<attempt::Answer>>,
    /// Why the last attempt was refused,
    /// for the log and the telling.
    cause: String,
    /// The player has had no output since it started;
    /// the first refusal is told at once.
    starting: bool,
}

/// Starting and reading one keeper.
impl OutputKeeper {
    /// What:
    ///     `fn new(output) -> OutputKeeper` builds a keeper around an output or none.
    /// Why:
    ///     The player may start with an output it was handed,
    ///     or with none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(output: SoundOutput | null): OutputKeeper {
    ///   return { output, open: null, ring: null, recovery: null, attempt: null, cause: "", starting: false };
    /// }
    /// ```
    pub fn new(output: Option<Box<dyn SoundOutput>>) -> OutputKeeper {
        return OutputKeeper {
            output,
            open: None,
            ring: None,
            recovery: None,
            attempt: None,
            cause: String::new(),
            starting: false,
        };
    }

    /// The output open now,
    /// for the player's own calls.
    pub fn output(&self) -> Option<&dyn SoundOutput> {
        return self.output.as_deref();
    }

    /// Whether an attempt is running.
    pub fn is_opening(&self) -> bool {
        return self.attempt.is_some();
    }

    /// The producer is gone,
    /// so an output opened later gets no ring.
    pub fn forget_ring(&mut self) {
        self.ring = None;
    }

    /// Whether the keeper holds a ring for a later output.
    pub fn has_ring(&self) -> bool {
        return self.ring.is_some();
    }

    /// Store a new ring from its read end's home and the loaded format.
    pub fn replace_ring(
        &mut self,
        home: RingHome,
        rate: u32,
        channels: u16,
    ) {
        self.ring = Some(Ring::new(home, rate, channels));
    }

    /// Whether an output is open or could be opened.
    pub fn has_output_or_opener(&self) -> bool {
        return self.output.is_some() || self.open.is_some();
    }
}

/// Keeping the output.
impl OutputKeeper {
    /// Look for the first output of this run;
    /// `worker` is the thread to wake.
    /// The player then makes its ring if it has a loaded track,
    /// and calls `tend_output`.
    pub fn start_finding(
        &mut self,
        open: OpenSoundOutput,
        worker: Thread,
        now: Instant,
    ) {
        self.open = Some((open, worker));
        self.starting = true;
        self.recovery = Some(Recovery::starting_at(now, Duration::ZERO));
    }

    /// Move the open output onto the ring the player just stored.
    /// The player has already replaced the ring and its producer.
    pub fn open_on_current_ring(
        &mut self,
        now: Instant,
        playing: bool,
    ) -> Vec<OutputNotice> {
        let Some(ring) = self.ring.clone() else {
            return Vec::new();
        };
        let open_error = match self.output.as_mut() {
            Some(output) => output.open(&ring.home, ring.rate, ring.channels, ring.rate as usize).err(),
            None => None,
        };
        if let Some(error) = open_error {
            tracing::warn!(error = %error, "audio reconfigure failed");
            return self.lose_sound_output(now, false, playing);
        }
        return Vec::new();
    }

    /// Close an output that takes no more samples and start a stretch without one.
    fn lose_sound_output(
        &mut self,
        now: Instant,
        pulled_out: bool,
        playing: bool,
    ) -> Vec<OutputNotice> {
        if self.open.is_none() {
            self.output = None;
            return vec![OutputNotice::RingProducerGone];
        }
        if let Some(output) = self.output.take() {
            // Closing a dead device can hang too.
            let closer = std::thread::Builder::new().name("close-sound-output".to_string());
            if let Err(error) = closer.spawn(move || drop(output)) {
                tracing::warn!(error = %error, "no thread to close the sound output on");
            }
        }
        // A stretch still running (the stream was waiting, or was opened and never took a sample) goes on,
        // so an output that is opened and lost over and over is still told about after it stayed away.
        if self.recovery.is_some() {
            return self.note_refused("the sound output was lost before it took a sample".to_string(), now, playing);
        }
        tracing::warn!("the sound output was lost");
        self.recovery = Some(Recovery::starting_at(now, SETTLE_AFTER_LOSS));
        if !pulled_out {
            return vec![OutputNotice::Lost];
        }
        return Vec::new();
    }

    /// The stream is open and takes nothing:
    /// no output for the line and the telling,
    /// and nothing to open.
    fn wait_for_the_stream(
        &mut self,
        now: Instant,
    ) -> Vec<OutputNotice> {
        tracing::warn!("the sound output stopped with nowhere to play to");
        self.cause = "the sound server has nowhere to play to".to_string();
        self.recovery = Some(Recovery::starting_at(now, Duration::ZERO));
        return vec![OutputNotice::Lost];
    }

    /// Whether an open stream waits,
    /// while the track is to play,
    /// and no stretch says so yet.
    fn stream_began_to_wait(
        &self,
        playing: bool,
    ) -> bool {
        let Some(output) = self.output.as_ref() else {
            return false;
        };
        return playing && self.recovery.is_none() && output.flow() == Flow::Waiting;
    }

    /// A play,
    /// a seek or a load asks for the output at once.
    pub fn ask_for_sound_output(
        &mut self,
        now: Instant,
        playing: bool,
    ) -> Vec<OutputNotice> {
        let mut notices = Vec::new();
        // A press on a waiting stream starts the stretch itself, so its failure is answered in the window.
        if self.stream_began_to_wait(playing) {
            notices.extend(self.wait_for_the_stream(now));
        }
        if let Some(recovery) = self.recovery.as_mut() {
            recovery.ask_again(now);
        }
        return notices;
    }

    /// One turn of the engine's loop:
    /// notice a loss,
    /// take an attempt's answer,
    /// tell what is due,
    /// and start the attempt that is due.
    pub fn tend_output(
        &mut self,
        now: Instant,
        playing: bool,
        draining: bool,
        paused_output: PausedOutput,
    ) -> Vec<OutputNotice> {
        let mut notices = Vec::new();
        // Read first: a backend notes why before it says the output is lost, so the question below sees it.
        let lost = match self.output.as_ref() {
            Some(output) => output.is_lost(),
            None => false,
        };
        let pulled_out = match self.output.as_mut() {
            Some(output) => output.take_pulled_out(),
            None => false,
        };
        let mut player_playing = playing;
        if pulled_out && player_playing {
            tracing::info!("paused: the sound output was pulled out");
            notices.push(OutputNotice::PauseForPulledOut);
            player_playing = false;
        }
        if lost {
            notices.extend(self.lose_sound_output(now, pulled_out, player_playing));
        }
        if let Some(attempt) = self.attempt.as_ref() {
            match attempt.try_recv() {
                Err(mpsc::TryRecvError::Empty) => {}
                Ok((Ok(output), ring)) => {
                    self.attempt = None;
                    notices.extend(self.take_opened_output(output, ring.as_ref(), player_playing, draining));
                }
                Ok((Err(cause), _)) => {
                    self.attempt = None;
                    notices.extend(self.note_refused(cause, now, player_playing));
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.attempt = None;
                    notices.extend(self.note_refused("opening the sound output stopped without an answer".to_string(), now, player_playing));
                }
            }
        }
        // An opened output ends the stretch only when its stream takes samples.
        let flows = match self.output.as_ref() {
            Some(output) => output.flow() == Flow::Flowing,
            None => false,
        };
        if flows && self.recovery.is_some() {
            self.recovery = None;
            self.starting = false;
            tracing::info!("the sound output is open");
            notices.push(OutputNotice::Back);
        }
        if self.stream_began_to_wait(player_playing) {
            notices.extend(self.wait_for_the_stream(now));
        }
        let Some(recovery) = self.recovery.as_ref() else {
            return notices;
        };
        let due = match paused_output {
            PausedOutput::KeepTrying => recovery.is_due(now),
            PausedOutput::TryOnce => {
                if player_playing {
                    recovery.is_due(now)
                } else {
                    recovery.refusals() == 0
                }
            }
        };
        if player_playing
            && let Some(recovery_to_tell) = self.recovery.as_mut()
            && let Some(asked) = recovery_to_tell.take_due_telling(now)
        {
            notices.push(OutputNotice::Told {
                asked,
                reason: self.cause.clone(),
            });
            return notices;
        }
        if self.output.is_none()
            && self.attempt.is_none()
            && due
            && let Some((open, worker)) = self.open.as_ref()
        {
            // The lost output gives the read end back only when it is closed, which can take long.
            // An attempt before that is refused for the player's own doing and would double the wait,
            // so none is made: the first turn after the ring is home opens.
            if self.ring.as_ref().is_some_and(Ring::is_lent) {
                self.cause = "the lost sound output has not closed yet".to_string();
                return notices;
            }
            self.attempt = Some(attempt_on_a_thread(open, worker, None, self.ring.clone()));
        }
        return notices;
    }

    /// An attempt succeeded.
    fn take_opened_output(
        &mut self,
        output: Box<dyn SoundOutput>,
        opened_around: Option<&Ring>,
        playing: bool,
        draining: bool,
    ) -> Vec<OutputNotice> {
        if !same_ring(opened_around, self.ring.as_ref()) {
            // A load or a seek replaced the ring while the output was opening: move it over, off this thread.
            if let Some((open, worker)) = self.open.as_ref() {
                self.attempt =
                    Some(attempt_on_a_thread(open, worker, Some(output), self.ring.clone()));
            }
            return Vec::new();
        }
        output.set_playing(playing);
        output.set_draining(draining);
        self.output = Some(output);
        return Vec::new();
    }

    /// An attempt was refused.
    fn note_refused(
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
