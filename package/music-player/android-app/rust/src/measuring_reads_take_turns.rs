//! The order in which the charging job's measuring reads are served:
//! what is heard goes first,
//! and behind it one measuring read asks the drive at a time.
//!
//! The charging job measures with as many threads as the phone has cores.
//! A drive that answers one read after another
//! (a slow card,
//! a provider of a cloud folder) would otherwise hold the playing song's next piece behind one read of every thread.
//! With the turn here it waits behind one read at most,
//! as it does with one thread.
//! The desktop player has the same sign (`what_is_heard_goes_first.rs`).
//!
//! Only threads that said so take turns ([`give_way_on_this_thread`]):
//! the foreground service's measuring and the playing song read as before.
//!
//! This holds a lock,
//! and needs one:
//! who may read next depends on two facts together,
//! whether the playing song reads and whether another measuring read is out.
//! It is held only to look at them,
//! never while the drive is read.

// Android before API 29 has no thread-local storage of its own, and clippy built for it reports a `const`
// initializer as one that could be `const`.
#![allow(clippy::missing_const_for_thread_local, reason = "the initializer already is const")]

/// The package that reads a file ahead;
/// its `Drive` is a file read at a place.
use monochromatic_file_read_ahead::{
    Drive,
    Stamp,
};
/// The decoder's view of where bytes come from:
/// something to read and seek in.
use symphonia::core::io::MediaSource;
/// A value of its own for every thread,
/// like a variable local to one web worker.
use std::cell::Cell;
/// Rust's reading and seeking interfaces.
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// `Arc` is a shared owner,
/// `Condvar` lets a thread sleep until another wakes it,
/// `Mutex` lets one thread at a time touch a value,
/// `LazyLock` builds a value on first use.
use std::sync::{
    Arc,
    Condvar,
    LazyLock,
    Mutex,
    PoisonError,
};
/// Spans of time and points on a clock that only goes forward.
use std::time::{
    Duration,
    Instant,
};

/// A measuring read out for longer than this is not waited for,
/// so one file whose drive never answers does not stop the measuring of all.
/// The desktop player counts a reader as stalled after the same time (`measure/reading_turns.rs`).
pub(crate) const STALLED_AFTER: Duration = Duration::from_secs(10);

/// How often a waiting reader looks whether the read ahead of it has stalled.
const LOOK_AGAIN: Duration = Duration::from_millis(20);

/// Who asks the drive now.
#[derive(Default)]
struct Asking {
    /// Guards alive of readers of what is heard.
    heard: usize,
    /// The measuring read that is out:
    /// its number and when it started.
    measuring: Option<(u64, Instant)>,
    /// The number the last turn got.
    last_number: u64,
}

/// The turns of one drive's readers.
pub(crate) struct ReadingTurns {
    /// The facts,
    /// under one lock held only to read or change them.
    asking: Mutex<Asking>,
    /// Wakes waiting readers when a guard or a turn goes.
    changed: Condvar,
    /// After how long a measuring read is no longer waited for.
    stalled_after: Duration,
}

/// Keeps the sign "what is heard is being read" up until it is thrown away.
pub(crate) struct Heard {
    /// The turns this guard holds back.
    turns: Arc<ReadingTurns>,
}

/// One measuring read's turn,
/// given up when it is thrown away.
pub(crate) struct Turn {
    /// The turns this one was taken from.
    turns: Arc<ReadingTurns>,
    /// Which turn this is,
    /// so a late end of a stalled read gives up nothing of its successor's.
    number: u64,
}

/// The one order of the app's process.
/// What:
///     `fn shared_turns() -> Arc<ReadingTurns>` builds the one turns value of this process.
/// Why:
///     `LazyLock::new` takes a named function,
/// so the process-wide value needs no closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sharedTurns = () => new ReadingTurns(STALLED_AFTER);
/// ```
fn shared_turns() -> Arc<ReadingTurns> {
    return Arc::new(ReadingTurns::new(STALLED_AFTER));
}

static SHARED: LazyLock<Arc<ReadingTurns>> = LazyLock::new(shared_turns);

/// Making,
/// raising and taking turns.
impl ReadingTurns {
    /// Turns that stop waiting for a measuring read after `stalled_after`.
    pub(crate) fn new(stalled_after: Duration) -> Self {
        return Self {
            asking: Mutex::new(Asking::default()),
            changed: Condvar::new(),
            stalled_after,
        };
    }

    /// The turns every part of the app shares.
    pub(crate) fn shared() -> Arc<Self> {
        return Arc::clone(&SHARED);
    }

    /// Says that what is heard is being read;
    /// no measuring read starts while the guard lives.
    pub(crate) fn raise(self: &Arc<Self>) -> Heard {
        self.asking.lock().unwrap_or_else(PoisonError::into_inner).heard += 1;
        return Heard {
            turns: Arc::clone(self),
        };
    }

