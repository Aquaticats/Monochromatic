//! What the sound engine asks of a sound output,
//! and the error an output's opening returns:
//! the flow state,
//! the `SoundOutput` trait,
//! the opener alias
//! and the crate's own output error.

/// What:
///     `use std::fmt;` imports the formatting module (it defines `Display`,
///     `Formatter` and the `write!` macro target).
/// Why:
///     `OutputError` prints its message through `Display`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no import: toString() is built in
/// ```
use std::fmt;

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
use crate::MeterSnapshot;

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
    ) -> Result<(), OutputError>;

    /// Play or be silent.
    fn set_playing(
        &self,
        on: bool,
    );

    /// Lets a paused output stop being called once its last sound has left it;
    /// asked at every look.
    /// An output without such a rest does nothing.
    fn rest_when_quiet(&self) {
    }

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

    /// What:
    ///     A check that answers whether the device this output played on was pulled out since the loss,
    ///     run once more right before the next output opens.
    /// Why:
    ///     Windows can report a moved default before it reports the old device gone;
    ///     asking again after the settling time tells a pulled headset from a move the person chose.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// oldOutputGoneCheck(): (() => boolean) | undefined; // none when the backend cannot say
    /// ```
    fn old_output_gone_check(&self) -> Option<Box<dyn Fn() -> bool + Send>> {
        return None;
    }
}

/// Opens an output on whichever device the system plays to now;
/// the thread is woken when the output takes samples or is lost.
pub type OpenSoundOutput =
    Arc<dyn Fn(Thread) -> Result<Box<dyn SoundOutput>, OutputError> + Send + Sync>;

/// What:
///     `pub struct OutputError { message: String }` is the failure of opening or building an output.
///     It holds an owned `String` message,
///     whose sibling is `&str` (which could not outlive the call);
///     the caller's own error converts into it through `From`.
/// Why:
///     The output trait and its opener live in this crate,
///     which knows nothing of a player's own error type;
///     a player converts its error at its adapter boundary.
/// Gotcha:
///     `OutputError` is not `Clone` or `Eq` like a plain message record:
///     its message is read through `Display`,
///     and `std::error::Error` is implemented for use with `anyhow` and `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OutputError extends Error {
///   constructor(readonly message: string) { super(message); }
/// }
/// ```
#[derive(Debug)]
pub struct OutputError {
    /// What:
    ///     `message: String` is the human-readable failure text.
    /// Why:
    ///     The error prints this message through `Display`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly message: string;
    /// ```
    message: String,
}

/// Constructing and printing `OutputError`.
impl OutputError {
    /// What:
    ///     `pub fn new(message: String) -> OutputError` wraps an owned message.
    /// Why:
    ///     A player's adapter turns its own error text into a crate error without naming the field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(message: string): OutputError { return new OutputError(message); }
    /// ```
    pub fn new(message: String) -> OutputError {
        return OutputError {
            message,
        };
    }
}

/// `Display` writes the message the adapter stored.
impl fmt::Display for OutputError {
    /// What:
    ///     `fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result` writes the message.
    /// Why:
    ///     Logs and `to_string` on the error show the same text the player built.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string { return this.message; }
    /// ```
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(f, "{}", self.message);
    }
}

/// The message is the whole error;
/// there is no separate cause.
impl std::error::Error for OutputError {}

/// What:
///     `#[cfg(test)] #[path = "output_tests.rs"] mod tests;` declares a
///     test-only submodule whose code lives in the sibling file `output_tests.rs`.
/// Why:
///     The error type and default trait method are checked beside their code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // output.unit.test.ts, run only by the test runner
/// ```
#[cfg(test)]
#[path = "output_tests.rs"]
mod tests;
