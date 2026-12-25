//! What happens at a quit,
//! so the sound stops and the session is saved whatever the music's drive does
//!
//! The engine thread saves as it always did.
//! When it does not answer in time,
//! because a call to a drive holds it,
//! the thread that quits saves the place the engine last made known.
//! A process whose thread waits for an answer of a file system in user space stays until the answer comes:
//! the kernel keeps it,
//! and no code here changes that.

/// Import the engine and what its drop needs.
use super::{
    Engine,
    panic_payload,
};
/// Import the command that asks the worker to quit.
use crate::command::Command;
/// Import the shared slot's two wrappers.
use std::sync::{
    Arc,
    Mutex,
};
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
/// Import the parent module's controller.
use crate::controller::Controller;
/// Import the cache handle,
/// which seals a track's name.
use crate::peakcache::CacheHandle;
/// Import the playback mode.
use crate::command::PlaybackMode;
/// Import the session record.
use crate::session::Session;
/// Import the owned path type.
use std::path::PathBuf;
/// Import the channel types for the stages of a quit and the sealed name.
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
    Sender,
};
/// Import the clock and its length of time.
use std::time::{
    Duration,
    Instant,
};

/// How long a quit waits for the engine thread to save the session
/// before saving what it last made known.
pub(super) const SESSION_SAVE_WAIT: Duration = Duration::from_secs(1);

/// How long the engine thread waits for the music folder to take what was measured and not yet written.
/// What it does not take is measured again at a later start.
const FOLDER_WRITE_WAIT: Duration = Duration::from_millis(500);

/// How long the quitting thread waits,
/// after the save,
/// for the engine thread to end.
pub(super) const ENGINE_END_WAIT: Duration = Duration::from_millis(750);

/// How long sealing the track's name may take in a quit without the engine.
const SEAL_WAIT: Duration = Duration::from_millis(200);

/// How long after a quit asked from outside the window the window has to leave its event loop.
/// A window that runs leaves it within a tenth of a second of such a quit,
/// measured on 2026-12-25 over 126 runs of the real player on half a processor to two,
/// so this is many times that,
/// and with the engine's two waits after it the process still ends within five seconds.
pub const WINDOW_LEAVE_WAIT: Duration = Duration::from_secs(2);

/// How long after the window closes the process is told to end,
/// whatever any thread does.
pub const PROCESS_EXIT_WAIT: Duration = Duration::from_secs(3);

/// What the engine thread reports while it quits.
pub(super) enum QuitStage {
    /// The session is saved.
    Saved,
    /// Everything is put away.
    Finished,
}

/// The place the engine last made known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaceAtQuit = { root?: string; track?: string; positionSecs: number; volume: number; mode: PlaybackMode };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PlaceAtQuit {
    /// The open folder.
    root: Option<PathBuf>,
    /// The selected track,
    /// below that folder.
    track: Option<PathBuf>,
    /// Position in seconds.
    position_secs: f64,
    /// When that position was true,
    /// in nanoseconds since 1970.
    written_at_nanos: u64,
    /// Volume.
    volume: f32,
    /// Playback mode.
    playback_mode: PlaybackMode,
}

/// The quit methods of the controller.
impl Controller {
    /// Take the place as it is now,
    /// without asking any drive.
    pub(super) fn place_at_quit(&self) -> PlaceAtQuit {
        let track: Option<PathBuf> = self.track_below_the_folder();
        return PlaceAtQuit {
            root: self.source_root.clone(),
            track,
            position_secs: self.audible_secs(),
            written_at_nanos: self.time_of_the_present_place(),
            volume: self.volume,
            playback_mode: self.queue.playback_mode(),
        }
    }

