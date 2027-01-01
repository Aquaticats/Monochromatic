//! PipeWire output:
//!  the thin FFI boundary.
//!  ALL PipeWire/SPA/realtime code is confined to this module so the rest of the player (engine.rs) only ever
//! calls `Output::new`,
//!  `Output::reconfigure`,
//!  and pushes `f32` samples into the returned ring-buffer producer.
//!
//! Mental model for a TypeScript reader:
//!  PipeWire is a C audio server.
//!  We open one background loop (its own OS thread,
//!  managed by C),
//!  create an output "stream",
//!  and register a `process` callback that the C loop calls on a
//! realtime thread whenever the speakers need more samples.
//!  That callback copies samples out of a lock-free queue (the ring buffer) and into the hardware buffer.
//!  We hand the WRITE end of that queue back to the engine.
//!
//! Several types here are `!Send` (they use `Rc` internally,
//!  like a value that must stay on the thread that made it).
//!  So `Output` is created,
//!  used,
//!  and dropped entirely on the engine's controller thread;
//!  only the realtime `process` callback runs elsewhere (on PipeWire's own thread),
//!  and it touches only the ring-buffer consumer it was given.

/// What:
///      `use std::io::Cursor;`.
///  `Cursor` wraps an in-memory `Vec<u8>` and gives it the `Read`/`Write` interface a serializer expects.
/// Why:
///       The SPA pod serializer writes bytes into a `Cursor<Vec<u8>>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buf = []; // a sink the serializer appends to
/// ```
use std::io::Cursor;

/// What:
///      `use std::mem::size_of;`.
///  `size_of::<T>()` returns the byte size of a type at compile time (a `usize`).
/// Why:
///       One `f32` sample is 4 bytes;
///  we compute strides from this rather than hard-coding `4`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const F32_BYTES = 4; // Float32 is 4 bytes
/// ```
use std::mem::size_of;

/// What:
///      `use std::sync::atomic::{AtomicBool, Ordering};`.
///  `AtomicBool` is a `bool`
///           that can be read and written from multiple threads WITHOUT a lock (the
///           hardware guarantees the read/write is indivisible).
///  `Ordering` says how strictly this access is ordered against other memory operations;
///  siblings range from `Relaxed` (loosest,
///  just atomicity) up to `SeqCst` (strictest,
///  a global order).
/// Why:
///       The engine thread flips a "playing" flag and the realtime audio callback reads it;
///  a plain `bool` shared across threads is undefined behaviour,
///  so it must be atomic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let playing = false; // a cross-thread boolean flag
/// ```
use std::sync::atomic::{
    AtomicBool,
    AtomicU8,
    Ordering,
};

/// What:
///      `use std::sync::Arc;`.
///  `Arc<T>` is an ATOMICALLY reference-counted shared pointer:
///  cloning it just bumps a thread-safe counter,
///  and the inner `T` is freed when the last clone drops.
///  Sibling:
///  `Rc<T>`,
///  the same idea but NOT thread-safe (single-thread only).
/// Why:
///       The same `AtomicBool` must live in two places at once (the `Output` on the
///           engine thread and the `ProcessData` on the audio thread);
///  `Arc` lets both hold a clone of one shared cell.
///  `Rc` would not compile here because the cell crosses a thread boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // both closures capture the same `playing` variable
/// ```
use std::sync::Arc;

/// What:
///      `use std::thread::Thread;`.
///  `Thread` is a cheap,
///  cloneable HANDLE to a running thread (it wraps an internal `Arc`).
///  We only ever call `.unpark()` on it.
///           Sibling you might expect:
///  `JoinHandle`,
///  which OWNS the thread and can wait for it;
///  `Thread` is just a wake-able reference.
/// Why:
///       The realtime audio callback holds one so it can wake (`unpark`) the engine
///           worker after it drains the ring buffer,
///  telling it to decode more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Thread = WorkerRef; // a handle you can post "wake up" to
/// ```
use std::thread::Thread;

/// What:
///      `use pipewire as pw;`.
///  Import the crate and rename it `pw` for short.
/// Why:
///       Every PipeWire call below is `pw::...`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pw from "pipewire";
/// ```
use pipewire as pw;

/// What:
///      `use pw::spa;` brings in the `spa` submodule
///           (the lower-level "Simple Plugin API" types:
///      audio formats,
///      pods).
/// Why:
///       Format negotiation needs spa.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spa } from "pipewire";
/// ```
use pw::spa;

/// What:
///      `use pw::context::ContextRc;`.
///  The PipeWire "context" object:
///  the root handle from which you connect to the server.
/// Why:
///       We create one context and keep it alive for the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Context } from "pipewire";
/// ```
use pw::context::ContextRc;

/// What:
///      `use pw::core::CoreRc;`.
///  The connected "core":
///  your session with the PipeWire server,
///  created from a context.
/// Why:
///       Streams are created from a `Core`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Core } from "pipewire";
/// ```
use pw::core::CoreRc;

