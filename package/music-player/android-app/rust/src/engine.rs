//! Native playback engine:
//!  the per-track primitive behind Kotlin's `AudioEngine`.
//! A single worker thread owns the decode `Source`,
//!  the SPSC ring producer,
//!  and the AAudio output stream,
//!  and processes `Command`s;
//!  the realtime AAudio callback only pops samples,
//!  gates on the play flag,
//!  applies volume,
//!  and advances the played-frame counter.
//!  Kotlin drives it over JNI and POLLS state from `Control`'s atomics (no native-to-JVM callbacks).
//!  Ports the desktop engine's ringbuf + worker model to AAudio;
//!  the queue/advance/shuffle stay in Kotlin's PlayerController.
//!
//! Threads,
//!  for a TypeScript reader:
//!  `Engine::new` starts a background worker
//! (`std::thread`).
//!  Kotlin (running on the JVM,
//!  calling in over JNI) talks to it two ways.
//!  Slow,
//!  owned-state commands (load a file,
//!  seek,
//!  quit) go down a one-way queue
//! (an `mpsc` channel:
//!  many senders,
//!  one receiver).
//!  Fast,
//!  per-sample knobs (play,
//! pause,
//!  volume,
//!  normalization gain) skip the queue and write shared ATOMIC fields in `Control` directly,
//!  so the next audio callback observes them with no round trip.
//! Unlike the desktop engine,
//!  there is NO callback into the caller:
//!  Kotlin polls the same `Control` atomics for position/duration/ended.
//!  The atomics are the entire shared surface;
//!  picture them as a small struct of values updated and read by three threads at once (JNI/main,
//!  the decode worker,
//!  the realtime AAudio callback) without a lock.

/// What:
///      `use std::os::fd::{BorrowedFd, RawFd};`.
///  Two file-descriptor types from the standard library's Unix fd module.
///  A "file descriptor" is the small integer the OS hands you to refer to an open file/socket/pipe.
///  `RawFd` is literally that integer (a bare `i32`) with NO ownership meaning:
///  holding one does not keep the file open and dropping one does not close it.
///           `BorrowedFd<'fd>` is a typed,
///  lifetime-tagged BORROW of an fd you do not own (you may use it but must not close it).
///  Sibling you might expect:
///           `OwnedFd`,
///  which DOES own the fd and closes it on drop;
///  we never construct one of those directly here,
///  we go through `std::fs::File` instead.
/// Why:
///       Kotlin passes the audio file's fd in as a plain integer over JNI;
///  we need `RawFd` to receive it and `BorrowedFd` to wrap it safely before duplicating.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RawFd = number; // the OS handle integer
/// type BorrowedFd = number; // same integer, but "do not close this yourself"
/// ```
use std::os::fd::{
    BorrowedFd,
    RawFd,
};

/// What:
///      `use std::sync::atomic::Ordering;`.
///  The enum that picks how strongly a given atomic access synchronizes with other threads.
///  Its variants include `Relaxed`,
///  `Acquire` and `Release`.
/// Why:
///       The handle publishes and reads `Control`'s atomic cells with an explicit ordering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JS Atomics operations also take an ordering argument.
/// ```
use std::sync::atomic::Ordering;

/// What:
///      `use std::sync::mpsc::{self, Sender};`.
///  The multi-producer/single-consumer channel:
///  a thread-safe one-way queue.
///  `Sender` is the push end;
///  the matching pop end is `Receiver` (we do not name it here because only the worker uses it,
///  inside `engine_worker`).
///  `self` also imports the `mpsc` module itself so we can call `mpsc::channel()` below.
/// Why:
///       The JNI/main thread sends slow,
///  owned-state `Command`s (load/seek/quit) to the worker thread through this queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a thread-safe queue; we keep only the Sender (push) end here.
/// ```
use std::sync::mpsc::{
    self,
    Sender,
};

/// What:
///      `use std::sync::Arc;`.
///  `Arc<T>` = "Atomically Reference-Counted" shared pointer:
///  a value of `T` lives on the heap,
///  and every `Arc` clone is another owner;
///  the `T` is freed only when the LAST `Arc` is dropped,
///  and the counter is updated atomically so clones can live on different threads.
///  Siblings the reader might expect:
///  `Rc<T>`,
///  the same idea but with a NON-atomic counter,
///           usable only within one thread (cheaper,
///  but would be rejected here because we cross threads);
///  `Box<T>`,
///  a single-owner heap pointer with no sharing.
/// Why:
///       The one `Control` struct must be shared by three threads at once,
///  so we wrap it in `Arc` and hand each thread its own clone of the pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no wrapper: a plain object reference is already shared and GC-freed.
/// ```
use std::sync::Arc;

/// What:
///      `use std::thread::{self, JoinHandle};`.
///  `thread::spawn`/`thread::Builder` start a worker;
///  a `JoinHandle<T>` lets us later wait for that worker to finish (and recover its return value of type `T`).
///  `self` imports the `thread` module itself so we can call `thread::Builder::new()`.
/// Why:
///       The engine runs decode/output on its own OS thread;
///  `Drop` joins it on exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JoinHandle ~ a Worker + a promise that resolves when the worker exits.
/// ```
use std::thread::{
    self,
    JoinHandle,
};

/// What:
///      `use crate::engine_worker;`.
///  Import a SIBLING MODULE in this same crate
///           (not a single name) so we can call `engine_worker::worker_run(...)` below.
///           `crate::` means "from the root of this crate" (this package).
/// Why:
///       `new` spawns the worker by handing the channel receiver and shared control to `worker_run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as engineWorker from "./engine_worker";
/// ```
use crate::engine_worker;

/// What:
///      `use crate::engine_worker::AudioOutput;`.
///      The interface the worker opens its output through.
/// Why:
///      The engine is built over whichever output it is given:
///      AAudio on the phone,
///      a stand-in in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioOutput } from "./engine_worker";
/// ```
use crate::engine_worker::AudioOutput;

