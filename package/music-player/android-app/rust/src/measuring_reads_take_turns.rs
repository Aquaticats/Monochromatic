//! The order in which the measuring reads of both jobs are served:
//! what is heard goes first,
//! and behind it one measuring song asks the drive at a time.
//!
//! The charging job measures with as many threads as the phone has cores,
//! and the visible service with half that at least two.
//! A drive that answers one read after another
//! (a slow card,
//! a provider of a cloud folder) would otherwise hold the playing song's next piece behind one read of every thread,
//! and pay for a change of file at every piece.
//! With the turn here the playing song waits behind one read at most,
//! as it does with one thread,
//! and the pieces of one song follow each other while its reader keeps asking.
//! The desktop player has the same sign (`what_is_heard_goes_first.rs`).
//!
//! Only threads that said so take turns ([`give_way_on_this_thread`]):
//! the measuring threads of both jobs say so,
//! and the playing song reads as before.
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
/// `MutexGuard` borrows that value while the lock is held,
/// `LazyLock` builds a value on first use.
use std::sync::{
    Arc,
    Condvar,
    LazyLock,
    Mutex,
    MutexGuard,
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

/// How long a reader keeps the drive after a read without asking for another.
/// A thread reading one song ahead asks again within microseconds,
/// so the pieces of that song follow each other.
/// A decoder that has not asked for this long is busy with the bytes it already has,
/// and another reader may read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOMENT_WITHOUT_ASKING = 1; // milliseconds
/// ```
const MOMENT_WITHOUT_ASKING: Duration = Duration::from_millis(1);

/// What the reader that holds the turn is doing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Doing = 'reading' | 'betweenReads';
/// ```
#[derive(Clone, Copy)]
enum Doing {
    /// A read is out at the drive now;
    /// another reader waits for it to end or for [`STALLED_AFTER`].
    Reading,
    /// A read ended and the reader has not asked for another;
    /// another reader may go once [`MOMENT_WITHOUT_ASKING`] passes.
    BetweenReads,
}

/// One reader that holds the turn.
struct Holder {
    /// Which turn this is,
    /// so a late end of a stolen read frees nothing of its successor's.
    number: u64,
    /// When this read started or ended.
    since: Instant,
    /// What the holder is doing with the turn.
    doing: Doing,
}

/// Who asks the drive now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Asking = {
///   heard: number;
///   measuring?: { number: bigint; since: number; doing: Doing };
///   lastNumber: bigint;
/// };
/// ```
#[derive(Default)]
struct Asking {
    /// Guards alive of readers of what is heard.
    heard: usize,
    /// The reader that holds the measuring turn,
    /// or nothing.
    measuring: Option<Holder>,
    /// The number the last turn got.
    last_number: u64,
}

/// Reading the facts under the one lock.
impl Asking {
    /// Whether the turn is free at `now`:
    /// no reader holds it,
    /// the holder is stalled in a read,
    /// or it has been between reads for a moment.
    fn free(
        &self,
        now: Instant,
        stalled_after: Duration,
        moment: Duration,
    ) -> bool {
        // What:     `let Some(holder) = ... else` runs the first block only when there is a holder,
        //           and the `else` block returns early otherwise.
        // Why:      no holder means nobody keeps the turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!holder) return true;
        // ```
        let Some(holder) = self.measuring.as_ref() else {
            return true;
        };
        // What:     `match` on a two-variant enum picks the time the holder may keep the turn.
        // Why:      a read out is waited for longer than a pause between two reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const limit = holder.doing === 'reading' ? stalledAfter : moment;
        // ```
        let limit = match holder.doing {
            Doing::Reading => stalled_after,
            Doing::BetweenReads => moment,
        };
        // What:     `saturating_duration_since` answers zero instead of panicking when `now` is before the stored moment.
        // Why:      the condition never panics on a clock that did not move.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Math.max(0, now - holder.since) >= limit;
        // ```
        return now.saturating_duration_since(holder.since) >= limit;
    }

    /// How long until the holder may be past the time it keeps the turn,
    /// or nothing when no holder stands and only what is heard blocks.
    fn wait_for(
        &self,
        now: Instant,
        stalled_after: Duration,
        moment: Duration,
    ) -> Option<Duration> {
        // What:     `?` returns no value when there is no holder.
        // Why:      without a holder the waiter sleeps until what is heard changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const holder = this.measuring; if (!holder) return undefined;
        // ```
        let holder = self.measuring.as_ref()?;
        // What:     `match` picks the same limit `free` uses.
        // Why:      the waiter wakes at the first moment the holder may let go.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const limit = holder.doing === 'reading' ? stalledAfter : moment;
        // ```
        let limit = match holder.doing {
            Doing::Reading => stalled_after,
            Doing::BetweenReads => moment,
        };
        // What:     `saturating_sub` answers zero rather than a negative duration.
        // Why:      the sleep length is never negative.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Math.max(0, limit - (now - holder.since));
        // ```
        return Some(limit.saturating_sub(now.saturating_duration_since(holder.since)));
    }

    /// Whether the holder is turn number `number`.
    fn holds(
        &self,
        number: u64,
    ) -> bool {
        // What:     `is_some_and` is true for the holder only when the closure accepts its number.
        // Why:      a late end of a stolen turn must not touch the new holder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.measuring?.number === number;
        // ```
        return self.measuring.as_ref().is_some_and(|holder| return holder.number == number);
    }
}

/// The turns of one drive's readers.
pub(crate) struct ReadingTurns {
    /// The facts,
    /// under one lock held only to read or change them.
    asking: Mutex<Asking>,
    /// Wakes waiting readers when what is heard or a turn changes.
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
static SHARED: LazyLock<Arc<ReadingTurns>> = LazyLock::new(|| return Arc::new(ReadingTurns::new(STALLED_AFTER)));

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
            // What:     `now` is one clock reading used both for the test and the sleep length.
            // Why:      the two agree, so a waiter never sleeps for zero beside a free turn.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const now = performance.now();
            // ```
            let now = Instant::now();
            // What:     `asking.free(...)` tells whether no holder keeps the turn or its holder may let go.
            // Why:      only when nothing is heard and the turn is free may it be taken.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (asking.heard === 0 && asking.free(now, stalledAfter, moment)) break;
            // ```
            if asking.heard == 0 && asking.free(now, self.stalled_after, MOMENT_WITHOUT_ASKING) {
                break;
            }
            asking = self.wait_for_change(asking, now);
        }
        asking.last_number += 1;
        let number = asking.last_number;
        asking.measuring = Some(Holder {
            number,
            since: Instant::now(),
            doing: Doing::Reading,
        });
        return Turn {
            turns: Arc::clone(self),
            number,
        };
    }

    /// Sleeps until what is heard or the holder may change,
    /// giving the lock up while asleep.
    fn wait_for_change<'a>(
        &self,
        asking: MutexGuard<'a, Asking>,
        now: Instant,
    ) -> MutexGuard<'a, Asking> {
        // What:     `if` chooses between a sleep with an end and one without.
        // Why:      what is heard wakes a waiter with a notice; a holder needs a timeout to let another in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waitFor = asking.heard > 0 ? undefined : asking.waitFor(now, stalledAfter, moment);
        // ```
        let wait_for = if asking.heard > 0 {
            None
        } else {
            asking.wait_for(now, self.stalled_after, MOMENT_WITHOUT_ASKING)
        };
        // What:     `match` sleeps on the condition variable either with a timeout or until woken.
        // Why:      a waiter costs no processor time while it sleeps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return waitFor === undefined ? changed.wait(asking) : changed.waitTimeout(asking, waitFor);
        // ```
        return match wait_for {
            Some(wait) => self
                .changed
                .wait_timeout(asking, wait)
                .unwrap_or_else(PoisonError::into_inner)
                .0,
            None => self.changed.wait(asking).unwrap_or_else(PoisonError::into_inner),
        };
    }

    /// Takes the turn for one read of a reader,
    /// or keeps the turn this reader already holds while it asked a moment ago.
    fn begin_read(
        self: &Arc<Self>,
        held: &mut Option<Turn>,
    ) {
        let mut asking = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            // What:     `is_some_and` checks that a held turn still is the current holder's number.
            // Why:      a reader whose turn was taken while it paused must ask for a new one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const mine = held !== undefined && asking.holds(held.number);
            // ```
            let mine = held.as_ref().is_some_and(|turn| return asking.holds(turn.number));
            if !mine {
                // What:     `if let Some(old) = held.take()` takes a stale turn out to drop it.
                // Why:      dropping it needs no lock of ours, and a stale one frees nothing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const old = held; held = undefined; if (old) { drop(old); }
                // ```
                if let Some(old) = held.take() {
                    drop(asking);
                    drop(old);
                    asking = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
                    continue;
                }
            }
            let now = Instant::now();
            if mine && asking.heard == 0 {
                // What:     `if let Some(holder) = ...` reaches the holder this turn names.
                // Why:      the reader keeps its turn and just says a read is out again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // asking.measuring.doing = 'reading'; asking.measuring.since = now;
                // ```
                if let Some(holder) = asking.measuring.as_mut() {
                    holder.doing = Doing::Reading;
                    holder.since = now;
                }
                return;
            }
            if mine {
                // What:     `held.take()` and the two drops give the turn up before waiting.
                // Why:      what is heard goes first, and a measuring reader waits like any other.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const old = held; held = undefined; drop(asking); drop(old);
                // ```
                let old = held.take();
                drop(asking);
                drop(old);
                asking = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
                continue;
            }
            if asking.heard == 0 && asking.free(now, self.stalled_after, MOMENT_WITHOUT_ASKING) {
                asking.last_number += 1;
                let number = asking.last_number;
                asking.measuring = Some(Holder {
                    number,
                    since: now,
                    doing: Doing::Reading,
                });
                // What:     `Some(Turn { ... })` stores the taken turn in the reader for its next reads.
                // Why:      the next piece of the same song needs no wait while the reader keeps asking.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // held = new Turn(self, number);
                // ```
                *held = Some(Turn {
                    turns: Arc::clone(self),
                    number,
                });
                return;
            }
            asking = self.wait_for_change(asking, now);
        }
    }

    /// Says the reader of `held` finished one read;
    /// it keeps the turn for a moment in case it asks again.
    fn end_read(
        &self,
        held: &Option<Turn>,
    ) {
        // What:     `let Some(turn) ... else` returns when this reader holds no turn.
        // Why:      a reader that never took one has nothing to mark.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const turn = held; if (!turn) return;
        // ```
        let Some(turn) = held.as_ref() else {
            return;
        };
        let mut asking = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        let mut changed = false;
        if let Some(holder) = asking.measuring.as_mut() {
            if holder.number == turn.number {
                holder.doing = Doing::BetweenReads;
                holder.since = Instant::now();
                changed = true;
            }
        }
        drop(asking);
        if changed {
            self.changed.notify_all();
        }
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
        // What:     `asking.holds(...)` says whether this turn is still the one out.
        // Why:      a turn taken over while it paused must not clear its successor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const released = asking.holds(this.number);
        // ```
        let released = asking.holds(self.number);
        if released {
            asking.measuring = None;
        }
        drop(asking);
        if released {
            self.turns.changed.notify_all();
        }
    }
}

