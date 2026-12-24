//! The trash asked for on a thread of its own
//!
//! What:
//! `ask_to_move` and `ask_to_put_back` hand one request to the trash thread and return at once;
//! `deliver` says on the window thread what came of each.
//! Why:
//! the system's trash call takes as long as the drive takes,
//! up to 25 seconds through a Flatpak's portal and without end on a hung drive,
//! and the window draws and answers meanwhile.
//! One thread takes the requests in the order they were asked for,
//! so an Undo never overtakes its move.

/// Import the cell type that lets the window thread change its own state.
/// What:
///     `std::cell::RefCell` holds a value that may be changed through a shared handle,
///     and checks at run time that only one place changes it at a time;
///     its sibling `Cell` only swaps whole values.
/// Why:
///     The state below is a queue that several window callbacks change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object may be changed.
/// ```
use std::cell::RefCell;
/// Import the queue that gives back its oldest entry first.
/// What:
///     `std::collections::VecDeque` is a list that is cheap to take from at both ends;
///     its sibling `Vec` is only cheap at the end.
/// Why:
///     Answers arrive in the order of the requests,
/// so the oldest entry is the one answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an array with `push` and `shift`.
/// ```
use std::collections::VecDeque;
/// Import the wrapper that says a value may be looked at again after a panic.
/// What:
///     `std::panic::AssertUnwindSafe` is a promise to the compiler that nothing half changed is read afterwards.
/// Why:
///     `catch_unwind` asks for that promise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `try`/`catch` asks for no promise.
/// ```
use std::panic::AssertUnwindSafe;
/// Import the function that stops a panic.
/// What:
///     `std::panic::catch_unwind` runs a function and answers with a failure when it panics
///     (Rust's word for an error nobody handles).
/// Why:
///     A panic inside the trash library must not end the thread and leave every later request unanswered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `try { run() } catch (error) { ... }`.
/// ```
use std::panic::catch_unwind;
/// Import the borrowed path type.
/// What:
///     `Path` is a read-only view of a file path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The callers only lend the paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;
/// Import the owned path type.
/// What:
///     `PathBuf` owns its bytes;
///     its sibling `Path` only borrows them.
/// Why:
///     A request outlives the call that made it,
/// so it keeps its own copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;
/// Import the shared ownership type that may cross threads.
/// What:
///     `std::sync::Arc` is a counted shared handle;
///     its sibling `Rc` may not leave its thread.
/// Why:
///     The window thread keeps the trash and the trash thread uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is a shared reference.
/// ```
use std::sync::Arc;
/// Import the channel's receiving end.
/// What:
///     `std::sync::mpsc::Receiver` takes out what the other end of a channel (a queue between threads) put in.
/// Why:
///     The trash thread takes requests and the window thread takes answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `onmessage` side of a `MessagePort`.
/// ```
use std::sync::mpsc::Receiver;
/// Import the channel's sending end.
/// What:
///     `std::sync::mpsc::Sender` puts values into a channel without waiting.
/// Why:
///     Asking must never wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `postMessage` side of a `MessagePort`.
/// ```
use std::sync::mpsc::Sender;
/// Import the maker of a channel.
/// What:
///     `std::sync::mpsc::channel` answers a sender and a receiver joined to each other.
/// Why:
///     Each direction between the two threads needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { port1, port2 } = new MessageChannel();
/// ```
use std::sync::mpsc::channel;
/// Import the length of time type.
/// What:
///     `std::time::Duration` is a span such as half a second.
/// Why:
///     A quit waits for the trash thread no longer than this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Import the handle that reaches the window from another thread.
/// What:
///     `slint::ComponentHandle` is the trait that gives a window its `as_weak`,
///     a handle that does not keep the window alive.
/// Why:
///     The trash thread wakes the window thread through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `new WeakRef(window)`.
/// ```
use slint::ComponentHandle;