/// What:
///      `use crate::error::PlayerError;`.
///  Import the crate's one unified error enum
///           (defined in `error.rs`) so this file can return and construct it.
/// Why:
///       `load` returns `Result<(), PlayerError>` and builds a `PlayerError` when the worker has gone away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "./error";
/// ```
use crate::error::PlayerError;

/// What:
///     `#[path = "engine_control.rs"] mod engine_control;`
///     declares the child module that holds the shared atomic state.
/// Why:
///     `Control` and `MILLIS_PER_SEC` live in their own file so each file stays within the code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as engineControl from "./engine_control";
/// ```
#[path = "engine_control.rs"]
mod engine_control;
/// What:
///     `pub(crate) use self::engine_control::{Control, MILLIS_PER_SEC};`
///     brings the shared state type and its constant back into the engine module.
/// Why:
///     Other modules still import them as `crate::engine::Control` and `crate::engine::MILLIS_PER_SEC`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Control, MILLIS_PER_SEC } from "./engine_control";
/// ```
pub(crate) use self::engine_control::{
    Control,
    MILLIS_PER_SEC,
};

/// What:
///     `#[path = "engine_command.rs"] mod engine_command;` declares the child module that holds the worker's commands.
/// Why:
///     The command enum lives in its own file so each file stays within the code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as engineCommand from "./engine_command";
/// ```
#[path = "engine_command.rs"]
mod engine_command;
/// What:
///     `pub(crate) use self::engine_command::Command;` brings the command enum back into the engine module.
/// Why:
///     Other modules still import it as `crate::engine::Command`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Command } from "./engine_command";
/// ```
pub(crate) use self::engine_command::Command;
/// What:
///     `#[path = "engine_quit.rs"] mod engine_quit;`
///     declares the child module that holds what dropping the engine does.
/// Why:
///     The destructor lives in its own file,
///     as the desktop engine names its quit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as engineQuit from "./engine_quit";
/// ```
#[path = "engine_quit.rs"]
mod engine_quit;
#[path = "engine_provider.rs"]
mod provider;

/// What:
///      `pub struct Engine { ... }`.
///  The main-thread handle to the engine,
///  i.e. the value that lives behind the JNI `jlong` Kotlin stores.
///  `pub` (fully public) because Kotlin's JNI glue constructs and calls it.
///  It holds the channel sender,
///  the worker's join handle,
///  the shared control,
///  and the play intent;
///           because the AAudio stream lives in the WORKER,
///  this handle contains nothing thread-bound and is therefore `Send` (movable across threads).
/// Why:
///       One owner object Kotlin can hold,
///  call methods on,
///  and drop to shut down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Engine {
///   tx: Sender<Command>;
///   worker: JoinHandle | null;
///   control: Control; // shared
///   playIntent: boolean;
/// }
/// ```
pub struct Engine {
    /// Where the loaded track's file lay when it was handed over,
    /// or nothing before the first load.
    /// `Option<PathBuf>` is `string | null` for a path.
    source_path: Option<std::path::PathBuf>,
    /// The track that plays and the one that can come next,
    /// each read into memory ahead of its decoder.
    read_ahead: crate::read_ahead::ReadAhead,
    /// Dropping this handle interrupts a provider that has no random access.
    provider_wakeup: Option<std::os::unix::net::UnixStream>,
    /// What:
    ///      `tx: Sender<Command>`.
    ///  The SEND end of the command channel.
    ///  `Sender<T>` is generic over the message type,
    ///  pinned here to `Command` via the `<Command>` type argument.
    /// Why:
    ///       `load`/`seek_to`/`drop` push commands to the worker through it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tx: Sender<Command>;
    /// ```
    tx: Sender<Command>,
    /// What:
    ///      `worker: Option<JoinHandle<()>>`.
    ///  The worker's join handle wrapped in `Option`.
    ///  `Option<T>` is Rust's null-safe "maybe a value" type:
    ///  it is either `Some(value)` or `None`.
    ///  `JoinHandle<()>` returns the unit type `()` (pronounced "unit",
    ///  Rust's "nothing" / `void`-like value),
    ///  meaning the worker thread produces no result.
    /// Why:
    ///       `Drop` calls `.take()` to MOVE the handle out (leaving `None`) so it can join the worker exactly once;
    ///  `Option` models "already joined".
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// worker: JoinHandle | null;
    /// ```
    worker: Option<JoinHandle<()>>,
    /// What:
    ///      `control: Arc<Control>`.
    ///  The shared control,
    ///  held through an `Arc` (the atomically reference-counted shared pointer from the imports).
    ///  This handle owns one of the several `Arc` clones;
    ///  the worker owns another.
    /// Why:
    ///       The main thread reads position/duration/playing/ended off this same shared
    ///           `Control` that the worker and callback write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// control: Control; // shared object reference
    /// ```
    control: Arc<Control>,
    /// What:
    ///      `play_intent: bool`.
    ///  A plain (non-atomic) boolean:
    ///  what Kotlin LAST asked
    ///           for (its `playWhenReady`),
    ///  distinct from whether the engine is actually sounding right now.
    ///  `bool` not `AtomicBool` because only this main-thread handle reads and writes it.
    /// Why:
    ///       Lets `play_when_ready` report intent even when,
    ///  say,
    ///  the track has ended
    ///           but the user never pressed pause.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// playIntent: boolean;
    /// ```
    play_intent: bool,
}

/// What became of a request to play the next track from the bytes held for it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum NextLoad {
    /// The held bytes became the playing track.
    Loaded,
    /// No whole held track waits for that token,
    /// so the caller opens the file itself.
    NotHeld,
    /// The held track cannot start,
    /// as a file that is not audio.
    Unplayable,
    /// The worker is gone.
    WorkerGone,
}

