//! Keeping a sound output:
//! noticing that it was lost,
//! opening it again on a helper thread,
//! and saying so.
//! The waits and when a person is told are the package `sound-output-recovery`,
//! the same rules as the Android player's.
//!
//! The ring's read end outlives an output,
//! so the next one goes on with the next sample:
//! nothing is decoded again,
//! and the position,
//! which is counted from what the ring still holds,
//! stays true.
//! Unlike the Android player,
//! a paused desktop player keeps trying,
//! so a player started without an output finds one without a press.

/// What:
///     `Arc` and `Mutex` share the read end's home;
///     `mpsc` carries an attempt's answer back.
/// Why:
///     An attempt runs on a thread of its own,
///     because opening an output may take long or hang.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a Promise from a worker
/// ```
use std::sync::{
    Arc,
    Mutex,
    mpsc,
};
/// The handle that wakes the controller's thread.
use std::thread::Thread;
/// Points and lengths of time.
use std::time::{
    Duration,
    Instant,
};

/// The two ends of the sample ring are made by splitting it.
use ringbuf::traits::Split;
/// The sample ring kept on the heap.
use ringbuf::HeapRb;
/// The rules shared with the Android player.
use sound_output_recovery::{
    Recovery,
    RingHome,
    SETTLE_AFTER_LOSS,
};

/// What the window is told.
use crate::command::Update;
/// The controller these methods extend.
use crate::controller::Controller;
/// The format of the loaded track.
use crate::decode::AudioSpec;
/// The output as the controller sees it.
use crate::sound_output::{
    Flow,
    OpenSoundOutput,
    SoundOutput,
};

/// The ring the producer feeds,
/// as the output needs to know it.
#[derive(Clone)]
struct Ring {
    /// Where the read end is when no output holds it.
    home: RingHome,
    /// Frames each second.
    rate: u32,
    /// Samples each frame.
    channels: u16,
}

/// One attempt's answer:
/// the output,
/// or why there is none,
/// and the ring it was opened around.
type Answer = (Result<Box<dyn SoundOutput>, String>, Option<Ring>);

/// What the controller keeps to open an output again.
#[derive(Default)]
pub(crate) struct OutputKeeper {
    /// Opens an output and wakes the controller's thread;
    /// `None` where nothing can be opened (tests).
    open: Option<(OpenSoundOutput, Thread)>,
    /// The ring the producer feeds.
    ring: Option<Ring>,
    /// The stretch without an output,
    /// when there is one.
    recovery: Option<Recovery>,
    /// The attempt that is running.
    attempt: Option<mpsc::Receiver<Answer>>,
    /// Why the last attempt was refused,
    /// for the log.
    cause: String,
    /// The player has had no output since it started;
    /// the first refusal is told at once.
    starting: bool,
}

/// What the controller asks of the keeper itself.
impl OutputKeeper {
    /// Whether an attempt is running.
    #[cfg(test)]
    pub(crate) fn is_opening(&self) -> bool {
        return self.attempt.is_some();
    }

    /// The producer is gone,
    /// so an output opened later gets no ring.
    pub(crate) fn forget_ring(&mut self) {
        self.ring = None;
    }
}

/// Builds the output's stream around the ring,
/// when there is one.
fn opened_around(
    mut output: Box<dyn SoundOutput>,
    ring: Option<&Ring>,
) -> Result<Box<dyn SoundOutput>, String> {
    if let Some(held) = ring
        && let Err(error) = output.open(&held.home, held.rate, held.channels, held.rate as usize)
    {
        return Err(error.to_string());
    }
    return Ok(output);
}

