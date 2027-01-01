//! The window's callback,
//! shared by the engine's worker thread and everybody who sends it commands.
//!
//! It outlives the worker,
//! so a command sent to a worker that ended is logged once,
//! and the window hears once that nothing plays.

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
///      `use std::sync::Mutex;`.
///  A lock that lets one thread at a time use the value inside;
///  its sibling `RwLock` would let several readers in at once.
/// Why:
///       the callback may be called by one thread only at a time,
///  and the worker and a sender on another thread both call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread runs everything, so there is nothing to import.
/// ```
use std::sync::Mutex;

/// What:
///      `use crate::command::Update;` is everything the engine can tell the window.
/// Why:
///       the relay hands each one to the callback,
///  and makes the one that says nothing plays any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Update } from './command';
/// ```
use crate::command::Update;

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
pub(super) struct UpdateRelay {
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
    pub(super) fn new(callback: Box<dyn Fn(Update) + Send>) -> UpdateRelay {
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
    pub(super) fn send(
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
    pub(super) fn report_worker_stopped(&self) {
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

/// Deliver a drive wait's notice through this relay.
impl crate::drive_wait::UpdateDelivery for UpdateRelay {
    /// Send one update to the window.
    fn send_update(
        &self,
        update: Update,
    ) {
        self.send(update);
    }
}
