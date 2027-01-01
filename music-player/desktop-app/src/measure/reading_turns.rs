//! Whose turn it is to read:
//! the readers of all sweeps together,
//! the sign that what is heard goes first,
//! and the files that do not answer.
//!
//! A reader holds a turn for one file.
//! Before each small piece it asks whether it may go on.
//! A reader that has not moved for a while is not counted,
//! so another takes its place.

/// The number of readers is searched for in the sibling file.
use super::how_many_readers::ReaderCount;
/// Import the sign that what is heard goes first.
use crate::what_is_heard_goes_first::HeardFirst;
/// Import the locks of the standard library.
/// What:
///     `Arc` shares ownership,
/// `Condvar` sleeps and wakes threads,
/// `Mutex` guards a value.
/// Why:
///     Readers on many threads wait for their turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import.
/// ```
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    PoisonError,
};
/// Import the clock.
use std::time::{
    Duration,
    Instant,
};

/// A window of the search lasts at least this long.
pub(crate) const WINDOW: Duration = Duration::from_millis(200);
/// A reader that has not moved for this long is not counted.
/// It only lets another one start.
pub(crate) const STALLED_AFTER: Duration = Duration::from_secs(10);
/// Pieces per allowed reader a window needs before its rate says anything.
const PIECES_FOR_A_RATE: u32 = 4;
/// How long a held reader sleeps before it looks again.
const LOOK_AGAIN: Duration = Duration::from_millis(20);

/// One reader that holds a turn.
struct Reader {
    /// Its number.
    id: u64,
    /// The sweep it belongs to.
    sweep: u64,
    /// When it last started or finished a piece.
    moved: Instant,
    /// True while this module holds it back,
    /// which is no stall.
    held: bool,
}

/// Everything the turns decide from.
struct Turns {
    /// Readers holding a turn,
    /// the longest holder first.
    readers: Vec<Reader>,
    /// The search for how many may read.
    count: ReaderCount,
    /// Start of the running window.
    window_start: Instant,
    /// Bytes read in the running window.
    bytes: u64,
    /// Pieces read in the running window.
    pieces: u32,
    /// Raises of the sign when the window started.
    raised_before: u64,
    /// Last number given out,
    /// to readers and to sweeps.
    last_number: u64,
}

/// The turns of one controller's sweeps.
pub(crate) struct ReadingTurns {
    /// One lock for the whole state,
    /// held for a few steps between two pieces and never across a read.
    turns: Mutex<Turns>,
    /// Wakes readers when a turn ends or the number allowed changes.
    changed: Condvar,
    /// The sign that what is heard goes first.
    pub(crate) heard: Arc<HeardFirst>,
    /// When an unmoved reader stops counting.
    stalled_after: Duration,
    /// The clock that times each reader's last move,
    /// the monotone clock in production or one a test moves.
    now: Arc<dyn Fn() -> Instant + Send + Sync>,
}

/// One reader's turn;
/// dropping it gives the place back.
pub(crate) struct Turn {
    /// The turns this one is part of.
    turns: Arc<ReadingTurns>,
    /// The reader's number.
    id: u64,
}

/// Taking a turn and looking at all of them.
impl ReadingTurns {
    /// Turns for at most `most` readers at once.
    pub(crate) fn new(
        most: usize,
        heard: Arc<HeardFirst>,
        stalled_after: Duration,
        now: Arc<dyn Fn() -> Instant + Send + Sync>,
    ) -> ReadingTurns {
        return ReadingTurns {
            turns: Mutex::new(Turns {
                readers: Vec::new(),
                count: ReaderCount::new(most),
                window_start: (now)(),
                bytes: 0,
                pieces: 0,
                raised_before: 0,
                last_number: 0,
            }),
            changed: Condvar::new(),
            heard,
            stalled_after,
            now,
        };
    }

    /// A number no other sweep has,
    /// to ask later about its readers.
    pub(crate) fn number_a_sweep(&self) -> u64 {
        let mut turns = self.turns.lock().unwrap_or_else(PoisonError::into_inner);
        turns.last_number += 1;
        return turns.last_number;
    }

    /// Readers of `sweep` that have not moved for too long.
    pub(crate) fn stalled(
        &self,
        sweep: u64,
    ) -> usize {
        let turns = self.turns.lock().unwrap_or_else(PoisonError::into_inner);
        // What:     `iter().filter(..).count()` counts the entries for which the closure `|reader|` is true.
        // Why:      The sweep's coordinator does not wait for a file that does not answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return readers.filter((reader) => reader.sweep === sweep && isStalled(reader)).length;
        // ```
        let mut stalled: usize = 0;
        for reader in &turns.readers {
            if reader.sweep == sweep && self.is_stalled(reader) {
                stalled += 1;
            }
        }
        return stalled;
    }

    /// True when a reader that is not held back has not moved for too long.
    fn is_stalled(
        &self,
        reader: &Reader,
    ) -> bool {
        return !reader.held
            && (self.now)().saturating_duration_since(reader.moved) > self.stalled_after;
    }

    /// Waits for a place and takes it.
    pub(crate) fn take(
        self: &Arc<ReadingTurns>,
        sweep: u64,
    ) -> Turn {
        let mut turns = self.turns.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            let mut counted: usize = 0;
            for reader in &turns.readers {
                if !self.is_stalled(reader) {
                    counted += 1;
                }
            }
            if counted < turns.count.allowed() {
                break;
            }
            // What:     `wait_timeout` sleeps until woken or the time passes and gives the lock back.
            // Why:      A reader that stalls wakes nobody, so a waiting one looks again by itself.
            turns = self
                .changed
                .wait_timeout(turns, LOOK_AGAIN)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        // Time without any reader is not part of a rate.
        if turns.readers.is_empty() {
            self.new_window(&mut turns);
        }
        turns.last_number += 1;
        let id: u64 = turns.last_number;
        turns.readers.push(Reader {
            id,
            sweep,
            moved: (self.now)(),
            held: false,
        });
        return Turn {
            turns: Arc::clone(self),
            id,
        };
    }