/// Imports the window the answers are shown in.
use crate::AppWindow;
/// Imports the file actions and their error type.
use crate::ui_files::{
    FileActionError,
    move_broke_off,
    move_to_trash,
    put_back_broke_off,
    restore_from_trash,
};

/// How long a quit waits for the trash thread to finish what was asked.
///
/// Nothing is lost without the wait:
/// a move to the trash is a rename or a copy that removes the file only after it is whole,
/// so the file stays whole in one of the two places wherever the process ends.
/// The wait lets a move asked for just before the quit happen,
/// and lets an Undo finish its two steps,
/// an empty file at the old name and the rename over it (`trash` crate,
/// `freedesktop.rs`,
/// `restore_all`).
/// It is the time a quit already gives the music folder for its writes (`FOLDER_WRITE_WAIT` in `engine_quit.rs`),
/// and together with the engine's waits it stays below `PROCESS_EXIT_WAIT`.
pub(crate) const QUIT_WAIT: Duration = Duration::from_millis(500);

/// What:
///     `trait Trash` names the two calls that reach the system's trash;
///     `Send + Sync` says a value of it may be used from another thread.
/// Why:
///     A test plays a trash that answers late or never,
///     and no test touches the person's trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Trash { moveToTrash(path: string): boolean; putBack(path: string): void }
/// ```
pub(crate) trait Trash: Send + Sync {
    /// Move the file;
    /// `true` says Undo can be offered.
    fn move_to_trash(
        &self,
        path: &Path,
    ) -> Result<bool, FileActionError>;

    /// Put the file this player last moved from `path` back.
    fn put_back(
        &self,
        path: &Path,
    ) -> Result<(), FileActionError>;
}

/// What:
///     `struct SystemTrash` holds nothing;
///     it is the production `Trash`.
/// Why:
///     It forwards to the two functions of `ui_files`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const systemTrash: Trash = { moveToTrash, putBack: restoreFromTrash };
/// ```
struct SystemTrash;

/// The system's trash.
impl Trash for SystemTrash {
    /// Move the file to the system's trash.
    fn move_to_trash(
        &self,
        path: &Path,
    ) -> Result<bool, FileActionError> {
        return move_to_trash(path);
    }

    /// Put the file back from the system's trash.
    fn put_back(
        &self,
        path: &Path,
    ) -> Result<(), FileActionError> {
        return restore_from_trash(path);
    }
}

/// What:
///     `enum Request` is one of two shapes,
///     and a move also carries the row's name.
/// Why:
///     The message after a move shows the name the row had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { kind: 'move'; name: string } | { kind: 'putBack' };
/// ```
enum Request {
    /// Move the file to the trash.
    Move {
        /// The name of the row,
        /// as the library lists it.
        name: String,
    },
    /// Put the file back.
    PutBack,
}

/// One request on its way to the trash thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Job = { path: string; request: Request; window: WeakRef<AppWindow> };
/// ```
struct Job {
    /// The file.
    path: PathBuf,
    /// What to do with it.
    request: Request,
    /// The window to wake with the answer.
    /// What:
    ///     `slint::Weak<AppWindow>` is a handle that does not keep the window alive and may cross threads.
    /// Why:
    ///     The window itself may not leave its thread.
    window: slint::Weak<AppWindow>,
}

/// What came of one request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { kind: 'moved'; path: string; name: string; wayBack: boolean | Error } | { kind: 'putBack'; error?: Error };
/// ```
enum Answer {
    /// A move ended.
    Moved {
        /// The file that was to move.
        path: PathBuf,
        /// The name of its row.
        name: String,
        /// Whether Undo can be offered,
        /// or why the file stays.
        outcome: Result<bool, FileActionError>,
    },
    /// An Undo ended.
    PutBack(
        /// Nothing,
        /// or why the file stays in the trash.
        Result<(), FileActionError>,
    ),
}

