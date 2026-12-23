//! A stand-in for the device's output in the engine's tests on the host:
//! it keeps the function the worker hands over,
//! and a test calls it for a block the way AAudio's thread would.

/// What:
///      `use std::sync::{Arc, Mutex};`.
///      `Arc` is a shared pointer that several threads may hold (its sibling `Rc` stays on one thread);
///      `Mutex` lets one thread at a time use the value inside it.
/// Why:
///      The worker's thread stores the function and the test's thread calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // nothing to import: one thread shares objects freely
/// ```
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
};

/// What:
///      `use std::sync::atomic::{AtomicBool, Ordering};`.
///      A flag several threads may read and write without a lock,
///      and the ordering argument each access takes.
/// Why:
///      A test tells the output to refuse the next opening.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a plain boolean field
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// What:
///      `use crate::engine_worker::AudioOutput;`.
///      The interface the worker opens its output through.
/// Why:
///      This stand-in implements it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioOutput } from "./engine_worker";
/// ```
use crate::engine_worker::AudioOutput;

/// What:
///      `use crate::error::PlayerError;`.
///      The player's error type.
/// Why:
///      A refused opening answers with it,
///      as a device does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "./error";
/// ```
use crate::error::PlayerError;

/// The function that fills a block,
/// boxed because each opening hands over one of its own type.
type Render = Box<dyn FnMut(&mut [f32]) + Send>;

/// What every handle on one stand-in shares.
#[derive(Default)]
struct Shared {
    /// The open output's render function,
    /// or nothing while no output is open.
    render: Mutex<Option<Render>>,
    /// The rate and channel count of each output opened so far.
    opened: Mutex<Vec<(u32, u16)>>,
    /// Whether the next openings fail.
    refuse: AtomicBool,
}

/// What:
///      `pub(crate) struct FakeSpeaker` is a handle on the shared stand-in;
///      `#[derive(Clone, Default)]` gives it a copy that shares the same state and an empty starting value.
/// Why:
///      The worker owns one handle and the test keeps another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeSpeaker implements AudioOutput {}
/// ```
#[derive(Clone, Default)]
pub(crate) struct FakeSpeaker {
    /// The state behind every handle.
    shared: Arc<Shared>,
}

/// One open output of the stand-in;
/// dropping it closes it,
/// as dropping a stream does.
pub(crate) struct FakeStream {
    /// The stand-in this output belongs to.
    speaker: FakeSpeaker,
}

/// What a test does with the stand-in.
impl FakeSpeaker {
    /// Makes every later opening fail,
    /// as a device that is gone does.
    pub(crate) fn refuse_openings(&self) {
        self.shared.refuse.store(true, Ordering::Release);
    }

    /// The rate and channel count of each output opened so far.
    pub(crate) fn opened(&self) -> Vec<(u32, u16)> {
        return self.shared.opened.lock().expect("no test panics while holding this").clone();
    }

    /// Asks the open output for one block of this many samples;
    /// nothing while no output is open.
    /// The block starts filled with a value no track holds,
    /// so a slot left unwritten shows.
    pub(crate) fn pull(
        &self,
        samples: usize,
    ) -> Option<Vec<f32>> {
        let mut render = self.render_slot();
        // What:     `render.as_mut()?` borrows the stored function, or returns `None` from here when there is none.
        // Why:      No open output means no block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (render === undefined) return undefined;
        // ```
        let fill = render.as_mut()?;
        let mut block: Vec<f32> = vec![9.0; samples];
        fill(&mut block);
        return Some(block);
    }

    /// The locked place of the render function.
    fn render_slot(&self) -> MutexGuard<'_, Option<Render>> {
        return self.shared.render.lock().expect("no test panics while holding this");
    }
}

/// The stand-in as the worker's output.
impl AudioOutput for FakeSpeaker {
    /// One open output is a value whose dropping closes it.
    type Stream = FakeStream;

    /// Keeps the render function until the stream is dropped,
    /// or refuses.
    fn open<Fill>(
        &mut self,
        rate: u32,
        channels: u16,
        render: Fill,
    ) -> Result<FakeStream, PlayerError>
    where
        Fill: FnMut(&mut [f32]) + Send + 'static,
    {
        if self.shared.refuse.load(Ordering::Acquire) {
            return Err(PlayerError::Audio("the output is gone".to_owned()));
        }
        self.shared.opened.lock().expect("no test panics while holding this").push((rate, channels));
        *self.render_slot() = Some(Box::new(render));
        return Ok(FakeStream {
            speaker: self.clone(),
        });
    }
}

/// Closing an output takes its render function away.
impl Drop for FakeStream {
    /// Runs when the worker lets go of the stream.
    fn drop(&mut self) {
        *self.speaker.render_slot() = None;
    }
}