    /// Waits until nothing that is heard is being read and no other measuring read is out.
    pub(crate) fn take(self: &Arc<Self>) -> Turn {
        let mut asking = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            // What:     `match` reads the measuring holder, treating its absence as free.
            // Why:      the turn is free when nobody has it or its holder has stalled.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const free = measuring === undefined || now - measuring.since >= stalledAfter;
            // ```
            let free: bool = match asking.measuring {
                Some((_, since)) => since.elapsed() >= self.stalled_after,
                None => true,
            };
            if asking.heard == 0 && free {
                break;
            }
            // What:     `wait_timeout` gives the lock up while this thread sleeps and takes it again after.
            // Why:      a stalled holder never wakes anybody, so a waiter looks again by itself.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await Promise.race([changed(), sleep(LOOK_AGAIN)]);
            // ```
            asking = self
                .changed
                .wait_timeout(asking, LOOK_AGAIN)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        asking.last_number += 1;
        let number = asking.last_number;
        asking.measuring = Some((number, Instant::now()));
        return Turn {
            turns: Arc::clone(self),
            number,
        };
    }
}

/// The end of a reading of what is heard.
impl Drop for Heard {
    /// Takes the sign down and wakes the waiting readers.
    fn drop(&mut self) {
        self.turns.asking.lock().unwrap_or_else(PoisonError::into_inner).heard -= 1;
        self.turns.changed.notify_all();
    }
}

/// The end of a measuring read.
impl Drop for Turn {
    /// Gives the turn up and wakes the waiting readers.
    fn drop(&mut self) {
        let mut asking = self.turns.asking.lock().unwrap_or_else(PoisonError::into_inner);
        // What:     `match` reads the measuring holder's number, and clears it only when it is ours.
        // Why:      The turn is only given up when this read still holds it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (asking.measuring?.number === this.number) asking.measuring = undefined;
        // ```
        let mine: bool = match asking.measuring {
            Some((number, _)) => number == self.number,
            None => false,
        };
        if mine {
            asking.measuring = None;
        }
        drop(asking);
        self.turns.changed.notify_all();
    }
}

// What:     `thread_local!` makes a variable with one value per thread; `Cell` is a box whose value can be swapped.
// Why:      the charging job's threads say once that they give way, and nothing between them and the reads changes.
//
// In TS you'd write (pseudocode):
// ```ts
// let givesWay = false; // one per worker
// ```
thread_local! {
    /// Whether this thread's measuring reads take turns.
    static GIVES_WAY: Cell<bool> = const { Cell::new(false) };
}

/// Has every file this thread opens from now on read in turns.
pub(crate) fn give_way_on_this_thread() {
    GIVES_WAY.set(true);
}

/// The turns this thread's reads take,
/// or nothing when it reads as before.
pub(crate) fn turns_of_this_thread() -> Option<Arc<ReadingTurns>> {
    if GIVES_WAY.get() {
        return Some(ReadingTurns::shared());
    }
    return None;
}

/// A file whose every read takes a turn first.
pub(crate) struct TakingTurns<F> {
    /// The file that is read.
    file: F,
    /// The turns its reads take.
    turns: Arc<ReadingTurns>,
}

/// Making one.
impl<F> TakingTurns<F> {
    /// `file`,
    /// read in `turns`.
    pub(crate) fn new(file: F, turns: Arc<ReadingTurns>) -> Self {
        return Self {
            file,
            turns,
        };
    }
}

/// The reading of a file that a decoder reads directly.
impl<F: Read> Read for TakingTurns<F> {
    /// One read of the file,
    /// in a turn.
    fn read(
        &mut self,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let _turn = self.turns.take();
        return self.file.read(into);
    }
}

/// Seeking asks the drive for nothing,
/// so it takes no turn.
impl<F: Seek> Seek for TakingTurns<F> {
    /// Moves the place.
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> std::io::Result<u64> {
        return self.file.seek(to);
    }
}

/// What the decoder asks of a stream beyond reading and seeking.
impl<F: MediaSource> MediaSource for TakingTurns<F> {
    /// Whether the file can be jumped in.
    fn is_seekable(&self) -> bool {
        return self.file.is_seekable();
    }

    /// The file's length.
    fn byte_len(&self) -> Option<u64> {
        return self.file.byte_len();
    }
}

/// The reading of a file that is read ahead into memory.
impl<F: Drive> Drive for TakingTurns<F> {
    /// The file's size and time of change,
    /// which is not a read of its bytes.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return self.file.stamp();
    }

    /// One read at a place,
    /// in a turn.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let _turn = self.turns.take();
        return self.file.read_at(offset, into);
    }
}

/// Tests on an imitated slow drive.
#[cfg(test)]
#[path = "measuring_reads_take_turns_tests.rs"]
mod tests;