/// Opens (or takes over) an output and builds its stream around the ring,
/// on a thread of its own.
fn attempt_on_a_thread(
    open: &OpenSoundOutput,
    worker: &Thread,
    held: Option<Box<dyn SoundOutput>>,
    ring: Option<Ring>,
) -> mpsc::Receiver<Answer> {
    let (answer, answered) = mpsc::channel::<Answer>();
    let opener = Arc::clone(open);
    let to_wake = worker.clone();
    let spawned = std::thread::Builder::new().name("open-sound-output".to_string()).spawn(move || {
        let found = match held {
            Some(output) => Ok(output),
            None => opener(to_wake.clone()),
        };
        let outcome = match found {
            Ok(output) => opened_around(output, ring.as_ref()),
            Err(error) => Err(error.to_string()),
        };
        // A dropped receiver means the controller is gone: the output closes here.
        if answer.send((outcome, ring)).is_err() {
            tracing::debug!("the player quit while a sound output was opening");
        }
        to_wake.unpark();
    });
    if let Err(error) = spawned {
        tracing::warn!(error = %error, "no thread to open the sound output on");
    }
    return answered;
}

/// Whether two looks at the ring saw the same one.
fn same_ring(
    one: Option<&Ring>,
    other: Option<&Ring>,
) -> bool {
    return match (one, other) {
        (Some(first), Some(second)) => Arc::ptr_eq(&first.home, &second.home),
        (None, None) => true,
        _ => false,
    };
}