/// What:
///      `use pw::stream::{StreamFlags, StreamListener, StreamRc};`.
///  `Stream` is an audio stream;
///  `StreamFlags` are connect-time options;
///  a `StreamListener` is the live registration of our callbacks (dropping it unregisters them).
/// Why:
///       We create a stream,
///  register a process callback,
///  and connect it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Stream, StreamFlags, StreamListener } from "pipewire";
/// ```
use pw::stream::{
    StreamFlags,
    StreamListener,
    StreamRc,
};

/// What:
///      `use pw::thread_loop::ThreadLoopRc;`.
///  A loop that runs on its OWN OS thread,
///           spawned and driven by PipeWire's C code.
/// Why:
///       Audio must run independently of our decode/command loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a Worker that owns its own event loop, but driven by C
/// ```
use pw::thread_loop::ThreadLoopRc;

/// What:
///      `use spa::param::audio::{AudioFormat, AudioInfoRaw};`.
///  `AudioFormat` names the sample encoding (we use `F32LE` = little-endian 32-bit float).
///  `AudioInfoRaw` is a small struct describing format + rate + channels that we turn into a "pod".
/// Why:
///       To tell PipeWire we will feed interleaved f32 at a given rate/channels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioFormat, AudioInfoRaw } from "pipewire/spa";
/// ```
use spa::param::audio::{
    AudioFormat,
    AudioInfoRaw,
};

/// What:
///      `use spa::pod::{serialize::PodSerializer, Object, Pod, Value};`.
///  A "pod" (Plain Old Data) is SPA's self-describing binary value format.
///  `PodSerializer` turns a `Value` into bytes;
///  `Object`/`Value` build the structured value;
///  `Pod` is a borrowed view over the bytes.
/// Why:
///       Stream format parameters are passed to PipeWire as a serialized pod.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = encodePod({ type: "Format", ... }); // bespoke binary encoding
/// ```
use spa::pod::{
    Object,
    Pod,
    Value,
    serialize::PodSerializer,
};

/// What:
///      `use spa::utils::Direction;`.
///  Enum:
///  is this stream `Output` (we produce audio) or `Input` (we capture)?
///  Sibling:
///  `Input`.
/// Why:
///       A music player produces audio,
///  so `Output`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Direction = "input" | "output";
/// ```
use spa::utils::Direction;

/// The read end of the sample ring,
/// on loan,
/// and the slot it returns to.
use sound_output_recovery::{
    LentRing,
    RingHome,
};

/// What:
///      `use crate::error::PlayerError;`.
///  Our one app-wide error type.
/// Why:
///       Fallible methods here return `PlayerError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "./error";
/// ```
use crate::error::PlayerError;
/// How a stream stands.
use monochromatic_sound_engine::Flow;
/// Imports the underrun meter and its snapshot that the realtime callback feeds
/// from the sound engine crate (`package/sound-engine/core-rust`).
use monochromatic_sound_engine::{
    AudioMeter,
    MeterSnapshot,
};

/// What:
///      `const F32_BYTES: usize = size_of::<f32>();`.
///  Bytes in one `f32` sample (4).
///           `usize` because it measures memory and feeds stride math.
/// Why:
///       Stride = bytes per audio frame = `F32_BYTES * channels`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const F32_BYTES = 4;
/// ```
const F32_BYTES: usize = size_of::<f32>();

/// What:
///      `pub const FILL_FRAMES_FLOOR: usize = 2_048;`.
///  The fewest frames one output callback hands to PipeWire when the graph asks for less
///           (about 43 ms at 48 kHz).
///  `usize` because it is a frame count used for buffer arithmetic.
/// Why:
///       One callback per graph cycle (a few milliseconds) would turn every late wake-up of the audio thread
///  into an audible skip,
///  while handing over the whole quarter-second buffer made the audible position trail the ring by that much.
///  This floor bounds the position error and keeps a margin against scheduling jitter.
///  It is also how much audio can still be on its way to the speakers after the ring ran empty,
///  so the controller waits that long before it rebuilds the stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILL_FRAMES_FLOOR = 2048;
/// ```
pub const FILL_FRAMES_FLOOR: usize = 2_048;

/// What:
/// `scratch_for` allocates the callback's reusable scratch for the whole ring-buffer capacity.
/// Why:
/// the realtime callback must never allocate,
/// so its buffer is allocated here on the engine thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratchFor = (capacityFrames: number, channels: number) => new Float32Array(capacityFrames * channels);
/// ```
fn scratch_for(
    capacity_frames: usize,
    channels: usize,
) -> Vec<f32> {
    return vec![0.0; capacity_frames * channels];
}

/// What:
/// `fill_frames_for` chooses how many frames one callback fills,
/// bounded by the preallocated scratch.
/// Why:
/// PipeWire may raise its quantum after the first callback,
/// and a larger request must not resize the scratch on the realtime thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fillFramesFor = (availFrames: number, requestedFrames: bigint, scratchFrames: number) => Math.min(availFrames, Math.max(Number(requestedFrames), FILL_FRAMES_FLOOR), scratchFrames);
/// ```
fn fill_frames_for(
    avail_frames: usize,
    requested_frames: u64,
    scratch_frames: usize,
) -> usize {
    let wanted_frames: usize = match usize::try_from(requested_frames) {
        Ok(requested) => requested.max(FILL_FRAMES_FLOOR),
        Err(_error) => FILL_FRAMES_FLOOR,
    };
    return avail_frames.min(wanted_frames).min(scratch_frames);
}