/// What:
///      `impl Engine { ... }`.
///  The handle's methods:
///  construction,
///  the JNI-facing control surface (load/play/pause/seek/volume/normalization),
///  and the pollers Kotlin reads (position/duration/is_playing/is_ended/play_when_ready).
/// Why:
///       Group everything Kotlin calls over JNI with the `Engine` type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Engine { /* new, load, play, pause, seekTo, ... pollers */ }
/// ```
impl Engine {
    /// What:
    ///      `pub fn new() -> Result<Engine, std::io::Error>` builds the engine that plays through AAudio.
    ///      `#[cfg(target_os = "android")]` compiles it for Android only,
    ///      where AAudio exists.
    /// Why:
    ///      The app's JNI entry asks for an engine without naming an output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): Engine { return Engine.spawnWithOutput(new AaudioOutput()); }
    /// ```
    #[cfg(target_os = "android")]
    pub fn new() -> Result<Engine, std::io::Error> {
        // What:     `return Engine::spawn_with_output(engine_worker::AaudioOutput);` passes the device's output.
        //           `AaudioOutput` has no fields, so writing its name makes the value.
        // Why:      This is the one place that picks the device.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Engine.spawnWithOutput(new AaudioOutput());
        // ```
        return Engine::spawn_with_output(engine_worker::AaudioOutput);
    }

    /// What:
    ///      `pub fn new()` on a host test build starts an engine over the test's stand-in output.
    /// Why:
    ///      The host tests call the JNI entries Kotlin calls,
    ///      and those entries create their engine through `Engine::new`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): Engine { return Engine.spawnWithOutput(new FakeSpeaker()); }
    /// ```
    #[cfg(all(test, not(target_os = "android")))]
    pub fn new() -> Result<Engine, std::io::Error> {
        // What:     `FakeSpeaker::default()` makes the stand-in output the engine's tests hear through.
        // Why:      The host has no AAudio; the test calls only state that needs no sound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Engine.spawnWithOutput(new FakeSpeaker());
        // ```
        return Engine::spawn_with_output(engine_worker::test_output::FakeSpeaker::default());
    }

