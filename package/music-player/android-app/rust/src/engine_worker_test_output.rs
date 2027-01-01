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
    AtomicUsize,
    Ordering,
};

/// What:
///      `use crate::engine_worker::{AudioOutput, OutputStream};`.
///      The interfaces the worker opens its output through and starts or pauses it through.
/// Why:
///      This stand-in implements them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioOutput, OutputStream } from "./engine_worker";
/// ```
use crate::engine_worker::{
    AudioOutput,
    OutputStream,
};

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
    /// The flag of the open output,
    /// raised by a test to take the device away.
    lost: Mutex<Option<Arc<AtomicBool>>>,
    /// Whether an opening waits until the test lets it go,
    /// so a test can say what happens while the worker is busy.
    hold: AtomicBool,
    /// Whether an opening is waiting now.
    waiting: AtomicBool,
    /// Whether the open output was asked to play (its AAudio stream is started).
    started: AtomicBool,
    /// Whether the output came to rest by playing out what it had buffered.
    finished: AtomicBool,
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

    /// Lets openings succeed again.
    pub(crate) fn accept_openings(&self) {
        self.shared.refuse.store(false, Ordering::Release);
    }

    /// Takes the device away from the open output,
    /// as AAudio's error callback reports it.
    /// The output's function is kept,
    /// and like a disconnected stream's it is called no more.
    pub(crate) fn disconnect(&self) {
        if let Some(lost) = self.lost_flag() {
            lost.store(true, Ordering::Release);
        }
    }

    /// The flag handed over with the latest opening.
    fn lost_flag(&self) -> Option<Arc<AtomicBool>> {
        return self
            .shared
            .lost
            .lock()
            .expect("no test panics while holding this")
            .clone();
    }

    /// Makes every later opening wait until [`FakeSpeaker::release_openings`],
    /// as a slow device does.
    pub(crate) fn hold_openings(&self) {
        self.shared.hold.store(true, Ordering::Release);
    }

    /// Lets the waiting opening go on.
    pub(crate) fn release_openings(&self) {
        self.shared.hold.store(false, Ordering::Release);
    }

    /// Whether the worker is inside an opening that waits.
    pub(crate) fn is_opening(&self) -> bool {
        return self.shared.waiting.load(Ordering::Acquire);
    }

    /// Whether the open output was asked to play;
    /// `false` while no output is open or while it rests.
    pub(crate) fn is_started(&self) -> bool {
        return self.shared.started.load(Ordering::Acquire);
    }

    /// Whether the output rests because it was asked to play out what it had buffered;
    /// `false` after a pause,
    /// which freezes that.
    pub(crate) fn has_finished(&self) -> bool {
        return self.shared.finished.load(Ordering::Acquire);
    }

    /// Whether an output is open and its stream rests,
    /// taking no callback.
    pub(crate) fn is_resting(&self) -> bool {
        let open = self
            .shared
            .render
            .lock()
            .expect("no test panics while holding this")
            .is_some();
        return open && !self.is_started();
    }

    /// The rate and channel count of each output opened so far.
    pub(crate) fn opened(&self) -> Vec<(u32, u16)> {
        return self
            .shared
            .opened
            .lock()
            .expect("no test panics while holding this")
            .clone();
    }

    /// Asks the open output for one block of this many samples;
    /// nothing while no output is open.
    /// The block starts filled with a value no track holds,
    /// so a slot left unwritten shows.
    pub(crate) fn pull(
        &self,
        samples: usize,
    ) -> Option<Vec<f32>> {
        if self
            .lost_flag()
            .is_some_and(|lost| return lost.load(Ordering::Acquire))
        {
            return None;
        }
        // What:     `if !self.is_started() { return None; }` makes a resting stream ask for no block.
        // Why:      AAudio calls the data callback only while the stream is started.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.isStarted()) return undefined;
        // ```
        if !self.is_started() {
            return None;
        }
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
        return self
            .shared
            .render
            .lock()
            .expect("no test panics while holding this");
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
        lost: Arc<AtomicBool>,
        render: Fill,
    ) -> Result<FakeStream, PlayerError>
    where
        Fill: FnMut(&mut [f32]) + Send + 'static,
    {
        self.shared
            .waiting
            .store(self.shared.hold.load(Ordering::Acquire), Ordering::Release);
        while self.shared.hold.load(Ordering::Acquire) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        self.shared.waiting.store(false, Ordering::Release);
        if self.shared.refuse.load(Ordering::Acquire) {
            return Err(PlayerError::Audio("the output is gone".to_owned()));
        }
        self.shared
            .opened
            .lock()
            .expect("no test panics while holding this")
            .push((rate, channels));
        *self
            .shared
            .lost
            .lock()
            .expect("no test panics while holding this") = Some(lost);
        *self.render_slot() = Some(Box::new(render));
        // Opening leaves the stream resting until the worker starts it, as AAudio does.
        self.shared.started.store(false, Ordering::Release);
        return Ok(FakeStream {
            speaker: self.clone(),
        });
    }
}