/// What:
/// `AtStep` adds the failing PipeWire step to an error.
/// Why:
/// every setup call can fail for its own reason,
/// and the user-facing error names which call it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface AtStep<T> { atStep(step: string): T }
/// ```
trait AtStep<T> {
    /// What:
    /// `at_step` turns a failure into the audio error that names `step`.
    /// Why:
    /// the message shows the step and the debug text of the cause.
    fn at_step(
        self,
        step: &str,
    ) -> Result<T, PlayerError>;
}

/// Failures of any debuggable type become audio errors.
impl<T, E: std::fmt::Debug> AtStep<T> for Result<T, E> {
    /// What:
    /// `at_step` keeps a success and wraps a failure as `PlayerError::Audio`.
    /// Why:
    /// one place spells the message,
    /// so the call sites stay one line each.
    fn at_step(
        self,
        step: &str,
    ) -> Result<T, PlayerError> {
        return match self {
            Ok(value) => Ok(value),
            Err(error) => Err(PlayerError::Audio(format!("{step}: {error:?}"))),
        };
    }
}

/// What:
///      `pub struct Output { ... }`.
///  Owns the whole PipeWire pipeline.
///  FIELD ORDER IS THE DROP ORDER:
///  Rust drops fields top-to-bottom,
///  so the listener (which holds a raw pointer into the stream) drops before the stream,
///  and both before the core/context/loop.
/// Why:
///       Keeps all the `!Send` PipeWire objects alive together and tears them down in a safe order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Output { listener; stream; core; context; threadLoop; playing; worker; }
/// ```
pub struct Output {
    /// What:
    ///     The registry listener;
    ///     dropping it ends the listening.
    ///     Its name starts with `_` because nothing reads it.
    /// Why:
    ///     It is what tells `watched`,
    ///     and is dropped before the connection.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly registryListener: Listener;
    /// ```
    _registry_listener: pw::registry::Listener,
    /// The registry itself,
    /// which the listener binds objects through;
    /// dropped after its listener.
    _registry: pw::registry::RegistryRc,
    /// What the registry said about the output,
    /// and whether to keep silent meanwhile.
    watched: Arc<output_watch::Watched>,
    /// What:
    ///      `listener: Option<StreamListener<ProcessData>>`.
    ///  The live callback registration,
    ///  or `None` before the first stream.
    ///  Dropping it unregisters the callback.
    /// Why:
    ///       Must outlive nothing and be dropped first (it points into stream).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// listener: StreamListener | null;
    /// ```
    listener: Option<StreamListener<ProcessData>>,
    /// What:
    ///      `stream: Option<StreamRc>`.
    ///  The current output stream,
    ///  or `None`.
    /// Why:
    ///       Recreated per track at that track's native rate/channels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stream: Stream | null;
    /// ```
    stream: Option<StreamRc>,
    /// Raised when the server ends the stream or the connection;
    /// read by the engine thread.
    lost: Arc<AtomicBool>,
    /// How the present stream stands,
    /// as `lost_reports` notes it.
    flow: Arc<AtomicU8>,
    /// Keeps the connection's error callback registered;
    /// dropped before the connection.
    _core_listener: pw::core::Listener,
    /// What:
    ///      `core: CoreRc`.
    ///  The connected session.
    ///  Held for the program's life.
    /// Why:
    ///       Needed to create streams.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// core: Core;
    /// ```
    core: CoreRc,
    /// What:
    ///      `_context: ContextRc`.
    ///  The context the core came from.
    ///  The leading `_` says "kept only to stay alive,
    ///  not otherwise used".
    /// Why:
    ///       The core depends on the context outliving it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private context: Context; // kept alive, never read
    /// ```
    _context: ContextRc,
    /// What:
    ///      `thread_loop: ThreadLoopRc`.
    ///  The background audio loop.
    /// Why:
    ///       Drives the realtime callback;
    ///  dropped last.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// threadLoop: ThreadLoop;
    /// ```
    thread_loop: ThreadLoopRc,
    /// What:
    ///      `playing: Arc<AtomicBool>`.
    ///  The MASTER copy of the play/pause flag.
    ///  Created once here and cloned into each new `ProcessData` on `reconfigure`,
    ///  so the flag survives track changes.
    /// Why:
    ///       `set_playing` writes it from the engine thread;
    ///  the realtime callback reads its clone.
    ///  One shared cell keeps them in sync.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// playing: { value: boolean };
    /// ```
    playing: Arc<AtomicBool>,
    /// What:
    ///      `worker: Thread`.
    ///  The engine worker's thread handle,
    ///  kept so each new stream's callback (built in `reconfigure`) can be handed a clone.
    /// Why:
    ///       The callback needs it to `unpark()` the worker when the ring buffer drains;
    ///           storing it here lets it survive across per-track reconfigures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// worker: WorkerRef;
    /// ```
    worker: Thread,
    /// What:
    ///      `meter: Arc<AudioMeter>`.
    ///  Underrun counters shared with every stream this output creates.
    /// Why:
    ///       The engine thread reads them once a second to report stutter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// meter: AudioMeter;
    /// ```
    meter: Arc<AudioMeter>,
    /// What:
    ///      `draining: Arc<AtomicBool>`.
    ///  The master copy of the end-of-track flag;
    ///  each stream's callback gets a clone and `reconfigure` clears it.
    /// Why:
    ///       `set_draining` writes it from the engine thread;
    ///  the realtime callback reads its clone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// draining: { value: boolean };
    /// ```
    draining: Arc<AtomicBool>,
    /// The shared gain target of the app's own volume.
    app_volume: crate::app_volume::AppVolumeTarget,
    /// How the present stream rests and what says when it may.
    rest: paused_rest::Rest,
}

