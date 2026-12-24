//! Engine:
//!  the worker-thread front door.
//!  `Engine::spawn` starts a background thread running `run`,
//!  which owns a `Controller` (the real playback state,
//!  in `controller.rs`) and drives it from the command channel.
//!
//! Threads,
//!  for a TypeScript reader:
//!  `Engine::spawn` starts a background worker
//! (`std::thread`).
//!  The UI talks to it through a one-way queue of `Command`s
//! (an `mpsc` channel:
//!  many senders,
//!  one receiver).
//!  The worker replies by calling an `on_update` callback the UI supplied.
//!  The PipeWire output runs its OWN thread internally;
//!  the controller thread only decodes and pushes samples into the ring buffer the output hands back.

/// What:
///      `use std::sync::atomic::{AtomicBool, Ordering};`.
///  The one-boolean lock that records whether the worker's death was already reported,
///  and the memory ordering that swaps it.
/// Why:
///       several threads can send commands;
///  only the first failed send logs a warning and tells the window playback stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In JS one thread runs the event loop, so a plain boolean is enough.
/// let reportedStopped = false;
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// What:
///      `use std::sync::{Arc, Mutex};`.
///  `Arc` shares one value between the UI thread,
///  the worker and off-UI senders;
///  `Mutex` lets only one thread call the UI callback at a time.
///  Siblings:
///  `Rc` is single-threaded and `RefCell` has no thread safety.
/// Why:
///       the update callback must survive the worker thread so a failed command can still tell the window playback stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS closures are shared freely and there is no thread lock.
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// What:
///      `use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};`.
///  The multi-producer/single-consumer channel:
///  `Sender` pushes,
///  `Receiver` pops,
///           `TryRecvError` reports "empty" vs "all senders gone".
///  `self` also imports the `mpsc` module itself (for `mpsc::channel()`).
/// Why:
///       The UI thread sends `Command`s to this worker thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a thread-safe queue split into a Sender (push) and a Receiver (tryPop)
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    Sender,
    TryRecvError,
};

/// What:
///      `use std::thread::{self, JoinHandle, Thread};`.
///  `thread::spawn` starts a worker;
///  a `JoinHandle` lets us wait for it to finish;
///  a `Thread` is a cheap,
///           cloneable HANDLE to a running thread (it wraps an internal `Arc`),
///  used here only to call `.unpark()` on the worker.
///  Sibling you might expect:
///  there is no separate "thread id" type you'd pass around;
///  `Thread` is that handle.
/// Why:
///       The engine runs on its own thread,
///  and other threads need a `Thread` handle to wake it from a park (see `park_timeout` in `run`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JoinHandle ~ a Worker + exit promise; Thread ~ a WorkerRef you can post "wake" to
/// ```
/// Import the once-only flag of a quit and the threads' own paths.
use std::cell::Cell;
/// Import what a quit does.
use self::engine_quit::{
    ENGINE_END_WAIT,
    PlaceAtQuit,
    QuitStage,
    wait_for_the_engine,
};
/// Import the thread types.
use std::thread::{
    self,
    JoinHandle,
    Thread,
};

/// What:
///      `use std::time::Duration;`.
///  A span of time (here,
///  a sleep interval).
/// Why:
///       We sleep briefly when idle to avoid busy-spinning the CPU.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
///      `use crate::command::{Command, Update};`.
///  The UI->engine and engine->UI message enums.
/// Why:
///       The channel carries `Command`s;
///  the callback delivers `Update`s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command, Update } from "./command";
/// ```
use crate::command::{
    Command,
    Update,
};

/// What:
///      `use crate::controller::Controller;`.
///  The playback state machine.
/// Why:
///       `run` builds one and forwards commands/audio pumping to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from "./controller";
/// ```
use crate::audio_meter::MeterReporter;
/// Imports the controller that the worker thread owns.
use crate::controller::Controller;
/// Imports the call that raises the decode thread's scheduling priority.
use crate::thread_priority::raise_current_thread_for_decode;

/// What:
///      `use crate::peakcache::CacheHandle;`.
///  The synchronous handle to the peak-cache actor.
/// Why:
///       `run` opens the production cache (`CacheHandle::open`) and injects it into the controller,
///  so the controller constructor stays test-friendly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheHandle } from "./peakcache";
/// ```
use crate::peakcache::CacheHandle;

/// What:
///      `use crate::output::Output;`.
///  The PipeWire output (FFI boundary).
/// Why:
///       `run` tries to create one and hands it to the controller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Output } from "./output";
/// ```
use crate::output::Output;

/// What:
///      `use crate::error::PlayerError;`.
///  The one error type all fallible functions of this crate return.
/// Why:
///       An audio setup reports why no output could start,
///  and `run` turns that error into the `Update::AudioUnavailable` message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "./error";
/// ```
use crate::error::PlayerError;

/// What:
///      `type AudioSetup = Box<dyn FnOnce(Thread) -> Result<Output, PlayerError> + Send>;`.
///  The callable that starts audio on the worker thread:
///  it asks rtkit for the decode priority and opens the platform output.
///  Its siblings a reader might expect are `Rc<dyn ...>` for one thread only and a generic type parameter,
///  but the callable crosses into the spawned worker and is only called once.
/// Why:
///       The worker takes it as a value so a test can hold that step back with a gate
///  and prove the first queue does not wait for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AudioSetup = (worker: WorkerRef) => Output;
/// ```
type AudioSetup = Box<dyn FnOnce(Thread) -> Result<Output, PlayerError> + Send>;

