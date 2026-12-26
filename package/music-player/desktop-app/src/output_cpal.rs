//! cpal output (macOS CoreAudio / Windows WASAPI):
//!  the thin cross-platform-audio boundary,
//!  the non-Linux counterpart to `output_pipewire.rs`.
//!  It exposes the SAME `Output` surface the engine already drives (`Output::new`,
//! `Output::reconfigure`,
//!  `Output::set_playing`),
//!  so nothing outside this file changes between platforms.
//!
//! Mental model for a TypeScript reader:
//!  cpal is a small Rust library that talks to the operating system's audio engine (CoreAudio on macOS,
//!  WASAPI on Windows,
//!  both reached through one cpal API).
//!  We pick the default output device,
//!  and per track we open an output "stream" at that track's sample rate.
//!  cpal calls a callback on a realtime thread whenever the speakers need more samples;
//!  that callback copies samples out of a lock-free queue (the ring buffer) into the buffer cpal hands us.
//!  We give the WRITE end of that queue back to the engine,
//!  just like the PipeWire backend does.
//!
//! Unlike the PipeWire path,
//!  the bytes cpal hands us are ALREADY `f32` (it asks us for the sample type),
//!  so there is no little-endian byte conversion and no scratch buffer:
//!  we pop straight into cpal's buffer.
//!
//! `cpal::Stream` is `!Send` on both macOS and Windows (it keeps a non-thread-safe handle),
//!  so `Output` is created,
//!  used,
//!  and dropped entirely on the engine's controller thread;
//!  only the realtime callback runs elsewhere,
//!  and it touches only the ring-buffer consumer it was given.
//!  Stopping is automatic:
//!  dropping the `Stream` (on reconfigure,
//!  or when `Output` drops) stops and disposes it,
//!  so no manual `Drop` impl is needed (the PipeWire path needed one only to order its background-loop teardown).

/// What:
///      `use std::sync::atomic::{AtomicBool, Ordering};`.
///  `AtomicBool` is a `bool`
///           that can be read/written from multiple threads WITHOUT a lock (the hardware
///           makes the access indivisible).
///  `Ordering` says how strictly the access is ordered against other memory operations;
///  siblings range from `Relaxed`
///           (loosest) to `SeqCst` (strictest).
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
///  cloning bumps a thread-safe counter,
///  and the inner `T` is freed
///           when the last clone drops.
///  Sibling:
///  `Rc<T>`,
///  the same idea but NOT thread-safe (single-thread only).
/// Why:
///       One `AtomicBool` must live in two places at once (the `Output` on the engine
///           thread and the realtime callback on cpal's thread);
///  `Arc` lets both hold a clone of one shared cell.
///  `Rc` would not compile because the cell crosses a thread boundary.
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
///  Sibling you might expect:
///  `JoinHandle`,
///  which OWNS the thread and can wait for it;
///  `Thread` is just a wake-able handle.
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
///      `use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};`.
///  These are TRAITS
///           (interfaces):
///  importing them brings their methods into scope.
///  `HostTrait` gives `default_output_device`;
///  `DeviceTrait` gives `build_output_stream`;
///           `StreamTrait` gives `play`.
///  In Rust a trait's methods are callable only when the trait is in scope.
/// Why:
///       We call all three method families below,
///  so all three traits must be imported even though we never name the trait types directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: TS methods don't need their interface imported to be callable
/// ```
use cpal::traits::{
    DeviceTrait,
    StreamTrait,
};
/// What:
///     `HostTrait` gives `default_output_device` on the systems that do not use Windows' own reads.
/// Why:
///     The Windows branch picks the concrete endpoint through `output_cpal_windows.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HostTrait } from "cpal";
/// ```
#[cfg(not(target_os = "windows"))]
use cpal::traits::HostTrait;

/// What:
///      `use cpal::{BufferSize, StreamConfig};`.
///  `StreamConfig` is the struct describing a stream (channel count,
///  sample rate,
///  buffer size).
///  `BufferSize` is an enum:
///  `Default` (let the OS audio engine pick) or `Fixed(n)`.
///  The sample rate is a plain `u32`:
///  cpal 0.18 made `SampleRate` a `u32` TYPE ALIAS
///           (cpal 0.15 had a `SampleRate(u32)` newtype),
///  so it is neither imported nor wrapped anymore.
/// Why:
///       We build one `StreamConfig` per track to open the output stream at that
///           track's native rate and channel count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BufferSize, StreamConfig } from "cpal";
/// ```
use cpal::{
    BufferSize,
    StreamConfig,
};