/// What:
///      `impl Output { ... }`.
///  Methods for the output pipeline.
/// Why:
///       Construction and per-track reconfiguration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Output { /* new, reconfigure, set_playing */ }
/// ```
impl Output {
    /// What:
    ///      `pub fn new(worker: Thread) -> Result<Output, PlayerError>`.
    ///  Initialise PipeWire,
    ///  build the loop/context/core,
    ///  and start the loop thread.
    ///  `worker` is the engine worker's thread handle,
    ///  taken by value (the caller hands us its own clone).
    /// Why:
    ///       One-time setup of the audio pipeline;
    ///  we keep `worker` so per-track callbacks can wake the worker on drain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static create(worker: WorkerRef): Output { ... }
    /// ```
    pub fn new(
        worker: Thread,
        app_volume: crate::app_volume::AppVolumeTarget,
    ) -> Result<Output, PlayerError> {
        // What:     `pw::init();`. Initialises the PipeWire library (global C setup). Safe
        //           to call; idempotent in practice.
        // Why:      Required before any other PipeWire call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pw.init();
        // ```
        pw::init();

        // What:     `let thread_loop = unsafe { ThreadLoopRc::new(Some("music-player-audio"), None)
        //           }.at_step("thread loop")?;`. `ThreadLoopRc::new` is an `unsafe fn` (its safety contract is about
        //           keeping the loop alive correctly, which the `Output` struct guarantees). `Some("music-player-
        //           audio")` names the thread; `None` = no extra properties. `.at_step("thread loop")` turns a
        //           `pw::Error` into our `PlayerError::Audio` that names the step; `?` returns early.
        // Why:      Create the background audio loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const threadLoop = new ThreadLoop("music-player-audio");
        // ```
        let thread_loop = unsafe { ThreadLoopRc::new(Some("music-player-audio"), None) }
            // What:     `.at_step("thread loop")` keeps a success and wraps a failure as `PlayerError::Audio` that
            //           names the step and shows the cause in its debug form.
            // Why:      Wrap the low-level error in our `Audio` variant.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // throws new PlayerError.Audio(`thread loop: ${e}`) on failure
            // ```
            .at_step("thread loop")?;

        // What:     `let context = ContextRc::new(&thread_loop, None).at_step("context")?;`. `ContextRc::new` takes
        //           a reference to anything loop-like (`&thread_loop` lends it) plus optional properties (`None`).
        //           Builds the refcounted context; a failure becomes the audio error that names the "context" step.
        // Why:      The root from which we connect to the server.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const context = new Context(threadLoop);
        // ```
        let context = ContextRc::new(&thread_loop, None).at_step("context")?;

        // What:     `let core = context.connect_rc(None).at_step("core connect")?`. `connect_rc` opens the session;
        //           `None` = default connection properties; a failure becomes the audio error that names the "core
        //           connect" step.
        // Why:      We need a `Core` to make streams.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const core = context.connect();
        // ```
        let core = context
            // What:     `Some(...)` hands over the connection's own properties (`None` would leave PipeWire's
            //           defaults, where the application's name is the program file's).
            // Why:      A mixer labels the player by the connection's application name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const core = context.connect(applicationProperties());
            // ```
            .connect_rc(Some(named_properties::of_the_application()))
            .at_step("core connect")?;

        // What:     `thread_loop.start();`. Spawns the loop's OS thread and begins
        //           processing. After this, callbacks can fire on that thread.
        // Why:      Bring the audio pipeline to life.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // threadLoop.start();
        // ```
        // A server that goes away reports it on the connection itself, before any stream says anything.
        let lost = Arc::new(AtomicBool::new(false));
        let core_listener =
            lost_reports::watch_connection(&core, Arc::clone(&lost), worker.clone());

        // Sinks, links and routes are heard on the same connection, before the stream is linked.
        let watched = Arc::new(output_watch::Watched::default());
        let (registry_listener, registry) =
            output_watch::listen(&core, &watched).at_step("registry")?;

        thread_loop.start();

        // What:     `let playing = Arc::new(AtomicBool::new(false));`. Build the shared
        //           play/pause flag, initially `false` (paused). `Arc::new` heap-allocates
        //           the cell and starts its reference count at 1; `AtomicBool::new(false)`
        //           is the initial value.
        // Why:      A brand-new output is silent until the engine says play.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const playing = { value: false };
        // ```
        let playing = Arc::new(AtomicBool::new(false));

        // What:     `Ok(Output { listener: None, stream: None, core, _context: context, thread_loop, playing, worker })`.
        //           Build the struct (no stream yet) and wrap in `Ok`. Field shorthand for
        //           `core`/`thread_loop`/`playing`/`worker`. Tail -> return.
        // Why:      Hand back the ready (but silent) output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Output(null, null, core, context, threadLoop, playing, worker);
        // ```
        return Ok(Output {
            _registry_listener: registry_listener,
            _registry: registry,
            watched,
            listener: None,
            stream: None,
            lost,
            flow: Arc::new(AtomicU8::new(lost_reports::STARTING)),
            _core_listener: core_listener,
            core,
            _context: context,
            thread_loop,
            playing,
            worker,
            meter: Arc::new(AudioMeter::new()),
            draining: Arc::new(AtomicBool::new(false)),
            app_volume,
            rest: paused_rest::Rest::default(),
        });
    }