/// The window thread's ends of the trash thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Line = { jobs: Port<Job>; answers: Port<Answer>; ended: Promise<void> };
/// ```
struct Line {
    /// Where requests go.
    jobs: Sender<Job>,
    /// Where answers come from.
    answers: Receiver<Answer>,
    /// Closes when the thread ends;
    /// nothing is ever sent.
    /// What:
    ///     `Receiver<()>` carries the empty value `()`,
    /// TypeScript's `void`.
    /// Why:
    ///     A quit waits on it with a bound,
    /// which waiting for the thread itself does not allow.
    ended: Receiver<()>,
}

/// What the window thread knows about the trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type State = { trash: Trash; line?: Line; underWay: Array<{ path: string; isMove: boolean }> };
/// ```
struct State {
    /// The trash the next thread is started with.
    /// What:
    ///     `Arc<dyn Trash>` is a shared handle to any value with the `Trash` calls.
    /// Why:
    ///     The system's trash in the app,
    /// a played one in tests.
    trash: Arc<dyn Trash>,
    /// The running thread,
    /// started by the first request.
    /// `Option` is "one or none".
    line: Option<Line>,
    /// The requests not yet answered,
    /// oldest first:
    /// the file,
    /// and whether it is a move.
    under_way: VecDeque<(PathBuf, bool)>,
}

// What:     `thread_local!` declares a value of which each thread has its own.
// Why:      Only the window thread asks and shows answers, so no lock is needed.
//
// In TS you'd write (pseudocode):
// ```ts
// const state: State = { trash: systemTrash, underWay: [] };
// ```
thread_local! {
    /// The window thread's trash state.
    static STATE: RefCell<State> = RefCell::new(State {
        // `Arc::new` puts the value behind a shared handle.
        trash: Arc::new(SystemTrash),
        // `None`: no thread yet.
        line: None,
        // An empty queue.
        under_way: VecDeque::new(),
    });
}

/// What:
///     `ask_to_move` asks for `path` to go to the trash and returns at once.
///     A file whose move is already under way is not asked for again.
/// Why:
///     Delete pressed twice on one row is one wish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askToMove(window: AppWindow, name: string, path: string): void
/// ```
pub(crate) fn ask_to_move(
    window: &AppWindow,
    name: &str,
    path: &Path,
) {
    if is_being_moved(path) {
        tracing::debug!(path = %path.display(), "this file's move to the trash is already under way");
        return;
    }
    let request = Request::Move {
        // `to_owned` copies the borrowed text into one the request keeps.
        name: name.to_owned(),
    };
    ask(window, path, request);
}

/// What:
///     `ask_to_put_back` asks for Undo of the move of `path` and returns at once.
/// Why:
///     Putting back waits for the drive as moving does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askToPutBack(window: AppWindow, path: string): void
/// ```
pub(crate) fn ask_to_put_back(
    window: &AppWindow,
    path: &Path,
) {
    ask(window, path, Request::PutBack);
}

/// What:
///     `is_being_moved` says whether the newest request about `path` is a move not yet answered.
/// Why:
///     The file can leave the folder before the system's call returns,
///     and the player's own move is no news to report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isBeingMoved = (path: string) => state.underWay.findLast((entry) => entry.path === path)?.isMove ?? false;
/// ```
pub(crate) fn is_being_moved(path: &Path) -> bool {
    // What:     `with_borrow` lends the thread's state to the closure `|state| { .. }`, an arrow function.
    // Why:      A thread's own value is only reachable this way.
    return STATE.with_borrow(|state| {
        // `.iter().rev()` walks the queue newest first.
        for (asked, is_move) in state.under_way.iter().rev() {
            if asked == path {
                // `*is_move` copies the flag out of the borrowed entry.
                return *is_move;
            }
        }
        return false;
    });
}