/// What:
///      `use ringbuf::traits::{Consumer, Split};`.
///  These TRAITS bring methods into scope:
///  `Split::split` (cut a ring buffer into a producer and a consumer half)
///           and `Consumer::pop_slice` (drain samples out).
/// Why:
///       We split the buffer and the callback pops from the consumer half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: importing interfaces to unlock .split()/.popSlice()
/// ```
use ringbuf::traits::Consumer;

/// The kinds of report a stream's error callback gets.
use cpal::ErrorKind;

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
use monochromatic_sound_engine::MeterSnapshot;
/// Imports the error type that the output returns on failure.
use crate::error::PlayerError;
/// How a stream stands.
use monochromatic_sound_engine::Flow;

/// What:
///      `pub const FILL_FRAMES_FLOOR: usize = 2_048;`.
///  An upper bound,
/// in frames,
/// of the audio that can still be on its way to the speakers after the ring ran empty
///           (about 43 ms at 48 kHz).
///  The PipeWire backend uses the same number as the smallest buffer it hands over per callback.
/// Why:
///       The controller waits this long before it rebuilds the stream at the end of a track whose successor needs
///  another sample rate,
/// so the last frames are not cut off.
///  The device buffer here is smaller,
/// so the wait is conservative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILL_FRAMES_FLOOR = 2048;
/// ```
pub const FILL_FRAMES_FLOOR: usize = 2_048;

/// What:
///     `matches!` answers whether the value is one of the listed forms;
///     `!` negates it.
///     A glitch,
///     a refused real-time priority and a change the system followed by itself
///     (macOS moving its default-output stream) leave the stream playing;
///     every other report ends it.
/// Why:
///     Windows ends the stream when the default device changes (`StreamInvalidated`) or goes
///     (`DeviceNotAvailable`),
///     macOS pauses it when no device is left,
///     ALSA stops its thread;
///     each needs a new stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endsStream = (kind: ErrorKind): boolean => !["xrun", "realtimeDenied", "deviceChanged"].includes(kind);
/// ```
fn ends_stream(kind: ErrorKind) -> bool {
    return !matches!(kind, ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged);
}

/// What an error that may mean a pull-out leaves for the engine's thread to look into.
/// What:
///     `u8` is a small whole number (not `u32`):
/// the three states fit,
/// and an atomic of it exists.
/// Why:
///     The error callback runs on the sound system's thread and may only note what it saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTHING = 0, ROUTE_ENDED = 1, DEVICE_NOT_AVAILABLE = 2;
/// ```
const NOTHING: u8 = 0;
/// The stream or its route ended or changed.
const ROUTE_ENDED: u8 = 1;
/// The device itself is not available.
const DEVICE_NOT_AVAILABLE: u8 = 2;

/// What:
///     `Option<u8>` is "a note or nothing".
/// Why:
///     Dropouts and refused priorities leave the device where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteFor(kind: ErrorKind): number | undefined
/// ```
fn note_for(kind: ErrorKind) -> Option<u8> {
    // What:     `match` picks by the variant; `|` is "or", `_` every other one.
    //           `Some(x)` is "there is one", `None` "there is none".
    // Why:      Three kinds can follow a pulled plug.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kind) { ... }
    // ```
    return match kind {
        ErrorKind::DeviceNotAvailable => Some(DEVICE_NOT_AVAILABLE),
        ErrorKind::StreamInvalidated | ErrorKind::DeviceChanged => Some(ROUTE_ENDED),
        _ => None,
    };
}

