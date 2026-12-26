//! The quit of the engine as a value that any thread can hold,
//! so a window that cannot close the app does not keep it open

/// Import what a quit is made of,
/// from the file that holds its steps.
/// What:
///     `super::{..}` names items of the module around this one:
///     the stages a quit goes through,
/// the place it saves,
/// its waits and the function that waits for the engine.
/// Why:
///     The steps stay in one place,
/// and this file holds who may run them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { QuitStage, PlaceAtQuit, waitForTheEngine } from './engine_quit';
/// ```
use super::{
    ENGINE_END_WAIT,
    PlaceAtQuit,
    QuitStage,
    SESSION_SAVE_WAIT,
    wait_for_the_engine,
};
/// Import the command that asks the worker to quit.
/// What:
///     `Command` is everything the engine can be asked.
/// Why:
///     The quit is one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from './command';
/// ```
use crate::command::Command;
/// Import the shared drive wait so a quit ends an opening that is still hanging.
use crate::drive_wait::DriveWait;
/// Import the cache handle.
/// What:
///     `CacheHandle` is the sending side of the private cache's thread.
/// Why:
///     A quit seals a name and waits for the cache's writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheHandle } from './peakcache';
/// ```
use crate::peakcache::CacheHandle;
/// Import the one flag two threads read and write without taking turns.
/// What:
///     `AtomicBool` is a `bool` that several threads may read and write at once;
///     `Ordering` says what else a reader of it is sure to see.
/// Why:
///     The thread that ends a stuck app asks whether the window got out of its event loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: there is one thread, so a plain boolean does.
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import the channel ends a quit uses.
/// What:
///     `Sender` and `Receiver` are the two ends of a queue between threads.
/// Why:
///     A quit sends the engine a command and reads its stages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a message port.
/// ```
use std::sync::mpsc::{
    Receiver,
    Sender,
};
/// Import the shared slot's two wrappers.
/// What:
///     `Arc` is a shared owner of one value across threads;
///     `Mutex` gives its holders turns.
/// Why:
///     Every holder of a quit sees the same stages and the same "already done".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: objects are shared by reference, so there is nothing to import.
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// Import the handle that wakes a sleeping thread.
/// What:
///     `Thread` is the standard library's handle of one thread;
/// its `unpark` ends that thread's sleep.
/// Why:
///     The engine sleeps between its turns,
/// and a quit must not wait for it to wake by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a worker wakes on a message, so there is nothing to import.
/// ```
use std::thread::Thread;
/// Import the clock and its length of time.
/// What:
///     `Instant` is a moment,
/// `Duration` a length of time.
/// Why:
///     The waits of a quit have one total.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now() and a number of milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Everything a quit needs,
/// apart from the window that usually asks for it.
///
/// A window whose compositor stopped answering leaves its event loop and then waits for the compositor without end
/// (`doc/troubleshooting/winit-waits-without-end-for-a-stopped-wayland-compositor-as-the-app-closes.md`).
/// A media control's quit arrives on a thread of its own,
/// which holds one of these and can end the app without the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class EngineQuit { quit(): void; endUnlessTheWindowLeaves(wait, left, end): void }
/// ```
/// What:
///     `#[derive(Clone)]` writes the method `clone`,
///     which copies each field.
/// Why:
///     The engine and the media controls' thread each hold one.
#[derive(Clone)]
pub struct EngineQuit {
    /// The sending end of the engine's commands.
    tx: Sender<Command>,
    /// The engine's thread,
    /// to wake it.
    worker: Thread,
    /// A handle of the cache's thread,
    /// asked to finish its writes and to seal a name.
    cache: CacheHandle,
    /// The stages the engine reports while it quits.
    /// What:
    ///     `Arc<Mutex<..>>` is a value several owners share and take turns on;
    ///     a `Receiver` alone has exactly one owner.
    /// Why:
    ///     Whichever thread quits reads the stages.
    stages: Arc<Mutex<Receiver<QuitStage>>>,
    /// The place the engine last made known,
    /// for a quit it does not answer.
    /// `Option` is empty until the engine's first turn.
    known_place: Arc<Mutex<Option<PlaceAtQuit>>>,
    /// Whether the quit already ran;
    /// whoever holds the lock is running it.
    done: Arc<Mutex<bool>>,
    /// The program's name on the session bus,
    /// which the quit gives up before anything else,
    /// or `None` when this program does not hold it.
    name_holder: Option<Arc<monochromatic_opened_files::Holder>>,
    /// The one wait for a drive on the engine thread,
    /// ended by a quit.
    drive_wait: Arc<DriveWait>,
}

