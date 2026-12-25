//! What one held file has in memory,
//! and the choice of the piece to read next.

/// Import the file's size and time.
use super::Stamp;
/// Import the record of which pieces are held,
/// kept so the next missing one is found at once.
/// What:
///     `super::` is the parent module,
///     the crate's own `lib.rs`.
/// Why:
///     The choice of the next piece must not walk the held ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunsOfHeldPieces } from './runs_of_held_pieces';
/// ```
use super::runs_of_held_pieces::RunsOfHeldPieces;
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
/// Import a span of time.
/// What:
///     `Duration` is a length of time (its sibling `Instant` is a moment).
/// Why:
///     How long the drive took to refuse a piece counts beside how often it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: milliseconds as a number
/// ```
use std::time::Duration;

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

/// What:
///     `const` is a fixed value;
///     `u64` (not `usize` or `u32`) is the type the pieces of a file are counted in.
///     It is how many pieces,
///     from the leading reader's place on,
///     are held before another reader's piece is read:
///     8 pieces are 1 MiB,
///     about six seconds of uncompressed CD sound.
/// Why:
///     A measurement looks at places all over the file,
///     and each jump makes a cloud mount start a new request.
///     With only two pieces held,
///     the sound ran out while such jumps were answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PIECES_BEFORE_OTHERS = 8;
/// ```
pub(super) const PIECES_BEFORE_OTHERS: u64 = 8;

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
    /// The first of them that is not there is known to fail,
    /// or nothing more will ever be read:
    /// a read answers an error at once.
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

/// How long the failed tries of a piece may take together
/// before the piece is known to fail,
/// however few they are.
/// A drive can take seconds to refuse a read (a bad sector of a disk),
/// and waiting for three such refusals would keep the sound standing three times as long.
/// About one second is what a person waits for a seek without taking it for stuck,
/// and it is long enough that a drive which refuses within a third of a second still gets its three tries.
/// A choice,
/// not a measurement.
pub(super) const LONGEST_TIME_OF_TRIES: Duration = Duration::from_secs(1);

/// How many tries of a piece must fail in a row,
/// with no read of the drive answering between them,
/// before the piece is known to fail,
/// unless they took `LONGEST_TIME_OF_TRIES` together sooner.
/// With the waits of the reading thread the tries of one piece come 0,
/// 100 and 300 milliseconds after the first,
/// each plus what the drive takes to refuse.
/// So a read that fails once or twice and then works does not reach a reader,
/// and a reader of a piece that keeps failing has its answer in about 300 milliseconds.
pub(super) const TRIES_BEFORE_KNOWN_TO_FAIL: u32 = 3;

/// What:
///     One piece whose read failed:
///     how often in a row,
///     how long the drive took over those tries,
///     and why the last time.
///     `u32` is an unsigned 32-bit number (its sibling `u64` is twice as wide).
/// Why:
///     The count tells a hiccup from a piece that keeps failing and spaces the tries;
///     `u32` is what the doubling of the wait takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Failed = { tries: number; took: number; why: Why };
/// ```
pub(super) struct Failed {
    /// Tries in a row that failed.
    pub(super) tries: u32,
    /// The time the drive took over them together,
    /// without the pauses between them.
    pub(super) took: Duration,
    /// What the last one said.
    pub(super) why: Why,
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
    /// Changed only by `hold` and `make_room`,
    /// which keep `runs` in step.
    pub(super) pieces: BTreeMap<u64, Vec<u8>>,
    /// The numbers in `pieces`,
    /// as runs of neighbours.
    runs: RunsOfHeldPieces,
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
    /// The pieces whose reads failed since the drive last answered one,
    /// by piece number.
    /// Any piece that arrives empties it:
    /// the drive answers again,
    /// so every piece gets fresh tries.
    pub(super) failing: BTreeMap<u64, Failed>,
    /// Set when nobody holds the file any more.
    pub(super) stop: bool,
    /// The thread to wake on news.
    pub(super) waker: Option<Thread>,
}