    /// What:
    ///      `open` builds a playback stream of this format around the ring whose read end is in `ring`.
    /// Why:
    ///       Called per track and per seek with a new ring,
    ///      and after a loss with the ring that was playing,
    ///       so the next output goes on with the next sample.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// open(ring: RingHome, rate: number, channels: number, capacityFrames: number): void;
    /// ```
    pub fn open(
        &mut self,
        ring: &RingHome,
        rate: u32,
        channels: u16,
        capacity_frames: usize,
    ) -> Result<(), PlayerError> {
        let channels_usize = channels as usize;

        // The flag stays raised for the life of this output, so a stream built now would be closed as lost
        // at the engine's next look. A load or a seek can get here before that look: it is told now,
        // and the output is given up as one that was lost.
        if self.is_lost() {
            return Err(PlayerError::Audio("the sound output was lost".to_string()));
        }

        // What:     `self.draining.store(false, Ordering::Relaxed);`. A new stream starts a new track.
        // Why:      The end-of-track flag of the previous stream must not silence this stream's underrun count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.draining.value = false;
        // ```
        self.draining.store(false, Ordering::Relaxed);
        // Whether the stream is opened active comes from the play flag.
        let playing_now = self.playing.load(Ordering::Relaxed);

        // What:     `let guard = self.thread_loop.lock();`. Lock the audio loop: while held,
        //           the loop thread will not touch loop objects, so we can safely
        //           create/destroy streams. The returned `guard` UNLOCKS automatically when
        //           it goes out of scope (even on an early `?` return).
        // Why:      PipeWire requires the loop locked when mutating its objects from another
        //           thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = threadLoop.lock(); // released when it falls out of scope
        // ```
        let guard = self.thread_loop.lock();

        // What:     `self.listener = None;`. Drop the previous callback registration FIRST
        //           (it holds a raw pointer into the old stream).
        // Why:      Unregister before destroying the stream it points at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.listener?.unregister(); this.listener = null;
        // ```
        self.listener = None;

        // What:     `self.stream = None;`. Drop the previous stream (destroys the C object),
        //           now that no listener references it.
        // Why:      Replace it with a fresh stream below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stream = null;
        // ```
        self.stream = None;

        // What:     `LentRing::borrow` takes the read end out of its home; `let ... else` leaves when it is away.
        // Why:      The stream just closed has sent it home.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lent = LentRing.borrow(ring); if (!lent) throw new PlayerError();
        // ```
        let Some(lent) = LentRing::borrow(ring) else {
            return Err(PlayerError::Audio(
                "the last output has not given the sample ring back".to_string(),
            ));
        };
        // A fresh stream starts its own silence count; an opened paused stream rests at once.
        let silence = self.rest.begin(rate, playing_now);

        let process_data = ProcessData {
            ring: lent,
            channels: channels_usize,
            scratch: scratch_for(capacity_frames, channels_usize),
            playing: Arc::clone(&self.playing),
            worker: self.worker.clone(),
            meter: Arc::clone(&self.meter),
            draining: Arc::clone(&self.draining),
            watched: Arc::clone(&self.watched),
            silence,
            app_stage: monochromatic_sound_engine::AppVolumeStage::new(
                rate,
                self.app_volume.gain(),
            ),
            app_volume: self.app_volume.clone(),
        };

        // What:     `let stream = StreamRc::new(self.core.clone(), "music-player", properties! { ...
        //           }).at_step("stream new")?`. Create a new stream on our core, named "music-player", with media
        //           metadata. `properties! { *KEY => "val" }` builds the dictionary; the `*` dereferences each key
        //           constant. A failure becomes the audio error that names the "stream new" step.
        // Why:      A fresh stream to negotiate this track's format.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stream = new Stream(core, "music-player", { MEDIA_TYPE: "Audio", MEDIA_CATEGORY: "Playback", MEDIA_ROLE: "Music" });
        // ```
        let stream = StreamRc::new(
            self.core.clone(),
            "music-player",
            // What:     the stream's properties are built in a file of their own.
            // Why:      What a mixer reads stays in one place with the reason for each name.
            named_properties::of_the_stream(),
        )
        .at_step("stream new")?;

        // What:     `let listener = stream.add_local_listener_with_user_data(process_data).process(process_stream_bu
        //           ffer).register().at_step("listener")?`. Attach our state as the callback's user data, set the
        //           `process` callback to the named function `process_stream_buffer`, and register it (returns an
        //           owned `StreamListener`). The function receives `&StreamRef` and `&mut ProcessData`.
        // Why:      This callback is how PipeWire pulls samples from us in realtime.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listener = stream.onProcess(processData, (stream, pd) => { ...fill buffer... });
        // ```
        let lost = Arc::clone(&self.lost);
        // The old stream's listener is gone; the new stream has taken nothing yet,
        // or rests at once when it opens paused.
        let flow_start = if playing_now {
            lost_reports::STARTING
        } else {
            lost_reports::RESTING
        };
        self.flow.store(flow_start, Ordering::Release);
        let flow = Arc::clone(&self.flow);
        let to_wake = self.worker.clone();
        let watched = Arc::clone(&self.watched);
        let listener = stream
            .add_local_listener_with_user_data(process_data)
            // What:     `.process(process_stream_buffer)`. Register the realtime callback. `process_stream_buffer`
            //           takes the stream reference and the user data as parameters; the stream reference keeps its
            //           own name so it never shadows the `stream` being built here. This runs on PipeWire's thread;
            //           it must not block/allocate.
            // Why:      Feed the hardware buffer from our ring buffer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // (stream, pd) => { ... }
            // ```
            .process(process_stream_buffer)
            // A stream the server ended, or one that lost its connection, takes no more samples.
            .state_changed(move |stream_now, _data, old, new| {
                // The stream has a number once the server knows it.
                let node = stream_now.node_id();
                if node != pw::constants::ID_ANY {
                    let mut watch = watched.lock();
                    watch.own_node_is(node);
                    watched.note(&watch);
                }
                let woke_with_nowhere = flow.load(Ordering::Acquire) == lost_reports::WAKE_FAILED;
                lost_reports::note_state(&lost, &flow, &to_wake, &old, &new);
                // A woken stream that found a sink plays again; the old sink's doubt is gone with it.
                if woke_with_nowhere && matches!(new, pw::stream::StreamState::Streaming) {
                    let mut watch = watched.lock();
                    watch.forget_doubt();
                    watched.held.store(false, Ordering::Release);
                }
                // A stream left without its sink while in doubt may still hold buffers it filled before the
                // silence began; thrown away, they are not played on the sink it is linked to next.
                if matches!(new, pw::stream::StreamState::Paused)
                    && watched.held.load(Ordering::Acquire)
                    && let Err(error) = stream_now.flush(false)
                {
                    tracing::warn!(error = %error, "the buffers of a lost sound output were not thrown away");
                }
            })
            .register()
            .at_step("listener")?;

        // What:     `let mut info = AudioInfoRaw::new();`. Build the format descriptor. `mut`
        //           because we set fields next.
        // Why:      Describe the audio we will send.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const info = new AudioInfoRaw();
        // ```
        let mut info = AudioInfoRaw::new();

        // What:     `info.set_format(AudioFormat::F32LE);`. Interleaved 32-bit little-endian
        //           float samples. Sibling formats: `S16LE`, etc.
        // Why:      Our decoders output `f32`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // info.format = "F32LE";
        // ```
        info.set_format(AudioFormat::F32LE);

        // What:     `info.set_rate(rate);`. Samples per second for THIS track.
        // Why:      Per-track native rate; PipeWire resamples to the device.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // info.rate = rate;
        // ```
        info.set_rate(rate);

        // What:     `info.set_channels(channels as u32);`. Channel count; the API wants
        //           `u32`, so widen our `u16`.
        // Why:      Stereo/mono layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // info.channels = channels;
        // ```
        info.set_channels(channels as u32);

        // What:     `let values: Vec<u8> = PodSerializer::serialize(Cursor::new(Vec::new()), &Value::Object(Object {
        //           type_, id, properties: info.into() })).at_step("pod serialize")?.0.into_inner();`. Serialize the
        //           format object into bytes. `Value::Object` wraps an `Object` whose `type_` and `id` are SPA
        //           constants (object is a Format / EnumFormat). `info.into()` converts the `AudioInfoRaw` into the
        //           object's property list. `serialize(...)` returns `Result<(Cursor, ...)>`; `.at_step("pod
        //           serialize")` names the step on failure, `?` unwraps; `.0` takes the cursor; `.into_inner()`
        //           extracts the `Vec<u8>`.
        // Why:      Stream parameters must be passed as serialized pod bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const values = encodeFormatPod({ type: "Format", id: "EnumFormat", info });
        // ```
        let values: Vec<u8> = PodSerializer::serialize(
            Cursor::new(Vec::new()),
            &Value::Object(Object {
                // What:     `type_: pw::spa::sys::SPA_TYPE_OBJECT_Format`. The raw SPA
                //           constant marking this object as a "Format" object. `pw::spa::sys`
                //           is the raw C-binding submodule.
                // Why:      PipeWire identifies the object kind by this tag.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // type: SPA_TYPE_OBJECT_Format,
                // ```
                type_: pw::spa::sys::SPA_TYPE_OBJECT_Format,
                // What:     `id: pw::spa::sys::SPA_PARAM_EnumFormat`. Marks the parameter as
                //           the set of formats we can accept.
                // Why:      Stream negotiation reads `EnumFormat`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // id: SPA_PARAM_EnumFormat,
                // ```
                id: pw::spa::sys::SPA_PARAM_EnumFormat,
                // What:     `properties: info.into()`. `.into()` converts the `AudioInfoRaw`
                //           into the `Vec<Property>` the object wants.
                // Why:      The format fields become the object's properties.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // properties: infoToProps(info),
                // ```
                properties: info.into(),
            }),
        )
        .at_step("pod serialize")?
        .0
        .into_inner();

        // What:     `let Some(pod) = Pod::from_bytes(&values) else { return Err(...) };`. `Pod::from_bytes` returns
        //           `Option<&Pod>` (a borrowed view over `values`); `let ... else` returns our error when it is
        //           `None` and otherwise binds the `&Pod`.
        // Why:      `connect` takes pod references, not raw bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pod = Pod.fromBytes(values); if (!pod) throw new PlayerError("invalid format pod");
        // ```
        let Some(pod) = Pod::from_bytes(&values) else {
            return Err(PlayerError::Audio("invalid format pod".to_string()));
        };

        // What:     `let mut params = [pod];`. A fixed array of one pod reference; `mut`
        //           because `connect` takes `&mut [&Pod]`.
        // Why:      The parameter list for stream negotiation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const params = [pod];
        // ```
        let mut params = [pod];
        // An opened paused stream starts inactive, so it rests before any Play.
        let mut stream_flags =
            StreamFlags::AUTOCONNECT | StreamFlags::MAP_BUFFERS | StreamFlags::RT_PROCESS;
        if !playing_now {
            stream_flags |= StreamFlags::INACTIVE;
        }

        // What:     `stream.connect(Direction::Output, None, StreamFlags::AUTOCONNECT | StreamFlags::MAP_BUFFERS |
        //           StreamFlags::RT_PROCESS, &mut params).at_step("connect")?;`. Connect the stream as an output.
        //           `None` = auto-pick a target sink. The flags: AUTOCONNECT (link to a sink automatically),
        //           MAP_BUFFERS (memory-map buffers so our callback gets a byte slice), RT_PROCESS (run `process` on
        //           the realtime thread). `|` combines the bit flags. `&mut params` lends the param list. A failure
        //           becomes the audio error that names the "connect" step.
        // Why:      Start streaming audio at the negotiated format.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stream.connect("output", null, AUTOCONNECT | MAP_BUFFERS | RT_PROCESS, params);
        // ```
        stream
            .connect(Direction::Output, None, stream_flags, &mut params)
            .at_step("connect")?;

        // What:     `self.stream = Some(stream);`. Store the new stream (moves it into the
        //           struct; the C object it points to stays put, so the listener's pointer
        //           remains valid).
        // Why:      Keep it alive while playing this track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stream = stream;
        // ```
        self.stream = Some(stream);

        // What:     `self.listener = Some(listener);`. Store the registration so the
        //           callbacks stay active.
        // Why:      Dropping it would unregister the callback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.listener = listener;
        // ```
        self.listener = Some(listener);

        // What:     `drop(guard);`. Explicitly release the loop lock now (it would also
        //           release at end of scope; doing it here is clearer).
        // Why:      Let the audio loop resume processing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.unlock();
        // ```
        drop(guard);

        // What:     `Ok(producer)`. Return the WRITE half of the ring buffer. Tail -> return.
        // Why:      The engine pushes decoded samples into it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return producer;
        // ```
        return Ok(());
    }

