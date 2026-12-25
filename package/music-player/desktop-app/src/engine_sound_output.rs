//! How an output is opened for the engine:
//! the real one,
//! or the one a test hands in.
//! Whatever opens it runs on a helper thread,
//! at the start and after each loss.

/// A shared pointer for the function that opens outputs.
use std::sync::Arc;
/// The handle that wakes the engine's thread.
use std::thread::Thread;

/// The player's error type.
use crate::error::PlayerError;
/// The real audio output.
use crate::output::Output;
/// What the controller asks of an output,
/// and how one is opened.
use crate::sound_output::{
    OpenSoundOutput,
    SoundOutput,
};

/// Asks rtkit to raise the engine's thread,
/// so decoding keeps up when the machine is busy.
fn raise_for_decode() {
    crate::thread_priority::raise_current_thread_for_decode();
}

/// Opens PipeWire (or ALSA,
/// or the system's own sound) and hands it the thread to wake.
fn open_real_output(worker: Thread) -> Result<Box<dyn SoundOutput>, PlayerError> {
    return Ok(Box::new(Output::new(worker)?));
}

/// What production does once before the first output,
/// and how it opens each.
pub(super) fn real() -> (fn(), OpenSoundOutput) {
    return (raise_for_decode, Arc::new(open_real_output));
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
            Some(first) => first(worker),
            None => Err(PlayerError::Audio(
                "the test's output was already asked for".to_string(),
            )),
        };
    });
    return (leave_the_thread_as_it_is, open);
}