/// What:
///     `#[cfg(test)]` compiles the child module for tests only,
///     `#[path]` names its file.
/// Why:
///     Its test compares the private choice with the way of looking it replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // held_pieces.choice-of-next-piece.unit.test.ts
/// ```
#[cfg(test)]
#[path = "choice_of_next_piece_tests.rs"]
mod choice_of_next_piece_tests;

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

    /// Why `index` is known to fail,
    /// when it is:
    /// a read of it is answered with this at once.
    pub(super) fn known_to_fail(
        &self,
        index: u64,
    ) -> Option<&Why> {
        // `?` leaves with "nothing" when no try of this piece failed.
        let failed = self.failing.get(&index)?;
        if failed.tries < TRIES_BEFORE_KNOWN_TO_FAIL && failed.took < LONGEST_TIME_OF_TRIES {
            return None;
        }
        // `Some(...)` is the "there is one" answer; `&` lends the reason without copying it.
        return Some(&failed.why);
    }

    /// Takes note that a try of `index` failed after the drive took `took`
    /// and answers how many in a row that makes.
    pub(super) fn note_failed(
        &mut self,
        index: u64,
        why: Why,
        took: Duration,
    ) -> u32 {
        // `map_or` reads the earlier count, or takes 0 when this is the first failure.
        // `|failed| ...` is a short function: the arrow function of TS.
        let earlier = self
            .failing
            .get(&index)
            .map_or(0, |failed| return failed.tries);
        // `saturating_add` stays at the largest number instead of wrapping to 0.
        let tries = earlier.saturating_add(1);
        let before = self
            .failing
            .get(&index)
            .map_or(Duration::ZERO, |failed| return failed.took);
        let together = before.saturating_add(took);
        self.failing.insert(
            index,
            Failed {
                tries,
                took: together,
                why,
            },
        );
        return tries;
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
            while index * (PIECE_BYTES as u64) < end {
                // The first piece that is not there decides: a reader comes to it before any later one.
                if !self.pieces.contains_key(&index) {
                    if self.spent.is_some() || self.known_to_fail(index).is_some() {
                        return Readiness::Failing;
                    }
                    return Readiness::Waiting;
                }
                index += 1;
            }
            return Readiness::Ready;
        }
        if self.spent.is_some() {
            return Readiness::Failing;
        }
        return Readiness::Waiting;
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

    /// Puts away the bytes of a piece that arrived.
    pub(super) fn hold(
        &mut self,
        index: u64,
        piece: Vec<u8>,
    ) {
        // `Vec<u8>` is a growable byte array; it is moved in, not copied.
        self.held_bytes += piece.len();
        self.runs.add(index);
        self.pieces.insert(index, piece);
    }

    /// The first piece from `from` up to but not `end` that is missing and may be read.
    fn first_missing(
        &self,
        from: u64,
        end: u64,
    ) -> Option<u64> {
        let index = self.runs.first_not_held(from);
        if index < end.min(self.piece_count()) {
            // `Some(...)` is the "there is one" answer.
            return Some(index);
        }
        // `None` is "nothing".
        return None;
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
    /// the rest ahead of the leading place and then the rest behind it,
    /// and last,
    /// with nothing else to read,
    /// a piece that failed before.
    pub(super) fn next_to_read(&self) -> Option<u64> {
        if self.spent.is_some() {
            return None;
        }
        if let Some(index) = self.next_wanted() {
            return Some(index);
        }
        return self.failed_to_try_again();
    }

    /// The missing piece that failed and was tried the fewest times,
    /// so that several take turns.
    /// Without this,
    /// a piece that a reader asked for far ahead and was refused would never be tried again,
    /// and would be refused for ever after the drive came back.
    fn failed_to_try_again(&self) -> Option<u64> {
        let mut chosen: Option<(u64, u32)> = None;
        // `&self.failing` lends the map to walk it; `(&index, failed)` takes each entry apart.
        for (&index, failed) in &self.failing {
            // `is_none_or` is "there is no value yet, or it passes this test".
            if self.missing(index) && chosen.is_none_or(|(_, fewest)| return failed.tries < fewest)
            {
                chosen = Some((index, failed.tries));
            }
        }
        // `map` turns `Some((index, tries))` into `Some(index)` and leaves "nothing".
        return chosen.map(|(index, _)| return index);
    }

    /// The piece that readers wait for or that is read ahead,
    /// in the order `next_to_read` tells.
    fn next_wanted(&self) -> Option<u64> {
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
            // The reserve comes before any other reader; a small room has a smaller one.
            // What:     `a..b` is the numbers from `a` up to but not `b`; `min` takes the smaller of two.
            // Why:      A piece known to fail is passed over, so it does not keep every other reader waiting.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let index = leading + 2; index < reserveEnd; index++) if (missing(index)) return index;
            // ```
            let reserve_end = leading + PIECES_BEFORE_OTHERS.min(self.room_pieces() - 1);
            for index in leading + 2..reserve_end {
                if self.missing(index) && self.known_to_fail(index).is_none() {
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
            // What:     `.or_else(..)` calls the short function `|| ..` only when the first answer is "nothing".
            // Why:      The start is looked at when nothing is missing ahead.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return this.firstMissing(leading, count) ?? this.firstMissing(0, leading);
            // ```
            return self
                .first_missing(leading, count)
                .or_else(|| return self.first_missing(0, leading));
        }
        // It does not fit: keep what lies ahead, and the one piece behind.
        return self.first_missing(leading, leading + room - 1);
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
                self.runs.remove(index);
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
                runs: RunsOfHeldPieces::new(),
                held_bytes: 0,
                room_bytes,
                ahead: true,
                leading_at: 0,
                wanted: Vec::new(),
                failing: BTreeMap::new(),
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