    /// What:
    ///      `pub fn set_playing(&self, on: bool)`.
    ///  Flip the shared pause/play flag.
    ///           Takes `&self` (read-only borrow) because writing an atomic does NOT need exclusive access;
    ///  the cell handles concurrent writes.
    /// Why:
    ///       The engine calls this on pause/play so the realtime callback can react immediately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setPlaying(on: boolean): void { Atomics.store(playingFlag, 0, on ? 1 : 0); }
    /// ```
    pub fn set_playing(
        &self,
        on: bool,
    ) {
        // What:     `self.playing.store(on, Ordering::Relaxed);`. The atomic WRITE: store
        //           `on` into the shared flag. `Relaxed` matches the loose ordering used by
        //           the callback's `.load` (a lone flag needs no stronger guarantee).
        // Why:      Make the new state visible to the audio thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(playingFlag, 0, on ? 1 : 0);
        // ```
        self.playing.store(on, Ordering::Relaxed);
        // The flag is raised before the stream wakes, so its first callback already plays.
        if on {
            self.wake_stream();
        }
    }

    /// Lets a paused stream rest;
    /// asked at every engine look.
    pub fn rest_when_quiet(&self) {
        self.rest_stream_when_quiet();
    }

    /// What:
    ///      `pub fn set_draining(&self, on: bool)`.
    ///  Tell the output the decoder pushed the last frame of the track,
    ///  so the empty buffers that follow are not counted as underruns.
    ///  `reconfigure` clears it.
    /// Why:
    ///       The end of a track is silence by design;
    ///  counting it would make the underrun log cry wolf at every track change.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setDraining(on: boolean): void { Atomics.store(drainingFlag, 0, on ? 1 : 0); }
    /// ```
    pub fn set_draining(
        &self,
        on: bool,
    ) {
        // What:     `self.draining.store(on, Ordering::Relaxed);`. Atomic write of the flag.
        // Why:      Make the new state visible to the audio thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(drainingFlag, 0, on ? 1 : 0);
        // ```
        self.draining.store(on, Ordering::Relaxed);
    }

