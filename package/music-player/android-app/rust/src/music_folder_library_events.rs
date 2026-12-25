//! The answers one music-folder owner gives,
//! and the queue the app's one reading thread waits on.
//!
//! What:
//! the owner's thread pushes answers;
//! the reading thread takes them one at a time.
//! The queue ends when the app closes the owner or when the owner's thread ends,
//! also by a failed opening or a panic.
//! Why:
//! a reader must never wait for an answer that cannot come.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Events { async next(): Promise<Event | undefined>; push(e); close(); end(); }
//! ```

/// The first-in-first-out list the answers wait in;
/// TS would use an array with `shift`.
use std::collections::VecDeque;
/// The raw operating-system error number and error kinds.
use std::io;
/// A lock around the queue and the signal a sleeping reader waits for.
/// The one lock is needed because the reader sleeps until the owner's thread or `close` changes the queue.
use std::sync::{
    Condvar,
    Mutex,
    MutexGuard,
    PoisonError,
};
/// The launch entry shape.
use truepeak_core::facts_of_a_library::LaunchEntry;
/// The level shape,
/// which only the tests' copy of the opening's levels names.
#[cfg(test)]
use truepeak_core::facts_of_a_library::Level;
/// The saved place shape.
use truepeak_core::appended_records::ListeningState;
/// The exception Kotlin caught and the provider's error shape.
use crate::music_folder_cache_folders::{
    CaughtException,
    ProviderFailure,
};

/// What the opened library holds,
/// with paths below the opened folder.
#[derive(Clone, Debug)]
pub(crate) struct OpenSummary {
    /// The sorted list a launch shows,
    /// or one run of it once it was handed out by [`Events::wait`].
    /// A queue,
    /// so a run is taken from its front without moving the rest.
    pub(crate) launch_list: VecDeque<LaunchEntry>,
    /// Whether further runs of the same list follow this one.
    pub(crate) more_follows: bool,
    /// Each live path carrying a level.
    #[cfg(test)]
    pub(crate) levels: Vec<(Vec<u8>, Level)>,
    /// This device's last track and position,
    /// when it wrote one inside the opened folder.
    pub(crate) last_place: Option<ListeningState>,
    /// Whether the own facts file had a damaged start.
    pub(crate) damaged_start: bool,
    /// Whether the own facts file had a newer format.
    pub(crate) newer_format: bool,
}

/// How many rows of the opened list one answer hands over.
/// Kotlin makes its arrays and objects for one run at a time,
/// so a long list is never held twice on its side.
pub(crate) const OPENED_ROWS_AT_ONCE: usize = 512;

/// How many rows of a look or write answer one event hands over.
/// Kotlin makes its arrays and objects for one run at a time,
/// so a long answer never holds a string or an object for every track.
pub(crate) const REPORTED_ROWS_AT_ONCE: usize = OPENED_ROWS_AT_ONCE;

/// Splitting an opened list into the runs that are handed out.
impl OpenSummary {
    /// Take the next run off the front of the list,
    /// or `None` when what is left is one run or less.
    fn take_run(&mut self) -> Option<OpenSummary> {
        if self.launch_list.len() <= OPENED_ROWS_AT_ONCE {
            return None;
        }
        return Some(OpenSummary {
            launch_list: self.launch_list.drain(..OPENED_ROWS_AT_ONCE).collect(),
            more_follows: true,
            #[cfg(test)]
            levels: self.levels.clone(),
            last_place: self.last_place.clone(),
            damaged_start: self.damaged_start,
            newer_format: self.newer_format,
        });
    }
}

/// Why opening or writing failed.
#[derive(Clone)]
pub(crate) struct Problem {
    /// The result code shared with Kotlin's `MUSIC_FOLDER_ERROR_*`.
    pub(crate) code: i32,
    /// The operating system's error number when Rust itself met the error on an open file,
    /// or 0.
    pub(crate) errno: i32,
    /// The exception Kotlin caught,
    /// when the failure came from a provider call.
    pub(crate) exception: Option<CaughtException>,
    /// Whether this installation had written this folder before.
    pub(crate) earlier_write_worked: bool,
    /// How many bytes the failed write needed,
    /// or 0 when nothing was being written.
    pub(crate) bytes_needed: u64,
}