/// What:
///      `struct UpdateRelay { callback, reported_stopped }`.
///  The UI callback shared by the worker and every command sender,
///  plus the flag that limits the worker-gone warning and update to the first failed send.
/// Why:
///       the callback used to live only inside the worker's `Controller`;
///  when that worker panicked it went away with it,
///  so a failed send could neither log once nor tell the window playback stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UpdateRelay { callback; reportedStopped = false; }
/// ```
struct UpdateRelay {
    /// What:
    ///      `callback: Mutex<Box<dyn Fn(Update) + Send>>`.
    ///  The UI callback behind a lock so the worker and an off-UI sender do not call it at once.
    ///  Siblings:
    ///  `Rc<dyn Fn>` is single-threaded,
    ///  and an unguarded `Box` cannot be shared across threads.
    /// Why:
    ///       one owner keeps the callback alive after the worker thread has gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// callback: (update: Update) => void;
    /// ```
    callback: Mutex<Box<dyn Fn(Update) + Send>>,
    /// What:
    ///      `reported_stopped: AtomicBool`.
    ///  True once a failed command has logged the dead worker and sent the paused update.
    ///  Siblings:
    ///  a plain `bool` cannot be changed by two threads at once.
    /// Why:
    ///       a dead worker makes every later send fail;
    ///  without the flag each such send would repeat the warning and the update.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportedStopped: boolean;
    /// ```
    reported_stopped: AtomicBool,
}

/// Methods of `UpdateRelay`.
impl UpdateRelay {
    /// What:
    ///      `fn new(callback: Box<dyn Fn(Update) + Send>) -> UpdateRelay`.
    ///  Wrap the callback in a shared relay that has not reported a dead worker yet.
    /// Why:
    ///       the engine,
    ///  the worker and its senders all point at one relay.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function makeRelay(callback) { return { callback, reportedStopped: false }; }
    /// ```
    fn new(callback: Box<dyn Fn(Update) + Send>) -> UpdateRelay {
        // What:     `return UpdateRelay { callback: Mutex::new(callback), reported_stopped: AtomicBool::new(false) };`.
        //           Wrap the callback in a mutex and initialise the flag to false.
        // Why:      neither the worker nor a sender has reported a failure yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { callback, reportedStopped: false };
        // ```
        return UpdateRelay {
            callback: Mutex::new(callback),
            reported_stopped: AtomicBool::new(false),
        };
    }

    /// What:
    ///      `fn send(&self, update: Update)`.
    ///  Call the UI callback under the mutex.
    /// Why:
    ///       delivering an update is the relay's one job.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// send(update) { this.callback(update); }
    /// ```
    fn send(
        &self,
        update: Update,
    ) {
        // What:     `let callback = match self.callback.lock() { Ok(guard) => guard, Err(poisoned) => poisoned.into_inner() };`.
        //           Lock the callback; a poisoned lock still yields the guard.
        // Why:      the callback stays usable even if a panic happened while it was called.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const callback = this.callback;
        // ```
        let callback = match self.callback.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        // What:     `(*callback)(update);`. Call the boxed callback through the guard.
        // Why:      hand the update to the UI or the test channel.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // callback(update);
        // ```
        (*callback)(update);
    }

    /// What:
    ///      `fn report_worker_stopped(&self)`.
    ///  Log the first failed command and send `Update::Playing(false)` once.
    /// Why:
    ///       the window must stop claiming playback when the worker is gone,
    ///  and later drops log only at debug level.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportWorkerStopped() {
    ///   if (this.reportedStopped) { logger.debug('worker already gone'); return; }
    ///   this.reportedStopped = true;
    ///   logger.warn('worker gone; command dropped');
    ///   this.send({ kind: 'playing', on: false });
    /// }
    /// ```
    fn report_worker_stopped(&self) {
        // What:     `if self.reported_stopped.swap(true, Ordering::SeqCst) { ...; return; }`.
        //           Mark the stop as reported and learn whether it was already reported.
        // Why:      only the first failed send warns and updates the window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.reportedStopped) { logger.debug('worker already gone'); return; }
        // this.reportedStopped = true;
        // ```
        if self.reported_stopped.swap(true, Ordering::SeqCst) {
            tracing::debug!("engine worker is already gone; the command was dropped");
            return;
        }
        // What:     `tracing::warn!("...");`. Log the first failed command.
        // Why:      a dead worker now has a log line instead of silence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // logger.warn('engine worker thread is gone; the command was dropped and playback is marked paused');
        // ```
        tracing::warn!(
            "engine worker thread is gone; the command was dropped and playback is marked paused"
        );
        // What:     `self.send(Update::Playing(false));`. Tell the window playback is not playing.
        // Why:      the window must stop showing a playing state over a dead worker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.send({ kind: 'playing', on: false });
        // ```
        self.send(Update::Playing(false));
    }
}

/// What:
///      `fn panic_payload(payload: &(dyn std::any::Any + Send)) -> String`.
///  Turn a joined worker thread's panic payload into text a log line can show.
/// Why:
///       `JoinHandle::join` hands back the panic as an untyped box;
///  the log line needs the message it carried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function panicPayload(error: unknown): string { return error instanceof Error ? error.message : String(error); }
/// ```
fn panic_payload(payload: &(dyn std::any::Any + Send)) -> String {
    // What:     `if let Some(text) = payload.downcast_ref::<&str>() { return (*text).to_string(); }`.
    //           A literal panic message is stored as `&str`, copied into an owned `String` here.
    // Why:      most `panic!` calls carry text that the log should show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof error === 'string') return error;
    // ```
    if let Some(text) = payload.downcast_ref::<&str>() {
        return (*text).to_string();
    }
    // What:     `if let Some(text) = payload.downcast_ref::<String>() { return text.clone(); }`.
    //           A formatted panic message is stored as an owned `String`, cloned for the log.
    // Why:      `panic!("{}", value)` produces a `String` payload.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error instanceof Error) return error.message;
    // ```
    if let Some(text) = payload.downcast_ref::<String>() {
        return text.clone();
    }
    // What:     `return "non-text panic payload".to_string();`. Fallback for any other payload.
    // Why:      the log line still needs some text if the panic carried no string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'non-text panic payload';
    // ```
    return "non-text panic payload".to_string();
}

/// What a quit does,
/// so it never waits for a drive.
#[path = "engine_quit.rs"]
mod engine_quit;
pub use self::engine_quit::{
    PROCESS_EXIT_WAIT,
    end_the_process_after,
};