/// What:
///      `impl OutputStream for FakeStream` records the worker's start and pause asks.
/// Why:
///      A test can tell a started stream from a resting one and sees that no callback is asked while resting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // FakeStream implements OutputStream
/// ```
impl OutputStream for FakeStream {
    /// Marks the open output as started.
    fn start(&self) -> Result<(), PlayerError> {
        self.speaker.shared.finished.store(false, Ordering::Release);
        self.speaker.shared.started.store(true, Ordering::Release);
        return Ok(());
    }

    /// Marks the open output as resting.
    fn pause(&self) -> Result<(), PlayerError> {
        self.speaker.shared.started.store(false, Ordering::Release);
        return Ok(());
    }

    /// Marks the open output as resting after what it had buffered.
    fn finish(&self) -> Result<(), PlayerError> {
        self.speaker.shared.finished.store(true, Ordering::Release);
        self.speaker.shared.started.store(false, Ordering::Release);
        return Ok(());
    }
}

/// Closing an output takes its render function away.
impl Drop for FakeStream {
    /// Runs when the worker lets go of the stream.
    fn drop(&mut self) {
        *self.speaker.render_slot() = None;
        self.speaker.shared.started.store(false, Ordering::Release);
    }
}

/// The rate of the tracks the engine's tests make:
/// low,
/// so a track of seconds is small.
pub(crate) const TRACK_RATE: u32 = 8000;

/// What:
///      `pub(crate) fn wav_track(samples: &[i16]) -> std::fs::File` makes a one-channel 16-bit WAV file
///      of these samples and returns it open.
///      `&[i16]` is a lent run of signed 16-bit integers,
///      `std::fs::File` an open file.
/// Why:
///      A load takes an open file,
///      as the app hands one over,
///      and the real decoder reads it.
///      The name is removed at once,
///      so no run leaves a file behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wavTrack(samples: Int16Array): FileHandle
/// ```
pub(crate) fn wav_track(samples: &[i16]) -> std::fs::File {
    /// What:
    ///      A counter every call moves on,
    ///      shared by the threads of one test run.
    /// Why:
    ///      Two tracks of one process get two names.
    static MADE: AtomicUsize = AtomicUsize::new(0);
    let number = MADE.fetch_add(1, Ordering::Relaxed);
    // Under the build folder, as the crate's other tests are: what lies behind `/tmp` is unknown.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch");
    std::fs::create_dir_all(&folder).expect("the scratch folder is made");
    let path = folder.join(format!("track-{}-{number}.wav", std::process::id()));
    let data_bytes = (samples.len() * size_of::<i16>()) as u32;
    let block_align = size_of::<i16>() as u16;
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    // The size of what follows this field: the rest of the header and the samples.
    bytes.extend_from_slice(&(data_bytes + 36).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    // The format chunk of plain PCM: its size, the PCM tag, one channel.
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&TRACK_RATE.to_le_bytes());
    bytes.extend_from_slice(&(TRACK_RATE * u32::from(block_align)).to_le_bytes());
    bytes.extend_from_slice(&block_align.to_le_bytes());
    bytes.extend_from_slice(&(i16::BITS as u16).to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    std::fs::write(&path, bytes).expect("the test track is written");
    let file = std::fs::File::open(&path).expect("the test track opens");
    std::fs::remove_file(&path).expect("the test track's name is removed");
    return file;
}