/// Whether the output a stream was opened on was pulled out.
/// Where a device's name outlives it (ALSA's `default`),
/// only the error can say;
/// elsewhere the device is gone when the system no longer lists it.
/// What:
///     `Option<&str>` is a borrowed text or nothing;
/// `Option<&[String]>` is a borrowed list of owned texts,
/// or nothing when unreadable.
/// Why:
///     A pure function of what was seen,
/// so it is tested without a device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pulledOut(note: number, namesOutlive: boolean, openedOn: string | undefined, present: string[] | undefined): boolean
/// ```
fn pulled_out(
    note: u8,
    names_outlive_devices: bool,
    opened_on: Option<&str>,
    present: Option<&[String]>,
) -> bool {
    // What:     `let ... else` returns early when there is no list; `?` would need an Option return.
    // Why:      An unreadable device list is unknown, not empty, so it pauses nothing on every system.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (present === undefined) return false;
    // ```
    let Some(present) = present else {
        return false;
    };
    if names_outlive_devices {
        return note == DEVICE_NOT_AVAILABLE;
    }
    // What:     `is_some_and` asks only when there is a name; `.iter().any(...)` is TS's `.some(...)`.
    // Why:      An unknown name proves nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openedOn !== undefined && !present.includes(openedOn);
    // ```
    return opened_on.is_some_and(|old| return !present.iter().any(|name| return name == old));
}

/// What:
///     `enum AudioService` is the Windows Audio service's state when an output was opened or judged:
///     either running with its process id,
///     or not running.
/// Why:
///     A restarted service has another process id,
///     and a stopped one has none;
///     both mean a missing device was not pulled out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AudioService = { running: true; pid: number } | { running: false };
/// ```
#[cfg(any(target_os = "windows", test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AudioService {
    /// The service runs under this process id.
    Running(u32),
    /// The service is not running (stopped or starting or stopping).
    NotRunning,
}

/// Whether the Windows Audio service is another process now,
/// or not running.
/// What:
///     `Option<AudioService>` is unknown when it could not be read.
/// Why:
///     A device gone while the service restarted was not pulled out,
///     so the music goes on when the output is back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceRestarted(opened: AudioService | undefined, now: AudioService | undefined): boolean
/// ```
#[cfg(any(target_os = "windows", test))]
fn service_restarted(
    opened: Option<AudioService>,
    now: Option<AudioService>,
) -> bool {
    return match now {
        Some(AudioService::NotRunning) => true,
        Some(AudioService::Running(pid)) => match opened {
            Some(AudioService::Running(before)) => before != pid,
            _ => false,
        },
        None => false,
    };
}

/// Whether a Windows endpoint notification is about the console output moving.
/// Why:
///     Only the render console default matters to the player's output;
///     other flows and roles leave the sound where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultOutputChanged(isRender: boolean, isConsole: boolean): boolean { return isRender && isConsole; }
/// ```
#[cfg(any(target_os = "windows", test))]
fn default_output_changed(
    is_render: bool,
    is_console: bool,
) -> bool {
    return is_render && is_console;
}

/// What:
///     `Option<String>` is an owned text or nothing.
///     `.ok()?` turns an error into nothing and leaves.
///     `.id()` asks the device for its lasting name,
///     `.to_string()` prints it.
/// Why:
///     The name of what plays now is compared with the list later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultOutputName(): string | undefined
/// ```
#[cfg(not(target_os = "windows"))]
fn default_output_name() -> Option<String> {
    return Some(cpal::default_host().default_output_device()?.id().ok()?.to_string());
}