/// What:
///     `ask` hands one request to the trash thread,
///     starting it for the first one.
/// Why:
///     Both kinds of request wait in the same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ask(window: AppWindow, path: string, request: Request): void
/// ```
fn ask(
    window: &AppWindow,
    path: &Path,
    request: Request,
) {
    // `matches!` is true when the value has this shape; `{ .. }` ignores what it carries.
    let is_move = matches!(request, Request::Move { .. });
    let job = Job {
        // `to_path_buf` copies the borrowed path into an owned one.
        path: path.to_path_buf(),
        request,
        window: window.as_weak(),
    };
    // `with_borrow_mut` lends the state for changing.
    let sent: bool = STATE.with_borrow_mut(|state| {
        if state.line.is_none() {
            // `Arc::clone` makes a second handle to the same trash.
            state.line = start_line(Arc::clone(&state.trash));
        }
        // `let Some(..) = .. else` leaves when no thread could be started.
        let Some(line) = state.line.as_ref() else {
            return false;
        };
        // `is_err` says the thread is gone.
        if line.jobs.send(job).is_err() {
            state.line = None;
            return false;
        }
        state.under_way.push_back((path.to_path_buf(), is_move));
        return true;
    });
    if !sent {
        tracing::error!(path = %path.display(), "the trash thread took no request");
        // `&` lends the error to the message.
        let refused = if is_move {
            move_broke_off(path)
        } else {
            put_back_broke_off(path)
        };
        crate::ui_overlays::show_file_error(window, &refused);
    }
}

/// What:
///     `start_line` starts the trash thread and answers the window thread's ends of it,
///     or nothing when the system gives no thread.
/// Why:
///     A player that never deletes starts none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startLine(trash: Trash): Line | undefined
/// ```
fn start_line(trash: Arc<dyn Trash>) -> Option<Line> {
    // `channel::<Job>()` answers both ends of a queue of jobs.
    let (jobs, asked) = channel::<Job>();
    let (answering, answers) = channel::<Answer>();
    let (ending, ended) = channel::<()>();
    // What:     `Builder::new().name(..).spawn(move || { .. })` starts a named thread;
    //           `move` hands it the values it uses.
    // Why:      The name shows in a list of the process's threads.
    let spawned = std::thread::Builder::new()
        // `to_owned` makes the text the builder keeps.
        .name("trash".to_owned())
        .spawn(move || {
            // Held until the thread ends: dropping it closes `ended`.
            let _ending: Sender<()> = ending;
            // The loop ends when the window thread drops `jobs` and the queue is empty.
            for job in asked {
                // `&*trash` lends the trash inside the shared handle.
                let answer = run(&*trash, job.path, job.request);
                if answering.send(answer).is_err() {
                    tracing::debug!("the trash answered after the player stopped listening");
                }
                wake(&job.window);
            }
        });
    // `match` takes the two cases of a start: it worked, or the system refused.
    return match spawned {
        // `Some`: here are the ends.
        Ok(_thread) => Some(Line {
            jobs,
            answers,
            ended,
        }),
        Err(error) => {
            tracing::error!(%error, "no thread could be started for the trash");
            None
        }
    };
}

/// What:
///     `run` does one request and answers what came of it,
///     also when the call panics.
/// Why:
///     It runs on the trash thread,
///     which must live for the next request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(trash: Trash, path: string, request: Request): Answer
/// ```
fn run(
    trash: &dyn Trash,
    path: PathBuf,
    request: Request,
) -> Answer {
    return match request {
        Request::Move {
            name,
        } => {
            // `catch_unwind` answers `Err` for a panic; `unwrap_or_else` then makes the failure to show.
            let outcome = catch_unwind(AssertUnwindSafe(|| return trash.move_to_trash(&path)))
                .unwrap_or_else(|_panic| {
                    tracing::error!(path = %path.display(), "the move to the trash broke off");
                    return Err(move_broke_off(&path));
                });
            Answer::Moved {
                path,
                name,
                outcome,
            }
        }
        Request::PutBack => {
            // The same for the way back.
            let outcome = catch_unwind(AssertUnwindSafe(|| return trash.put_back(&path)))
                .unwrap_or_else(|_panic| {
                    tracing::error!(path = %path.display(), "the way back from the trash broke off");
                    return Err(put_back_broke_off(&path));
                });
            // `Answer::PutBack(..)` wraps the outcome in the Undo shape.
            Answer::PutBack(outcome)
        }
    };
}