    /// What:
    ///      `pub(crate) fn spawn_with_output<O>(output: O) -> Result<Engine, std::io::Error>`.
    ///  `<O>` is a type parameter for the output;
    ///  `AudioOutput + Send + 'static` says it opens outputs,
    ///      may move to the worker thread and borrows nothing.
    ///  The constructor.
    ///  Returns a `Result<Engine, std::io::Error>`:
    ///  Rust's two-channel "either it worked or it failed" type,
    ///  holding `Ok(Engine)` on success or `Err(io::Error)` on failure.
    ///  The only failure is the OS refusing to create the thread.
    /// Why:
    ///       Spawn the worker and hand back a ready-to-use handle,
    ///  surfacing the rare thread-spawn failure instead of crashing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static spawnWithOutput(output: AudioOutput): Engine { /* throws on OS thread-spawn failure */ }
    /// ```
    pub(crate) fn spawn_with_output<O: AudioOutput + Send + 'static>(
        output: O
    ) -> Result<Engine, std::io::Error> {
        // What:     `let control = Arc::new(Control::new());`. Inner first: `Control::new()`
        //           builds a fresh control value; `Arc::new(...)` is the WRAPPER
        //           CONSTRUCTOR that moves it onto the heap behind an atomic refcount so it
        //           can be shared across threads. `let` binds the result to `control`.
        // Why:      We need a shareable control because the worker thread also holds a
        //           clone of it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const control = new Control();
        // ```
        let control = Arc::new(Control::new());
        // What:     `let (tx, rx) = mpsc::channel::<Command>();`. Create the channel and
        //           DESTRUCTURE the returned pair into `tx` (the `Sender`) and `rx` (the
        //           `Receiver`). `::<Command>` is the "turbofish" pinning the message type.
        // Why:      `tx` stays on this handle; `rx` is handed to the worker so it can pop
        //           commands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [tx, rx] = makeChannel<Command>();
        // ```
        let (tx, rx) = mpsc::channel::<Command>();
        // What:     `let worker_control = Arc::clone(&control);`. `&control` BORROWS the
        //           `Arc` read-only (we are only lending it, not giving it away);
        //           `Arc::clone(...)` makes ANOTHER owning handle to the SAME heap
        //           `Control` (it bumps the refcount, it does NOT copy the `Control`).
        // Why:      The worker thread needs its own owning handle to the shared control;
        //           cloning the `Arc` is how two threads co-own one value.
        // Gotcha:   `Arc::clone` clones the POINTER, not the data. Both handles see the
        //           same mutations through the inner atomics.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const workerControl = control; // same shared object, no copy
        // ```
        let worker_control = Arc::clone(&control);
        // What:     `let worker = thread::Builder::new() .name("mp-engine".to_string())
        //           .spawn(move || engine_worker::worker_run(rx, worker_control, output))?;`. A
        //           builder chain: `Builder::new()` starts a configurable thread spec;
        //           `.name("mp-engine".to_string())` gives the OS thread a name (the
        //           `&str` literal is converted to an owned `String` via `.to_string()`,
        //           which the API requires); `.spawn(...)` actually starts it. The argument
        //           `move || engine_worker::worker_run(rx, worker_control)` is a CLOSURE
        //           (`move ||` = "take ownership of `rx` and `worker_control` and run this
        //           on the new thread"). `.spawn` returns a `Result`, and the trailing `?`
        //           is the PROPAGATION OPERATOR: on `Ok` it unwraps the `JoinHandle`, on
        //           `Err` it returns that error from `new` immediately.
        // Why:      All decode/output runs on this named worker thread; the `?` bubbles a
        //           thread-spawn failure up as `new`'s `Err`.
        // Gotcha:   `?` is an early-return-on-error, not a "maybe" operator like TS's
        //           optional chaining `?.`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const worker = startNamedWorker("mp-engine", () =>
        //   engineWorker.workerRun(rx, workerControl, output)); // throws on thread-spawn failure
        // ```
        let worker = thread::Builder::new()
            .name("mp-engine".to_string())
            .spawn(move || engine_worker::worker_run(rx, worker_control, output))?;
        // What:     `Ok(Engine { tx, worker: Some(worker), control, play_intent: false })`.
        //           `Engine { ... }` is a struct literal (with field shorthand for `tx` and
        //           `control`, whose variable names match the field names). `Some(worker)`
        //           wraps the join handle in the present variant of `Option` so `Drop` can
        //           later `.take()` it. `Ok(...)` wraps the whole `Engine` in the success
        //           variant of `Result`. No trailing `;`, so this is the tail expression
        //           and the return value.
        // Why:      Hand back a fully-built engine on the success channel.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Engine(tx, /* worker */ worker, control, /* playIntent */ false);
        // ```
        return Ok(Engine {
            source_path: None,
            read_ahead: crate::read_ahead::ReadAhead::default(),
            provider_wakeup: None,
            tx,
            worker: Some(worker),
            control,
            play_intent: false,
        });
    }

    /// What:
    ///      `pub(crate) fn load_with_token(&mut self, token: u64, fd: RawFd, play: bool, starting_gain: f32) -> Result<(), PlayerError>`.
    ///           `&mut self` is a MUTABLE BORROW of the engine (this method may change its fields,
    ///  here `play_intent`).
    ///  `token: u64` is the number the caller knows the track by;
    ///  `fd: RawFd` is the raw OS file-descriptor integer Kotlin passed over JNI;
    ///  `play: bool` says whether to start playing;
    ///  `starting_gain: f32` is the gain the new track begins at (32-bit float,
    ///      matching Kotlin's `Float`
    ///           and the realtime callback's `norm_gain`).
    ///           Returns `Result<(), PlayerError>`:
    ///  `Ok(())` (success carrying the unit value,
    ///  i.e. "nothing") or `Err(PlayerError)`.
    /// Why:
    ///       Receive Kotlin's fd,
    ///  duplicate it so the worker can own a copy,
    ///  and hand the file,
    ///      play intent and starting gain to the worker to open and (optionally) play.
    ///  The caller guarantees `fd >= 0` and that the fd is alive for this synchronous call (Kotlin is
    ///           inside the file descriptor's `use {}`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// load(fd: number, play: boolean, startingGain: number): void { /* throws PlayerError on worker-gone */ }
    /// ```
    /// Loads the track at `fd` under `token`,
    /// so the bytes held for that track ahead can become the playing ones.
    pub(crate) fn load_with_token(
        &mut self,
        token: u64,
        fd: RawFd,
        play: bool,
        starting_gain: f32,
    ) -> Result<(), PlayerError> {
        // What:     `let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };`. `unsafe { ... }`
        //           is a block where we promise the compiler we have manually upheld a
        //           safety rule it cannot check. Inside, `BorrowedFd::borrow_raw(fd)` wraps
        //           the raw integer fd into a typed BORROW (`BorrowedFd`) without taking
        //           ownership of it.
        // Why:      We only need to read the fd long enough to duplicate it; wrapping it as
        //           a borrow (not an owner) means we will NOT close Kotlin's original fd.
        //           The `unsafe` is required because the compiler cannot verify the fd is
        //           actually valid; the caller's contract (see the method's Why) provides
        //           the guarantee.
        // Gotcha:   `unsafe` does NOT turn off safety everywhere; it just lets you call a
        //           few operations the compiler trusts you to use correctly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const borrowed = fd; // "borrow": use it, but it is the JVM's to close
        // ```
        if fd < 0 {
            return Err(PlayerError::Unsupported(
                "invalid file descriptor".to_owned(),
            ));
        }
        let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };
        // What:     `let file = std::fs::File::from(borrowed.try_clone_to_owned()?);`. Inner
        //           first: `borrowed.try_clone_to_owned()` asks the OS to DUPLICATE the fd
        //           into a new OWNED one (`OwnedFd`), returning a `Result`; the trailing
        //           `?` unwraps the `OwnedFd` on success or returns the error from `load`.
        //           `std::fs::File::from(...)` then converts that `OwnedFd` into a
        //           `std::fs::File` (an owned file handle that closes the dup on drop).
        // Why:      The worker outlives this call and Kotlin will close the original fd, so
        //           we must hand the worker its OWN duplicated, owned file, not a borrow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = openFromDuplicatedFd(borrowed); // throws on dup failure
        // ```
        let file = std::fs::File::from(borrowed.try_clone_to_owned()?);
        // What:     `self.play_intent = play;`. A plain field assignment on the mutably
        //           borrowed engine: record whether the user wants playback.
        // Why:      So `play_when_ready` reports the latest intent even before the worker
        //           has finished loading.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.playIntent = play;
        // ```
        // Noted here, while the file is certainly open, for the day its card leaves.
        self.source_path =
            crate::files_on_a_leaving_volume::target_of(std::os::fd::AsRawFd::as_raw_fd(&file));
        self.play_intent = play;
        // What:     `.fetch_add(1, Ordering::Release)` adds one to the shared counter as one step.
        //           `.store(play, Ordering::Release)` then writes whether to play.
        // Why:      The count goes first, so the old output is silent before the new wish reaches it.
        //           The wish is written here and never by the worker, so a `play` or `pause`
        //           given while the worker is still opening the file is not overwritten.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.add(this.control.loadsRequested, 0, 1);
        // Atomics.store(this.control.playing, 0, play);
        // ```
        self.control.loads_requested.fetch_add(1, Ordering::Release);
        self.control.playing.store(play, Ordering::Release);
        // What:     `self.tx.send(Command::Load(file, starting_gain)) .map_err(PlayerError::engine_worker_gone)?;`.
        //           `Command::Load(file, starting_gain)` is a WRAPPER CONSTRUCTOR building the `Load`
        //           variant (it MOVES the owned `file` into the message). `self.tx.send(...)`
        //           returns a `Result` that errs only if the worker is gone. `.map_err(...)`
        //           takes the named function `PlayerError::engine_worker_gone` (it ignores the
        //           original error) and REPLACES any send error with a
        //           `PlayerError::Unsupported(...)` whose message is an owned `String`.
        //           The trailing `?` then propagates that converted error out of `load`.
        // Why:      Convert the channel's low-level send error into the engine's unified
        //           `PlayerError`, and bail out of `load` if the worker has already exited.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try {
        //   this.tx.send({ kind: "load", file, startingGain: starting_gain });
        // } catch {
        //   throw new PlayerError.Unsupported("engine worker gone");
        // }
        // ```
        // Read ahead from here on: a file that is in memory whole is closed.
        let metadata = file.metadata().ok();
        if metadata.as_ref().is_some_and(|info| return !info.is_file()) {
            // A provider pipe cannot satisfy the read-ahead drive's read_at calls.
            let (stream, cancel) = provider::Provider::new(file)?;
            self.read_ahead.forget_for_pipe();
            self.provider_wakeup = Some(cancel);
            self.tx
                .send(Command::Load(Box::new(stream), None, starting_gain))
                .map_err(PlayerError::engine_worker_gone)?;
            return Ok(());
        }
        self.provider_wakeup = None;
        let length = metadata.map(|found| return found.len());
        // What:     `self.read_ahead.play_file(token, file, length)` hands the open file to the
        //           read-ahead list, which keeps its identity beside it.
        // Why:      A second open of the same file finds these held bytes instead of reading the
        //           drive again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = this.readAhead.playFile(token, file, length);
        // ```
        let source = self.read_ahead.play_file(token, file, length);
        let held = source.held_file();
        self.tx
            .send(Command::Load(Box::new(source), held, starting_gain))
            .map_err(PlayerError::engine_worker_gone)?;
        // What:     `Ok(())`. `Ok(...)` wraps the success channel of `Result`, and `()` is
        //           the unit value ("nothing"). No trailing `;`, so this is the tail
        //           expression and the function's return value.
        // Why:      Signal "loaded successfully, no payload" to the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return; // success, no value
        // ```
        return Ok(());
    }

    /// Whether the loaded track still reads from a file under `folder`,
    /// a volume's mount folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// needsFilesUnder(folder: string): boolean
    /// ```
    pub fn needs_files_under(
        &self,
        folder: &std::path::Path,
    ) -> bool {
        // `as_deref` lends the path out of the option; `is_some_and` asks only when there is one.
        // A track that is in memory whole needs no file any more.
        if self.read_ahead.playing_is_whole() {
            return false;
        }
        return self.source_path.as_deref().is_some_and(|path| {
            return crate::files_on_a_leaving_volume::is_on_volume(path, folder);
        });
    }

    /// Takes the file of the track that can come next,
    /// read ahead once the playing file is whole.
    /// Answers whether the next track is held;
    /// a file refused for want of room is let go.
    pub(crate) fn hold_next_file(
        &mut self,
        token: u64,
        file: std::fs::File,
    ) -> bool {
        let metadata = file.metadata().ok();
        if metadata.as_ref().is_some_and(|info| return !info.is_file()) {
            return false;
        }
        let length = metadata.map(|found| return found.len());
        // What:     `self.read_ahead.hold_next_file(token, file, length)` lists the next held file
        //           under the open file's identity.
        // Why:      The estimate of the next track finds its held bytes too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.readAhead.holdNextFile(token, file, length);
        // ```
        return self.read_ahead.hold_next_file(token, file, length);
    }

    /// [`Engine::load_with_token`] over a drive a test gives,
    /// with the open file's identity when the test has one.
    #[cfg(test)]
    pub(crate) fn load_drive_with_token(
        &mut self,
        token: u64,
        drive: Box<dyn monochromatic_file_read_ahead::Drive>,
        length: Option<u64>,
        play: bool,
        starting_gain: f32,
        identity: Option<crate::read_ahead_held_file::FileIdentity>,
    ) -> Result<(), PlayerError> {
        self.source_path = None;
        self.provider_wakeup = None;
        self.play_intent = play;
        self.control.loads_requested.fetch_add(1, Ordering::Release);
        self.control.playing.store(play, Ordering::Release);
        let source = self
            .read_ahead
            .play_drive_with_identity(token, drive, length, identity);
        let held = source.held_file();
        self.tx
            .send(Command::Load(Box::new(source), held, starting_gain))
            .map_err(PlayerError::engine_worker_gone)?;
        return Ok(());
    }

    /// [`Engine::hold_next_file`] over any drive,
    /// for a test that imitates a slow or hanging storage.
    #[cfg(test)]
    pub(crate) fn hold_next_drive(
        &mut self,
        token: u64,
        drive: Box<dyn monochromatic_file_read_ahead::Drive>,
        length: Option<u64>,
    ) -> bool {
        return self.read_ahead.hold_next(token, drive, length);
    }

    /// Lets the file of the next track go.
    pub(crate) fn forget_next(&mut self) {
        self.read_ahead.forget_next();
    }

    /// Lets the next track go when its bytes are not whole in memory;
    /// a whole next track holds no file and stays.
    /// Answers whether a whole next track remains held.
    pub(crate) fn let_go_of_unfinished_next(&mut self) -> bool {
        return self.read_ahead.let_go_of_unfinished_next();
    }

    /// Whether all of the next track the caller holds under `token` is in memory.
    pub(crate) fn next_is_whole(
        &self,
        token: u64,
    ) -> bool {
        return self.read_ahead.whole_next_file(token).is_some();
    }

    /// Plays the next track from the whole bytes held for `token`,
    /// without opening or reading its file.
    pub(crate) fn load_next(
        &mut self,
        token: u64,
        play: bool,
        starting_gain: f32,
    ) -> NextLoad {
        let Some(held_next) = self.read_ahead.whole_next_file(token) else {
            return NextLoad::NotHeld;
        };
        // A file that cannot start must not take the playing place, as a descriptor open checks today.
        if !crate::opening_probe::can_start_held(&held_next) {
            return NextLoad::Unplayable;
        }
        let Some(source) = self.read_ahead.play_held_next(token) else {
            return NextLoad::NotHeld;
        };
        self.provider_wakeup = None;
        // All of it is in memory, so the playing track needs no file of its own.
        self.source_path = None;
        self.play_intent = play;
        self.control.loads_requested.fetch_add(1, Ordering::Release);
        self.control.playing.store(play, Ordering::Release);
        let held = source.held_file();
        if self
            .tx
            .send(Command::Load(Box::new(source), held, starting_gain))
            .is_err()
        {
            return NextLoad::WorkerGone;
        }
        return NextLoad::Loaded;
    }

    /// Plays the track that plays now again from its first byte,
    /// from the bytes already held for it,
    /// or answers nothing when they are not there to play again.
    pub(crate) fn play_again(
        &mut self,
        play: bool,
        starting_gain: f32,
    ) -> Option<Result<(), PlayerError>> {
        let source = self.read_ahead.play_again()?;
        self.play_intent = play;
        self.control.loads_requested.fetch_add(1, Ordering::Release);
        self.control.playing.store(play, Ordering::Release);
        let held = source.held_file();
        let sent = self
            .tx
            .send(Command::Load(Box::new(source), held, starting_gain))
            .map_err(PlayerError::engine_worker_gone);
        return Some(sent);
    }

    /// Whether every byte of the playing file is in memory.
    pub(crate) fn playing_is_whole(&self) -> bool {
        return self.read_ahead.playing_is_whole();
    }

    /// Fixes the room for a test,
    /// so that what fits and what does not is the same on every machine.
    #[cfg(test)]
    pub(crate) fn set_room_for_tests(
        &mut self,
        room: usize,
    ) {
        self.read_ahead.set_room(room);
    }

    /// The playing and the next held file,
    /// each with its token,
    /// for tests.
    #[cfg(test)]
    pub(crate) fn held(&self) -> [Option<(u64, monochromatic_file_read_ahead::HeldFile)>; 2] {
        return self.read_ahead.held();
    }

    /// What:
    ///      `pub fn play(&mut self)`.
    ///  A control method that takes a MUTABLE BORROW
    ///           (`&mut self`) because it changes `play_intent`.
    ///  No return type means it returns the unit value `()`.
    /// Why:
    ///       Resume playback:
    ///  the realtime callback un-gates on its next buffer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// play(): void { ... }
    /// ```
    pub fn play(&mut self) {
        // What:     `self.play_intent = true;`. Plain boolean field assignment.
        // Why:      Record that the user wants sound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.playIntent = true;
        // ```
        self.play_intent = true;
        // What:     `if ... .load(Ordering::Acquire)` reads the shared flag; the call inside queues a seek to the
        //           second already reached, ahead of the play.
        // Why:      After a read that failed, a play is a wish to try the file again from where the sound stopped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.control.readFailed) this.seekTo(this.positionSec());
        // ```
        if self.control.read_failed.load(Ordering::Acquire) {
            self.seek_to(self.position_sec());
        }
        // What:     `self.control.playing.store(true, Ordering::Release);`. `.store(true,
        //           Ordering::Release)` atomically WRITES `true` into the `playing`
        //           `AtomicBool`. `Ordering::Release` means "make all my earlier writes
        //           visible to any thread that later reads this with `Acquire`" (siblings:
        //           `Relaxed` gives no such guarantee, `Acquire` is the matching read side).
        // Why:      Flip the lock-free play gate the realtime callback reads; `Release`
        //           pairs with the callback's `Acquire` load so the callback sees a
        //           consistent state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.control.playing, 0, 1); // 1 = true
        // ```
        self.control.playing.store(true, Ordering::Release);
        // What:     `let _ = self.tx.send(Command::Play);` queues the word for the worker and drops the answer.
        // Why:      An output that would not open is tried at once; a worker that is gone plays nothing anyway.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.tx.send({ kind: "play" });
        // ```
        let _ = self.tx.send(Command::Play);
    }

    /// What:
    ///      `pub fn pause(&mut self)`.
    ///  The mirror of `play`:
    ///  a `&mut self` control method returning nothing.
    /// Why:
    ///       Pause:
    ///  the callback emits silence on its next buffer while KEEPING the audio already buffered (so resume is instant).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pause(): void { ... }
    /// ```
    pub fn pause(&mut self) {
        // What:     `self.play_intent = false;`. Plain boolean field assignment.
        // Why:      Record that the user wants silence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.playIntent = false;
        // ```
        self.play_intent = false;
        // What:     `self.control.playing.store(false, Ordering::Release);`. Atomically
        //           write `false` into the `playing` gate with `Release` ordering (same
        //           pairing as in `play`).
        // Why:      Tell the realtime callback to stop draining the ring on its next buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.control.playing, 0, 0); // 0 = false
        // ```
        self.control.playing.store(false, Ordering::Release);
    }

    /// What:
    ///      `pub fn seek_to(&self, position_sec: f64)`.
    ///  `&self` is a READ-ONLY BORROW
    ///           (this method does not mutate the engine;
    ///  it only sends a command).
    ///           `position_sec: f64` is the seek target in seconds (`f64`,
    ///  not `f32`,
    ///  for precision).
    ///  Returns nothing.
    /// Why:
    ///       Ask the worker to reposition the loaded track;
    ///  the worker re-flushes the ring buffer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekTo(positionSec: number): void { ... }
    /// ```
    pub fn seek_to(
        &self,
        position_sec: f64,
    ) {
        // The sought second is noted before the command is queued, so a reader straight after `seek_to` reports it.
        let clamped = if position_sec > 0.0 {
            position_sec
        } else {
            0.0
        };
        self.control
            .owed_seek_bits
            .store(clamped.to_bits(), Ordering::Release);
        self.control.seeks_requested.fetch_add(1, Ordering::AcqRel);
        // What:     `let _ = self.tx.send(Command::Seek(position_sec));`.
        //           `Command::Seek(position_sec)` is a WRAPPER CONSTRUCTOR building the
        //           `Seek` variant around the position. `self.tx.send(...)` returns a
        //           `Result`; `let _ =` DISCARDS it (the `_` is the throw-away binding).
        // Why:      A seek after the worker has exited is harmless, so the send error is not
        //           worth surfacing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { this.tx.send({ kind: "seek", positionSec }); } catch {}
        // ```
        let _ = self.tx.send(Command::Seek(position_sec));
    }

    /// What:
    ///      `pub fn set_volume(&self, volume: f32)`.
    ///  A read-only-borrow (`&self`) method taking `volume: f32` (a 32-bit float linear gain;
    ///  sibling `f64` would be needless precision for a volume knob).
    ///  Returns nothing.
    /// Why:
    ///       Set the user volume;
    ///  the callback multiplies every sample by it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setVolume(volume: number): void { ... }
    /// ```
    pub fn set_volume(
        &self,
        volume: f32,
    ) {
        // What:     `self.control.volume_bits.store(volume.to_bits(), Ordering::Relaxed);`.
        //           `volume.to_bits()` REINTERPRETS the `f32` as its raw `u32` bit-pattern
        //           (a conversion, not a numeric cast). `.store(..., Ordering::Relaxed)`
        //           atomically writes those bits into `volume_bits`; `Relaxed` because a
        //           volume change needs no happens-before relationship with other memory.
        // Why:      The cell stores bits, so we store the bit-pattern; `Relaxed` is the
        //           cheapest ordering and is correct for an independent scalar like volume.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.control.volumeBits, 0, f32ToBits(volume));
        // ```
        self.control
            .volume_bits
            .store(volume.to_bits(), Ordering::Relaxed);
    }

    /// What:
    ///      `pub fn set_normalization_gain(&self, gain: f32)`.
    ///  A read-only-borrow method taking an `f32` linear gain.
    ///  Unlike `set_volume`,
    ///      which writes its atomic at once,
    ///  this sends `Command::SetNormalizationGain(gain)` down the worker's command queue.
    /// Why:
    ///       A gain that arrives after its load goes through the same queue as the load,
    ///      so the load is handled first and cannot overwrite it,
    ///      while queue order keeps it behind the load it belongs to
    ///           and before any later load.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setNormalizationGain(gain: number): void {
    ///   this.tx.send({ kind: "setGain", gain }); // ignored if the worker is gone
    /// }
    /// ```
    pub fn set_normalization_gain(
        &self,
        gain: f32,
    ) {
        // What:     `let _ = self.tx.send(Command::SetNormalizationGain(gain));`.
        //           `Command::SetNormalizationGain(gain)` is a WRAPPER CONSTRUCTOR building that variant;
        //           `.send(...)` queues it for the worker. `let _ =` discards the send error, as `seek_to` does,
        //           because a gone worker means no track can play.
        // Why:      Put the late gain in the worker's ordered queue instead of writing the gain slot directly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { this.tx.send({ kind: "setGain", gain }); } catch {}
        // ```
        let _ = self.tx.send(Command::SetNormalizationGain(gain));
    }

    /// What:
    ///      `pub fn position_sec(&self) -> f64`.
    ///  A read-only-borrow poller returning the current playback position in seconds as an `f64` (the wide double;
    ///           sibling `f32` would lose precision for long-running positions).
    /// Why:
    ///       Kotlin polls this for the progress bar;
    ///  0 when nothing is loaded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// positionSec(): number { ... }
    /// ```
    pub fn position_sec(&self) -> f64 {
        // A seek the worker has not taken up yet is the position now: the track it belongs to may not have
        // published its frames, or the worker may not have applied the seek, so the plain frames read as 0.
        let requested = self.control.seeks_requested.load(Ordering::Acquire);
        let handled = self.control.seeks_handled.load(Ordering::Acquire);
        if requested > handled {
            return f64::from_bits(self.control.owed_seek_bits.load(Ordering::Acquire));
        }
        // What:     `let rate = self.control.rate.load(Ordering::Acquire);`. `.load(
        //           Ordering::Acquire)` atomically READS the sample rate. `Ordering::Acquire`
        //           means "and make visible all writes the writer published with a matching
        //           `Release`" (sibling `Relaxed` would not establish that ordering).
        // Why:      We need the rate to convert frames into seconds, and `Acquire` ensures
        //           we see a coherent set of `rate`/`start_frame`/`frames_played`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rate = Atomics.load(this.control.rate, 0);
        // ```
        let rate = self.control.rate.load(Ordering::Acquire);
        // What:     `if rate == 0 { return 0.0; }`. A plain guard: if no track is loaded
        //           (rate is the 0 sentinel), early-`return` the float `0.0`. `0.0` is an
        //           `f64` literal (a float, matching the return type, not the integer `0`).
        // Why:      Avoid dividing by zero and report "no position" cleanly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (rate === 0) return 0;
        // ```
        if rate == 0 {
            return 0.0;
        }
        // What:     `let frames = self.control.start_frame.load(Ordering::Acquire) +
        //           self.control.frames_played.load(Ordering::Acquire);`. Two atomic
        //           `.load(Ordering::Acquire)` reads (the seek base and frames played),
        //           added with plain `+`. Both use `Acquire` so the pair is coherent with
        //           the worker/callback's `Release` writes.
        // Why:      Absolute position = where the stream started (the seek target) plus how
        //           many frames have played since.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frames =
        //   Atomics.load(this.control.startFrame, 0) + Atomics.load(this.control.framesPlayed, 0);
        // ```
        let frames = self.control.start_frame.load(Ordering::Acquire)
            + self.control.frames_played.load(Ordering::Acquire);
        // What:     `frames as f64 / rate as f64`. `frames as f64` and `rate as f64` are
        //           explicit numeric CASTS from the unsigned 64-bit integers to `f64`
        //           floats (the `as` keyword); `/` is then floating-point division. No
        //           trailing `;`, so this is the tail expression and the return value.
        // Why:      Cast to float so the division yields fractional seconds, not truncated
        //           integer division.
        // Gotcha:   `as f64` on a `u64` can lose precision for astronomically huge frame
        //           counts, but real audio never reaches that range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return frames / rate; // both already floats in TS
        // ```
        return frames as f64 / rate as f64;
    }

    /// What:
    ///      `pub fn duration_sec(&self) -> f64`.
    ///  A read-only-borrow poller returning the loaded track's duration in seconds as an `f64`.
    /// Why:
    ///       Kotlin polls this for the progress bar's total length;
    ///  0 when unknown.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSec(): number { ... }
    /// ```
    pub fn duration_sec(&self) -> f64 {
        // What:     `self.control.duration_ms.load(Ordering::Acquire) as f64 /
        //           MILLIS_PER_SEC`. `.load(Ordering::Acquire)` atomically reads the
        //           duration in milliseconds; `as f64` CASTS that `u64` to a float; `/
        //           MILLIS_PER_SEC` divides by 1000.0 to get seconds. Tail expression, so
        //           it is the return value.
        // Why:      Convert the stored milliseconds into the seconds Kotlin's UI expects.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Atomics.load(this.control.durationMs, 0) / MILLIS_PER_SEC;
        // ```
        return self.control.duration_ms.load(Ordering::Acquire) as f64 / MILLIS_PER_SEC;
    }

    /// What:
    ///      `pub fn is_playing(&self) -> bool`.
    ///  A read-only-borrow poller returning a plain `bool`:
    ///  whether the engine is ACTUALLY sounding (playing and not yet ended),
    ///  which differs from `play_when_ready` (mere intent).
    /// Why:
    ///       Kotlin polls this to know if sound is really coming out right now.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isPlaying(): boolean { ... }
    /// ```
    pub fn is_playing(&self) -> bool {
        // What:     `self.control.playing.load(Ordering::Acquire) &&
        //           !self.control.ended.load(Ordering::Acquire)`. Two atomic
        //           `.load(Ordering::Acquire)` reads combined with `&&` (boolean AND). The
        //           `!` before the second is boolean NOT: "playing AND not ended". The third asks
        //           that a track is loaded (rate 0 means none), the fourth that the output has not been
        //           refused. Tail expression, so it is the return value.
        // Why:      A track that played to its end is "not playing" even though the play
        //           gate may still be set, so we AND in `!ended`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (
        //   Atomics.load(this.control.playing, 0) && !Atomics.load(this.control.ended, 0)
        // );
        // ```
        return self.control.playing.load(Ordering::Acquire)
            && !self.control.ended.load(Ordering::Acquire)
            && self.control.rate.load(Ordering::Acquire) != 0
            && !self.control.output_refused.load(Ordering::Acquire);
    }

    /// What:
    ///      `pub fn is_ended(&self) -> bool`.
    ///  A read-only-borrow poller returning a plain `bool`:
    ///  whether the loaded track has played through to its end.
    /// Why:
    ///       Kotlin's poller de-duplicates this into a single `onTrackEnded` callback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isEnded(): boolean { ... }
    /// ```
    pub fn is_ended(&self) -> bool {
        // What:     `self.control.ended.load(Ordering::Acquire)`. A single atomic
        //           `.load(Ordering::Acquire)` of the `ended` flag. Tail expression, so it
        //           is the return value.
        // Why:      Report whether the callback has marked the track finished.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Atomics.load(this.control.ended, 0);
        // ```
        return self.control.ended.load(Ordering::Acquire);
    }

    /// What:
    ///      `pub fn read_stopped(&self) -> bool` borrows the engine read-only (`&self`) and answers yes or no.
    /// Why:
    ///      Kotlin has to know that the sound stopped because the file could not be read:
    ///      decoding failed,
    ///      and the callback has played out what it had and taken its one pause.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readStopped(): boolean { return this.control.readFailed && !this.control.pauseForFailedRead; }
    /// ```
    pub fn read_stopped(&self) -> bool {
        return self.control.read_failed.load(Ordering::Acquire)
            && !self.control.pause_for_failed_read.load(Ordering::Acquire);
    }

    /// What:
    ///      `pub fn handled_load(&self) -> u64`,
    ///      the number of the last load the worker finished with.
    pub fn handled_load(&self) -> u64 {
        return self.control.handled_load.load(Ordering::Acquire);
    }

    /// What:
    ///      `pub fn failed_load(&self) -> u64`.
    ///  A read-only-borrow poller returning the sequence number of the most
    ///           recent queued load that the worker could not open for playback,
    ///  or 0 when none has failed.
    /// Why:
    ///       Kotlin compares it with the number of loads it has queued,
    ///  and reports the load failure
    ///           when the failed one is the load it is still waiting for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// failedLoad(): number { ... }
    /// ```
    pub fn failed_load(&self) -> u64 {
        // What:     `self.control.failed_load.load(Ordering::Acquire)`. One atomic load; tail expression.
        // Why:      Report the worker's last load failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Atomics.load(this.control.failedLoad, 0);
        // ```
        return self.control.failed_load.load(Ordering::Acquire);
    }

    /// How many times so far the output stayed away long enough for the app to be told.
    /// Kotlin compares it with the count it saw last.
    pub fn output_failures(&self) -> u64 {
        return self.control.output_failures.load(Ordering::Acquire);
    }

    /// Whether the latest attempt to open the output was refused.
    pub fn output_missing(&self) -> bool {
        return self.control.output_refused.load(Ordering::Acquire);
    }

    /// Whether the failure last counted followed a play,
    /// a seek or a load,
    /// so that someone waits for the answer.
    pub fn output_failure_was_asked(&self) -> bool {
        return self.control.output_failure_asked.load(Ordering::Acquire);
    }
}

/// What:
///      `#[cfg(test)] #[path = "engine_tests.rs"] mod tests;` attaches the sibling file of tests,
///      compiled by the test runner only.
/// Why:
///      The handle and its worker thread are driven together over a stand-in output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // engine.test.ts
/// ```
#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