    /// Whether the output was just found to be pulled out;
    /// the stream stays silent from then on.
    pub fn take_pulled_out(&self) -> bool {
        return self.watched.take_pulled_out(&self.playing);
    }

    /// Whether the present stream takes samples,
    /// or waits for somewhere to play to.
    pub fn flow(&self) -> Flow {
        // While it is in doubt, a stream left without a sink is not yet one with nowhere to play;
        // a woken stream found to have nowhere is the answer a Play asked for.
        let stands = lost_reports::flow_of(&self.flow);
        if self.watched.held.load(Ordering::Acquire)
            && stands == Flow::Waiting
            && self.flow.load(Ordering::Acquire) != lost_reports::WAKE_FAILED
        {
            return Flow::Starting;
        }
        return stands;
    }

    /// Whether the server ended the stream or the connection,
    /// so no more samples are taken.
    pub fn is_lost(&self) -> bool {
        return self.lost.load(Ordering::Acquire);
    }

    /// What:
    ///      `pub fn meter_snapshot(&self) -> MeterSnapshot`.
    ///  Reads the underrun counters the realtime callback has written so far.
    /// Why:
    ///       The engine thread calls it once a second and logs what changed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// meterSnapshot(): MeterSnapshot { ... }
    /// ```
    pub fn meter_snapshot(&self) -> MeterSnapshot {
        return self.meter.snapshot();
    }
}

