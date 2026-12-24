//! What one held file has in memory,
//! and the choice of the piece to read next.

/// Import the file's size and time.
use super::Stamp;
/// Import a map that keeps its keys in order.
/// What:
///     `BTreeMap` is a `Map` sorted by key (its sibling `HashMap` has no order).
/// Why:
///     Pieces are looked at from the first to the last when one has to go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map, with keys sorted when walked
/// ```
use std::collections::BTreeMap;
/// Import the lock,
/// the signal and the guard of the lock.
/// What:
///     `Mutex<T>` lets one thread at a time at a `T`;
/// `MutexGuard` is the right to do so;
///     `Condvar` lets a thread sleep until another says something changed.
///     `PoisonError` is what a lock answers after a thread died holding it.
/// Why:
///     The reading thread and the readers share one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, promises for waiting
/// ```
use std::sync::{
    Condvar,
    Mutex,
    MutexGuard,
    PoisonError,
};
/// Import the handle of a running thread,
/// to wake it.
use std::thread::Thread;

/// What:
///     `const` is a fixed value;
///     `usize` is the number type of memory sizes.
///     128 KiB is the most one request on a FUSE mount carries by default
///     (`FUSE_DEFAULT_MAX_PAGES_PER_REQ`,
///     32 pages of 4 KiB,
///     in Linux `fs/fuse/fuse_i.h`).
/// Why:
///     A reader waits for one piece at most,
///     so a piece is one request to a cloud or phone mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PIECE_BYTES = 128 * 1024;
/// ```
pub const PIECE_BYTES: usize = 128 * 1024;

/// The fewest pieces a small room keeps:
/// the one behind the leading place,
/// the leading reader's one and the next.
pub const FEWEST_PIECES: usize = 3;

/// What:
///     `enum` is a value that is exactly one of the listed variants.
/// Why:
///     A caller with a deadline reads only when it does not have to wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Readiness = "ready" | "waiting" | "failing";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Readiness {
    /// The bytes ahead are in memory.
    Ready,
    /// They are still coming.
    Waiting,
    /// They are not there and the last read of the drive failed,
    /// or nothing more will ever be read.
    Failing,
}

/// What:
///     Why a read failed:
///     the system's kind of error and its words.
/// Why:
///     An `io::Error` cannot be copied,
///     and every waiting reader needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Why = { kind: string; words: string };
/// ```
pub(super) struct Why {
    /// The system's class of the error.
    pub(super) kind: std::io::ErrorKind,
    /// What it said.
    pub(super) words: String,
}

/// Handing the failure to a waiting reader.
impl Why {
    /// A fresh error that says the same.
    pub(super) fn to_error(&self) -> std::io::Error {
        // `.clone()` copies the text, since the record keeps its own.
        return std::io::Error::new(self.kind, self.words.clone());
    }
}

/// What:
///     Everything about one held file that more than one thread looks at.
/// Why:
///     One record under one lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type State = { stamp?: Stamp; pieces: Map<number, Uint8Array>; leadingAt: number; /* ... */ };
/// ```
pub(super) struct State {
    /// Size and time at opening;
    /// `None` until the file is open.
    pub(super) stamp: Option<Stamp>,
    /// Set when nothing more will ever be read:
    /// the file did not open or it changed.
    pub(super) spent: Option<Why>,
    /// Piece number to its bytes (`Vec<u8>` is a growable byte array).
    pub(super) pieces: BTreeMap<u64, Vec<u8>>,
    /// Bytes in `pieces`.
    pub(super) held_bytes: usize,
    /// Bytes allowed.
    pub(super) room_bytes: usize,
    /// Whether to read more than readers ask for.
    pub(super) ahead: bool,
    /// The byte the leading reader reads next.
    pub(super) leading_at: u64,
    /// Pieces readers wait for,
    /// each with whether the reader is the leading one.
    pub(super) wanted: Vec<(u64, bool)>,
    /// How many reads of the drive failed so far.
    pub(super) failures: u64,
    /// The piece of the last read,
    /// when it failed,
    /// and why.
    pub(super) failing: Option<(u64, Why)>,
    /// Set when nobody holds the file any more.
    pub(super) stop: bool,
    /// The thread to wake on news.
    pub(super) waker: Option<Thread>,
}