/// What:
///      `const IDLE_PARK_FALLBACK_MS: u64 = 100;`.
///  Milliseconds the worker will PARK
///           (block,
///  using ~0 CPU) when there is no audio work this cycle,
///  if nothing wakes it sooner.
///  `u64` (not `u32`/`i64`) is what `Duration::from_millis` wants.
///  The worker is normally woken EARLY by an `unpark()` call:
///  the audio callback unparks it after draining the ring buffer (space freed -> decode more),
///  and command senders unpark it after queueing a command (act on it now).
///  This timeout is only a SAFETY NET in case an `unpark` is ever missed;
///           it caps any stall well under the ~1 second the ring buffer holds,
///  so a missed wake never causes an audio gap.
/// Why:
///       Replaces the old busy-poll:
///  the worker used to skip its sleep whenever a push accepted even one sample,
///  so during playback it spun a whole CPU core.
///           Parking until explicitly woken drops idle CPU to near zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDLE_PARK_FALLBACK_MS = 100; // ms safety-net before re-checking when idle
/// ```
const IDLE_PARK_FALLBACK_MS: u64 = 100;

/// What:
///      `pub struct Engine { ... }`.
///  The handle the UI keeps.
///  It is `Send` (a channel sender,
///  a thread handle,
///  a join handle and the shared update relay),
///  unlike the controller's internal state.
/// Why:
///       Lets the UI send commands and stop the worker on drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Engine { tx: Sender<Command>; worker: WorkerRef; handle: ThreadHandle | null; updates: UpdateRelay; }
/// ```
pub struct Engine {
    /// What:
    ///      `tx: Sender<Command>`.
    ///  The send end of the command channel.
    /// Why:
    ///       `send` pushes commands to the worker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tx: Sender<Command>;
    /// ```
    tx: Sender<Command>,
    /// What:
    ///      `worker: Thread`.
    ///  A cloneable handle to the worker thread (the one running `run`).
    ///  We never join through this;
    ///  we only call `.unpark()` on it.
    /// Why:
    ///       After sending a command we must WAKE the worker,
    ///  which is otherwise parked
    ///           (blocked) when idle;
    ///  without this the command would sit unhandled until the fallback timeout fires.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// worker: WorkerRef;
    /// ```
    worker: Thread,
    /// What:
    ///      `handle: Option<JoinHandle<()>>`.
    ///  The worker's join handle,
    ///  or `None`
    ///           after we have joined it.
    ///  `JoinHandle<()>` = the thread returns nothing.
    /// Why:
    ///       `Drop` joins the thread so the output cleans up before exit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handle: ThreadHandle | null;
    /// ```
    handle: Option<JoinHandle<()>>,
    /// What:
    ///      `updates: Arc<UpdateRelay>`.
    ///  The one relay that carries updates to the UI and remembers whether the worker's death was reported.
    ///  Siblings:
    ///  `Box` has one owner and cannot be cloned into the worker;
    ///  `Rc` is single-threaded.
    /// Why:
    ///       a command sent after the worker panicked still needs a way to tell the window playback stopped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// updates: UpdateRelay;
    /// ```
    updates: Arc<UpdateRelay>,
    /// What:
    ///     `cache` is a clone of the peak-cache actor handle for the Settings page to send a memory limit.
    /// Why:
    ///     The worker owns the controller's handle;
    ///     the window reaches the same actor through this clone without
    ///     waiting for the worker thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cache: CacheHandle;
    /// ```
    cache: CacheHandle,
    /// The stages the worker reports while it quits.
    quit_stages: Receiver<QuitStage>,
    /// The place the worker last made known,
    /// for a quit it does not answer.
    /// `Arc<Mutex<..>>` is a value two threads share and take turns on;
    /// `Option` is empty until the first turn.
    known_place: Arc<Mutex<Option<PlaceAtQuit>>>,
    /// Whether the quit already ran.
    /// `Cell` lets a shared borrow change it.
    has_quit: Cell<bool>,
}

/// What:
///      `fn send_and_wake(tx: &Sender<Command>, worker: &Thread, command: Command, updates: &UpdateRelay)`.
///           Queue `command` on the channel,
///  then unpark the worker.
///  Borrows the channel,
///  the worker handle and the relay;
///  takes the command by value.
///  Module-private.
/// Why:
///       `Engine::send` and `CommandSender::send` share this exact send-then-wake contract;
///  defining it once keeps the "never queue a command without waking the worker" rule in one place.
///  A failed send is reported through `updates`,
///  which logs it and tells the window playback stopped.
///  A free function (rather than `Engine::send`
///           delegating through `sender()`) avoids the per-send `tx`/`worker` clones that `sender()` would add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendAndWake(tx: Sender<Command>, worker: WorkerRef, command: Command, updates: UpdateRelay): void {
///   try { tx.send(command); } catch { updates.reportWorkerStopped(); }
///   worker.postWakeUp();
/// }
/// ```
fn send_and_wake(
    tx: &Sender<Command>,
    worker: &Thread,
    command: Command,
    updates: &UpdateRelay,
) {
    // What:     `if tx.send(command).is_err() { updates.report_worker_stopped(); }`. Send the command;
    //           a dead worker is reported through the shared relay instead of being discarded.
    // Why:      A dead worker during shutdown is worth one warning, and the window must stop claiming playback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { tx.send(command); } catch { updates.reportWorkerStopped(); }
    // ```
    if tx.send(command).is_err() {
        updates.report_worker_stopped();
    }
    // What:     `worker.unpark();`. Wake the worker if it is parked; if it is not parked yet,
    //           this leaves a one-shot permit so its next `park` returns immediately (so the
    //           wake is never lost).
    // Why:      Make the worker act on the command now, not after the fallback timeout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // worker.postWakeUp();
    // ```
    worker.unpark();
}