/// Name the problem behind one I/O error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const problemOf = (error: Error, earlierWriteWorked: boolean, bytesNeeded: number): Problem => ...
/// ```
pub(crate) fn problem_of(
    error: &io::Error,
    earlier_write_worked: bool,
    bytes_needed: u64,
) -> Problem {
    // What:     `match` looks inside the error for the provider's own shape:
    //           `Some(inner)` is an inner error to ask, `None` is an error made by the app itself.
    // Why:      Only a provider call carries a result code and a caught exception.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inner = error.cause; const provider = inner instanceof ProviderFailure ? inner : undefined;
    // ```
    let provider: Option<&ProviderFailure> = match error.get_ref() {
        Some(inner) => inner.downcast_ref::<ProviderFailure>(),
        None => None,
    };
    // What:     `raw_os_error` is the Linux error number, absent for errors made by the app.
    let errno: i32 = error.raw_os_error().unwrap_or(0);
    let code: i32 = match provider {
        Some(failure) => failure.code,
        None => code_of(errno, error.kind()),
    };
    // What:     `match` takes the exception out of the provider failure, or leaves nothing when there is none.
    // Why:      Kotlin's caught exception travels with the failure so Kotlin can read it again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exception = provider?.exception?.clone() ?? undefined;
    // ```
    let exception: Option<CaughtException> = match provider {
        Some(failure) => failure.exception.clone(),
        None => None,
    };
    return Problem {
        code,
        errno,
        exception,
        earlier_write_worked,
        bytes_needed,
    };
}

/// The Kotlin result code of an error Rust met itself.
fn code_of(
    errno: i32,
    kind: io::ErrorKind,
) -> i32 {
    // Linux numbers: no space 28, quota 122, not permitted 1, permission 13, no file 2, not a folder 20.
    if errno == 28 || errno == 122 {
        return 5;
    }
    if errno == 1 || errno == 13 {
        return 4;
    }
    if errno == 2 || errno == 20 {
        return 1;
    }
    return match kind {
        io::ErrorKind::NotFound => 1,
        io::ErrorKind::Unsupported => 3,
        io::ErrorKind::PermissionDenied => 4,
        io::ErrorKind::StorageFull => 5,
        io::ErrorKind::AlreadyExists => 7,
        io::ErrorKind::InvalidInput => 8,
        _ => 9,
    };
}

/// The answer to a look or a write,
/// with paths below the opened folder.
/// It carries what changed since the answer before and takes nothing else away.
#[derive(Clone)]
pub(crate) struct Report {
    /// The rows of the tracks whose facts were touched since the last answer to a look or a flush.
    /// A row without a length and a level says that nothing about its track counts any longer.
    /// An answer about a written listening place has none.
    pub(crate) rows: VecDeque<LaunchEntry>,
    /// Paths whose old level no longer counts.
    pub(crate) changed: Vec<Vec<u8>>,
    /// Number of records written.
    pub(crate) written: usize,
    /// Why a write failed.
    pub(crate) problem: Option<Problem>,
    /// Paths of the records this answer's write could not put into the folder,
    /// each named once after it was touched,
    /// not again at every later failed write.
    pub(crate) kept: Vec<Vec<u8>>,
    /// Whether this answers a look,
    /// which is what measuring waits for.
    pub(crate) looked: bool,
    /// Whether further runs of the same answer's rows follow this one.
    pub(crate) more_follows: bool,
}

/// Splitting an answer's rows into runs the app can apply one at a time.
impl Report {
    /// Take the next run of rows off the front of the report,
    /// or `None` when what is left is one run or less.
    fn take_run(&mut self) -> Option<Report> {
        if self.rows.len() <= REPORTED_ROWS_AT_ONCE {
            return None;
        }
        return Some(Report {
            rows: self.rows.drain(..REPORTED_ROWS_AT_ONCE).collect(),
            changed: Vec::new(),
            written: self.written,
            problem: self.problem.clone(),
            kept: Vec::new(),
            looked: false,
            more_follows: true,
        });
    }
}