/// The piece that holds the byte at `offset`.
pub(super) fn piece_of(offset: u64) -> u64 {
    return offset / PIECE_BYTES as u64;
}

/// The questions asked of the record and the changes made to it.
impl State {
    /// How many pieces the file has;
    /// 0 until it is open.
    pub(super) fn piece_count(&self) -> u64 {
        // `let ... else` leaves early when there is no value.
        let Some(stamp) = self.stamp else {
            return 0;
        };
        // `div_ceil` divides and rounds up: a last short piece counts.
        return stamp.size.div_ceil(PIECE_BYTES as u64);
    }

    /// How many pieces the room takes.
    fn room_pieces(&self) -> u64 {
        return (self.room_bytes / PIECE_BYTES).max(FEWEST_PIECES) as u64;
    }

    /// Whether every byte is in memory.
    pub(super) fn is_whole(&self) -> bool {
        return self.stamp.is_some() && self.pieces.len() as u64 == self.piece_count();
    }

    /// Whether the leading reader can go on for `margin` bytes without waiting.
    pub(super) fn readiness(
        &self,
        margin: usize,
    ) -> Readiness {
        // `is_some_and` is "there is a value and it passes this test".
        if let Some(stamp) = self.stamp {
            let end = stamp
                .size
                .min(self.leading_at.saturating_add(margin as u64));
            let mut index = piece_of(self.leading_at);
            let mut all = true;
            while index * (PIECE_BYTES as u64) < end {
                if !self.pieces.contains_key(&index) {
                    all = false;
                }
                index += 1;
            }
            if all {
                return Readiness::Ready;
            }
        }
        if self.spent.is_some() || self.failing.is_some() {
            return Readiness::Failing;
        }
        return Readiness::Waiting;
    }

    /// Why the last read failed,
    /// when it was of `index` and came after `failures_before` failures.
    pub(super) fn failure_of(
        &self,
        index: u64,
        failures_before: u64,
    ) -> Option<&Why> {
        // `as_ref()` looks into the `Option` without taking the value out; `?` leaves on `None`.
        let (failed, why) = self.failing.as_ref()?;
        if *failed == index && self.failures > failures_before {
            return Some(why);
        }
        return None;
    }

    /// Moves the leading place and answers whether it is now in another piece.
    pub(super) fn move_leading(
        &mut self,
        to: u64,
    ) -> bool {
        let moved = piece_of(to) != piece_of(self.leading_at);
        self.leading_at = to;
        return moved;
    }

    /// Takes back one wish for a piece.
    pub(super) fn unwant(
        &mut self,
        index: u64,
        leading: bool,
    ) {
        for position in 0..self.wanted.len() {
            if self.wanted[position] == (index, leading) {
                // `swap_remove` removes by moving the last entry into the gap.
                self.wanted.swap_remove(position);
                return;
            }
        }
    }

    /// Copies from the held piece at `at` into `into` and answers how many bytes.
    pub(super) fn copy_at(
        &self,
        at: u64,
        into: &mut [u8],
    ) -> usize {
        let Some(piece) = self.pieces.get(&piece_of(at)) else {
            return 0;
        };
        // The place inside the piece; `%` is the remainder.
        let from = (at % PIECE_BYTES as u64) as usize;
        // `saturating_sub` stops at 0 instead of wrapping.
        let count = into.len().min(piece.len().saturating_sub(from));
        // `a[x..y]` is a view of part of an array, like `subarray`.
        into[..count].copy_from_slice(&piece[from..from + count]);
        return count;
    }

    /// Whether a piece is missing and may be read.
    fn missing(
        &self,
        index: u64,
    ) -> bool {
        return index < self.piece_count() && !self.pieces.contains_key(&index);
    }