    /// Forgets the running window.
    fn new_window(
        &self,
        turns: &mut Turns,
    ) {
        turns.window_start = (self.now)();
        turns.bytes = 0;
        turns.pieces = 0;
        turns.raised_before = self.heard.times_raised();
    }
}

/// What a reader does between two pieces.
impl Turn {
    /// Returns true when this reader may ask the drive for its next piece,
    /// and false once a quit was asked for.
    /// What:
    ///     `bool` is the answer "may read" or "stop";
    ///     its siblings are `Result<bool, Error>` (which this needs no error text for)
    ///     and `()` (which cannot say the reader must stop).
    /// Why:
    ///     a measuring read that sees the quit must not start another piece of its file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitToRead(): boolean
    /// ```
    pub(crate) fn wait_to_read(&self) -> bool {
        loop {
            // What: ask whether the player is quitting before marking this reader and waiting.
            // Why: no new piece starts after the quit was asked for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (SweepGate.shared().isQuitting()) return false;
            // ```
            if crate::sweep_gate::SweepGate::shared().is_quitting() {
                return false;
            }
            self.mark(true);
            self.turns.heard.wait_until_lowered();
            // What: check the quit again after the wait, which a quit can end.
            // Why: the wait may have been woken by the quit rather than by the sign lowering.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (SweepGate.shared().isQuitting()) return false;
            // ```
            if crate::sweep_gate::SweepGate::shared().is_quitting() {
                return false;
            }
            let mut turns = self
                .turns
                .turns
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            // What:     count the counted readers that hold their turn longer than this one.
            // Why:      When fewer are allowed, the newest ones pause between two pieces, not after their file.
            // A reader that holds a file on a leaving drive waits for nothing: its read is refused.
            // What:     `true` says the piece may be asked for; a leaving drive refuses it at the read itself.
            // Why:      an eject keeps its retry meaning, while a quit returns false and starts nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (SweepGate.shared().isDriveLeaving()) return true;
            // ```
            if crate::sweep_gate::SweepGate::shared().is_drive_leaving() {
                return true;
            }
            let mut ahead: usize = 0;
            for reader in &turns.readers {
                if reader.id == self.id {
                    break;
                }
                if !self.turns.is_stalled(reader) {
                    ahead += 1;
                }
            }
            if ahead < turns.count.allowed() && !self.turns.heard.is_raised() {
                for reader in &mut turns.readers {
                    if reader.id == self.id {
                        reader.held = false;
                        reader.moved = (self.turns.now)();
                    }
                }
                // What: `true` says the next piece may be asked for.
                // Why: the turn is free and nothing that is heard holds it back.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return true;
                // ```
                return true;
            }
            drop(
                self.turns
                    .changed
                    .wait_timeout(turns, LOOK_AGAIN)
                    .unwrap_or_else(PoisonError::into_inner),
            );
        }
    }

    /// True when this reader is not held back and its last request has not moved for too long.
    pub(crate) fn is_silent(&self) -> bool {
        let turns = self
            .turns
            .turns
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for reader in &turns.readers {
            if reader.id == self.id {
                return self.turns.is_stalled(reader);
            }
        }
        return false;
    }

    /// Sets whether this reader is held back,
    /// and that it moved now.
    fn mark(
        &self,
        held: bool,
    ) {
        let mut turns = self
            .turns
            .turns
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for reader in &mut turns.readers {
            if reader.id == self.id {
                reader.held = held;
                reader.moved = (self.turns.now)();
            }
        }
    }

    /// Counts a piece that arrived,
    /// and judges the window when it is long enough.
    pub(crate) fn has_read(
        &self,
        bytes: usize,
    ) {
        self.mark(false);
        let mut turns = self
            .turns
            .turns
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        turns.bytes += bytes as u64;
        turns.pieces += 1;
        let elapsed: Duration = (self.turns.now)().saturating_duration_since(turns.window_start);
        let allowed: usize = turns.count.allowed();
        // What:     `u32::try_from` converts the wider `usize` to `u32`, giving the largest on overflow.
        // Why:      The piece counter is a `u32`.
        let needed: u32 = u32::try_from(allowed)
            .unwrap_or(u32::MAX)
            .saturating_mul(PIECES_FOR_A_RATE);
        if elapsed < WINDOW || turns.pieces < needed {
            return;
        }
        // A window in which something was heard first, or with too few readers, says nothing.
        let undisturbed: bool =
            !self.turns.heard.is_raised() && self.turns.heard.times_raised() == turns.raised_before;
        if undisturbed && turns.readers.len() >= allowed {
            let rate: f64 = turns.bytes as f64 / elapsed.as_secs_f64();
            let next: usize = turns.count.next(rate);
            if next != allowed {
                tracing::debug!(readers = next, rate, "background readers changed");
                self.turns.changed.notify_all();
            }
        }
        self.turns.new_window(&mut turns);
    }
}

/// Gives the place back,
/// also when the reader's thread panics.
impl Drop for Turn {
    /// Removes the reader and wakes the waiting ones.
    fn drop(&mut self) {
        let mut turns = self
            .turns
            .turns
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut left: Vec<Reader> = Vec::with_capacity(turns.readers.len());
        for reader in turns.readers.drain(..) {
            if reader.id != self.id {
                left.push(reader);
            }
        }
        turns.readers = left;
        self.turns.changed.notify_all();
    }
}
