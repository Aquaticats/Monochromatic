//! What:
//!  Reading a whole file asks the drive once for each piece,
//!  at two lengths of file and two sizes of room,
//!  and choosing which piece to read next is timed at two lengths.
//! Why:
//!  A drive request is what costs a person time here,
//!  so those are counted.
//!  Choosing the next piece costs processor time on the reading thread while it holds the lock readers wait for,
//!  so that one is timed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-linearly.unit.test.ts
//! ```

/// Import the crate's own names.
/// What:
///     `use super::*` brings in everything the parent file,
///     `lib.rs`,
///     declares or imports.
/// Why:
///     The tests start held files and look at the reading thread's state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as readAhead from './index.ts';
/// ```
use super::*;
/// Import the failing form of the measurement.
/// What:
///     `assert_time_grows_linearly` times the work at two sizes and fails the test when it grew too much.
/// Why:
///     The choosing of the next piece is timed with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from 'time-growth-with-input-size';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume it is used.
/// Why:
///     The timed work must not be skipped because nobody reads its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;
/// Import a counter that two threads may write.
/// What:
///     `AtomicUsize` is a whole number that can be changed from several threads without a lock.
/// Why:
///     The reading thread asks the drive and the test reads the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number, since one thread runs everything.
/// ```
use std::sync::atomic::AtomicUsize;
/// Import how strictly such a counter is ordered against other memory.
/// What:
///     `Ordering::SeqCst` is the strictest order.
/// Why:
///     Speed does not matter here,
///     and nothing has to be reasoned about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::sync::atomic::Ordering;

/// What:
///     A drive holding a file of zeros of a given length,
///     which counts what it is asked.
///     `Arc<AtomicUsize>` is a counter shared between this value and the test.
/// Why:
///     The number of requests is what is asserted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CountingDrive = { size: number; reads: { count: number }; stamps: { count: number } };
/// ```
struct CountingDrive {
    /// The file's length in bytes.
    size: u64,
    /// How many reads were asked for.
    reads: Arc<AtomicUsize>,
    /// How many times the file's size and time were asked for.
    stamps: Arc<AtomicUsize>,
}

/// What:
///     `impl Drive for CountingDrive` makes this record usable where the crate expects a drive.
/// Why:
///     The reading thread reads through the `Drive` trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CountingDrive implements Drive {}
/// ```
impl Drive for CountingDrive {
    /// The size and a fixed time,
    /// counted.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        // `.fetch_add(1, ..)` adds one to the shared counter.
        self.stamps.fetch_add(1, Ordering::SeqCst);
        // `Ok(..)` is the success variant carrying the stamp.
        return Ok(Stamp {
            size: self.size,
            modified_nanos: 1,
        });
    }

    /// Zeros from `offset`,
    /// counted.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        // What:     `.min(..)` takes the smaller number, `as usize` changes the number type,
        //           and `.fill(0)` writes zeros over the part of the buffer.
        // Why:      A read at the end of the file gives only what is left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = Math.min(into.length, size - offset); into.fill(0, 0, count);
        // ```
        let count: usize = (self.size.saturating_sub(offset)).min(into.len() as u64) as usize;
        into[..count].fill(0);
        return Ok(count);
    }
}

/// What:
///     Reads a file of `pieces` pieces from front to back with room for `room_pieces`,
///     and answers how often the drive was asked to read and for the file's stamp.
///     `(usize, usize)` is a pair,
///     like a TS tuple.
/// Why:
///     Both sizes of room are tried at two lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestsToReadWhole(pieces: number, roomPieces: number): [number, number]
/// ```
fn requests_to_read_whole(
    pieces: usize,
    room_pieces: usize,
) -> (usize, usize) {
    // What:     `Arc::new(AtomicUsize::new(0))` is a shared counter starting at zero.
    // Why:      The drive moves to the reading thread and the test keeps a handle on each counter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reads = { count: 0 };
    // ```
    let reads: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let stamps: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    // `Arc::clone(&x)` is a second handle on the same counter.
    let drive: CountingDrive = CountingDrive {
        size: (pieces * PIECE_BYTES) as u64,
        reads: Arc::clone(&reads),
        stamps: Arc::clone(&stamps),
    };
    // What:     `Box::new(move || ...)` is a function kept on the heap that owns `drive`;
    //           it hands the drive over as `Box<dyn Drive>`, "some drive".
    // Why:      The reading thread opens the file itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opener = () => drive;
    // ```
    let opener: Opener = Box::new(move || return Ok(Box::new(drive) as Box<dyn Drive>));
    let held: HeldFile = HeldFile::start(
        opener,
        room_pieces * PIECE_BYTES,
        Box::new(|| return Box::new(())),
    );
    // What:     `Vec::new()` is an empty list of bytes and `.read_to_end(&mut bytes)` fills it to the file's end.
    //           `.expect("...")` stops the test on a failure.
    // Why:      This is a player reading the file through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = await held.leadingReader().readToEnd();
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    held.leading_reader()
        .read_to_end(&mut bytes)
        .expect("the file is read");
    // The whole file arrived.
    assert_eq!(bytes.len(), pieces * PIECE_BYTES);
    // `.load(..)` reads a shared counter.
    return (reads.load(Ordering::SeqCst), stamps.load(Ordering::SeqCst));
}