    /// The selected track as the session stores it,
    /// below the open folder.
    fn track_below_the_folder(&self) -> Option<PathBuf> {
        // What:     `?` leaves with `None` when there is no value; `ok()?` also when cutting the folder off is refused.
        // Why:      Only a track inside the open folder has a place to save.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!current || !root || !current.startsWith(root)) return undefined; return relative(root, current);
        // ```
        let path: &PathBuf = self.queue.current_path()?;
        let root: &PathBuf = self.source_root.as_ref()?;
        let below = path.strip_prefix(root).ok()?;
        return Some(below.to_path_buf());
    }

    /// Stop the sound,
    /// save,
    /// then give the music folder a moment for what is not written.
    pub(super) fn quit(
        mut self,
        stages: &Sender<QuitStage>,
    ) {
        // What:     `if let Some(output) = self.output.as_ref()` runs when there is a sound output, borrowed.
        // Why:      The sound stops before anything that can take time.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.output?.setPlaying(false);
        // ```
        if let Some(output) = self.output.as_ref() {
            output.set_playing(false);
        }
        self.save_session();
        // `let _ =` drops the answer: a closed channel means nobody waits.
        let _ = stages.send(QuitStage::Saved);
        // `close` frees the controller, so the next line is true when it is sent.
        self.close();
        let _ = stages.send(QuitStage::Finished);
    }

    /// What:
    ///     `close` takes the controller by value (`mut self`,
    ///     so nobody can use it afterwards),
    ///     writes what waits for the music folder,
    ///     ends its worker and frees the controller.
    /// Why:
    ///     it is the part of a quit after the session is saved,
    ///     and a test measures it as one step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void
    /// ```
    pub(crate) fn close(mut self) {
        self.flush_before_switch();
        if let Some(library) = self.music_folder_start.library.take() {
            library.close_within(FOLDER_WRITE_WAIT);
        }
        // What:     the list and the facts are swapped for empty ones; the old ones are freed on their own threads.
        // Why:      freeing a million tracks here takes a quarter of a second.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.queue.letGoOfTheList(); this.replaceKnownFacts(new Map());
        // ```
        self.queue.let_go_of_the_list();
        // The paths of files that would not play are as many as the library in the worst case: freed elsewhere too.
        // `std::mem::take` leaves an empty table behind and hands back the full one.
        let reported = std::mem::take(&mut *crate::mutex_poison_recovery::lock_recovering_from_poison(
            &self.reported_unplayable,
        ));
        crate::prepared_track_list::free_elsewhere(reported);
        self.replace_known_facts(Default::default());
        // `drop` frees the controller here.
        drop(self);
    }
}

/// Put a known place over a stored session,
/// and keep the place by the track's hash whatever the sealing of its name answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sessionWithPlace(stored: Session, place: PlaceAtQuit, sealed?: { name?: string }): Session
/// ```
fn session_with_place(
    stored: Session,
    place: &PlaceAtQuit,
    sealed: Option<Option<String>>,
) -> Session {
    let before: Option<PathBuf> = stored.source_root.clone();
    let mut next: Session = session_with_named_place(stored, place, sealed);
    // What:     `if let (Some(a), Some(b)) = (x, y) && ...` runs when both are present and the folder is the stored one.
    // Why:      A hash is only good for the folder it was taken in.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (place.root && place.track && next.sourceRoot === place.root) next.lastPlace = byHash(place);
    // ```
    if let (Some(root), Some(track)) = (place.root.as_ref(), place.track.as_ref())
        && next.source_root.as_ref() == Some(root)
        && let Some(below) = crate::music_folder_library_service::path_below_root(root, &root.join(track))
    {
        next.last_place = Some(crate::session::PlaceByHash {
            track: crate::session::hash_of_a_track(&below),
            position_secs: place.position_secs,
            written_at_nanos: place.written_at_nanos,
        });
    } else if next.source_root != before {
        next.last_place = None;
    }
    return next
}