/// What:
///      `impl Drop for Output { ... }`.
///  Custom cleanup when an `Output` is dropped
///           (goes out of scope).
///  `Drop` is the destructor trait.
/// Why:
///       Stop the loop thread BEFORE the fields (stream/core/...) are destroyed,
///  so no realtime callback runs during teardown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Output { [Symbol.dispose]() { this.threadLoop.stop(); } }
/// ```
impl Drop for Output {
    /// What:
    ///      `fn drop(&mut self)`.
    ///  Runs once,
    ///  automatically,
    ///  at end of life.
    /// Why:
    ///       Stop the audio loop first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() { ... }
    /// ```
    fn drop(&mut self) {
        // What:     `self.thread_loop.stop();`. Stops the loop and joins its OS thread.
        //           After this no callbacks fire.
        // Why:      Make destroying the stream/core safe (no concurrent access).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.threadLoop.stop();
        // ```
        self.thread_loop.stop();
        // After this method returns, the struct fields drop in declaration order:
        // listener (unregister) -> stream (destroy) -> core -> context -> loop.
    }
}

/// How PipeWire says that an output is gone,
/// and why the output may change threads.
#[path = "output_pipewire_lost.rs"]
mod lost_reports;

/// How a paused stream rests.
#[path = "output_pipewire_rest.rs"]
mod paused_rest;

/// What:
///      `mod named_properties;` loads the next file as a part of this module.
/// Why:
///       The names the player gives the sound server are data with reasons of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as namedProperties from "./output_pipewire_named.ts";
/// ```
#[path = "output_pipewire_named.rs"]
mod named_properties;
/// The realtime callback and what it owns.
/// What:
///     `#[path = "..."]` names the file of the module;
/// `mod` compiles it as `output_watch`.
/// Why:
///     Listening to the registry is a subject of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as outputWatch from "./output_pipewire_watch";
/// ```
#[path = "output_pipewire_watch.rs"]
mod output_watch;

/// What:
///     `#[path = "..."]` names the file of the module;
///     `mod` compiles it as `realtime_callback`.
/// Why:
///     The function PipeWire calls for samples is a subject of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as realtimeCallback from "./output_pipewire_callback";
/// ```
#[path = "output_pipewire_callback.rs"]
mod realtime_callback;

/// The callback and its state,
/// used where a stream is built.
use realtime_callback::{
    ProcessData,
    process_stream_buffer,
};

/// Unit tests of the realtime scratch sizing,
/// in the sidecar file `output_pipewire_tests.rs`.
/// Role of the module:
/// the callback's scratch is allocated before the callback and never grown on the audio thread.
#[cfg(test)]
#[path = "output_pipewire_tests.rs"]
mod tests;

/// The tests against that private server.
#[cfg(test)]
#[path = "output_pipewire_private_server_tests.rs"]
mod private_server_tests;