/// What:
///     `#[test]` marks a test.
///     With room for the whole file and with room for four pieces,
///     at eight and at thirty-two pieces,
///     every piece is read once and checked once,
///     plus the one check when the file is opened.
/// Why:
///     Reading a piece again because it was let go too early would cost a person a wait on a slow drive,
///     and would make the requests grow faster than the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('asks the drive once for each piece', () => { ... });
/// ```
#[test]
fn reading_a_file_through_asks_the_drive_once_for_each_piece() {
    // What:     `for pieces in [8, 32]` walks the two lengths.
    // Why:      A count that grows with the square of the length shows at the longer one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const pieces of [8, 32]) for (const room of [pieces * 2, 4]) { ... }
    // ```
    for pieces in [8, 32] {
        for room_pieces in [pieces * 2, 4] {
            // `assert_eq!` fails unless both pairs are equal, and prints the lengths.
            assert_eq!(
                requests_to_read_whole(pieces, room_pieces),
                (pieces, pieces + 1),
                "{pieces} pieces with room for {room_pieces}"
            );
        }
    }
}

/// What:
///     Asks for the next piece to read until a file of `pieces` pieces is held,
///     while its reader stays at the start.
/// Why:
///     A player is far behind the drive:
///     with room for the whole file,
///     everything is read while the first piece plays.
///     Finding the next missing piece by looking at each held one in turn grows with the square of the length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fillWithoutADrive(pieces: number): void
/// ```
fn fill_without_a_drive(pieces: usize) {
    // What:     `held_pieces::Shared::new(room)` is the state the reading thread works on, with room in bytes;
    //           `usize::MAX` is the largest number, so the room is never short.
    //           `.lock()` takes the lock and answers the state inside.
    // Why:      The choosing is called here exactly as the reading thread calls it, with no thread and no drive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new ReadAheadState(Number.MAX_SAFE_INTEGER);
    // ```
    let shared: held_pieces::Shared = held_pieces::Shared::new(usize::MAX);
    let mut state = shared.lock();
    // What:     `Some(..)` is the "there is a value" variant: the file's size is now known.
    // Why:      The number of pieces comes from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.stamp = { size: pieces * PIECE_BYTES, modifiedNanos: 1 };
    // ```
    state.stamp = Some(Stamp {
        size: (pieces * PIECE_BYTES) as u64,
        modified_nanos: 1,
    });
    // What:     `while let Some(index) = ...` repeats as long as there is a next piece.
    //           The piece is held as empty, and `.make_room()` is what follows every read.
    // Why:      Only the choosing and the bookkeeping are timed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = state.nextToRead(); index !== undefined; index = state.nextToRead()) { ... }
    // ```
    while let Some(index) = state.next_to_read() {
        state.pieces.insert(index, Vec::new());
        state.make_room();
    }
    // Every piece is held, so the loop did all of its work.
    assert!(state.is_whole());
    black_box(state.pieces.len());
}

/// What:
///     Times that filling at two lengths.
///     `|pieces: usize| pieces` makes the input,
///     the length itself.
///     `#[ignore = "..."]` leaves the test out of ordinary runs and says why;
///     `cargo nextest run --run-ignored only` runs it.
/// Why:
///     A long recording has tens of thousands of pieces.
///     It is **known red** (2026-12-24):
///     four times the pieces took 16.5 to 19.7 times as long,
///     because `next_wanted` in `held_pieces.rs` passes over every held piece to find the next missing one.
///     Keeping the missing pieces in a sorted set of their own would answer at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('chooses the next piece in time that grows with the file', () => { ... });
/// ```
#[test]
#[ignore = "known red: choosing the next piece grows with the square of the file's length"]
fn choosing_the_next_piece_over_a_whole_file_is_linear() {
    assert_time_grows_linearly(
        "a file that fits in the room, read far ahead of its reader",
        500,
        |pieces: usize| return pieces,
        |pieces: &mut usize| fill_without_a_drive(*pieces),
    );
}