/// Put a known place over a stored session.
/// `sealed` is `None` when sealing the track's name did not answer:
/// the stored folder,
/// track and position then stay together as they were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sessionWithPlace(stored: Session, place: PlaceAtQuit, sealed?: { name?: string }): Session
/// ```
fn session_with_named_place(
    stored: Session,
    place: &PlaceAtQuit,
    sealed: Option<Option<String>>,
) -> Session {
    // What:     `stored.clone()` copies the stored record, which is still compared with below.
    // Why:      Everything the place does not name stays as stored.
    // In TS you'd write (pseudocode):
    // ```ts
    // const next = { ...stored, volume: place.volume, playbackMode: place.mode };
    // ```
    let mut next: Session = stored.clone();
    next.volume = place.volume;
    next.playback_mode = place.playback_mode;
    // `let Some(..) = .. else` leaves when no folder is open: the stored one stays.
    let Some(root) = place.root.as_ref() else {
        return next;
    };
    if place.track.is_none() {
        next.source_root = Some(root.clone());
        // The stored name, position and time belong to the folder that was left: with them the next start would
        // take them for a newer place than the one this folder records.
        if stored.source_root.as_ref() != Some(root) {
            next.selected = None;
            next.selected_sealed = None;
            next.position_secs = 0.0;
            next.position_written_at_nanos = None;
        }
        return next;
    }
    // What:     `let Some(answer) = sealed else { ... }` leaves when no answer came in time.
    // Why:      Nothing is known then, so the stored folder and its place stay together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sealed === undefined) return next;
    // ```
    let Some(answer) = sealed else {
        return next;
    };
    // What:     The second `let ... else` runs when the cache answered that it cannot seal the name.
    // Why:      A track, its position and its time are one place. Without the name the stored three stay as they
    //           are, and a folder that is not the stored one starts without a place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer.name === undefined) return stored.sourceRoot === place.root ? next : withoutAPlace(next, place.root);
    // ```
    let Some(sealed_name) = answer else {
        if stored.source_root.as_ref() != Some(root) {
            next.source_root = Some(root.clone());
            next.selected = None;
            next.selected_sealed = None;
            next.position_secs = 0.0;
        }
        return next;
    };
    next.source_root = Some(root.clone());
    next.selected = None;
    next.selected_sealed = Some(sealed_name);
    next.position_secs = place.position_secs;
    next.position_written_at_nanos = Some(
        place
            .written_at_nanos
            .max(stored.position_written_at_nanos.unwrap_or(0)),
    );
    return next
}

/// Save the session from the place the engine last made known.
/// The cache seals the name on its own thread,
/// and the answer is awaited for a stated time only,
/// so a held cache cannot hold the quit.
fn save_without_the_engine(
    place: &PlaceAtQuit,
    cache: &CacheHandle,
) {
    // `match` picks by whether a track is known.
    let sealed: Option<Option<String>> = match place.track.clone() {
        None => Some(None),
        // What:     `ask_to_seal` sends the question and gives the channel its answer comes on, or `None` when the
        //           cache is closed. `recv_timeout` waits for that long at most. `.as_deref()` lends the sealed
        //           bytes, and `.map(encode_hex)` writes them as the text the session file holds.
        // Why:      "Not answered" and "cannot seal" are told apart, because only the caller knows what stays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = await withTimeout(cache.askToSeal(track), SEAL_WAIT);
        // ```
        Some(track) => match cache.ask_to_seal(&track, std::thread::current()) {
            Some(answered) => match answered.recv_timeout(SEAL_WAIT) {
                Ok(bytes) => Some(bytes.as_deref().map(crate::peakcache::encode_hex)),
                Err(_no_answer_in_time) => None,
            },
            None => None,
        },
    };
    // The saving thread does it, so a disk that holds a save holds the quit no longer than its wait below.
    // `place.clone()` makes a copy the other thread can own.
    Session::update_later("the place at quit", (place.clone(), sealed), put_the_place);
}

/// Put the last known place into the stored session,
/// on the saving thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putThePlace(session: Session, [place, sealed]: [PlaceAtQuit, Sealed?]): void
/// ```
fn put_the_place(session: &mut Session, (place, sealed): (PlaceAtQuit, Option<Option<String>>)) {
    // `*session = ...` writes into the borrowed record; `&place` only lends the place.
    *session = session_with_place(session.clone(), &place, sealed);
}