/// Keeping the output.
impl Controller {
    /// Look for the first output of this run;
    /// `worker` is the thread to wake.
    pub(crate) fn find_sound_output(
        &mut self,
        open: OpenSoundOutput,
        worker: Thread,
        now: Instant,
    ) {
        self.keeper.open = Some((open, worker));
        self.keeper.starting = true;
        self.keeper.recovery = Some(Recovery::starting_at(now, Duration::ZERO));
        // A track loaded before this point has no ring yet.
        if let Some(spec) = self.spec
            && self.keeper.ring.is_none()
        {
            let unheard_frames = self.unheard_frames_for_current_track();
            self.new_ring(spec);
            self.gain_change.rewind_frames(unheard_frames);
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
        let capacity_samples = spec.rate as usize * spec.channels as usize;
        let (producer, consumer) = HeapRb::<f32>::new(capacity_samples).split();
        self.producer = Some(producer);
        self.keeper.ring = Some(Ring {
            home: Arc::new(Mutex::new(Some(consumer))),
            rate: spec.rate,
            channels: spec.channels,
        });
    }

    /// A new ring for a load or a seek,
    /// and the open output moved onto it.
    pub(crate) fn configure_output(
        &mut self,
        spec: AudioSpec,
    ) {
        if self.output.is_none() && self.keeper.open.is_none() {
            return;
        }
        self.new_ring(spec);
        let Some(ring) = self.keeper.ring.clone() else {
            return;
        };
        let Some(output) = self.output.as_mut() else {
            return;
        };
        if let Err(error) = output.open(&ring.home, ring.rate, ring.channels, ring.rate as usize) {
            tracing::warn!(error = %error, "audio reconfigure failed");
            self.lose_sound_output(Instant::now());
        }
    }

    /// Close an output that takes no more samples and start a stretch without one.
    fn lose_sound_output(
        &mut self,
        now: Instant,
    ) {
        if self.keeper.open.is_none() {
            self.output = None;
            self.producer = None;
            return;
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
        if self.keeper.recovery.is_some() {
            self.note_refused("the sound output was lost before it took a sample".to_string(), now);
            return;
        }
        tracing::warn!("the sound output was lost");
        self.keeper.recovery = Some(Recovery::starting_at(now, SETTLE_AFTER_LOSS));
        self.emit(Update::AudioOutputLost);
    }

    /// The stream is open and takes nothing:
    /// no output for the line and the telling,
    /// and nothing to open.
    fn wait_for_the_stream(
        &mut self,
        now: Instant,
    ) {
        tracing::warn!("the sound output stopped with nowhere to play to");
        self.keeper.cause = "the sound server has nowhere to play to".to_string();
        self.keeper.recovery = Some(Recovery::starting_at(now, Duration::ZERO));
        self.emit(Update::AudioOutputLost);
    }

    /// Whether an open stream waits,
    /// while the track is to play,
    /// and no stretch says so yet.
    fn stream_began_to_wait(&self) -> bool {
        let Some(output) = self.output.as_ref() else {
            return false;
        };
        return self.playing && self.keeper.recovery.is_none() && output.flow() == Flow::Waiting;
    }

    /// A play,
    /// a seek or a load asks for the output at once.
    pub(crate) fn ask_for_sound_output(
        &mut self,
        now: Instant,
    ) {
        // A press on a waiting stream starts the stretch itself, so its failure is answered in the window.
        if self.stream_began_to_wait() {
            self.wait_for_the_stream(now);
        }
        if let Some(recovery) = self.keeper.recovery.as_mut() {
            recovery.ask_again(now);
        }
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
        let lost = match self.output.as_ref() {
            Some(output) => output.is_lost(),
            None => false,
        };
        if lost {
            self.lose_sound_output(now);
        }
        if let Some(attempt) = self.keeper.attempt.as_ref() {
            match attempt.try_recv() {
                Err(mpsc::TryRecvError::Empty) => {}
                Ok((Ok(output), ring)) => {
                    self.keeper.attempt = None;
                    self.take_opened_output(output, ring.as_ref());
                }
                Ok((Err(cause), _)) => {
                    self.keeper.attempt = None;
                    self.note_refused(cause, now);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.keeper.attempt = None;
                    self.note_refused("opening the sound output stopped without an answer".to_string(), now);
                }
            }
        }
        // An opened output ends the stretch only when its stream takes samples.
        let flows = match self.output.as_ref() {
            Some(output) => output.flow() == Flow::Flowing,
            None => false,
        };
        if flows && self.keeper.recovery.is_some() {
            self.keeper.recovery = None;
            self.keeper.starting = false;
            self.no_sound_output = false;
            tracing::info!("the sound output is open");
            self.emit(Update::AudioOutputBack);
        }
        if self.stream_began_to_wait() {
            self.wait_for_the_stream(now);
        }
        let playing = self.playing;
        let Some(recovery) = self.keeper.recovery.as_mut() else {
            return;
        };
        if playing && let Some(asked) = recovery.take_due_telling(now) {
            if asked {
                self.no_sound_output = true;
                self.emit(Update::PlayUnheard);
            } else {
                self.report_no_sound_output(self.keeper.cause.clone());
            }
            return;
        }
        if self.output.is_none()
            && self.keeper.attempt.is_none()
            && recovery.is_due(now)
            && let Some((open, worker)) = self.keeper.open.as_ref()
        {
            self.keeper.attempt = Some(attempt_on_a_thread(open, worker, None, self.keeper.ring.clone()));
        }
    }

    /// An attempt succeeded.
    fn take_opened_output(
        &mut self,
        output: Box<dyn SoundOutput>,
        opened_around: Option<&Ring>,
    ) {
        if !same_ring(opened_around, self.keeper.ring.as_ref()) {
            // A load or a seek replaced the ring while the output was opening: move it over, off this thread.
            if let Some((open, worker)) = self.keeper.open.as_ref() {
                self.keeper.attempt =
                    Some(attempt_on_a_thread(open, worker, Some(output), self.keeper.ring.clone()));
            }
            return;
        }
        output.set_playing(self.playing);
        output.set_draining(self.clock.is_draining());
        self.output = Some(output);
    }

    /// An attempt was refused.
    fn note_refused(
        &mut self,
        cause: String,
        now: Instant,
    ) {
        tracing::warn!(cause = %cause, "the sound output did not open");
        self.keeper.cause = cause;
        let Some(recovery) = self.keeper.recovery.as_mut() else {
            return;
        };
        if self.playing {
            recovery.refused(now);
        } else {
            recovery.refused_while_paused(now);
        }
        // A player that never had an output says so at once, as it always has.
        if self.keeper.starting {
            self.keeper.starting = false;
            recovery.mark_told();
            self.report_no_sound_output(self.keeper.cause.clone());
        }
    }
}

/// An output played by the test,
/// for each way it goes away.
#[cfg(test)]
#[path = "controller_lost_output_tests.rs"]
mod tests;