/// What:
///     `wake` asks the window thread to run `deliver`.
/// Why:
///     Only that thread may change what the window shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// window.deref()?.queueTask(deliver);
/// ```
fn wake(window: &slint::Weak<AppWindow>) {
    // `upgrade_in_event_loop` runs the closure on the window thread with the window, if it still exists.
    if let Err(error) = window.upgrade_in_event_loop(|app| deliver(&app)) {
        tracing::debug!(%error, "the window was gone when the trash answered");
    }
}

/// What:
///     `deliver` shows every answer that has arrived.
/// Why:
///     The message and its Undo come when the file has moved,
///     never before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deliver(window: AppWindow): void
/// ```
pub(crate) fn deliver(window: &AppWindow) {
    loop {
        // The state is given back before anything is shown, so showing may ask the trash again.
        let arrived: Option<Answer> = STATE.with_borrow_mut(|state| {
            // `?` leaves with nothing when there is no thread; `try_recv` never waits and `ok()?` leaves when empty.
            let answer = state.line.as_ref()?.answers.try_recv().ok()?;
            state.under_way.pop_front();
            return Some(answer);
        });
        let Some(answer) = arrived else {
            return;
        };
        match answer {
            Answer::Moved {
                path,
                name,
                outcome,
            } => match outcome {
                Ok(way_back) => {
                    crate::ui_menu::show_moved_to_trash(window, &name, &path, way_back);
                }
                Err(error) => crate::ui_overlays::show_file_error(window, &error),
            },
            Answer::PutBack(outcome) => match outcome {
                // The list brings the row back by itself.
                Ok(()) => tracing::info!("a file was put back from the trash"),
                Err(error) => crate::ui_overlays::show_file_error(window, &error),
            },
        }
    }
}

/// What:
///     `finish_within` closes the line and waits at most `wait` for the thread to finish what was asked;
///     `false` says it is still at work.
/// Why:
///     A quit gives a move its moment,
///     and a drive that never answers must not hold the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function finishWithin(waitMs: number): Promise<boolean>
/// ```
pub(crate) fn finish_within(wait: Duration) -> bool {
    // `take` moves the line out and leaves `None`.
    let Some(line) = STATE.with_borrow_mut(|state| return state.line.take()) else {
        return true;
    };
    // `drop` closes the queue of jobs, which ends the thread's loop after the last one.
    drop(line.jobs);
    // What:     `recv_timeout` waits at most this long; the channel closing is the thread's end.
    // Why:      The timeout case is the drive that has not answered.
    let ended = !matches!(
        line.ended.recv_timeout(wait),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
    );
    if !ended {
        tracing::warn!("the trash has not answered; the player ends without waiting longer");
    }
    return ended;
}

/// What:
///     `replace_trash` makes this thread's requests go to `trash`,
///     with nothing under way.
/// Why:
///     A test plays the trash.
///     `#[cfg(test)]` leaves the function out of the app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceTrash(trash: Trash): void
/// ```
#[cfg(test)]
pub(crate) fn replace_trash(trash: Arc<dyn Trash>) {
    STATE.with_borrow_mut(|state| {
        state.trash = trash;
        state.line = None;
        state.under_way.clear();
    });
}

/// Tests of the trash thread and of the window while it works,
/// in the sidecar file `ui_trash_tests.rs`.
#[cfg(test)]
#[path = "ui_trash_tests.rs"]
mod tests;