/// Wait for the engine thread's stages,
/// and save in its place when it does not.
pub(super) fn wait_for_the_engine(
    stages: &Receiver<QuitStage>,
    place: Option<PlaceAtQuit>,
    cache: &CacheHandle,
) {
    // `Instant` is a point of the clock that only goes forward.
    let began = std::time::Instant::now();
    // `match` on what came within the wait.
    match stages.recv_timeout(SESSION_SAVE_WAIT) {
        Ok(QuitStage::Saved) => {
            let _ = stages.recv_timeout(ENGINE_END_WAIT);
        }
        Ok(QuitStage::Finished) | Err(RecvTimeoutError::Disconnected) => {}
        Err(RecvTimeoutError::Timeout) => {
            tracing::warn!(
                wait_ms = SESSION_SAVE_WAIT.as_millis(),
                "the engine thread did not answer the quit; saving the place it last made known"
            );
            if let Some(known) = place {
                save_without_the_engine(&known, cache);
            }
        }
    }
    // What the window saved last may still wait on the saving thread, which ends with the process.
    // Both waits of a quit together are the time given; what is left of it is waited here.
    let left: Duration = (SESSION_SAVE_WAIT + ENGINE_END_WAIT).saturating_sub(began.elapsed());
    if !Session::finish_saves(left) {
        tracing::warn!("the last changes of the session were not saved in time");
    }
}

/// End the process `wait` from now,
/// from a thread of its own,
/// unless it has ended by itself:
/// whatever still waits for a drive or a session bus is left.
pub fn end_the_process_after(wait: Duration) {
    std::thread::spawn(move || {
        std::thread::sleep(wait);
        tracing::warn!("the app did not finish closing in time; ending the process");
        std::process::exit(0);
    });
}


/// Everything a quit needs,
/// apart from the window that usually asks for it.
///
/// A window that waits for a compositor that stopped answering handles no press and no quit.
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
}

/// What an `EngineQuit` does.
impl EngineQuit {
    /// Put the parts together.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(tx, worker, cache, stages, knownPlace)
    /// ```
    pub(super) fn new(
        tx: Sender<Command>,
        worker: Thread,
        cache: CacheHandle,
        stages: Receiver<QuitStage>,
        known_place: Arc<Mutex<Option<PlaceAtQuit>>>,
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
        let left: Duration = (SESSION_SAVE_WAIT + ENGINE_END_WAIT).saturating_sub(started.elapsed());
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
                "a quit was asked and the window did not answer it; ending the app without the window"
            );
            quit.quit();
            end();
        });
    }
}

/// The quit of the engine as the window sees it.
impl Engine {
    /// Stop the sound and save the session,
    /// as [`EngineQuit::quit`] says.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// quit(): void
    /// ```
    pub fn quit(&self) {
        self.quit.quit();
    }

    /// Another handle on this engine's quit,
    /// for a thread other than the window's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// quitHandle(): EngineQuit
    /// ```
    pub fn quit_handle(&self) -> EngineQuit {
        // `clone()` shares the channel, the thread and the slots; nothing behind them is copied.
        return self.quit.clone();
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

/// Publish the controller's place for a quit the engine thread does not answer.
pub(super) fn publish_place(
    controller: &Controller,
    known_place: &Arc<Mutex<Option<PlaceAtQuit>>>,
) {
    // What:     The lock gives a turn on the shared slot, freed at the end of the line.
    // Why:      A call that holds the engine thread next must find the place here.
    // In TS you'd write (pseudocode):
    // ```ts
    // knownPlace.current = controller.placeAtQuit();
    // ```
    *crate::mutex_poison_recovery::lock_recovering_from_poison(known_place) =
        Some(controller.place_at_quit());
}

/// Tests of the quit.
#[cfg(test)]
#[path = "engine_quit_tests.rs"]
mod tests;