    /// The piece a waiting reader asks for,
    /// of the leading reader or of the others.
    fn asked(
        &self,
        leading: bool,
    ) -> Option<u64> {
        for &(index, by_leading) in &self.wanted {
            if by_leading == leading && self.missing(index) {
                return Some(index);
            }
        }
        return None;
    }

    /// The piece to read now,
    /// or `None` when there is nothing to do.
    /// In order:
    /// what the leading reader waits for,
    /// the leading reader's piece and the one after it,
    /// what another reader waits for,
    /// the rest ahead of the leading place and then the rest behind it.
    pub(super) fn next_to_read(&self) -> Option<u64> {
        if self.spent.is_some() {
            return None;
        }
        if let Some(index) = self.asked(true) {
            return Some(index);
        }
        let leading = piece_of(self.leading_at);
        if self.ahead {
            for index in [leading, leading + 1] {
                if self.missing(index) {
                    return Some(index);
                }
            }
        }
        if let Some(index) = self.asked(false) {
            return Some(index);
        }
        if !self.ahead {
            return None;
        }
        let count = self.piece_count();
        let room = self.room_pieces();
        if count <= room {
            // The whole file fits: from the leading place to the end, then from the start.
            for index in (leading..count).chain(0..leading.min(count)) {
                if self.missing(index) {
                    return Some(index);
                }
            }
            return None;
        }
        // It does not fit: keep what lies ahead, and the one piece behind.
        let ahead_end = count.min(leading + room - 1);
        for index in leading..ahead_end {
            if self.missing(index) {
                return Some(index);
            }
        }
        return None;
    }

    /// Drops pieces until the room holds them,
    /// the least useful first:
    /// those well behind the leading place,
    /// then those farthest ahead.
    /// A piece somebody waits for stays.
    pub(super) fn make_room(&mut self) {
        let keep_from = piece_of(self.leading_at).saturating_sub(1);
        while self.pieces.len() as u64 > self.room_pieces() {
            let mut victim: Option<u64> = None;
            for &index in self.pieces.keys() {
                let mut asked = false;
                for &(wanted, _) in &self.wanted {
                    asked = asked || wanted == index;
                }
                if asked {
                    continue;
                }
                // Keys come in rising order: the first one behind is the farthest behind,
                // and without any behind the last one is the farthest ahead.
                victim = Some(index);
                if index < keep_from {
                    break;
                }
            }
            let Some(index) = victim else {
                return;
            };
            if let Some(piece) = self.pieces.remove(&index) {
                self.held_bytes -= piece.len();
            }
        }
    }
}

/// What:
///     The record and the signal that says it changed.
/// Why:
///     Readers and the reading thread sleep on one signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shared = { state: State; moved: EventTarget };
/// ```
pub(super) struct Shared {
    /// The record behind its lock.
    state: Mutex<State>,
    /// Signalled on every change.
    pub(super) moved: Condvar,
}

/// Making,
/// taking and waiting on the record.
impl Shared {
    /// An empty record with this much room.
    pub(super) fn new(room_bytes: usize) -> Self {
        return Shared {
            state: Mutex::new(State {
                stamp: None,
                spent: None,
                pieces: BTreeMap::new(),
                held_bytes: 0,
                room_bytes,
                ahead: true,
                leading_at: 0,
                wanted: Vec::new(),
                failures: 0,
                failing: None,
                stop: false,
                waker: None,
            }),
            moved: Condvar::new(),
        };
    }

    /// Takes the record for this thread.
    pub(super) fn lock(&self) -> MutexGuard<'_, State> {
        // A dead thread does not make the bytes wrong, so go on with what is there.
        return self.state.lock().unwrap_or_else(PoisonError::into_inner);
    }

    /// Sleeps until the record changed,
    /// then takes it again.
    pub(super) fn wait<'held>(
        &self,
        held: MutexGuard<'held, State>,
    ) -> MutexGuard<'held, State> {
        return self
            .moved
            .wait(held)
            .unwrap_or_else(PoisonError::into_inner);
    }
}