/// What:
///      `pub struct Output { ... }`.
///  Owns the cpal output.
///  Fields:
///           - `device: cpal::Device`.
///  The default output device,
///  OWNED and kept so each `reconfigure` can build a fresh stream on it.
///           - `stream: Option<cpal::Stream>`.
///  The current output stream,
///  or `None`
///             before the first track.
///  `Option<T>` is Rust's "value or nothing" (it has no `null`);
///  sibling `Some(x)` carries a value.
///           - `playing: Arc<AtomicBool>`.
///  The MASTER play/pause flag,
///  cloned into each new stream's callback so the flag survives track changes.
///           - `worker: Thread`.
///  The engine worker's thread handle,
///  cloned into each callback so it can `unpark()` the worker on drain.
/// Why:
///       Mirrors the PipeWire `Output` field-for-field in PURPOSE so the engine sees one identical type.
///  `cpal::Device`/`Stream` replace the PipeWire core/context/loop because cpal manages those internally.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Output { device: AudioDevice; stream: AudioStream | null; playing: { value: boolean }; worker: WorkerRef; }
/// ```
pub struct Output {
    /// What the stream was opened on,
    /// by its lasting name.
    opened_on: Option<String>,
    /// The Windows Audio service when the stream was opened.
    #[cfg(target_os = "windows")]
    opened_service: Option<AudioService>,
    /// Set by Windows' notification callback when the default output moved.
    #[cfg(target_os = "windows")]
    default_changed: Arc<AtomicBool>,
    /// The registered default-change callback;
    /// unregisters when the output drops.
    #[cfg(target_os = "windows")]
    _default_watch: windows::DefaultWatch,
    /// What the error callback noted;
    /// the stream is silent until it is looked into.
    noted: Arc<AtomicU8>,
    /// What:
    ///      `device: cpal::Device`.
    ///  The chosen output device (speakers/DAC),
    ///  owned by this struct.
    ///  Sibling you might expect:
    ///  a borrowed `&Device`,
    ///  but we OWN it so it outlives every stream we build.
    /// Why:
    ///       `build_output_stream` is a method on the device;
    ///  keeping it lets per-track `reconfigure` reopen a stream without re-querying.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// device: AudioDevice;
    /// ```
    device: cpal::Device,
    /// What:
    ///      `stream: Option<cpal::Stream>`.
    ///  The live stream,
    ///  or `None`.
    ///  Dropping the `Stream` stops audio,
    ///  so replacing this field is how we tear a track's stream down.
    /// Why:
    ///       Recreated per track at that track's native rate/channels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stream: AudioStream | null;
    /// ```
    stream: Option<cpal::Stream>,
    /// Raised by the stream's error callback when the system took the device away.
    lost: Arc<AtomicBool>,
    /// What:
    ///      `playing: Arc<AtomicBool>`.
    ///  The shared play/pause flag (master copy).
    ///           `set_playing` writes it from the engine thread;
    ///  each callback reads a clone.
    /// Why:
    ///       One shared cell keeps engine and audio thread in sync across track changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// playing: { value: boolean };
    /// ```
    playing: Arc<AtomicBool>,
    /// What:
    ///      `worker: Thread`.
    ///  The engine worker's thread handle,
    ///  kept so each new stream's callback (built in `reconfigure`) gets a clone.
    /// Why:
    ///       The callback uses it to `unpark()` the worker when the ring buffer drains,
    ///           so the worker refills the freed space.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// worker: WorkerRef;
    /// ```
    worker: Thread,
}