/// One answer of the owner.
/// TS would write `type Event = { opened: OpenSummary | Problem } | { report: Report }`.
#[derive(Clone)]
pub(crate) enum Event {
    /// Opening finished.
    Opened(
        /// The library,
        /// or why it could not be opened.
        Result<OpenSummary, Problem>,
    ),
    /// A look or a write finished.
    Reported(
        /// What the look or write did.
        Report,
    ),
}

/// What the lock guards.
#[derive(Default)]
struct Queue {
    /// Answers nobody took yet.
    waiting: VecDeque<Event>,
    /// The app closed the owner:
    /// nothing more is handed out.
    closed: bool,
    /// The owner's thread ended:
    /// nothing more is added.
    ended: bool,
}

/// The queue shared between the owner's thread,
/// the reading thread and whoever closes.
#[derive(Default)]
pub(crate) struct Events {
    /// The guarded queue.
    queue: Mutex<Queue>,
    /// Signalled whenever the queue changes.
    changed: Condvar,
}

/// The operations on the queue.
impl Events {
    /// Lock the queue.
    /// A lock left by a panicking thread is still usable,
    /// because every change to the queue is whole.
    fn lock(&self) -> MutexGuard<'_, Queue> {
        return self.queue.lock().unwrap_or_else(PoisonError::into_inner);
    }

    /// Add one answer and wake the reader.
    pub(crate) fn push(&self, event: Event) {
        self.lock().waiting.push_back(event);
        self.changed.notify_all();
    }

    /// Wait for the next answer,
    /// or `None` once the owner was closed,
    /// or once its thread ended and every answer was taken.
    /// A long opened list is answered in runs of [`OPENED_ROWS_AT_ONCE`] rows,
    /// before any later answer.
    pub(crate) fn wait(&self) -> Option<Event> {
        let mut queue: MutexGuard<'_, Queue> = self.lock();
        loop {
            if queue.closed {
                return None;
            }
            // What:     `front_mut` borrows the oldest answer where it waits.
            // Why:      A run is cut off the list in place; the rest stays first in the queue.
            if let Some(Event::Opened(Ok(held))) = queue.waiting.front_mut()
                && let Some(run) = held.take_run()
            {
                return Some(Event::Opened(Ok(run)));
            }
            // What:     `front_mut` on a report borrows the oldest answer where it waits.
            // Why:      Its rows are cut into runs in place, so the rest stays first in the queue.
            if let Some(Event::Reported(held)) = queue.waiting.front_mut()
                && let Some(run) = held.take_run()
            {
                return Some(Event::Reported(run));
            }
            // What:     `if let Some(x)` runs the block only when an answer is there.
            if let Some(event) = queue.waiting.pop_front() {
                return Some(event);
            }
            if queue.ended {
                return None;
            }
            // What:     `wait` releases the lock while sleeping and takes it again after a signal.
            queue = self.changed.wait(queue).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Stop handing out answers and wake the reader.
    pub(crate) fn close(&self) {
        let mut queue: MutexGuard<'_, Queue> = self.lock();
        queue.closed = true;
        queue.waiting.clear();
        drop(queue);
        self.changed.notify_all();
    }

    /// Record that no further answer will be added and wake the reader.
    pub(crate) fn end(&self) {
        self.lock().ended = true;
        self.changed.notify_all();
    }

    /// Wait until the owner's thread ended,
    /// so a test can read what it wrote.
    #[cfg(test)]
    pub(crate) fn wait_until_ended(&self) {
        let mut queue: MutexGuard<'_, Queue> = self.lock();
        while !queue.ended {
            queue = self.changed.wait(queue).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Whether the owner was closed.
    pub(crate) fn is_closed(&self) -> bool {
        return self.lock().closed;
    }
}