/// What:
///      `#[derive(Clone)] pub struct CommandSender { ... }`.
///  A small bundle of the command channel's send end PLUS the worker's `Thread` handle.
///           `#[derive(Clone)]` auto-generates a `.clone()` that clones both fields (both are cheap:
///  a `Sender` clone shares the channel,
///  a `Thread` clone bumps an internal refcount).
/// Why:
///       Threads other than the UI (the file-picker thread) need to send commands AND wake the worker.
///  Handing out a bare `Sender` would let them queue a command without unparking,
///  so it would not be acted on until the timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CommandSender { tx: Sender<Command>; worker: WorkerRef; }
/// ```
#[derive(Clone)]
pub struct CommandSender {
    /// What:
    ///      `tx: Sender<Command>`.
    ///  The send end of the command channel.
    /// Why:
    ///       The picker thread pushes `OpenRoot` through it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tx: Sender<Command>;
    /// ```
    tx: Sender<Command>,
    /// What:
    ///      `worker: Thread`.
    ///  The same worker handle `Engine` holds.
    /// Why:
    ///       Wake the worker after queueing a command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// worker: WorkerRef;
    /// ```
    worker: Thread,
    /// What:
    ///      `updates: Arc<UpdateRelay>`.
    ///  The same relay `Engine` and the worker use,
    ///  so a failed off-UI send also warns once and pauses the window.
    ///  Siblings:
    ///  `Box` would need one owner;
    ///  `Rc` cannot cross to the picker thread.
    /// Why:
    ///       every sender faces the same dead worker and must report it through the same relay.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// updates: UpdateRelay;
    /// ```
    updates: Arc<UpdateRelay>,
}

/// What:
///      `impl CommandSender { ... }`.
///  Its one method.
/// Why:
///       Mirror `Engine::send` for off-UI threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CommandSender { send(command: Command): void { ... } }
/// ```
impl CommandSender {
    /// What:
    ///      `pub fn send(&self, command: Command)`.
    ///  Queue a command,
    ///  then wake the worker.
    ///  Read-only borrow of self.
    /// Why:
    ///       Same contract as `Engine::send`,
    ///  usable from another OS thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// send(command: Command): void { ... }
    /// ```
    pub fn send(
        &self,
        command: Command,
    ) {
        // What:     `send_and_wake(&self.tx, &self.worker, command, &self.updates);`. Delegate to the shared
        //           send-then-wake helper, lending this sender's channel, worker handle and relay.
        // Why:      One implementation of the "queue then unpark" contract, shared with
        //           `Engine::send`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sendAndWake(this.tx, this.worker, command, this.updates);
        // ```
        send_and_wake(&self.tx, &self.worker, command, &self.updates);
    }
}

/// What:
///      `fn initialize_audio(worker: Thread) -> Result<Output, PlayerError>`.
///  Asks rtkit to raise this worker thread's nice level and then opens the platform audio output.
/// Why:
///       Production passes this named function as its `AudioSetup`,
///  so the engine needs no closure for the common startup path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function initializeAudio(worker: WorkerRef): Output {
///   raiseCurrentThreadForDecode();
///   return Output.create(worker);
/// }
/// ```
fn initialize_audio(worker: Thread) -> Result<Output, PlayerError> {
    // What:     `raise_current_thread_for_decode();`. Ask rtkit to raise this thread's nice
    //           level so decoding keeps up when the machine is busy.
    // Why:      Decoding runs on this thread; refusal only logs and playback continues.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // raiseCurrentThreadForDecode();
    // ```
    raise_current_thread_for_decode();
    // What:     `return Output::new(worker);`. Open PipeWire (or ALSA with the fallback
    //           feature) and hand the worker handle to its realtime callback.
    // Why:      The caller needs the output or the backend's own error text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Output.create(worker);
    // ```
    return Output::new(worker);
}

/// What:
///      `impl Engine { ... }`.
///  The handle's methods.
/// Why:
///       Construction and command sending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Engine { /* spawn, sender, send */ }
/// ```
impl Engine {
    /// What:
    ///      `pub fn spawn<F>(on_update: F) -> Engine where F: Fn(Update) + Send + 'static`.
    ///           Start the worker.
    ///  `F` is the callback type;
    ///  the WHERE clause requires it be callable repeatedly (`Fn`),
    ///  movable to another thread (`Send`),
    ///  and own no short-lived borrows (`'static`).
    /// Why:
    ///       The UI passes a closure that forwards updates to the Slint loop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static spawn(onUpdate: (u: Update) => void): Engine { ... }
    /// ```
    pub fn spawn<F>(
        folder_write_notifier: crate::folder_write_notification::FolderWriteNotifier,
        on_update: F,
    ) -> Engine
    where
        F: Fn(Update) + Send + 'static,
    {
        // What:     Build the update relay first so the peak cache actor can report notice events through it.
        // Why:      The actor runs on another thread and must reach the window's event loop as `Update`s.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const updates = new UpdateRelay(onUpdate);
        // const cache = CacheHandle.openWithEvents((event) => updates.send({ kind: "keystoreEvent", event }));
        // return Engine.spawnWithRelay(cache, updates);
        // ```
        let updates: Arc<UpdateRelay> = Arc::new(UpdateRelay::new(Box::new(on_update)));
        // What:     Share the relay with the cache event callback.
        // Why:      The callback sends `Update`s through the same guarded callback as the engine worker.
        let event_updates: Arc<UpdateRelay> = Arc::clone(&updates);
        // What:     Wrap the shared event callback for the cache handle.
        // Why:      The handle takes one plain `KeystoreNoticeSink` value.
        let events: crate::peakcache_events::KeystoreNoticeSink =
            crate::peakcache_events::keystore_notice_sink_from(move |event| {
                event_updates.send(Update::KeystoreEvent(event));
            });
        // What:     Open the production peak cache with the event callback and start the worker.
        // Why:      The cache actor must exist before the worker reads it, and it reports notice facts through `events`.
        let cache: CacheHandle = CacheHandle::open_with_events(events);
        let setup_audio: AudioSetup = Box::new(initialize_audio);
        return Engine::spawn_with_relay(cache, setup_audio, updates, Some(folder_write_notifier));
    }

