//! One attempt to open an output,
//! on a thread of its own,
//! so that an opening that takes long or hangs holds nothing.

/// The ring's home is shared with the thread;
/// its answer comes back on a channel.
use std::sync::{
    Arc,
    mpsc,
};
/// The handle that wakes the controller's thread.
use std::thread::Thread;

/// Where the ring's read end is when no output holds it.
use sound_output_recovery::RingHome;

/// The output as the controller sees it.
use crate::output::{
    OpenSoundOutput,
    SoundOutput,
};

/// The ring the producer feeds,
/// as the output needs to know it.
#[derive(Clone)]
pub(crate) struct Ring {
    /// Where the read end is when no output holds it.
    pub(crate) home: RingHome,
    /// Frames each second.
    pub(crate) rate: u32,
    /// Samples each frame.
    pub(crate) channels: u16,
}

/// A ring home,
/// rate and channel count for one output's stream.
impl Ring {
    /// What:
    ///     `fn new(home, rate, channels) -> Ring` builds the ring description from its read end's home
    ///     and the loaded format.
    /// Why:
    ///     The player builds the home from its ring's read end and hands the description to the keeper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(home: RingHome, rate: number, channels: number): Ring {
    ///   return { home, rate, channels };
    /// }
    /// ```
    pub(crate) fn new(
        home: RingHome,
        rate: u32,
        channels: u16,
    ) -> Ring {
        return Ring {
            home,
            rate,
            channels,
        };
    }

    /// Whether an output still holds the read end.
    /// Its lock is held only to take the read end or to put it back,
    /// never while an output closes.
    pub(crate) fn is_lent(&self) -> bool {
        // A poisoned lock counts as not lent: the opening then says what is wrong.
        return match self.home.lock() {
            Ok(slot) => slot.is_none(),
            Err(_poisoned) => false,
        };
    }
}

/// One attempt's answer:
/// the output,
/// or why there is none,
/// and the ring it was opened around.
pub(crate) type Answer = (Result<Box<dyn SoundOutput>, String>, Option<Ring>);

/// Builds the output's stream around the ring,
/// when there is one.
pub(crate) fn opened_around(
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
pub(crate) fn attempt_on_a_thread(
    open: &OpenSoundOutput,
    worker: &Thread,
    held: Option<Box<dyn SoundOutput>>,
    ring: Option<Ring>,
) -> mpsc::Receiver<Answer> {
    let (answer, answered) = mpsc::channel::<Answer>();
    let opener = Arc::clone(open);
    let to_wake = worker.clone();
    let spawned = std::thread::Builder::new()
        .name("open-sound-output".to_string())
        .spawn(move || {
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
pub(crate) fn same_ring(
    one: Option<&Ring>,
    other: Option<&Ring>,
) -> bool {
    return match (one, other) {
        (Some(first), Some(second)) => Arc::ptr_eq(&first.home, &second.home),
        (None, None) => true,
        _ => false,
    };
}