/// What:
///      `impl Output { ... }`.
///  The methods for the cpal output.
/// Why:
///       Construction and per-track reconfiguration,
///  same surface as PipeWire.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Output { /* new, reconfigure, set_playing */ }
/// ```
impl Output {
    /// What:
    ///      `pub fn new(worker: Thread) -> Result<Output, PlayerError>`.
    ///  Pick the default output device and build a silent (stream-less) `Output`.
    ///  `worker` is the engine worker's thread handle,
    ///  taken by value (the caller hands us its own clone).
    ///  `Result<T, E>` is Rust's typed success-or-failure (no exceptions);
    ///  siblings `Ok(T)` and `Err(E)`.
    /// Why:
    ///       One-time setup;
    ///  we keep `worker` so per-track callbacks can wake the worker on drain.
    ///  Matches the PipeWire `new` signature exactly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static create(worker: WorkerRef): Output { ... } // throws on failure
    /// ```
    pub fn new(worker: Thread) -> Result<Output, PlayerError> {
        // What:     `let host = cpal::default_host();`. The "host" is the audio API
        //           backend; cpal exposes one default per OS (CoreAudio on macOS, WASAPI
        //           on Windows).
        // Why:      Devices are enumerated through a host.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const host = cpal.defaultHost();
        // ```
        let host = cpal::default_host();

        // What:     `let device = host.default_output_device().ok_or_else(|| ...)?;`.
        //           `default_output_device()` returns `Option<Device>` (`Some` with the
        //           system default, or `None` if there is no output). `.ok_or_else(|| ...)`
        //           turns `None` into an `Err(PlayerError)`, building the message lazily
        //           via the closure `|| ...`. `?` unwraps the `Ok`/returns the `Err`
        //           early. `.to_string()` allocates an owned `String` from the `&str`
        //           literal because `PlayerError::Audio` holds an owned `String`, not a
        //           borrowed `&str` (the error outlives this call).
        // Why:      No output device means we cannot play; surface it as our error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const device = host.defaultOutputDevice();
        // if (!device) throw new PlayerError("audio: no default output device");
        // ```
        #[cfg(target_os = "windows")]
        let device = windows::default_output_device(&host)
            .ok_or_else(|| return PlayerError::Audio("no default output device".to_string()))?;
        #[cfg(not(target_os = "windows"))]
        let device = host
            .default_output_device()
            .ok_or_else(|| return PlayerError::Audio("no default output device".to_string()))?;
        #[cfg(target_os = "windows")]
        let default_changed = Arc::new(AtomicBool::new(false));
        #[cfg(target_os = "windows")]
        let default_watch = windows::watch_default(worker.clone(), Arc::clone(&default_changed))
            .ok_or_else(|| return PlayerError::Audio("no default output watch".to_string()))?;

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

        // What:     `Ok(Output { device, stream: None, playing, worker })`. Construct the
        //           struct (no stream yet) and wrap it in the success variant `Ok`.
        //           `stream: None` is the "no value yet" case of `Option`. Field shorthand
        //           for `device`/`playing`/`worker`. No trailing `;`, so this is the tail
        //           expression that the function returns.
        // Why:      Hand back the ready (but silent) output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Output(device, null, playing, worker);
        // ```
        return Ok(Output {
            opened_on: None,
            #[cfg(target_os = "windows")]
            opened_service: None,
            #[cfg(target_os = "windows")]
            default_changed,
            #[cfg(target_os = "windows")]
            _default_watch: default_watch,
            noted: Arc::new(AtomicU8::new(NOTHING)),
            device,
            stream: None,
            lost: Arc::new(AtomicBool::new(false)),
            playing,
            worker,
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
        _capacity_frames: usize,
    ) -> Result<(), PlayerError> {
        // What:     `self.stream = None;`. Drop the previous stream by overwriting the
        //           field with the empty `Option`. Dropping a `cpal::Stream` stops and
        //           disposes it.
        // Why:      Stop the old track's audio before opening the new stream, and free its
        //           callback (which holds the OLD consumer) so the new buffer is the only
        //           one feeding the device.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stream?.stop(); this.stream = null;
        // ```
        self.stream = None;

        // The stream just closed has sent the read end home; each stream gets a fresh lost flag.
        let Some(mut lent) = LentRing::borrow(ring) else {
            return Err(PlayerError::Audio("the last output has not given the sample ring back".to_string()));
        };
        self.lost = Arc::new(AtomicBool::new(false));
        let lost = Arc::clone(&self.lost);
        let lost_wake = self.worker.clone();
        self.noted = Arc::new(AtomicU8::new(NOTHING));
        let noted = Arc::clone(&self.noted);
        let silenced = Arc::clone(&self.noted);
        #[cfg(target_os = "windows")]
        {
            self.opened_on = self.device.id().ok().map(|id| return id.id().to_string());
            self.opened_service = windows::audio_service();
        }
        #[cfg(not(target_os = "windows"))]
        {
            self.opened_on = default_output_name();
        }

        // What:     `let config = StreamConfig { channels, sample_rate: rate, buffer_size: BufferSize::Default };`.
        //           Build the stream description. `channels` is field shorthand (the `u16`
        //           count). `sample_rate: rate` assigns the raw `u32` directly, because
        //           cpal 0.18's `sample_rate` field is the `SampleRate = u32` type alias
        //           (cpal 0.15 needed `SampleRate(rate)` to wrap it). `BufferSize::Default`
        //           lets the OS audio engine choose the callback buffer size (sibling:
        //           `BufferSize::Fixed(n)`).
        // Why:      Open the device at THIS track's native rate/channels; the OS audio
        //           engine (CoreAudio on macOS, WASAPI on Windows) sample-rate-converts to
        //           the hardware clock, so the engine never resamples (mirrors PipeWire's
        //           transparent resampling).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const config = { channels, sampleRate: rate, bufferSize: "default" };
        // ```
        let config = StreamConfig {
            channels,
            sample_rate: rate,
            buffer_size: BufferSize::Default,
        };

        // What:     `let playing = Arc::clone(&self.playing);`. `&self.playing` lends the
        //           field read-only; `Arc::clone` makes another handle to the SAME shared
        //           flag (bumps the reference count, does not copy the bool).
        // Why:      The callback (next) reads pause/play decisions the engine makes on the
        //           other thread through this clone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const playing = this.playing; // same shared box
        // ```
        let playing = Arc::clone(&self.playing);

        // What:     `let worker = self.worker.clone();`. Clone the worker thread handle (a
        //           reference-count bump, not a new thread).
        // Why:      The callback uses it to `unpark()` the worker after draining, so the
        //           worker refills the freed buffer space.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const worker = this.worker;
        // ```
        let worker = self.worker.clone();

        // What:     `let stream = self.device.build_output_stream(config, move |data, _| { ... }, move |err| { ... }, None).map_err(...)?;`.
        //           Open an output stream. `config` is passed BY VALUE (cpal 0.18 changed
        //           `build_*_stream` to take `StreamConfig` by value, and the type is
        //           `Copy`, so the move is a cheap bit-copy; cpal 0.15 took `&config`).
        //           The first closure is the REALTIME data callback (cpal calls it to fill
        //           `data: &mut [f32]`); `move` makes it OWN the captured
        //           `consumer`/`playing`/`worker`. The second closure is the error
        //           callback. `None` is the optional timeout (sibling `Some(Duration)`).
        //           cpal infers the sample type as `f32` from the `data: &mut [f32]`
        //           parameter. `.map_err(|e| ...)` converts a `BuildStreamError` into our
        //           `PlayerError`; `?` returns early on failure.
        // Why:      This stream + its realtime callback are how the OS audio engine
        //           (CoreAudio/WASAPI) pulls samples from us, exactly like PipeWire's
        //           `process` callback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stream = device.buildOutputStream(config,
        //   (data) => { /* fill data from the ring buffer */ },
        //   (err) => { console.error("cpal stream error:", err); });
        // ```
        let stream = self
            .device
            .build_output_stream(
                config,
                // What:     `move |data: &mut [f32], _: &cpal::OutputCallbackInfo| { ... }`.
                //           The realtime callback. `|...|` is a closure (anonymous
                //           function); `move` transfers ownership of the captured variables
                //           into it. `data: &mut [f32]` is the hardware buffer to fill
                //           (interleaved `f32`, already the right sample type). `_` ignores
                //           the timing-info arg. This runs on the OS audio realtime thread
                //           (CoreAudio on macOS, WASAPI on Windows), so it must NOT
                //           allocate, lock, or block.
                // Why:      Copy decoded samples from the ring buffer into the speaker
                //           buffer (or silence when paused/underrun).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // (data, _info) => { /* fill data from the ring buffer */ }
                // ```
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    // What:     `let is_playing = playing.load(Ordering::Relaxed);`.
                    //           `.load(...)` is the atomic READ of the shared flag;
                    //           `Relaxed` is the loosest ordering (we only need the value
                    //           read indivisibly, no ordering against other memory, which
                    //           is correct for a lone flag).
                    // Why:      Decide, on the realtime thread, whether to feed real audio
                    //           or silence this cycle.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const isPlaying = Atomics.load(playingFlag, 0) !== 0;
                    // ```
                    let is_playing = playing.load(Ordering::Relaxed) && silenced.load(Ordering::Acquire) == NOTHING;

                    // What:     `let got = if is_playing { consumer.pop_slice(data) } else { 0 };`.
                    //           When playing, `pop_slice(data)` pops up to `data.len()`
                    //           samples straight into the speaker buffer and returns how
                    //           many were available (a `usize`). When paused, pop NOTHING
                    //           (`0`) so the buffered audio is preserved for a seamless
                    //           resume. `data` is `&mut [f32]`, lent to the popper.
                    // Why:      Pausing must stop draining the buffer at once; otherwise the
                    //           ~1 second already queued keeps playing (the pause-delay bug
                    //           the PipeWire path also guards).
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const got = isPlaying ? consumer.popSlice(data) : 0;
                    // ```
                    let got = if is_playing {
                        match lent.consumer.as_mut() {
                            Some(consumer) => consumer.pop_slice(data),
                            None => 0,
                        }
                    } else {
                        0
                    };

                    // What:     `if got > 0 { worker.unpark(); }`. When we popped at least
                    //           one sample we freed ring-buffer space; `unpark()` wakes the
                    //           engine worker (or leaves a one-shot permit if it is not
                    //           parked yet) so it decodes more. `unpark` is wait-free (an
                    //           atomic plus a wake): no lock, no allocation, safe in this
                    //           realtime callback.
                    // Why:      Backpressure signal that lets the worker BLOCK when the
                    //           buffer is full instead of busy-looping.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (got > 0) worker.postWakeUp();
                    // ```
                    if got > 0 {
                        worker.unpark();
                    }

                    // What:     `for s in data[got..].iter_mut() { *s = 0.0; }`. `data[got..]`
                    //           is the SLICE from index `got` to the end (range indexing,
                    //           not valid TS syntax). `iter_mut` yields mutable references
                    //           `s`; `*s = 0.0` writes through each reference. When paused
                    //           `got` is `0`, so this zeroes the WHOLE buffer: pure silence.
                    // Why:      Output silence for the unfilled tail (underrun) and while
                    //           paused, instead of stale/garbage samples.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // for (let i = got; i < data.length; i++) data[i] = 0;
                    // ```
                    for s in data[got..].iter_mut() {
                        *s = 0.0;
                    }
                },
                // What:     `move |err| { tracing::error!(error = %err, "cpal stream error"); }`.
                //           The error callback. `move` owns nothing it needs to keep;
                //           `|err|` binds the `cpal::StreamError`. `%err` logs the error's
                //           Display as a structured event.
                // Why:      Surface device-loss / overrun errors without crashing playback.
                //           Fires only on rare stream errors, never in the hot path, so the
                //           log write is acceptable here.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // (err) => { logger.error(`cpal stream error: ${err}`); }
                // ```
                move |err| {
                    tracing::error!(error = %err, "cpal stream error");
                    if let Some(note) = note_for(err.kind()) {
                        noted.fetch_max(note, Ordering::AcqRel);
                        lost_wake.unpark();
                    }
                    if ends_stream(err.kind()) {
                        lost.store(true, Ordering::Release);
                        lost_wake.unpark();
                    }
                },
                // What:     `None`. The optional stream timeout; `None` means "no timeout"
                //           (sibling `Some(Duration::from_millis(n))`).
                // Why:      We want the stream to wait indefinitely for buffers.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // undefined // no timeout
                // ```
                None,
            )
            // What:     `.map_err(|e| PlayerError::Audio(format!("build stream: {e:?}")))`.
            //           Transform an `Err(BuildStreamError)` into our
            //           `Err(PlayerError::Audio(...))`. `|e| ...` is a closure; `format!`
            //           builds an owned `String`; `{e:?}` uses the error's Debug
            //           formatting. `Ok` values pass through untouched.
            // Why:      Flatten cpal's error type into our one app-wide error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // throws new PlayerError(`build stream: ${e}`) on failure
            // ```
            .map_err(|e| return PlayerError::Audio(format!("build stream: {e:?}")))?;

        // What:     `stream.play().map_err(|e| ...)?;`. `play()` starts the stream (cpal
        //           streams are created paused). It returns `Result<(), PlayError>`;
        //           `.map_err` wraps any failure as our error and `?` returns it early.
        //           `()` is the empty "unit" value (like `void`).
        // Why:      Begin pulling samples; without this the callback never fires.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stream.play(); // throws on failure
        // ```
        stream
            .play()
            .map_err(|e| return PlayerError::Audio(format!("stream play: {e:?}")))?;

        // What:     `self.stream = Some(stream);`. Store the new stream in the field,
        //           wrapping it in `Some` (the "has a value" case of `Option`). Moving it
        //           in keeps it alive while this track plays.
        // Why:      Dropping the stream would stop audio; the struct must own it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stream = stream;
        // ```
        self.stream = Some(stream);

        // What:     `return Ok(producer)`. Wrap the WRITE half of the ring buffer in the success
        //           variant and return it from the function.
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
    ///       The engine calls this on pause/play so the realtime callback reacts immediately.
    ///  Identical to the PipeWire backend's method.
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
    }

    /// What:
    ///      `pub fn set_draining(&self, _on: bool)`.
    ///  Accepts the end-of-track hint and ignores it.
    /// Why:
    ///       The PipeWire backend uses the hint to keep the end of a track out of its underrun count;
    ///  this backend counts no underruns,
    /// so there is nothing to silence.
    ///  The method keeps the engine's call compiling on macOS and Windows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setDraining(_on: boolean): void {}
    /// ```
    pub fn set_draining(
        &self,
        _on: bool,
    ) {
    }

    /// Whether the output was just found to be pulled out;
    /// the stream stays silent from then on.
    pub fn take_pulled_out(&mut self) -> bool {
        // What:     `load` reads Windows' default-change notice without writing while all is well.
        // Why:      A concrete endpoint stream does not follow the default by itself,
        //           so Windows' own notice ends this stream and opens the new default.
        #[cfg(target_os = "windows")]
        if self.default_changed.load(Ordering::Acquire) {
            self.default_changed.store(false, Ordering::Release);
            self.lost.store(true, Ordering::Release);
            self.noted.store(ROUTE_ENDED, Ordering::Release);
        }
        let note = self.noted.load(Ordering::Acquire);
        if note == NOTHING {
            return false;
        }
        // What:     The active output endpoints' names now, or nothing when they cannot be read.
        // Why:      The old device is looked for among them;
        //           an unreadable list is unknown and pauses nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const present = listOutputNames(); // string[] | undefined
        // ```
        #[cfg(target_os = "windows")]
        let present = windows::output_ids();
        #[cfg(not(target_os = "windows"))]
        let present: Option<Vec<String>> = cpal::default_host()
            .output_devices()
            .ok()
            .map(|devices| return devices.filter_map(|device| return device.id().ok().map(|id| return id.to_string())).collect());
        let pulled = pulled_out(note, cfg!(target_os = "linux"), self.opened_on.as_deref(), present.as_deref());
        // What:     Compares the service's process id read when the stream opened with one read now.
        // Why:      A device gone while the audio service restarted or stopped was not pulled out.
        #[cfg(target_os = "windows")]
        let pulled = pulled && !service_restarted(self.opened_service, windows::audio_service());
        if pulled {
            self.playing.store(false, Ordering::Release);
        }
        #[cfg(not(target_os = "windows"))]
        {
            // A system that moved the stream itself (CoreAudio) now plays on the new default.
            self.opened_on = default_output_name();
        }
        self.noted.store(NOTHING, Ordering::Release);
        tracing::info!(note, pulled, "what became of the sound output");
        return pulled;
    }

    /// These systems report a stream that stops,
    /// so an open one is taken to flow.
    pub fn flow(&self) -> Flow {
        return Flow::Flowing;
    }

    /// Whether the system ended the stream,
    /// so no more samples are taken.
    pub fn is_lost(&self) -> bool {
        // Windows' default-change notice ends a concrete endpoint stream too.
        #[cfg(target_os = "windows")]
        if self.default_changed.load(Ordering::Acquire) {
            return true;
        }
        return self.lost.load(Ordering::Acquire);
    }

    /// What:
    ///      `pub fn meter_snapshot(&self) -> MeterSnapshot`.
    ///  Returns zeroed counters:
    /// this output does not count underruns yet.
    /// Why:
    ///       Keeps the engine's report call compiling on macOS and Windows without
    ///           claiming a measurement this platform does not make.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// meterSnapshot(): MeterSnapshot { return emptyMeterSnapshot(); }
    /// ```
    pub fn meter_snapshot(&self) -> MeterSnapshot {
        return MeterSnapshot::default();
    }
}

/// What:
///     `#[path = "output_cpal_windows.rs"] mod windows;` loads the Windows-only reads and notification.
/// Why:
///     The concrete default endpoint,
///     the service's process id and Windows' own default-change
///     notice need the Win32 bindings,
///     which only Windows builds have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as windows from "./output_cpal_windows";
/// ```
#[cfg(target_os = "windows")]
#[path = "output_cpal_windows.rs"]
mod windows;

/// Which reports end a stream.
#[cfg(test)]
#[path = "output_cpal_tests.rs"]
mod tests;
