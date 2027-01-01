//! How an output is opened for the engine:
//! the real one,
//! or the one a test hands in.
//! Whatever opens it runs on a helper thread,
//! at the start and after each loss.
//! The real output implements the sound engine crate's output trait here,
//! and the player's error converts to the crate's output error at this boundary.

/// A shared pointer for the function that opens outputs.
use std::sync::Arc;
/// The handle that wakes the engine's thread.
use std::thread::Thread;

/// Where the ring's read end is when no output holds it.
use sound_output_recovery::RingHome;

/// What the controller asks of an output,
/// how one is opened,
/// its flow state and the error it returns,
/// from the sound engine crate (`package/sound-engine/core-rust`).
use monochromatic_sound_engine::{
    Flow,
    MeterSnapshot,
    OpenSoundOutput,
    OutputError,
    SoundOutput,
};

/// The player's error type.
use crate::error::PlayerError;
/// The real audio output.
use crate::output::Output;

/// Converts the player's error into the sound engine crate's output error.
///
/// What:
///     `impl From<PlayerError> for OutputError` defines the conversion the `?` operator and
///     `OutputError::from` use at the adapter boundary.
/// Why:
///     The crate's output trait returns `OutputError`;
///     the desktop output and test openers still build `PlayerError`,
///     so this conversion keeps their message text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outputErrorOf(error: PlayerError): OutputError {
///   return new OutputError(String(error));
/// }
/// ```
impl From<PlayerError> for OutputError {
    /// What:
    ///     `fn from(error: PlayerError) -> OutputError` takes the player's error
    ///     and wraps its display text in the crate's error.
    /// Why:
    ///     `?` and `OutputError::from` convert a player error at the trait boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static from(error: PlayerError): OutputError {
    ///   return new OutputError(String(error));
    /// }
    /// ```
    fn from(error: PlayerError) -> OutputError {
        return OutputError::new(error.to_string());
    }
}

/// Asks rtkit to raise the engine's thread,
/// so decoding keeps up when the machine is busy.
fn raise_for_decode() {
    crate::thread_priority::raise_current_thread_for_decode();
}

/// Opens PipeWire (or ALSA,
/// or the system's own sound) and hands it the thread to wake and the shared gain target.
fn open_real_output(
    worker: Thread,
    app_volume: crate::app_volume::AppVolumeTarget,
) -> Result<Box<dyn SoundOutput>, OutputError> {
    // The `?` converts `PlayerError` into `OutputError` through the `From` impl above.
    return Ok(Box::new(Output::new(worker, app_volume)?));
}

/// Wraps an opener with the `'static` bound the shared pointer needs.
/// What:
///     `arc_of_opener` takes a closure that captures state and keeps it in an `Arc`.
/// Why:
///     The closure rule accepts a capturing closure whose callee requires `'static`,
///     which `Arc::new` alone does not state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arcOfOpener = (opener: () => SoundOutput) => opener;
/// ```
fn arc_of_opener<F>(opener: F) -> OpenSoundOutput
where
    F: Fn(Thread) -> Result<Box<dyn SoundOutput>, OutputError> + Send + Sync + 'static,
{
    return Arc::new(opener);
}

/// What production does once before the first output,
/// and how it opens each.
pub(super) fn real(app_volume: crate::app_volume::AppVolumeTarget) -> (fn(), OpenSoundOutput) {
    let open = arc_of_opener(move |worker| {
        return open_real_output(worker, app_volume.clone());
    });
    return (raise_for_decode, open);
}

/// A test's thread is never raised.
#[cfg(test)]
fn leave_the_thread_as_it_is() {}

/// The test's setup answers the first time;
/// every later attempt is refused.
#[cfg(test)]
pub(super) fn answering_once<A>(setup: A) -> (fn(), OpenSoundOutput)
where
    A: FnOnce(Thread) -> Result<Box<dyn SoundOutput>, PlayerError> + Send + 'static,
{
    let once = std::sync::Mutex::new(Some(setup));
    let open: OpenSoundOutput = Arc::new(move |worker| {
        let taken = crate::mutex_poison_recovery::lock_recovering_from_poison(&once).take();
        return match taken {
            Some(first) => match first(worker) {
                Ok(output) => Ok(output),
                Err(error) => Err(OutputError::from(error)),
            },
            None => Err(OutputError::from(PlayerError::Audio(
                "the test's output was already asked for".to_string(),
            ))),
        };
    });
    return (leave_the_thread_as_it_is, open);
}

/// The real output answers with its own methods,
/// converted to the sound engine crate's output trait.
impl SoundOutput for crate::output::Output {
    /// Builds the stream around the ring.
    fn open(
        &mut self,
        ring: &RingHome,
        rate: u32,
        channels: u16,
        capacity_frames: usize,
    ) -> Result<(), OutputError> {
        return match crate::output::Output::open(self, ring, rate, channels, capacity_frames) {
            Ok(()) => Ok(()),
            Err(error) => Err(OutputError::from(error)),
        };
    }

    /// Plays or is silent.
    fn set_playing(
        &self,
        on: bool,
    ) {
        crate::output::Output::set_playing(self, on);
    }

    /// Lets a paused output rest.
    fn rest_when_quiet(&self) {
        crate::output::Output::rest_when_quiet(self);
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

    /// Whether the old output's device is gone,
    /// asked right before the next output opens.
    fn old_output_gone_check(&self) -> Option<Box<dyn Fn() -> bool + Send>> {
        #[cfg(target_os = "windows")]
        {
            return crate::output::Output::old_output_gone_check(self);
        }
        #[cfg(not(target_os = "windows"))]
        {
            return None;
        }
    }
}