    /// What:
    ///      `pub(crate) fn spawn_with_cache_and_audio<F, A>(on_update: F, cache: CacheHandle, audio_setup: A) -> Engine`
    ///      starts the worker around an injected cache handle and an injected audio setup step.
    ///  `A` is the callable type;
    ///  the WHERE clause requires it to run once (`FnOnce`),
    ///  move to another thread (`Send`),
    ///  and own no short-lived borrows (`'static`).
    /// Why:
    ///       The engine tests hold the audio setup step back at a gate,
    ///  so they fail deterministically when the worker waits for it before answering a command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static spawnWithCacheAndAudio(onUpdate, cache, audioSetup): Engine { ... }
    /// ```
    #[cfg(test)]
    pub(crate) fn spawn_with_cache_and_audio<F, A>(
        on_update: F,
        cache: CacheHandle,
        audio_setup: A,
    ) -> Engine
    where
        F: Fn(Update) + Send + 'static,
        A: FnOnce(Thread) -> Result<Output, PlayerError> + Send + 'static,
    {
        let setup_audio: AudioSetup = Box::new(audio_setup);
        let updates: Arc<UpdateRelay> = Arc::new(UpdateRelay::new(Box::new(on_update)));
        return Engine::spawn_with_relay(cache, setup_audio, updates, None);
    }

    /// Start the worker around an already built cache,
    /// audio setup and update relay.
    /// What:
    ///     `spawn_with_relay` creates the command channel and worker thread,
    ///     shares the given relay with the controller and the senders,
    ///     and returns the public engine handle.
    /// Why:
    ///     `Engine::spawn` needs the relay before the cache actor opens so the actor can send notice events,
    ///     while test constructors build the relay from their own callback.
    ///
    fn spawn_with_relay(
        cache: CacheHandle,
        setup_audio: AudioSetup,
        updates: Arc<UpdateRelay>,
        folder_write_notifier: Option<crate::folder_write_notification::FolderWriteNotifier>,
    ) -> Engine {
        // What:     `let (tx, rx) = mpsc::channel::<Command>();`. Create the channel;
        //           destructure into sender `tx` and receiver `rx`. `::<Command>` is the
        //           turbofish pinning the element type.
        // Why:      The link between UI and worker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { tx, rx } = makeChannel<Command>();
        // ```
        let (tx, rx) = mpsc::channel::<Command>();

        // What:     `let run_updates: Arc<UpdateRelay> = Arc::clone(&updates);`.
        //           A second handle moved into the worker for its `Controller` and its `CommandSender`.
        // Why:      The worker and every sender deliver updates and report a dead worker through one relay.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const runUpdates = updates;
        // ```
        let run_updates: Arc<UpdateRelay> = Arc::clone(&updates);

        // What:     `let self_tx = tx.clone();`. A second sender clone moved into the worker.
        // Why:      The worker builds a `CommandSender` from it so the file watcher can inject
        //           `Command::Rescan` back into this same channel.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const selfTx = tx; // same channel, second handle
        // ```
        let self_tx = tx.clone();

        // What:     `let handle = thread::spawn(move || run(rx, self_tx, cache, setup_audio, run_updates));`.
        //           `thread::spawn` starts the worker; the `move` closure takes ownership of
        //           `rx`, `self_tx`, the injected `cache`, `setup_audio` and `run_updates`
        //           and runs `run(...)` on the new thread.
        // Why:      Decode/playback happens off the UI thread; the worker owns the self-sender
        //           used to wire the watcher and the handles it needs to start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handle = startWorker(() => run(rx, selfTx, cache, setupAudio, runUpdates));
        // ```
        // What:     Keep one clone of the cache handle for the window before the worker takes the original.
        // Why:      The Settings page applies a memory limit through this handle while the worker owns its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const uiCache = cache.clone();
        // ```
        let ui_cache: CacheHandle = cache.clone();
        // What:     One channel for the worker's quit stages and one shared slot for the known place.
        // Why:      The quitting thread waits on the first and falls back on the second.
        // In TS you'd write (pseudocode):
        // ```ts
        // const { port1, port2 } = new MessageChannel(); const knownPlace = { current: undefined };
        // ```
        let (stages_out, quit_stages) = mpsc::channel::<QuitStage>();
        let known_place: Arc<Mutex<Option<PlaceAtQuit>>> = Arc::new(Mutex::new(None));
        let worker_place: Arc<Mutex<Option<PlaceAtQuit>>> = Arc::clone(&known_place);
        let handle = thread::spawn(move || {
            run(rx, self_tx, cache, setup_audio, run_updates, folder_write_notifier, worker_place, stages_out);
        });

        // What:     `let worker = handle.thread().clone();`. `handle.thread()` borrows the
        //           spawned thread's `Thread` handle (`&Thread`); `.clone()` makes an owned
        //           copy (bumps an internal refcount, does not copy the thread).
        // Why:      Store a handle we can `unpark()` to wake the worker after sending a
        //           command. It refers to the SAME thread that `run` sees via
        //           `thread::current()`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const worker = handle.workerRef;
        // ```
        let worker = handle.thread().clone();

        // What:     `Engine { tx, worker, handle: Some(handle), updates }`. Build the handle (field
        //           shorthand for `tx`/`worker`/`updates`). `Some(handle)` wraps the join handle so
        //           `Drop` can `.take()` it. Tail -> return.
        // Why:      Hand the UI its control surface, with the relay used to report a dead worker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Engine(tx, worker, handle, updates);
        // ```
        return Engine {
            tx,
            worker,
            handle: Some(handle),
            updates,
            cache: ui_cache,
            quit_stages,
            known_place,
            has_quit: Cell::new(false),
        };
    }

    /// What:
    ///     `pub fn set_memory_limit(&self, chosen)` asks the peak-cache actor to take a chosen whole-MB limit,
    ///     or Automatic when `chosen` is `None`.
    /// Why:
    ///     The Settings page sends the limit straight to the cache actor without waiting for the worker thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setMemoryLimit(chosen: number | null): void { this.cache.setMemoryLimit(chosen); }
    /// ```
    /// Stop the sound and save the session,
    /// within a stated short time whatever any thread does.
    /// Only the first call does anything.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// quit(): void
    /// ```
    pub fn quit(&self) {
        // What:     `replace(true)` sets the flag and gives what it was.
        // Why:      The window's close and the engine's drop both come here.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.hasQuit) return; this.hasQuit = true;
        // ```
        if self.has_quit.replace(true) {
            return;
        }
        let _ = self.tx.send(Command::Quit);
        self.worker.unpark();
        // What:     The lock gives turns on the shared slot; `clone()` copies the place out and frees the lock at once.
        // Why:      The worker may be held by a drive while it is not holding this lock.
        // In TS you'd write (pseudocode):
        // ```ts
        // const place = this.knownPlace.current;
        // ```
        let place: Option<PlaceAtQuit> =
            crate::mutex_poison_recovery::lock_recovering_from_poison(&self.known_place).clone();
        wait_for_the_engine(&self.quit_stages, place, &self.cache);
    }