// What:     `thread_local!` makes a variable with one value per thread; `Cell` is a box whose value can be swapped.
// Why:      a measuring thread of either job says once that it gives way, and nothing between it and its reads
//           changes.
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

/// A file whose reads take a turn first and keep it while the reader keeps asking.
pub(crate) struct TakingTurns<F> {
    /// The file that is read.
    file: F,
    /// The turns its reads take.
    turns: Arc<ReadingTurns>,
    /// The turn this reader holds between its reads.
    held: Option<Turn>,
}

/// Making one.
impl<F> TakingTurns<F> {
    /// `file`,
    /// read in `turns`,
    /// with no turn held yet.
    pub(crate) fn new(file: F, turns: Arc<ReadingTurns>) -> Self {
        return Self {
            file,
            turns,
            held: None,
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
        self.turns.begin_read(&mut self.held);
        let result = self.file.read(into);
        self.turns.end_read(&self.held);
        return result;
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
        self.turns.begin_read(&mut self.held);
        let result = self.file.read_at(offset, into);
        self.turns.end_read(&self.held);
        return result;
    }
}

/// Tests on an imitated slow drive.
#[cfg(test)]
#[path = "measuring_reads_take_turns_tests.rs"]
mod tests;

/// Tests of a reader keeping its song's turn and giving it up.
#[cfg(test)]
#[path = "measuring_reads_keep_the_drive_tests.rs"]
mod keep_tests;
