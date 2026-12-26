//! What the controller asks of a sound output,
//! so a test can play one and the controller never learns which backend it holds.

/// What:
///     `use std::sync::Arc;` and `use std::thread::Thread;`:
///     a pointer shared between threads,
///     and the handle that wakes a thread.
/// Why:
///     The function that opens an output is called from helper threads and takes the worker to wake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // nothing to import
/// ```
use std::sync::Arc;
/// The handle that wakes a thread.
use std::thread::Thread;

/// The read end of the sample ring,
/// lent to the output.
use sound_output_recovery::RingHome;

/// The underrun counters.
use monochromatic_sound_engine::MeterSnapshot;
/// The player's error type.
use crate::error::PlayerError;

/// How an open stream stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    /// The stream was built and has not taken a sample yet.
    Starting,
    /// The stream takes samples,
    /// silence among them while paused.
    Flowing,
    /// The stream took samples and stopped with no error:
    /// the system has nowhere to play it to,
    /// and goes on by itself when it has.
    /// Nothing is opened again for this.
    Waiting,
}

/// What:
///     A `trait` is a named set of methods (a TS interface).
///     `: Send` promises the value may be moved to another thread.
/// Why:
///     An output is opened on a helper thread,
///     so that opening never holds the controller,
///     and closed on one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface SoundOutput { open(ring, rate, channels, capacityFrames): void; isLost(): boolean; ... }
/// ```
pub trait SoundOutput: Send {
    /// Whether the open stream takes samples,
    /// has not begun to,
    /// or stopped by itself and will go on by itself.
    fn flow(&self) -> Flow;

    /// Play what the ring holds,
    /// from the next sample on,
    /// in a stream of this format.
    /// Closing this output,
    /// or failing to open the stream,
    /// sends the read end home.
    ///
    /// # Errors
    ///
    /// When the stream cannot be built or the read end is not home.
    fn open(
        &mut self,
        ring: &RingHome,
        rate: u32,
        channels: u16,
        capacity_frames: usize,
    ) -> Result<(), PlayerError>;

    /// Play or be silent.
    fn set_playing(
        &self,
        on: bool,
    );

    /// Whether the track's last frame was pushed.
    fn set_draining(
        &self,
        on: bool,
    );

    /// The underrun counters.
    fn meter_snapshot(&self) -> MeterSnapshot;

    /// Whether the system took the output away,
    /// so it takes no more samples.
    fn is_lost(&self) -> bool;

    /// What:
    ///     A method with a body in a `trait` is the answer for every output that gives none of its own.
    /// Why:
    ///     `true` once when the output that played was pulled out:
    ///     the output is silent from then on,
    ///     and the controller pauses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takePulledOut?(): boolean; // false when absent
    /// ```
    fn take_pulled_out(&mut self) -> bool {
        return false;
    }
}

/// Opens an output on whichever device the system plays to now;
/// the thread is woken when the output takes samples or is lost.
pub type OpenSoundOutput =
    Arc<dyn Fn(Thread) -> Result<Box<dyn SoundOutput>, PlayerError> + Send + Sync>;

/// The real output answers with its own methods.
impl SoundOutput for crate::output::Output {
    /// Builds the stream around the ring.
    fn open(
        &mut self,
        ring: &RingHome,
        rate: u32,
        channels: u16,
        capacity_frames: usize,
    ) -> Result<(), PlayerError> {
        return crate::output::Output::open(self, ring, rate, channels, capacity_frames);
    }

    /// Plays or is silent.
    fn set_playing(
        &self,
        on: bool,
    ) {
        crate::output::Output::set_playing(self, on);
    }

    /// Notes that the last frame was pushed.
    fn set_draining(
        &self,
        on: bool,
    ) {
        crate::output::Output::set_draining(self, on);
    }

    /// Reads the underrun counters.
    fn meter_snapshot(&self) -> MeterSnapshot {
        return crate::output::Output::meter_snapshot(self);
    }

    /// The backend's own answer.
    fn flow(&self) -> Flow {
        return crate::output::Output::flow(self);
    }

    /// Whether the system took the output away.
    fn is_lost(&self) -> bool {
        return crate::output::Output::is_lost(self);
    }

    /// Ask the backend.
    fn take_pulled_out(&mut self) -> bool {
        return crate::output::Output::take_pulled_out(self);
    }
}