/// What an `EngineQuit` does.
impl EngineQuit {
    /// Put the parts together.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(tx, worker, cache, stages, knownPlace, nameHolder)
    /// ```
    pub(in crate::engine) fn new(
        tx: Sender<Command>,
        worker: Thread,
        cache: CacheHandle,
        stages: Receiver<QuitStage>,
        known_place: Arc<Mutex<Option<PlaceAtQuit>>>,
        name_holder: Option<Arc<monochromatic_opened_files::Holder>>,
        drive_wait: Arc<DriveWait>,
    ) -> EngineQuit {
        // What:     `Arc::new(Mutex::new(x))` puts `x` behind a lock that several owners share.
        //           A field written by its name alone takes the variable of that name.
        // Why:      Every clone of this value must see the same stages and the same "already done".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { tx, worker, cache, stages, knownPlace, done: false };
        // ```
        return EngineQuit {
            tx,
            worker,
            cache,
            stages: Arc::new(Mutex::new(stages)),
            known_place,
            done: Arc::new(Mutex::new(false)),
            name_holder,
            drive_wait,
        };
    }

    /// Stop the sound and save the session,
    /// within a stated short time whatever any thread does.
    /// Only the first call does anything;
    /// a call during the first returns when that one has.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// quit(): void
    /// ```
    pub fn quit(&self) {
        // What:     The lock gives turns; `mut done` is a handle through which the flag can be written,
        //           and the turn ends when `done` goes out of scope, at the end of this function.
        // Why:      The window's close, the engine's drop and a media control's quit all come here,
        //           and a second one must not leave while the first is still saving.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.hasQuit) return;
        // ```
        let mut done = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.done);
        // `*done` is the flag behind the handle.
        if *done {
            return;
        }
        // What:     close the shared gate, whose closed state is the quit sign every measuring read checks.
        // Why:      a read that starts after the quit is asked would hold a process in the drive's kernel work,
        //           which no later code can call back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sweepGate.close();
        // ```
        crate::sweep_gate::SweepGate::shared().close();
        // What:     `if let Some(holder)` runs the block only when this program holds its name on the session bus.
        // Why:      A new start that comes after this point must take the name and open its own window,
        //           not hand its songs to a player that is already quitting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.nameHolder?.releaseName();
        // ```
        if let Some(holder) = self.name_holder.as_ref() {
            holder.release_name();
        }
        // End an opening that still waits for its drive before the quit is queued.
        self.drive_wait
            .note_a_command_sent(crate::drive_wait::CommandEnds::Opening);
        // `let _ =` drops the answer: a worker that has ended needs no quit.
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
        let started = Instant::now();
        // `&` lends what the lock holds; only the thread that runs the quit reads it.
        wait_for_the_engine(
            &crate::mutex_poison_recovery::lock_recovering_from_poison(&self.stages),
            place,
            &self.cache,
        );
        // Nothing waits for the cache's thread when the process ends, so it is asked here.
        // It gets what the engine thread left of its own two waits, so the quit takes no longer than before.
        // What is not written by then is measured again at a later start.
        // `saturating_sub` stops at nothing instead of going below it.
        let left: Duration =
            (SESSION_SAVE_WAIT + ENGINE_END_WAIT).saturating_sub(started.elapsed());
        if !self.cache.finish_writes_within(left) {
            tracing::warn!(
                wait_ms = left.as_millis(),
                "the private cache did not finish writing before the quit"
            );
        }
        *done = true;
    }

    /// Called when a quit is asked from outside the window.
    /// Waits on a thread of its own;
    /// when the window has not left its event loop by then,
    /// quits the engine from that thread and calls `end`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// endUnlessTheWindowLeaves(wait: number, left: { value: boolean }, end: () => void): void
    /// ```
    pub fn end_unless_the_window_leaves(
        &self,
        wait: Duration,
        left: &'static AtomicBool,
        end: impl FnOnce() + Send + 'static,
    ) {
        // What:     `clone()` makes another handle on the same engine for the new thread to own.
        //           `&'static AtomicBool` is a borrow that lasts as long as the program.
        // Why:      The thread may outlive the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // setTimeout(() => { if (!left.value) { quit.quit(); end(); } }, wait);
        // ```
        let quit: EngineQuit = self.clone();
        // `move ||` is an arrow function that takes what it uses with it to the thread.
        std::thread::spawn(move || {
            std::thread::sleep(wait);
            // `Ordering::Acquire` sees everything the window did before it set the flag.
            if left.load(Ordering::Acquire) {
                return;
            }
            tracing::warn!(
                wait_ms = wait.as_millis(),
                "a quit was asked and the window has not left its event loop; ending the app without the window"
            );
            quit.quit();
            end();
        });
    }
}