    pub fn set_memory_limit(
        &self,
        chosen: Option<usize>,
    ) {
        // What:     Forward the limit through the engine's clone of the cache handle.
        // Why:      The handle queues one fire-and-forget actor message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.cache.setMemoryLimit(chosen);
        // ```
        self.cache.set_memory_limit(chosen);
    }

    /// What:
    ///      `pub fn sender(&self) -> CommandSender`.
    ///  Hand out a `CommandSender` (a CLONE of the channel's send end bundled with the worker `Thread` handle).
    ///           Both inner parts are `Send`,
    ///  so the bundle can be moved to another OS thread (the file-picker thread).
    /// Why:
    ///       The file dialog runs on its own thread and must send `OpenRoot` back AND wake the worker;
    ///  it cannot hold the `!Send` `Rc<Engine>` the UI uses.
    ///           Returning the bundle (not a bare `Sender`) guarantees that off-UI sends also unpark the worker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sender(): CommandSender { return new CommandSender(this.tx.clone(), this.worker, this.updates); }
    /// ```
    pub fn sender(&self) -> CommandSender {
        // What:     `CommandSender { tx: self.tx.clone(), worker: self.worker.clone(), updates: Arc::clone(&self.updates) }`.
        //           Clones the sender and worker handle and shares the update relay.
        // Why:      Give the caller its own send-and-wake handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new CommandSender(this.tx.clone(), this.worker, this.updates);
        // ```
        return CommandSender {
            tx: self.tx.clone(),
            worker: self.worker.clone(),
            updates: Arc::clone(&self.updates),
        };
    }

    /// What:
    ///      `pub fn send(&self, command: Command)`.
    ///  Forward a command to the worker.
    ///           Read-only borrow of self.
    /// Why:
    ///       The UI's only way to control playback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// send(command: Command): void { ... }
    /// ```
    pub fn send(
        &self,
        command: Command,
    ) {
        // What:     `send_and_wake(&self.tx, &self.worker, command, &self.updates);`. Delegate to the shared
        //           send-then-wake helper, lending this engine's channel, worker handle and relay.
        // Why:      One implementation of the "queue then unpark" contract, shared with
        //           `CommandSender::send` (the off-UI-thread handle).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sendAndWake(this.tx, this.worker, command, this.updates);
        // ```
        send_and_wake(&self.tx, &self.worker, command, &self.updates);
    }
}

/// Stop the worker when the engine is dropped,
/// without waiting for a drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Engine { [Symbol.dispose]() { this.quit(); } }
/// ```
impl Drop for Engine {
    /// Quit,
    /// then join the worker if it ends in time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() { ... }
    /// ```
    fn drop(&mut self) {
        self.quit();
        // What:     `take()` moves the handle out; `join_within` waits a bounded time for the thread.
        //           `Some(Err(payload))` is a thread that panicked.
        // Why:      A worker held by a drive is left running: the process ends without it.
        // In TS you'd write (pseudocode):
        // ```ts
        // const ended = await joinWithin(handle, engineEndWait);
        // ```
        if let Some(handle) = self.handle.take()
            && let Some(Err(payload)) =
                crate::joining_no_longer_than::join_within(handle, ENGINE_END_WAIT)
        {
            tracing::error!(
                panic = %panic_payload(payload.as_ref()),
                "engine worker thread panicked"
            );
        }
    }
}

/// What:
///      `fn run(rx: Receiver<Command>, self_tx: Sender<Command>, cache: CacheHandle, audio_setup: AudioSetup, updates: Arc<UpdateRelay>)`.
///           The worker's entry point:
///  set up state around the injected `cache`,
///  then loop handling commands and pumping audio until told to quit.
///  `updates` is the shared relay whose callback delivers updates.
/// Why:
///       Everything playback-related lives on this one thread.
///  The cache is injected (not opened here) so the engine tests can pass a degraded,
///  no-disk handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(rx, selfTx, cache, setupAudio, updates): void { ... }
/// ```
fn run(
    rx: Receiver<Command>,
    self_tx: Sender<Command>,
    cache: CacheHandle,
    setup_audio: AudioSetup,
    updates: Arc<UpdateRelay>,
    folder_write_notifier: Option<crate::folder_write_notification::FolderWriteNotifier>,
    known_place: Arc<Mutex<Option<PlaceAtQuit>>>,
    stages: Sender<QuitStage>,
) {
    // What:     `let mut pending_audio_setup: Option<AudioSetup> = Some(setup_audio);`. Keep the
    //           audio setup callable for the first loop pass; `Some` is the present case of
    //           `Option` (its sibling `None` means no setup is left).
    // Why:      A launch's queued commands must be handled before audio startup runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pendingAudioSetup: AudioSetup | null = setupAudio;
    // ```
    let mut pending_audio_setup: Option<AudioSetup> = Some(setup_audio);

    // What:     `let controller_updates = Arc::clone(&updates);`.
    //           Share the relay with the controller's callback built at `Controller::new`.
    // Why:      Every update takes the same guarded path, whether the controller or a failed sender sends it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const onUpdate = (update) => updates.send(update);
    // ```
    let controller_updates: Arc<UpdateRelay> = Arc::clone(&updates);
    // What:     `let mut controller = Controller::new(Box::new(move |update| controller_updates.send(update)), None, cache);`.
    //           Build the mutable controller state without an output yet, around the injected cache
    //           handle. `mut` because the loop mutates it.
    // Why:      Holds the queue, source, producer, and flags across the loop, and lets queued
    //           open commands emit their first queue before audio starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controller = new Controller(onUpdate, null, cache);
    // ```
    let mut controller = Controller::new(
        Box::new(move |update| {
            controller_updates.send(update);
        }),
        None,
        cache,
    );
    controller.music_folder_start.notifier = folder_write_notifier;

    // What:     `let self_sender = CommandSender { tx: self_tx, worker: thread::current(), updates };`.
    //           Bundle the self-sender with THIS worker thread's handle and the shared relay.
    //           `thread::current()` on the worker thread is the same thread the run loop parks on,
    //           so a watcher send both enqueues `Rescan` and unparks us.
    // Why:      The file watcher needs a send-and-wake handle to inject `Rescan`, and a failed send must be reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selfSender = new CommandSender(selfTx, currentWorkerRef, updates);
    // ```
    let self_sender = CommandSender {
        tx: self_tx,
        worker: thread::current(),
        updates,
    };
    // What:     `controller.sweep_sink = sink_from(move |report| sweep_sender.send(...));` wraps a callable that
    //           owns a clone of the engine's command sender into the sink type: each report becomes a
    //           `Command::SweepReport`.
    // Why:      Sweep threads cannot call the update callback, but they can send a command that wakes this loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.sweepSink = (report) => selfSender.send({ kind: "sweepReport", report });
    // ```
    let sweep_sender = self_sender.clone();
    controller.sweep_sink = crate::sweep_report::sink_from(move |report| {
        return sweep_sender.send(Command::SweepReport(report));
    });
    // What:     no `emit_source_root` here any more; `Command::NoLibrary` says "nothing to open" when that is true.
    // Why:      The old start-up signal said "no folder is open" before the launch had decided whether a saved folder or the
    //           music folder was about to open, so a library being read showed the "No folder is open" copy (EM1).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // nothing: the window learns about the folder from `reading` and `queue`
    // ```
    // What:     `controller.watcher = crate::watch::SourceWatcher::new(move |change| self_sender.send(...));`.
    //           Create the file watcher (or `None` if the OS watcher fails) with a change
    //           callback that enqueues `Rescan` and wakes this worker. The closure owns
    //           `self_sender`.
    // Why:      Once attached, every open/restore re-points it at the current Source Root, so
    //           on-disk changes drive live `Rescan`s; the watcher itself stays engine-agnostic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.watcher = SourceWatcher.new((change) => selfSender.send(change.kind === "everything" ? Command.Rescan : Command.SourceChanged(change)));
    // ```
    controller.watcher = crate::watch::SourceWatcher::new(move |change| {
        return self_sender.send(match change {
            crate::change_set::Change::Everything => Command::Rescan,
            paths @ crate::change_set::Change::Paths(_) => Command::SourceChanged(paths),
        });
    });

    // What:     `loop { ... }`. The main worker loop (Rust's `while (true)`); we `break` on
    //           quit.
    // Why:      Keep handling commands and feeding audio.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    // What:     `let mut meter_reporter = MeterReporter::new();`. Tracks when the underrun
    //           counters were last logged, so the log shows at most one line a second.
    // Why:      Created once per worker, outside the loop, so its cadence survives iterations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const meterReporter = new MeterReporter();
    // ```
    let mut meter_reporter = MeterReporter::new();
    loop {
        // What:     `let mut quitting = false;`. Flag set when a quit/disconnect is seen
        //           while draining commands.
        // Why:      Break the outer loop after the drain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let quitting = false;
        // ```
        let mut quitting = false;
        // The place before this turn's commands: one of them may be held by a drive.
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&known_place) =
            Some(controller.place_at_quit());

        // What:     `loop { ... }`. Inner loop: drain ALL queued commands without blocking,
        //           so the UI feels responsive.
        // Why:      Apply every pending command before decoding more audio.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { const r = rx.tryRecv(); ... }
        // ```
        loop {
            // What:     `match rx.try_recv() { ... }`. Non-blocking receive: `Ok(cmd)` a
            //           command, `Err(Empty)` nothing right now, `Err(Disconnected)` all
            //           senders dropped.
            // Why:      Pull commands until the channel is momentarily empty.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // switch (rx.tryRecv()) { ... }
            // ```
            match rx.try_recv() {
                // What:     `Ok(Command::Quit) => { quitting = true; break; }`. Stop
                //           requested: flag it and leave the drain loop.
                // Why:      Begin shutdown.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case Quit: quitting = true; break;
                // ```
                Ok(Command::Quit) => {
                    quitting = true;
                    break;
                }
                // What:     `Ok(command) => controller.handle_command(command)`. Any other
                //           command: apply it.
                // Why:      React to UI input.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // default: controller.handleCommand(command);
                // ```
                Ok(command) => {
                    controller.handle_command(command);
                    // The next command of the same turn may be held by a drive.
                    *crate::mutex_poison_recovery::lock_recovering_from_poison(&known_place) =
                        Some(controller.place_at_quit());
                }
                // What:     `Err(TryRecvError::Empty) => break`. No more commands now.
                // Why:      Move on to pumping audio.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case empty: break;
                // ```
                Err(TryRecvError::Empty) => break,
                // What:     `Err(TryRecvError::Disconnected) => { quitting = true; break; }`.
                //           The UI dropped the engine; shut down.
                // Why:      Nothing left to serve.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case disconnected: quitting = true; break;
                // ```
                Err(TryRecvError::Disconnected) => {
                    quitting = true;
                    break;
                }
            }
        }

        // What:     `if quitting { break; }` leaves the loop; the quit itself follows it.
        // Why:      The quit consumes the controller, which the loop only borrows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (quitting) break;
        // ```
        if quitting {
            break;
        }
        // What:     The place is put in the shared slot, the lock freed at the end of the line.
        // Why:      It is what a quit saves while this thread is held by a drive.
        // In TS you'd write (pseudocode):
        // ```ts
        // knownPlace.current = controller.placeAtQuit();
        // ```
        *crate::mutex_poison_recovery::lock_recovering_from_poison(&known_place) =
            Some(controller.place_at_quit());

        // What:     `let restore_worked = controller.poll_restore_events();` applies any events
        //           the restore walk or keystore worker sent before audio pumping starts.
        // Why:      the saved track must load as soon as the keystore opens, not wait for the
        //           rest of the folder walk or the idle park timeout.
        let restore_events_worked = controller.poll_restore_events();
        let music_folder_worked = controller.poll_music_folder_events();
        // What:     `poll_folder_wait()` acts on what the looking thread heard.
        // Why:      A folder that came back is opened here.
        // In TS you'd write (pseudocode):
        // ```ts
        // const folderWaitWorked = controller.pollFolderWait();
        // ```
        let folder_wait_worked = controller.poll_folder_wait();
        let restore_worked = restore_events_worked || music_folder_worked || folder_wait_worked;

        // What:     `if let Some(setup) = pending_audio_setup.take() { ... }`. Start audio once, after
        //           the commands already queued at startup have been handled. `take()` moves the
        //           callable out so later loop passes skip this block.
        // Why:      A listener gets the first queue without waiting for rtkit or the audio
        //           backend; a slow or hung backend cannot make the first queue never arrive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const setup = pendingAudioSetup; pendingAudioSetup = null;
        // if (setup) { try { controller.installOutput(setup(currentWorkerRef)); } catch (e) { warn(e); controller.emit(audioUnavailable(e)); } }
        // ```
        if let Some(setup) = pending_audio_setup.take() {
            // What:     `match setup(thread::current()) { ... }`. Run the audio setup with the
            //           handle of THIS worker thread; the setup returns an output or the
            //           backend's error.
            // Why:      The realtime callback needs this thread's handle to wake it, and the
            //           error text tells the window why playback stays silent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { controller.installOutput(setup(currentWorkerRef)); } catch (e) { ... }
            // ```
            match setup(thread::current()) {
                // What:     `Ok(output) => controller.install_output(output)`. Give the output
                //           to the controller and reconnect any track loaded before it arrived.
                // Why:      Playback and later loads now reach the speakers.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // controller.installOutput(output);
                // ```
                Ok(output) => controller.install_output(output),
                // What:     `Err(error) => { tracing::warn!(...); controller.emit(Update::AudioUnavailable { ... }); }`.
                //           Log the backend's error and tell the window audio is unavailable.
                // Why:      The worker still runs in silent mode and never crashes on missing audio.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // logger.warn({ error }, "audio init failed; degrading to silent mode");
                // controller.emit({ kind: "audioUnavailable", reason: String(error) });
                // ```
                Err(error) => {
                    tracing::warn!(error = %error, "audio init failed; degrading to silent mode");
                    controller.emit(Update::AudioUnavailable {
                        reason: error.to_string(),
                    });
                }
            }
        }

        // What:     `let applied_peak = controller.poll_pending_peak();`. Poll any
        //           in-flight current-track peak measurement without blocking.
        // Why:      If a measured gain landed, apply it before decoding the next audio
        //           chunk so future samples use exact normalization.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const appliedPeak = controller.pollPendingPeak();
        // ```
        let applied_peak = controller.poll_pending_peak();
        // What:     `let applied_visible_lookup = controller.poll_visible_track_lookup();`. Poll any
        //           in-flight visible-row cache answer without blocking.
        // Why:      Rows fill when the cache actor answers while the audio loop keeps pumping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const appliedVisibleLookup = controller.pollVisibleTrackLookup();
        // ```
        let applied_visible_lookup = controller.poll_visible_track_lookup();
        // What:     `let did_work = controller.pump_audio();`. Try to push one block of
        //           audio; returns whether anything happened.
        // Why:      Decide whether to sleep.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const didWork = controller.pumpAudio();
        // ```
        let pumped = controller.pump_audio();

        // What:     `let handed_off = controller.tick_playback();`. Emit the audible position when due and
        //           start the next track once the output consumed the last frame of the old one.
        // Why:      Position follows the speakers (frames taken from the ring), not the decoder, and the
        //           track-end handoff waits for the ring to play out instead of discarding its tail.
        //           A handoff counts as work so the new track is pumped at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handedOff = controller.tickPlayback();
        // ```
        let handed_off = controller.tick_playback();
        let did_work = pumped || handed_off || applied_visible_lookup;

        // What:     `controller.report_audio_meters(&mut meter_reporter);`. Log the output's
        //           underrun counters if a second has passed and they moved.
        // Why:      Logging happens here, on the worker thread, never in the realtime callback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // controller.reportAudioMeters(meterReporter);
        // ```
        controller.report_audio_meters(&mut meter_reporter);

        // What:     `if !applied_peak && !did_work && !restore_worked { thread::park_timeout(Duration::from_millis(IDLE_PARK_FALLBACK_MS)); }`.
        //           When neither a peak swap, a visible-row answer, restore work, nor audio pumping did work, PARK: block the
        //           thread (using ~0 CPU) until someone calls `unpark()` on this thread,
        //           or the timeout elapses, whichever comes first. `park_timeout` also
        //           returns immediately if an `unpark` permit was already left while we
        //           were busy, so a wake racing with this call is never lost.
        // Why:      Peak application counts as work because the next loop should observe
        //           fresh state immediately; otherwise the audio callback unparks us when
        //           it drains the ring buffer and command senders unpark us when they queue
        //           work. Blocking instead of looping is what stops the worker from pegging
        //           a CPU core; the timeout is only a safety net.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!appliedPeak && !didWork) await Promise.race([wokenSignal, sleep(IDLE_PARK_FALLBACK_MS)]);
        // ```
        if !applied_peak && !did_work && !restore_worked {
            thread::park_timeout(
                controller.idle_park_timeout(Duration::from_millis(IDLE_PARK_FALLBACK_MS)),
            );
        }
    }
    // The sound stops, the session is saved and the music folder gets its moment.
    controller.quit(&stages);
}

/// What:
///      `#[cfg(test)] #[path = "engine_tests.rs"] mod tests;`.
///  Pull the end-to-end integration test in from the sibling file `engine_tests.rs`;
///  test builds only.
/// Why:
///       Keep `engine.rs` to production code;
///  the live-update seam test lives beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // engine_tests.rs is engine.integration.test.ts beside engine.ts
/// ```
#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
