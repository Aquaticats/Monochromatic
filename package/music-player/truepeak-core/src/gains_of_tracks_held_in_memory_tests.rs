//! Tests for the in-memory table of track gains shared by both music player apps.
//!
//! What:
//! These tests drive the writer and reader handles through long fills,
//! replacements,
//! removals,
//! clears,
//! the entry bound with and without startable tracks,
//! tiny gains,
//! path separation,
//! part sharing,
//! and the measured per-track memory charge that justifies the cache budget share.
//! Why:
//! A track start reads this table on its own thread and must keep working while the cache actor writes,
//! and the table must stay inside the existing cache cap at large library sizes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gains_of_tracks_held_in_memory.unit.test.ts
//! ```

/// Import the table,
/// key type,
/// key function and private test helpers from the module under test.
/// What:
///     `super::*` brings `GainsOfTracksHeldInMemory`,
/// `GainsOfTracksReader`,
/// `track_gain_key`,
///     `TrackGainKey`,
/// `GainEntry`,
/// the part and snapshot internals,
/// and the constants into these tests.
/// Why:
///     Tests sit beside the module and drive its public surface plus small internal facts such as part sharing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as gainsTable from "./gains_of_tracks_held_in_memory.ts";
/// ```
use super::*;

/// Import the part types,
/// constants,
/// and helper estimates directly from the sibling parts module.
/// What:
///     `super::parts::*` brings `GainEntry`,
/// `Part`,
/// `TableSnapshot`,
/// `PART_ENTRIES`,
///     `MIN_PART_ENTRIES` and the held-bytes helper into these tests.
/// Why:
///     Tests inspect part sharing and measure the same stored entry layout the production parts use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as parts from "./gains_of_tracks_held_in_memory/parts.ts";
/// ```
use super::parts::*;

/// Import the cache budget helper whose split this table's share belongs to.
/// What:
///     `cache_budget` computes the resident cache cap and its named store shares.
/// Why:
///     The tests prove the gain table's share is counted inside the cap and holds a million tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cacheBudget from "./cache_budget.ts";
/// ```
use crate::cache_budget;
/// Import the one hang limit every test waits under.
use monochromatic_waiting_in_tests::A_HANG;

/// Import the standard memory-size query for the entry layout test.
/// What:
///     `size_of` returns the compile-time byte size of a Rust type.
/// Why:
///     One stored entry must be exactly the eight-byte key plus the four-byte gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Type sizes are not queried in TS.
/// ```
use std::mem::size_of;

/// Import the multi-producer channel used to pause the writer at the middle of a fill.
/// What:
///     `mpsc` provides channels for sending one value between the test's threads.
/// Why:
///     The long-fill test holds the writer midway while a reader reads the published snapshot,
///     and a bounded receive proves the read returns without waiting for the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A promise or condition variable coordinates threads in TS.
/// ```
use std::sync::mpsc;

/// Import the shared pointer used to hold a snapshot read in the part-sharing test.
/// What:
///     `Arc` is a thread-safe reference-counted pointer,
/// sibling of single-threaded `Rc` and single-owner `Box`.
/// Why:
///     Snapshots and their parts are shared with `Arc`,
/// so the test compares which part allocations stayed shared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Object identity comparisons need no explicit shared-pointer type in TS.
/// ```
use std::sync::Arc;

/// Import the thread spawner used for the concurrent long-fill test.
/// What:
///     `thread` spawns operating-system threads inside the test process.
/// Why:
///     The writer and reader must run on different threads to prove reads do not wait for the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Web Workers or worker_threads would run the two roles concurrently.
/// ```
use std::thread;

/// Import the duration type used for receive timeouts.
/// What:
///     `Duration` is a non-negative time span used as a channel wait bound.
/// Why:
///     A read that wrongly blocked fails the test at the timeout instead of hanging the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const timeoutMs = 10_000;
/// ```
use std::time::Duration;

/// Import the monotonic clock used by the release-build million-key measurement.
/// What:
///     `Instant` is a monotonic point in time whose elapsed duration is not affected by wall-clock changes.
/// Why:
///     The fill measurement times only the batch writes between two clock reads and puts the figure in the README.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = performance.now();
/// ```
use std::time::Instant;

/// The library size the design uses for its per-track memory example.
/// What:
///     `DESIGN_LIBRARY_TRACKS` is 4,500 tracks,
/// the design's worked library size.
/// Why:
///     Measuring this built table shows the real bytes per track behind the reserved charge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESIGN_LIBRARY_TRACKS = 4_500;
/// ```
const DESIGN_LIBRARY_TRACKS: usize = 4_500;

/// The library size the maximum cache cap must hold in this table.
/// What:
///     `MILLION_TRACKS` is 1,000,000 tracks.
/// Why:
///     The design requires the table's share of the maximum cache cap to hold a library of a million tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLION_TRACKS = 1_000_000;
/// ```
const MILLION_TRACKS: usize = 1_000_000;

/// The number of tracks the long-fill test writes across its two slices.
/// What:
///     `LONG_FILL_TRACKS` is 20,000 records,
/// many parts' worth of inserts.
/// Why:
///     The fill is long enough to span many part replacements while the reader checks halfway through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_FILL_TRACKS = 20_000;
/// ```
const LONG_FILL_TRACKS: usize = 20_000;

/// The size of the long fill's first slice.
/// What:
///     `HALF_FILL_TRACKS` is half of `LONG_FILL_TRACKS`.
/// Why:
///     The writer pauses after this many records so the reader proves a mid-fill read sees a published snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HALF_FILL_TRACKS = LONG_FILL_TRACKS / 2;
/// ```
const HALF_FILL_TRACKS: usize = LONG_FILL_TRACKS / 2;

/// The slice size the apps use when filling the table after launch.
/// What:
///     `FILL_SLICE_TRACKS` is 1,024 track pairs per batch write.
/// Why:
///     The release-build million-key measurement fills the table in slices of this size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILL_SLICE_TRACKS = 1_024;
/// ```
const FILL_SLICE_TRACKS: usize = 1_024;

/// Build a distinct key for a test track without hashing a path string.
/// What:
///     `key_for_index` turns an index into its big-endian eight-byte key.
///     `usize` (sibling `u32`) holds the test indexes without casts;
/// the returned key is `[u8; 8]`.
/// Why:
///     Big-endian bytes sort in the same order as the indexes,
///     so tests can reason about which part and entry the sorted table chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyForIndex(index: number): Uint8Array { return u64beBytes(BigInt(index)); }
/// ```
fn key_for_index(index: usize) -> TrackGainKey {
    // What:     Widen the index to `u64` and convert it to eight big-endian bytes.
    // Why:      The resulting key sorts in index order and fills exactly eight bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bigEndianU64(BigInt(index));
    // ```
    return (index as u64).to_be_bytes();
}

/// A read from another thread returns the published snapshot while the writer waits midway through a long fill.
/// What:
///     `reads_return_while_the_writer_is_midway_through_a_long_fill` pauses the writer after half its inserts,
///     reads the first and last keys from another thread,
/// and checks the first is known and the last is not yet.
/// Why:
///     A track start must read its gain from memory without waiting for the cache actor's write to finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writer writes first half; reader reads; writer writes second half;
/// expect(first).toBe(gain); expect(last).toBe(undefined);
/// ```
#[test]
fn reads_return_while_the_writer_is_midway_through_a_long_fill() {
    // What:     Create a table with room for the whole long fill.
    // Why:      The test isolates read concurrency from eviction at the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(LONG_FILL_TRACKS);
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(LONG_FILL_TRACKS);
    // What:     Take one reader handle for the reader thread and a second for the final check.
    // Why:      Reader handles are cloneable and carry no mutable borrow of the writer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader(); const readerAfter = table.reader();
    // ```
    let reader = table.reader();
    // What:     Take another reader handle to check the snapshot after the fill finishes.
    // Why:      The first handle moves into the reader thread and is consumed there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readerAfter = table.reader();
    // ```
    let reader_after = table.reader();
    // What:     Create the channel the writer uses to announce it reached the middle.
    // Why:      The main thread must wait until the first slice is published before reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [atMiddleTx, atMiddleRx] = channel();
    // ```
    let (at_middle_tx, at_middle_rx) = mpsc::channel();
    // What:     Create the channel that releases the writer after the reader's check.
    // Why:      The writer stays paused midway until the mid-fill read has been observed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [continueTx, continueRx] = channel();
    // ```
    let (continue_tx, continue_rx) = mpsc::channel();
    // What:     Spawn the writer thread that owns the table and fills it in two slices.
    //           `thread::spawn` takes a closure `move || ...`; `move` hands ownership of `table` and the channel ends to the thread.
    // Why:      The writer must run on another thread so the main thread's reader calls cannot be serialized by the writer's stack frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writer = spawn(() => { ...; return table; });
    // ```
    let writer = thread::spawn(move || {
        // What:     Record the first slice of keys with one gain.
        // Why:      These entries are visible before the writer pauses at the middle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let index = 0; index < HALF_FILL_TRACKS; index++) table.record(keyForIndex(index), 0.5);
        // ```
        for index in 0..HALF_FILL_TRACKS {
            // What:     Store one key from the first slice.
            // Why:      The reader later checks this key is known midway through the fill.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // table.record(keyForIndex(index), 0.5);
            // ```
            table.record(key_for_index(index), 0.5);
        }
        // What:     Announce through the channel that the first slice is published.
        // Why:      The main thread waits for this event before asking the reader to read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // atMiddleTx.send(undefined);
        // ```
        at_middle_tx
            .send(())
            .expect("signal writer reached the middle");
        // What:     Block until the main thread releases the writer after the mid-fill read.
        // Why:      This keeps the writer inside the long fill while another thread reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await continueRx.receive();
        // ```
        continue_rx
            .recv()
            .expect("wait for the reader's mid-fill check");
        // What:     Record the remaining keys in the second slice.
        // Why:      The final check proves the fill finished after the mid-fill read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let index = HALF_FILL_TRACKS; index < LONG_FILL_TRACKS; index++) table.record(keyForIndex(index), 0.5);
        // ```
        for index in HALF_FILL_TRACKS..LONG_FILL_TRACKS {
            // What:     Store one key from the second slice.
            // Why:      This key is absent during the mid-fill read and present after the writer ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // table.record(keyForIndex(index), 0.5);
            // ```
            table.record(key_for_index(index), 0.5);
        }
        // What:     Return the finished writer table to the joining main thread.
        // Why:      The test checks its final entry count after the join.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return table;
        // ```
        return table;
    });
    // What:     Wait with a bound for the writer to reach the middle of the fill.
    // Why:      A writer that never reaches the middle fails the test instead of hanging it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await withTimeout(atMiddleRx.receive(), 30_000);
    // ```
    at_middle_rx
        .recv_timeout(A_HANG)
        .expect("writer reaches the middle of the fill");
    // What:     Create a channel the reader thread uses to send back its two read answers.
    // Why:      Receiving with a timeout proves the read finished while the writer is paused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [readDoneTx, readDoneRx] = channel();
    // ```
    let (read_done_tx, read_done_rx) = mpsc::channel();
    // What:     Spawn a reader thread holding the cloned reader handle.
    // Why:      The read must happen on a thread separate from the writer that is waiting midway.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readThread = spawn(() => { const first = reader.gain(...); const last = reader.gain(...); readDoneTx.send([first, last]); });
    // ```
    let read_thread = thread::spawn(move || {
        // What:     Read the first slice's first key from the reader handle.
        // Why:      It must be known from the first slice published before the writer paused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = reader.gain(keyForIndex(0));
        // ```
        let first: Option<f32> = reader.gain(key_for_index(0));
        // What:     Read the second slice's last key from the reader handle.
        // Why:      It must be not known because the writer has not written the second slice yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = reader.gain(keyForIndex(LONG_FILL_TRACKS - 1));
        // ```
        let last: Option<f32> = reader.gain(key_for_index(LONG_FILL_TRACKS - 1));
        // What:     Send both read answers back to the test thread.
        // Why:      The test asserts on them after the bounded receive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readDoneTx.send([first, last]);
        // ```
        read_done_tx
            .send((first, last))
            .expect("send the mid-fill read answers");
    });
    // What:     Receive the reader's answers with a tight bound while the writer is still paused.
    // Why:      A read that blocked behind the writer would fail here instead of hanging indefinitely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [first, last] = await withTimeout(readDoneRx.receive(), 10_000);
    // ```
    let (first, last): (Option<f32>, Option<f32>) = read_done_rx
        .recv_timeout(A_HANG)
        .expect("mid-fill read returns while the writer waits midway");
    // What:     Assert the first slice's key is known and the second slice's key is not yet known.
    // Why:      These two answers prove the reader saw the published midpoint snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(first).toBe(0.5); expect(last).toBe(undefined);
    // ```
    assert_eq!(first, Some(0.5));
    // What:     Assert the not-yet-written key reads as not known.
    // Why:      Absence is represented by `None`, never by a stored gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(last).toBeUndefined();
    // ```
    assert_eq!(last, None);
    // What:     Release the writer to finish its second slice.
    // Why:      The writer can only complete after the mid-fill read was observed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // continueTx.send(undefined);
    // ```
    continue_tx.send(()).expect("release the writer to finish");
    // What:     Join the reader thread so its end is checked.
    // Why:      A panicking reader thread must fail the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await readThread.join();
    // ```
    read_thread.join().expect("the reader thread ends cleanly");
    // What:     Join the writer thread and take back the finished table.
    // Why:      The test checks the full fill's final state after both threads finish.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finishedTable = await writer.join();
    // ```
    let finished_table = writer.join().expect("the writer thread ends cleanly");
    // What:     Assert the finished table holds every key both before and after the pause.
    // Why:      The final snapshot must include the full fill, not only the first slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(finishedTable.entryCount()).toBe(LONG_FILL_TRACKS);
    // expect(readerAfter.gain(keyForIndex(LONG_FILL_TRACKS - 1))).toBe(0.5);
    // ```
    assert_eq!(finished_table.entry_count(), LONG_FILL_TRACKS);
    // What:     Check the last key from the second slice is known after the fill joined.
    // Why:      It confirms the released writer finished the second slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readerAfter.gain(keyForIndex(LONG_FILL_TRACKS - 1))).toBe(0.5);
    // ```
    assert_eq!(
        reader_after.gain(key_for_index(LONG_FILL_TRACKS - 1)),
        Some(0.5)
    );
}

/// A second measurement for the same key replaces the stored gain without adding an entry.
/// What:
///     `a_new_measurement_replaces_the_stored_gain` writes two gains for one key and checks the reader sees the newer one and the count stays one.
/// Why:
///     The cache reports a new measurement for a changed track under the same path key,
/// so replacement must overwrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.record(key, 0.5); table.record(key, 0.25);
/// expect(reader.gain(key)).toBe(0.25); expect(table.entryCount()).toBe(1);
/// ```
#[test]
fn a_new_measurement_replaces_the_stored_gain() {
    // What:     Create a small table and one reader handle.
    // Why:      This test needs only one key's replacement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    // What:     Take a reader handle for checking the published gains.
    // Why:      The read must observe each replacement without a message to the writer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Build the key this test writes and replaces.
    // Why:      Both measurements must use the same key to replace one entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = keyForIndex(1);
    // ```
    let key: TrackGainKey = key_for_index(1);
    // What:     Store the first measured gain.
    // Why:      It establishes the entry that the second measurement will replace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(key, 0.5);
    // ```
    table.record(key, 0.5);
    // What:     Assert the reader sees the first gain.
    // Why:      A known track returns the stored gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key)).toBe(0.5);
    // ```
    assert_eq!(reader.gain(key), Some(0.5));
    // What:     Store a replacement gain for the same key.
    // Why:      A new measurement for the same track replaces the old one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(key, 0.25);
    // ```
    table.record(key, 0.25);
    // What:     Assert the reader now sees the replacement gain.
    // Why:      The latest measurement is the one that answers track starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key)).toBe(0.25);
    // ```
    assert_eq!(reader.gain(key), Some(0.25));
    // What:     Assert the replacement did not add a second entry.
    // Why:      One key has exactly one entry in the bounded table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(1);
    // ```
    assert_eq!(table.entry_count(), 1);
}

/// Removing a track drops its gain and leaves other gains alone.
/// What:
///     `removing_a_track_drops_its_gain` stores two keys,
/// removes one,
/// and checks the reader answers not known for it and still knows the other.
/// Why:
///     A replaced or removed file must never keep answering with its old gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.remove(keyA); expect(reader.gain(keyA)).toBeUndefined(); expect(reader.gain(keyB)).toBe(gainB);
/// ```
#[test]
fn removing_a_track_drops_its_gain() {
    // What:     Create a table with room for a few keys and take a reader handle.
    // Why:      This test checks one removal beside one surviving entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    // What:     Create the reader handle that observes the drop.
    // Why:      The removed key must read as not known through the same lock-free path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Build the key that will be removed and the key that must survive.
    // Why:      Two distinct keys prove removal targets only the named track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removedKey = keyForIndex(1); const keptKey = keyForIndex(2);
    // ```
    let removed_key: TrackGainKey = key_for_index(1);
    // What:     Build the neighboring key that stays in the table.
    // Why:      It checks the removal did not drop or change another track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keptKey = keyForIndex(2);
    // ```
    let kept_key: TrackGainKey = key_for_index(2);
    // What:     Store gains for both keys.
    // Why:      Removal is meaningful only when the key was known beforehand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(removedKey, 0.5); table.record(keptKey, 0.75);
    // ```
    table.record(removed_key, 0.5);
    // What:     Store the surviving key's gain.
    // Why:      The test checks it still answers after the other key is removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keptKey, 0.75);
    // ```
    table.record(kept_key, 0.75);
    // What:     Remove the first key's entry.
    // Why:      The file was replaced or removed, so its old gain must drop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.remove(removedKey);
    // ```
    table.remove(removed_key);
    // What:     Assert the removed key reads as not known.
    // Why:      A stale gain must not answer for a changed file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(removedKey)).toBeUndefined();
    // ```
    assert_eq!(reader.gain(removed_key), None);
    // What:     Assert the surviving key still returns its gain.
    // Why:      Removing one track must not clear unrelated entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keptKey)).toBe(0.75);
    // ```
    assert_eq!(reader.gain(kept_key), Some(0.75));
    // What:     Assert the entry count dropped to one.
    // Why:      The bounded table tracks exactly the remaining entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(1);
    // ```
    assert_eq!(table.entry_count(), 1);
    // What:     Remove a key that was never stored.
    // Why:      A second removal must be a no-op and leave the table unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.remove(removedKey); expect(table.entryCount()).toBe(1);
    // ```
    table.remove(removed_key);
    // What:     Assert the no-op removal left the surviving entry and count intact.
    // Why:      Removing an unknown key must not disturb the table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keptKey)).toBe(0.75); expect(table.entryCount()).toBe(1);
    // ```
    assert_eq!(reader.gain(kept_key), Some(0.75));
    // What:     Check the entry count stayed one after the absent removal.
    // Why:      An absent key cannot change the table's entry count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(1);
    // ```
    assert_eq!(table.entry_count(), 1);
}

/// Clearing drops every stored gain.
/// What:
///     `clearing_the_table_drops_every_gain` stores entries,
/// calls clear,
/// and checks every key reads as not known with count zero.
/// Why:
///     A locked cache must leave the table empty rather than answer from an old unlock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.clear(); expect(reader.gain(keyA)).toBeUndefined(); expect(table.entryCount()).toBe(0);
/// ```
#[test]
fn clearing_the_table_drops_every_gain() {
    // What:     Create a table and reader handle for the clear check.
    // Why:      The clear must be visible through the same reader path as writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    // What:     Take a reader handle before writing entries.
    // Why:      It proves clear replaces the snapshot for existing readers too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Store two entries under different keys.
    // Why:      Clearing must drop all of them, not only one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyForIndex(1), 0.5); table.record(keyForIndex(2), 0.75);
    // ```
    table.record(key_for_index(1), 0.5);
    // What:     Store the second entry for the clear check.
    // Why:      The count starts at two before clear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyForIndex(2), 0.75);
    // ```
    table.record(key_for_index(2), 0.75);
    // What:     Clear the table.
    // Why:      The locked cache must leave no gains in memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.clear();
    // ```
    table.clear();
    // What:     Assert both keys now read as not known.
    // Why:      No stale gain may survive a clear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(1))).toBeUndefined(); expect(reader.gain(keyForIndex(2))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(1)), None);
    // What:     Check the second cleared key reads as not known too.
    // Why:      Clear drops every entry, not just the first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(2))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(2)), None);
    // What:     Assert the table's entry count is zero.
    // Why:      The cleared snapshot holds no entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(0);
    // ```
    assert_eq!(table.entry_count(), 0);
}

/// A key that was never written reads as not known.
/// What:
///     `an_unwritten_key_reads_as_not_known` writes one key and checks another distinct key returns the absent option.
/// Why:
///     An unseen track must start without a saved gain,
/// and an unknown key must never be stored as a fake gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(reader.gain(unwrittenKey)).toBeUndefined();
/// ```
#[test]
fn an_unwritten_key_reads_as_not_known() {
    // What:     Create a table and reader handle with one stored key.
    // Why:      The check asks for a different key than the one written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    // What:     Take the reader handle used for the absent-key read.
    // Why:      The reader answers "not known" for absence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Store one entry so the table is not empty.
    // Why:      The unwritten key must miss even while another key is known.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyForIndex(1), 0.5);
    // ```
    table.record(key_for_index(1), 0.5);
    // What:     Assert the other key reads as not known.
    // Why:      Unwritten keys must never answer with a default or sentinel gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(2))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(2)), None);
    // What:     Assert the read did not add an entry.
    // Why:      Not known is never stored as a value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(1);
    // ```
    assert_eq!(table.entry_count(), 1);
}

/// With no startable keys,
/// the bound evicts entries and keeps the table at its entry limit.
/// What:
///     `the_bound_evicts_entries_when_no_track_can_start_next` inserts ten keys into a four-entry table and checks the four highest keys remain.
/// Why:
///     The memory bound must cap the table even when the actor names no startable track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let i = 0; i < 10; i++) table.record(keyForIndex(i), 0.5);
/// expect(table.entryCount()).toBe(4);
/// ```
#[test]
fn the_bound_evicts_entries_when_no_track_can_start_next() {
    // What:     Create a four-entry table and reader handle.
    // Why:      The small bound makes eviction observable in a few writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    // What:     Take the reader handle for checking evicted and kept keys.
    // Why:      The eviction is visible through normal reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Insert ten ascending keys.
    // Why:      Six entries must be evicted so the count stays at four.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < 10; index++) table.record(keyForIndex(index), 0.5);
    // ```
    for index in 0..10 {
        // What:     Store one key in the full-table sequence.
        // Why:      The bound forces an eviction once four entries are present.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table.record(keyForIndex(index), 0.5);
        // ```
        table.record(key_for_index(index), 0.5);
    }
    // What:     Assert the table's entry count equals its four-entry limit.
    // Why:      The bound must never be exceeded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(4);
    // ```
    assert_eq!(table.entry_count(), 4);
    // What:     Assert the earlier evicted keys read as not known.
    // Why:      Evicted entries leave the table and stop answering gains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < 6; index++) expect(reader.gain(keyForIndex(index))).toBeUndefined();
    // ```
    for index in 0..6 {
        // What:     Check one evicted key returns the absent option.
        // Why:      An evicted track must start without a saved gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(reader.gain(keyForIndex(index))).toBeUndefined();
        // ```
        assert_eq!(reader.gain(key_for_index(index)), None);
    }
    // What:     Assert the later surviving keys still return their gain.
    // Why:      The bound keeps the most recent four entries in this key order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 6; index < 10; index++) expect(reader.gain(keyForIndex(index))).toBe(0.5);
    // ```
    for index in 6..10 {
        // What:     Check one surviving key returns its stored gain.
        // Why:      The table kept it after the bound evicted older entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(reader.gain(keyForIndex(index))).toBe(0.5);
        // ```
        assert_eq!(reader.gain(key_for_index(index)), Some(0.5));
    }
}

/// At the bound,
/// entries of tracks that cannot start next leave before startable entries.
/// What:
///     `at_the_bound_tracks_that_cannot_start_next_leave_first` marks two of four entries startable and checks new inserts evict non-startable entries first.
/// Why:
///     The saved track,
/// playing folder,
/// open page and visible search results should keep their gains longest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.setStartableKeys([key0, key2]); table.record(key4, 0.25);
/// expect(reader.gain(key1)).toBeUndefined(); expect(reader.gain(key0)).toBe(0.5);
/// ```
#[test]
fn at_the_bound_tracks_that_cannot_start_next_leave_first() {
    // What:     Create a four-entry table and reader handle.
    // Why:      The small bound makes the eviction choice visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    // What:     Take the reader handle that observes the eviction.
    // Why:      Startable entries must keep answering through normal reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Fill the table with four entries.
    // Why:      The next write happens at the bound and must choose a victim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < 4; index++) table.record(keyForIndex(index), 0.5);
    // ```
    for index in 0..4 {
        // What:     Store one of the four entries.
        // Why:      The table is full after these writes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table.record(keyForIndex(index), 0.5);
        // ```
        table.record(key_for_index(index), 0.5);
    }
    // What:     Mark the first and third entries as tracks that can start next.
    // Why:      The writer must keep these two and prefer evicting a non-startable entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setStartableKeys([keyForIndex(0), keyForIndex(2)]);
    // ```
    table.set_startable_keys(&[key_for_index(0), key_for_index(2)]);
    // What:     Insert a fifth non-startable key at the bound.
    // Why:      The first non-startable stored entry must be the victim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyForIndex(4), 0.25);
    // ```
    table.record(key_for_index(4), 0.25);
    // What:     Assert the non-startable key one was evicted.
    // Why:      Startable keys zero and two must survive ahead of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(1))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(1)), None);
    // What:     Assert both startable keys still return their gains.
    // Why:      The bound keeps tracks that can start next before others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(0))).toBe(0.5); expect(reader.gain(keyForIndex(2))).toBe(0.5);
    // ```
    assert_eq!(reader.gain(key_for_index(0)), Some(0.5));
    // What:     Check the second startable key also survived.
    // Why:      Both marked tracks must stay ahead of non-startable entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(2))).toBe(0.5);
    // ```
    assert_eq!(reader.gain(key_for_index(2)), Some(0.5));
    // What:     Assert the other non-startable key and the inserted key are still present.
    // Why:      Only one victim was evicted; the new key entered its slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(3))).toBe(0.5); expect(reader.gain(keyForIndex(4))).toBe(0.25);
    // ```
    assert_eq!(reader.gain(key_for_index(3)), Some(0.5));
    // What:     Check the newly inserted key returns its own gain.
    // Why:      The new measurement replaced the evicted victim's slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(4))).toBe(0.25);
    // ```
    assert_eq!(reader.gain(key_for_index(4)), Some(0.25));
    // What:     Change the startable list to only the first key.
    // Why:      The writer receives the current startable view and must prefer the remaining non-startable entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setStartableKeys([keyForIndex(0)]);
    // ```
    table.set_startable_keys(&[key_for_index(0)]);
    // What:     Insert another non-startable key at the bound.
    // Why:      Its eviction must come from the non-startable entries, leaving the startable key untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyForIndex(5), 0.125);
    // ```
    table.record(key_for_index(5), 0.125);
    // What:     Assert the first non-startable key in order was evicted.
    // Why:      The updated startable list made key two non-startable, so it leaves first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(2))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(2)), None);
    // What:     Assert the still-startable key zero remains.
    // Why:      It must not be evicted while a non-startable entry exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(0))).toBe(0.5);
    // ```
    assert_eq!(reader.gain(key_for_index(0)), Some(0.5));
    // What:     Assert the table stayed at four entries.
    // Why:      Every write at the bound keeps the table at its limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(4);
    // ```
    assert_eq!(table.entry_count(), 4);
}

/// When more tracks can start next than fit,
/// only startable entries remain and a non-startable insert is refused.
/// What:
///     `more_startable_tracks_than_fit_keep_only_startable_entries` marks four keys startable in a two-entry table,
///     inserts them,
/// and checks startable entries replace each other while a non-startable arriving key leaves.
/// Why:
///     The bound must still hold when the startable set itself exceeds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.setStartableKeys([key1, key2, key3, key4]);
/// // insert startable keys into capacity 2, then a non-startable key is refused
/// ```
#[test]
fn more_startable_tracks_than_fit_keep_only_startable_entries() {
    // What:     Create a two-entry table with a reader handle.
    // Why:      Two slots hold fewer startable keys than the test marks startable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(2); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(2);
    // What:     Take the reader handle for checking which keys remain.
    // Why:      The evicted startable key must read as not known while newer startable keys are known.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Mark four keys as tracks that can start next, more than the two slots.
    // Why:      This exercises the all-startable-plus-new-startable eviction path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setStartableKeys([keyForIndex(1), keyForIndex(2), keyForIndex(3), keyForIndex(4)]);
    // ```
    table.set_startable_keys(&[
        key_for_index(1),
        key_for_index(2),
        key_for_index(3),
        key_for_index(4),
    ]);
    // What:     Store the first two startable keys to fill both slots.
    // Why:      The next startable key must evict one of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyForIndex(1), 0.5); table.record(keyForIndex(2), 0.6);
    // ```
    table.record(key_for_index(1), 0.5);
    // What:     Store the second startable key.
    // Why:      The table reaches its two-entry bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyForIndex(2), 0.6);
    // ```
    table.record(key_for_index(2), 0.6);
    // What:     Insert a third startable key at the bound.
    // Why:      All stored entries are startable, so one of them must leave for the new startable track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyForIndex(3), 0.7);
    // ```
    table.record(key_for_index(3), 0.7);
    // What:     Assert the earliest startable entry was evicted.
    // Why:      The table keeps two entries and one startable track lost its slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(1))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(1)), None);
    // What:     Assert the two newer startable keys are stored with their gains.
    // Why:      The all-startable path kept the table at the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(2))).toBe(0.6); expect(reader.gain(keyForIndex(3))).toBe(0.7);
    // ```
    assert_eq!(reader.gain(key_for_index(2)), Some(0.6));
    // What:     Check the third startable key returned its gain.
    // Why:      The new key entered the freed slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(3))).toBe(0.7);
    // ```
    assert_eq!(reader.gain(key_for_index(3)), Some(0.7));
    // What:     Insert the fourth startable key at the bound.
    // Why:      It must replace the next earliest startable entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyForIndex(4), 0.8);
    // ```
    table.record(key_for_index(4), 0.8);
    // What:     Assert the previous earliest startable key is now evicted.
    // Why:      Only two startable slots exist, so another startable entry leaves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(2))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(2)), None);
    // What:     Insert a non-startable key while both slots hold startable entries.
    // Why:      The arriving non-startable key must leave first and not displace a startable entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyForIndex(0), 0.4);
    // ```
    table.record(key_for_index(0), 0.4);
    // What:     Assert the non-startable key did not enter.
    // Why:      Tracks that cannot start next leave first, including a newly arriving one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(0))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(0)), None);
    // What:     Assert the two startable entries are unchanged.
    // Why:      A refused non-startable insert must not evict a startable track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(3))).toBe(0.7); expect(reader.gain(keyForIndex(4))).toBe(0.8);
    // ```
    assert_eq!(reader.gain(key_for_index(3)), Some(0.7));
    // What:     Check the fourth startable key stayed with its gain.
    // Why:      The refused insert left both slots intact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(4))).toBe(0.8);
    // ```
    assert_eq!(reader.gain(key_for_index(4)), Some(0.8));
    // What:     Assert the entry count remains at the limit.
    // Why:      The refused insert did not exceed the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(2);
    // ```
    assert_eq!(table.entry_count(), 2);
}

/// A zero-byte budget holds no gain even for a startable track.
/// What:
///     `a_zero_byte_budget_holds_no_gain_even_for_a_startable_track` builds a budgeted table with zero bytes and checks no entry enters.
/// Why:
///     The entry limit derived from the byte budget must be respected at the smallest boundary too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = GainsOfTracksHeldInMemory.new(0); table.record(key, 0.5);
/// expect(table.entryCount()).toBe(0); expect(reader.gain(key)).toBeUndefined();
/// ```
#[test]
fn a_zero_byte_budget_holds_no_gain_even_for_a_startable_track() {
    // What:     Create a table whose byte budget is zero.
    // Why:      This exercises the byte-to-entry bound at zero capacity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.new(0);
    // ```
    let mut table = GainsOfTracksHeldInMemory::new(0);
    // What:     Take a reader handle to verify the key stays absent.
    // Why:      A refused insert must read as not known.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Build one key and mark it startable.
    // Why:      Even a preferred track must not enter a zero-entry table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = keyForIndex(1); table.setStartableKeys([key]);
    // ```
    let key: TrackGainKey = key_for_index(1);
    // What:     Set the startable list to that key.
    // Why:      This is the most preferred insert the table could receive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setStartableKeys([key]);
    // ```
    table.set_startable_keys(&[key]);
    // What:     Try to record its gain.
    // Why:      The zero entry limit must refuse it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(key, 0.5);
    // ```
    table.record(key, 0.5);
    // What:     Assert the derived entry capacity is zero.
    // Why:      Zero bytes divided by the per-track charge yields no entry slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCapacity()).toBe(0);
    // ```
    assert_eq!(table.entry_capacity(), 0);
    // What:     Assert the key reads as not known.
    // Why:      Nothing was stored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key)).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key), None);
    // What:     Assert the entry count is zero.
    // Why:      The bound held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(0);
    // ```
    assert_eq!(table.entry_count(), 0);
}

/// Gains of 1.0 and very small positive values round-trip with exact bits and are distinguishable from not known.
/// What:
///     `unity_and_tiny_positive_gains_round_trip_exactly` stores unity,
/// the smallest subnormal `f32`,
/// and the smallest normal `f32`,
///     checking each read has the same bits and an unwritten key remains not known.
/// Why:
///     Not known must never be encoded by a tiny or special gain value,
/// and `1.0` is the common unattenuated gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.record(k1, 1.0); table.record(k2, smallestSubnormal);
/// expect(reader.gain(k1)).toBe(1.0); expect(reader.gain(k2)).toBe(smallestSubnormal);
/// ```
#[test]
fn unity_and_tiny_positive_gains_round_trip_exactly() {
    // What:     Create a table with room for the three test gains and take a reader handle.
    // Why:      The gain tests need no eviction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    // What:     Take the reader handle for the round-trip checks.
    // Why:      Each stored gain must read back with its exact bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Store unity gain (1.0), the smallest positive subnormal `f32`, and the smallest normal `f32`.
    // Why:      These cover the common no-attenuation value and the smallest values a positive gain can hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gains = [[1, 1.0], [2, f32FromBits(1)], [3, f32MinPositive]];
    // ```
    let gains: [(usize, f32); 3] = [(1, 1.0), (2, f32::from_bits(1)), (3, f32::MIN_POSITIVE)];
    // What:     Walk each index and gain pair, store it, and read it back.
    // Why:      The test checks every value's exact bit pattern through the public reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, gain] of gains) { ... }
    // ```
    for (index, gain) in gains {
        // What:     Build the key for this gain's test track.
        // Why:      Each gain needs its own entry in the table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = keyForIndex(index);
        // ```
        let key: TrackGainKey = key_for_index(index);
        // What:     Store the gain under its key.
        // Why:      The table must keep every finite gain bit pattern exactly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table.record(key, gain);
        // ```
        table.record(key, gain);
        // What:     Read the stored gain and unwrap the present option.
        //           `.expect(...)` unwraps `Option::Some` and panics with the message on `None`;
        //           it is the documented intentional-panic form allowed by the crate's lints.
        // Why:      A stored gain must be known, not absent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = reader.gain(key)!;
        // ```
        let read: f32 = reader.gain(key).expect("stored tiny gain is known");
        // What:     Compare the read gain's bits with the stored gain's bits.
        // Why:      Exact bits prove no sentinel or truncation changed a tiny positive gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(floatBits(read)).toBe(floatBits(gain));
        // ```
        assert_eq!(read.to_bits(), gain.to_bits());
    }
    // What:     Assert an unwritten key remains not known beside the tiny stored gains.
    // Why:      Not known is absence, not one of the stored tiny values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(4))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(4)), None);
}

/// Two different track paths derive different keys and never answer for each other's gains.
/// What:
///     `two_different_paths_do_not_answer_for_each_other` derives keys from two path strings,
/// stores one gain,
/// and checks the other path misses until it has its own gain.
/// Why:
///     A changed track list must never hand one track another track's gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyA = trackGainKey("/music/one.flac"), keyB = trackGainKey("/music/two.flac");
/// table.record(keyA, 0.75); expect(reader.gain(keyB)).toBeUndefined();
/// ```
#[test]
fn two_different_paths_do_not_answer_for_each_other() {
    // What:     Derive one key from each of two distinct path strings.
    // Why:      The key function must not collapse two different tracks to one key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keyOne = trackGainKey("/music/library/one.flac");
    // const keyTwo = trackGainKey("/music/library/two.flac");
    // ```
    let key_one: TrackGainKey = track_gain_key("/music/library/one.flac");
    // What:     Derive the second path's key.
    // Why:      The two keys are compared and stored separately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keyTwo = trackGainKey("/music/library/two.flac");
    // ```
    let key_two: TrackGainKey = track_gain_key("/music/library/two.flac");
    // What:     Assert the paths produced different keys.
    // Why:      One path must not answer for another track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(keyOne).not.toEqual(keyTwo);
    // ```
    assert_ne!(key_one, key_two);
    // What:     Create a table and reader handle for the two keys.
    // Why:      The test checks lookups by each key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    // What:     Take the reader handle for the two path-key reads.
    // Why:      Each path key must answer only its own gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Store a gain for the first path's key.
    // Why:      This makes the first key known and leaves the second unknown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyOne, 0.75);
    // ```
    table.record(key_one, 0.75);
    // What:     Assert the first key reads its own gain and the second path's key is not known.
    // Why:      Different paths must not answer for each other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyOne)).toBe(0.75); expect(reader.gain(keyTwo)).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_one), Some(0.75));
    // What:     Check the second path's key does not answer with the first path's gain.
    // Why:      A changed track list cannot give a track another track's gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyTwo)).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_two), None);
    // What:     Store a separate gain for the second path's key.
    // Why:      Then both keys are known and must return their own distinct values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyTwo, 0.25);
    // ```
    table.record(key_two, 0.25);
    // What:     Assert both keys answer with their own gains.
    // Why:      Each path key maps to only its own measurement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyOne)).toBe(0.75); expect(reader.gain(keyTwo)).toBe(0.25);
    // ```
    assert_eq!(reader.gain(key_one), Some(0.75));
    // What:     Check the second key keeps its distinct gain.
    // Why:      The two table entries are independent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyTwo)).toBe(0.25);
    // ```
    assert_eq!(reader.gain(key_two), Some(0.25));
}

/// One stored entry is exactly an eight-byte key and a four-byte gain.
/// What:
///     `one_stored_entry_is_an_eight_byte_key_and_a_four_byte_gain` checks the compile-time sizes of the key,
/// gain and entry.
/// Why:
///     The per-track memory charge rests on the stored entry layout the design names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(entryByteSize).toBe(8 + 4);
/// ```
#[test]
fn one_stored_entry_is_an_eight_byte_key_and_a_four_byte_gain() {
    // What:     Assert the key type is eight bytes, the gain is four bytes, and one entry is twelve bytes.
    // Why:      The design's table holds only those two fields in each entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(sizeOfKey).toBe(8); expect(sizeOfGain).toBe(4); expect(sizeOfEntry).toBe(12);
    // ```
    assert_eq!(size_of::<TrackGainKey>(), 8);
    // What:     Assert the stored gain `f32` is four bytes.
    // Why:      The design names a four-byte gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(sizeOfGain).toBe(4);
    // ```
    assert_eq!(size_of::<f32>(), 4);
    // What:     Assert the combined entry stays twelve bytes with no hidden padding.
    // Why:      The measured table size and budget charge assume this layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(sizeOfEntry).toBe(12);
    // ```
    assert_eq!(size_of::<GainEntry>(), 12);
}

/// A built library stays within the reserved bytes per track taken from its measured size.
/// What:
///     `built_table_holds_only_the_reserved_bytes_per_track` builds a table of the design's 4,500 tracks and proves its estimated held bytes stay below `RESERVED_BYTES_PER_TRACK` per track,
/// printing the measured figure.
/// Why:
///     The cache budget share is justified by this measured built-table size rather than a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = GainsOfTracksHeldInMemory.new(4_500 * RESERVED_BYTES_PER_TRACK);
/// /* record 4_500 tracks */
/// expect(table.heldBytes()).toBeLessThanOrEqual(4_500 * RESERVED_BYTES_PER_TRACK);
/// ```
#[test]
fn built_table_holds_only_the_reserved_bytes_per_track() {
    // What:     Compute the budget for exactly the design's 4,500 tracks.
    // Why:      The production constructor divides this budget by the reserved per-track charge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const budget = DESIGN_LIBRARY_TRACKS * RESERVED_BYTES_PER_TRACK;
    // ```
    let budget: usize = DESIGN_LIBRARY_TRACKS * RESERVED_BYTES_PER_TRACK;
    // What:     Build the table through the production byte-budget constructor.
    // Why:      This checks the real entry capacity the cache share produces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.new(budget);
    // ```
    let mut table = GainsOfTracksHeldInMemory::new(budget);
    // What:     Assert the production constructor reserved exactly the requested track count.
    // Why:      The budget division must yield the design's library size at this charge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCapacity()).toBe(DESIGN_LIBRARY_TRACKS);
    // ```
    assert_eq!(table.entry_capacity(), DESIGN_LIBRARY_TRACKS);
    // What:     Fill the table with one gain per track.
    // Why:      A built table with real parts and splits is what the memory measurement needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < DESIGN_LIBRARY_TRACKS; index++) table.record(keyForIndex(index), 0.5);
    // ```
    for index in 0..DESIGN_LIBRARY_TRACKS {
        // What:     Store one measured track.
        // Why:      The table builds its sorted parts around these entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table.record(keyForIndex(index), 0.5);
        // ```
        table.record(key_for_index(index), 0.5);
    }
    // What:     Assert the table holds every track in the built library.
    // Why:      The measurement must include a full library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(DESIGN_LIBRARY_TRACKS);
    // ```
    assert_eq!(table.entry_count(), DESIGN_LIBRARY_TRACKS);
    // What:     Compute the estimated held bytes of the built table and the reserved budget bytes.
    // Why:      These two figures prove the reserved per-track charge covers the real table memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = table.heldBytes(); const reserved = DESIGN_LIBRARY_TRACKS * RESERVED_BYTES_PER_TRACK;
    // ```
    let held: usize = table.held_bytes();
    // What:     Compute the total bytes the budget reserved for this library size.
    // Why:      The held bytes must stay at or below this figure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reserved = budget;
    // ```
    let reserved: usize = budget;
    // What:     Assert the built table fits inside its reserved bytes.
    // Why:      The budget share and reserved per-track charge must cover the built table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(held).toBeLessThanOrEqual(reserved);
    // ```
    assert!(
        held <= reserved,
        "held {held} bytes exceeds reserved {reserved} bytes"
    );
    // What:     Print the measured figure so a reader can quote the bytes per track.
    // Why:      The cache budget comment cites this measured size beside the share.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log({ tracks: DESIGN_LIBRARY_TRACKS, heldBytes: held, heldMilliBytesPerTrack: ... });
    // ```
    eprintln!(
        "built table: tracks={} held_bytes={} held_milli_bytes_per_track={}",
        DESIGN_LIBRARY_TRACKS,
        held,
        held * 1000 / DESIGN_LIBRARY_TRACKS,
    );
}

/// One new measurement copies only the part it changes and shares every other part.
/// What:
///     `adding_one_measurement_shares_every_unaffected_part` fills more than one part,
/// inserts one new key in the first part,
///     and checks every other part is the same `Arc` allocation before and after.
/// Why:
///     One write in a large library must not copy the whole table;
/// part sharing is the property that bounds its cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = table.snapshot.load();
/// table.record(keyForIndex(0), 0.75);
/// const after = table.snapshot.load();
/// expect(after.parts[1]).toBe(before.parts[1]);
/// ```
#[test]
fn adding_one_measurement_shares_every_unaffected_part() {
    // What:     Compute a fill count that creates at least two parts while leaving the first part below its maximum.
    // Why:      The new smallest key must land in the first part without splitting it, so only that part changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filledTracks = PART_ENTRIES + PART_ENTRIES / 2;
    // ```
    let filled_tracks: usize = PART_ENTRIES + PART_ENTRIES / 2;
    // What:     Create a table with room for the fill plus the one new key.
    // Why:      The test isolates sharing from eviction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(filledTracks + 1);
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(filled_tracks + 1);
    // What:     Record filled keys starting at index one.
    // Why:      Key zero is reserved for the new smallest key inserted after the snapshot is captured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 1; index <= filledTracks; index++) table.record(keyForIndex(index), 0.5);
    // ```
    for index in 1..=filled_tracks {
        // What:     Store one fill entry.
        // Why:      These entries build multiple sorted parts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table.record(keyForIndex(index), 0.5);
        // ```
        table.record(key_for_index(index), 0.5);
    }
    // What:     Capture the published snapshot before the new measurement.
    // Why:      Comparing part `Arc` pointers proves which parts stayed shared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = table.snapshot.load();
    // ```
    let before: Arc<TableSnapshot> = Arc::clone(&*table.shared.snapshot.load());
    // What:     Assert the fill produced more than one part so sharing is meaningful.
    // Why:      With one part there would be no unaffected part to share.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(before.parts.length).toBeGreaterThan(1);
    // ```
    assert!(
        before.parts.len() >= 2,
        "the fill must build at least two parts"
    );
    // What:     Insert key zero, which sorts before all filled keys and lands in the first part.
    // Why:      This is one new measurement that must copy only the affected part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyForIndex(0), 0.75);
    // ```
    table.record(key_for_index(0), 0.75);
    // What:     Capture the published snapshot after the new measurement.
    // Why:      Comparing its parts with the old snapshot shows sharing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const after = table.snapshot.load();
    // ```
    let after: Arc<TableSnapshot> = Arc::clone(&*table.shared.snapshot.load());
    // What:     Assert the part count did not change.
    // Why:      The first part had room, so no split added a part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(after.parts.length).toBe(before.parts.length);
    // ```
    assert_eq!(after.parts.len(), before.parts.len());
    // What:     Assert the entry count grew by one.
    // Why:      Exactly one new measurement was added.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(after.entryCount).toBe(before.entryCount + 1);
    // ```
    assert_eq!(after.entry_count, before.entry_count + 1);
    // What:     Assert the first part is a new allocation holding the new key.
    // Why:      The part that received the entry must be replaced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(after.parts[0]).not.toBe(before.parts[0]);
    // ```
    assert!(
        !Arc::ptr_eq(&before.parts[0], &after.parts[0]),
        "the changed part must be replaced"
    );
    // What:     Check every other part is the same shared allocation as before.
    // Why:      Unaffected parts must not be copied by one write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 1; index < before.parts.length; index++) expect(after.parts[index]).toBe(before.parts[index]);
    // ```
    for index in 1..before.parts.len() {
        // What:     Assert this unaffected part kept its shared pointer.
        // Why:      Sharing every other part keeps one write's copied bytes bounded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(Arc.ptrEq(before.parts[index], after.parts[index])).toBe(true);
        // ```
        assert!(
            Arc::ptr_eq(&before.parts[index], &after.parts[index]),
            "unaffected part {index} must stay shared"
        );
    }
}

/// The cache budget split counts the gain table inside the cap and reserves room for a million tracks.
/// What:
///     `the_cache_budget_split_counts_the_gain_table_and_fits_a_million_tracks` checks the sum of every named split share including `gain_table`
///     stays within the cap,
/// and that the maximum cap's gain-table share holds a million tracks at the reserved per-track charge.
/// Why:
///     The table's bound is its share of the existing cache cap,
/// and the design requires a million-track library to fit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const split = cacheBudget.split(cacheBudget.CAP_MAX);
/// expect(sumOfShares(split)).toBeLessThanOrEqual(cacheBudget.CAP_MAX);
/// expect(split.gainTable).toBeGreaterThanOrEqual(1_000_000 * RESERVED_BYTES_PER_TRACK);
/// ```
#[test]
fn the_cache_budget_split_counts_the_gain_table_and_fits_a_million_tracks() {
    // What:     Split the maximum cache cap through the production budget function.
    // Why:      The maximum cap is the largest library the table must handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cap = cacheBudget.CAP_MAX; const split = cacheBudget.split(cap);
    // ```
    let cap: usize = cache_budget::CAP_MAX;
    // What:     Compute the split of the maximum cap.
    // Why:      This checks the production share values at full size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const split = cacheBudget.split(cap);
    // ```
    let split = cache_budget::split(cap);
    // What:     Sum every named share including the gain table.
    // Why:      The total must not exceed the existing cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const total = split.idsCache + split.measureCache + split.locksCache + split.sortFloor + split.unsaved + split.gainTable;
    // ```
    let total: usize = split.ids_cache
        + split.measure_cache
        + split.locks_cache
        + split.sort_floor
        + split.unsaved
        + split.gain_table;
    // What:     Assert the total of all shares stays within the cap.
    // Why:      The gain table is counted inside the existing cache cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(total).toBeLessThanOrEqual(cap);
    // ```
    assert!(total <= cap, "split total {total} exceeds cap {cap}");
    // What:     Assert the gain-table share holds a million tracks at the reserved per-track charge.
    // Why:      The design requires every track of a million-track library to fit at the maximum cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(split.gainTable).toBeGreaterThanOrEqual(1_000_000 * RESERVED_BYTES_PER_TRACK);
    // ```
    assert!(
        split.gain_table >= MILLION_TRACKS * RESERVED_BYTES_PER_TRACK,
        "gain table share {} cannot hold a million tracks at {} bytes each",
        split.gain_table,
        RESERVED_BYTES_PER_TRACK
    );
    // What:     Check the split total stays within the cap at several smaller caps too.
    // Why:      Integer floor division must never let the shares add up above any cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const smallerCap of [0, 1, 100, 1 << 20]) expect(sum(split(smallerCap))).toBeLessThanOrEqual(smallerCap);
    // ```
    for smaller_cap in [0_usize, 1, RESERVED_BYTES_PER_TRACK, PART_ENTRIES] {
        // What:     Split this smaller cap.
        // Why:      Flooring each share must still leave the sum within the cap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const smallerSplit = cacheBudget.split(smallerCap);
        // ```
        let smaller_split = cache_budget::split(smaller_cap);
        // What:     Sum the smaller split's named shares including the gain table.
        // Why:      This proves the total constraint across cap sizes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const smallerTotal = ...;
        // ```
        let smaller_total: usize = smaller_split.ids_cache
            + smaller_split.measure_cache
            + smaller_split.locks_cache
            + smaller_split.sort_floor
            + smaller_split.unsaved
            + smaller_split.gain_table;
        // What:     Assert this smaller total does not exceed its cap.
        // Why:      No cap size may produce an over-budget split.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(smallerTotal).toBeLessThanOrEqual(smallerCap);
        // ```
        assert!(
            smaller_total <= smaller_cap,
            "split total {smaller_total} exceeds smaller cap {smaller_cap}"
        );
    }
}

/// A batch write produces the same table as recording its pairs one by one in the same order.
/// What:
///     `a_batch_matches_recording_the_same_pairs_one_by_one` records an unsorted list with a repeated key both ways and checks every count and gain matches.
/// Why:
///     The batch path exists only to merge and publish once;
/// its result must equal the single-write rule,
/// with the last repeated gain winning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// batch.recordBatch(pairs); reference.record each pair;
/// expect(batch.entries).toEqual(reference.entries);
/// ```
#[test]
fn a_batch_matches_recording_the_same_pairs_one_by_one() {
    // What:     Create a batch table and a reference table with identical room.
    // Why:      Both tables start empty and must end with the same entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const batch = GainsOfTracksHeldInMemory.withMaxEntries(32);
    // const reference = GainsOfTracksHeldInMemory.withMaxEntries(32);
    // ```
    let mut batch_table = GainsOfTracksHeldInMemory::with_max_entries(32);
    // What:     Create the reference table that records pairs one by one.
    // Why:      Its rows are the expected result of the batch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reference = GainsOfTracksHeldInMemory.withMaxEntries(32);
    // ```
    let mut reference_table = GainsOfTracksHeldInMemory::with_max_entries(32);
    // What:     Take reader handles for comparing both tables after the writes.
    // Why:      Readers show the final published state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const batchReader = batch.reader(); const referenceReader = reference.reader();
    // ```
    let batch_reader = batch_table.reader();
    // What:     Take the reference table's reader handle.
    // Why:      The comparison reads the same keys from both tables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const referenceReader = reference.reader();
    // ```
    let reference_reader = reference_table.reader();
    // What:     Build a list of pairs with unsorted keys and one repeated key whose later gain must win.
    // Why:      It covers insertion, replacement, repeated-key last-wins, and order-independent merge into sorted parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pairs = [[key(5), 0.5], [key(2), 0.25], [key(9), 0.75], [key(2), 0.125]];
    // ```
    let pairs: [(TrackGainKey, f32); 4] = [
        (key_for_index(5), 0.5),
        (key_for_index(2), 0.25),
        (key_for_index(9), 0.75),
        (key_for_index(2), 0.125),
    ];
    // What:     Record all pairs one by one into the reference table.
    // Why:      This is the definition the batch result must match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [key, gain] of pairs) reference.record(key, gain);
    // ```
    for &(key, gain) in pairs.iter() {
        // What:     Store one pair through the single-write path.
        // Why:      The reference follows the established single measurement rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // reference.record(key, gain);
        // ```
        reference_table.record(key, gain);
    }
    // What:     Apply the same pairs in one batch write.
    // Why:      The batch must equal the reference result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // batch.recordBatch(pairs);
    // ```
    batch_table.record_batch(&pairs);
    // What:     Assert both tables hold the same number of entries.
    // Why:      Repeated keys must not add extra entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(batchTable.entryCount()).toBe(referenceTable.entryCount());
    // ```
    assert_eq!(batch_table.entry_count(), reference_table.entry_count());
    // What:     Assert every key's batch gain equals the reference gain.
    // Why:      This checks sorting, replacement, and last-wins repeated keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index <= 10; index++) expect(batchReader.gain(key(index))).toBe(referenceReader.gain(key(index)));
    // ```
    for index in 0..=10 {
        // What:     Read one key from both tables and compare their gains.
        // Why:      Every stored or missing gain must match the one-by-one result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(batchReader.gain(keyForIndex(index))).toBe(referenceReader.gain(keyForIndex(index)));
        // ```
        assert_eq!(
            batch_reader.gain(key_for_index(index)),
            reference_reader.gain(key_for_index(index)),
            "key index {index}"
        );
    }
    // What:     Assert the repeated key kept the later gain.
    // Why:      The fourth pair replaced the second pair's gain for key index two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(batchReader.gain(key(2))).toBe(0.125);
    // ```
    assert_eq!(batch_reader.gain(key_for_index(2)), Some(0.125));
}

/// A non-startable batch stops adding when the table fills and leaves earlier non-startable entries alone.
/// What:
///     `a_non_startable_batch_stops_adding_at_the_bound` starts with two entries,
/// records a batch larger than the table,
/// and checks the first keys fill it while later keys miss.
/// Why:
///     A library larger than the table must fill it once without churning existing tracks out on each slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.recordBatch(keys3to8); expect(keys1to4 present); expect(keys5to8 absent);
/// ```
#[test]
fn a_non_startable_batch_stops_adding_at_the_bound() {
    // What:     Create a four-entry table and reader handle.
    // Why:      The small bound makes the stopping point observable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    // What:     Take the reader handle for checking kept and skipped keys.
    // Why:      The result is observed through normal reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Pre-fill two non-startable entries.
    // Why:      Those entries must stay, not be replaced by later non-startable batch keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(key(1), 0.5); table.record(key(2), 0.6);
    // ```
    table.record(key_for_index(1), 0.5);
    // What:     Store the second existing entry.
    // Why:      The table starts half full.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(keyForIndex(2), 0.6);
    // ```
    table.record(key_for_index(2), 0.6);
    // What:     Build a six-key non-startable batch for the four-entry table.
    // Why:      Only the first two batch keys fit and the rest must stop at the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const batch = [key(3), key(4), key(5), key(6), key(7), key(8)].map(..., 0.7);
    // ```
    let mut batch: Vec<(TrackGainKey, f32)> = Vec::new();
    // What:     Append the six batch keys with one gain each.
    // Why:      The table should keep keys three and four from the batch and skip five through eight.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 3; index <= 8; index++) batch.push([keyForIndex(index), 0.7]);
    // ```
    for index in 3..=8 {
        // What:     Add one batch pair.
        // Why:      The batch has more non-startable keys than remaining slots.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // batch.push([keyForIndex(index), 0.7]);
        // ```
        batch.push((key_for_index(index), 0.7));
    }
    // What:     Apply the whole batch in one write.
    // Why:      The fill must stop adding when the table reaches its bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.recordBatch(batch);
    // ```
    table.record_batch(&batch);
    // What:     Assert the table holds exactly its four-entry bound.
    // Why:      The batch must not exceed the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(4);
    // ```
    assert_eq!(table.entry_count(), 4);
    // What:     Assert the two original entries still return their gains.
    // Why:      Later non-startable batch keys must not churn them out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(1))).toBe(0.5); expect(reader.gain(key(2))).toBe(0.6);
    // ```
    assert_eq!(reader.gain(key_for_index(1)), Some(0.5));
    // What:     Check the second original entry stayed unchanged.
    // Why:      The fill stopped before evicting any existing non-startable entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(2))).toBe(0.6);
    // ```
    assert_eq!(reader.gain(key_for_index(2)), Some(0.6));
    // What:     Assert the first two batch keys filled the remaining slots.
    // Why:      The batch adds in input order until the table is full.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(3))).toBe(0.7); expect(reader.gain(key(4))).toBe(0.7);
    // ```
    assert_eq!(reader.gain(key_for_index(3)), Some(0.7));
    // What:     Check the second fitting batch key is present.
    // Why:      It occupies the fourth and final slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(4))).toBe(0.7);
    // ```
    assert_eq!(reader.gain(key_for_index(4)), Some(0.7));
    // What:     Assert every batch key beyond the bound is absent.
    // Why:      The fill stops instead of evicting earlier non-startable entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 5; index <= 8; index++) expect(reader.gain(keyForIndex(index))).toBeUndefined();
    // ```
    for index in 5..=8 {
        // What:     Check one skipped batch key reads as not known.
        // Why:      It did not enter the full table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(reader.gain(keyForIndex(index))).toBeUndefined();
        // ```
        assert_eq!(reader.gain(key_for_index(index)), None);
    }
}

/// A startable key in a batch still takes the place of a non-startable entry at the bound.
/// What:
///     `a_startable_key_in_a_batch_evicts_a_non_startable_entry` sends a non-startable then a startable key into a full non-startable table and checks only the startable arrival enters.
/// Why:
///     A non-startable fill must not churn,
/// but a track that can start next must still be kept ahead of non-startable entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.recordBatch([[key(6), 0.6], [key(5), 0.5]]); expect(key(1) absent); expect(key(5) present);
/// ```
#[test]
fn a_startable_key_in_a_batch_evicts_a_non_startable_entry() {
    // What:     Create a full four-entry table and reader handle.
    // Why:      The batch arrives at the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    // What:     Take the reader handle for checking which entries remain.
    // Why:      The eviction result is observed through normal reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Fill the table with four non-startable entries.
    // Why:      The batch's startable key must take one of these slots.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 1; index <= 4; index++) table.record(keyForIndex(index), 0.5);
    // ```
    for index in 1..=4 {
        // What:     Store one existing non-startable entry.
        // Why:      The table reaches its bound after four writes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table.record(keyForIndex(index), 0.5);
        // ```
        table.record(key_for_index(index), 0.5);
    }
    // What:     Mark only key five as a track that can start next.
    // Why:      Key six is non-startable and must be skipped at the full table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setStartableKeys([keyForIndex(5)]);
    // ```
    table.set_startable_keys(&[key_for_index(5)]);
    // What:     Send a non-startable key then a startable key in one batch.
    // Why:      The non-startable key stops adding, while the startable key evicts a non-startable entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.recordBatch([[key(6), 0.6], [key(5), 0.5]]);
    // ```
    let batch: [(TrackGainKey, f32); 2] = [(key_for_index(6), 0.6), (key_for_index(5), 0.5)];
    // What:     Apply the two-entry batch in one write.
    // Why:      The startable key must still enter after the skipped non-startable key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.recordBatch(batch);
    // ```
    table.record_batch(&batch);
    // What:     Assert the first non-startable entry was evicted for the startable key.
    // Why:      Key one sorts first among non-startable entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(1))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(1)), None);
    // What:     Assert the startable key entered with its gain.
    // Why:      A startable key in a batch replaces a non-startable entry at the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(5))).toBe(0.5);
    // ```
    assert_eq!(reader.gain(key_for_index(5)), Some(0.5));
    // What:     Assert the arriving non-startable key was skipped.
    // Why:      It arrived while the table was full and cannot start next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(6))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(6)), None);
    // What:     Assert the other three original entries remain.
    // Why:      Only one non-startable victim left the table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 2; index <= 4; index++) expect(reader.gain(keyForIndex(index))).toBe(0.5);
    // ```
    for index in 2..=4 {
        // What:     Check one surviving original entry.
        // Why:      The table stayed at its bound with the remaining non-startable tracks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(reader.gain(keyForIndex(index))).toBe(0.5);
        // ```
        assert_eq!(reader.gain(key_for_index(index)), Some(0.5));
    }
    // What:     Assert the table stayed at four entries.
    // Why:      One entry left and one entered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(4);
    // ```
    assert_eq!(table.entry_count(), 4);
}

/// A batch into a full table that already holds startable entries stops non-startable churn and still lets a startable key replace a non-startable one.
/// What:
///     `a_batch_at_the_bound_keeps_startable_tracks_and_stops_non_startable_churn` fills a four-entry table with keys one and three startable,
///     sends only non-startable batch keys,
/// then sends a non-startable and a startable key together.
/// Why:
///     This is the required startable-at-the-bound batch case;
/// existing non-startable entries must not churn while a startable arrival still wins a slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.setStartableKeys([key(1), key(3)]);
/// table.recordBatch(nonStartableKeys5to8); expect(keys1to4 unchanged);
/// table.recordBatch([[key(9), 0.9], [key(10), 1.0]]); expect(key(2) evicted, key(10) present);
/// ```
#[test]
fn a_batch_at_the_bound_keeps_startable_tracks_and_stops_non_startable_churn() {
    // What:     Create a four-entry table and reader handle.
    // Why:      The small bound makes both batch outcomes observable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    // What:     Take the reader handle for checking which keys survive each batch.
    // Why:      The final table is checked through normal reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Put keys one through four into the table.
    // Why:      The table is full before the first batch arrives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 1; index <= 4; index++) table.record(keyForIndex(index), 0.5);
    // ```
    for index in 1..=4 {
        // What:     Store one initial entry.
        // Why:      Keys two and four will be the non-startable entries at the bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table.record(keyForIndex(index), 0.5);
        // ```
        table.record(key_for_index(index), 0.5);
    }
    // What:     Mark keys one and three as tracks that can start next.
    // Why:      The table now holds both startable and non-startable entries at the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setStartableKeys([keyForIndex(1), keyForIndex(3)]);
    // ```
    table.set_startable_keys(&[key_for_index(1), key_for_index(3)]);
    // What:     Build a four-key non-startable batch.
    // Why:      It must stop adding at the already full table without evicting keys two and four.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nonStartableBatch = [key(5), key(6), key(7), key(8)].map(..., 0.6);
    // ```
    let mut non_startable_batch: Vec<(TrackGainKey, f32)> = Vec::new();
    // What:     Append keys five through eight as non-startable pairs.
    // Why:      None is in the startable list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 5; index <= 8; index++) nonStartableBatch.push([keyForIndex(index), 0.6]);
    // ```
    for index in 5..=8 {
        // What:     Add one non-startable batch pair.
        // Why:      The batch tests stopping at a full mixed table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // nonStartableBatch.push([keyForIndex(index), 0.6]);
        // ```
        non_startable_batch.push((key_for_index(index), 0.6));
    }
    // What:     Apply the non-startable batch to the full table.
    // Why:      It must not evict any stored non-startable entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.recordBatch(nonStartableBatch);
    // ```
    table.record_batch(&non_startable_batch);
    // What:     Assert all four original entries remain with their gains.
    // Why:      A full table with startable and non-startable entries does not churn on a non-startable batch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 1; index <= 4; index++) expect(reader.gain(keyForIndex(index))).toBe(0.5);
    // ```
    for index in 1..=4 {
        // What:     Check one original entry survived the non-startable batch.
        // Why:      Both startable and non-startable original entries stay.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(reader.gain(keyForIndex(index))).toBe(0.5);
        // ```
        assert_eq!(reader.gain(key_for_index(index)), Some(0.5));
    }
    // What:     Assert every key in the non-startable batch stayed out.
    // Why:      The fill stopped at the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 5; index <= 8; index++) expect(reader.gain(keyForIndex(index))).toBeUndefined();
    // ```
    for index in 5..=8 {
        // What:     Check one skipped batch key reads as not known.
        // Why:      It never entered the full table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(reader.gain(keyForIndex(index))).toBeUndefined();
        // ```
        assert_eq!(reader.gain(key_for_index(index)), None);
    }
    // What:     Mark key ten as a track that can start next beside keys one and three.
    // Why:      The next batch's startable key must replace a non-startable entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setStartableKeys([keyForIndex(1), keyForIndex(3), keyForIndex(10)]);
    // ```
    table.set_startable_keys(&[key_for_index(1), key_for_index(3), key_for_index(10)]);
    // What:     Send a non-startable key nine and a startable key ten in one batch.
    // Why:      Key nine stops adding, while key ten evicts the first non-startable entry two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.recordBatch([[key(9), 0.9], [key(10), 1.0]]);
    // ```
    let mixed_batch: [(TrackGainKey, f32); 2] = [(key_for_index(9), 0.9), (key_for_index(10), 1.0)];
    // What:     Apply the mixed batch in one write.
    // Why:      This checks the startable arrival still wins a non-startable slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.recordBatch(mixedBatch);
    // ```
    table.record_batch(&mixed_batch);
    // What:     Assert non-startable key two was evicted for startable key ten.
    // Why:      Key two is the first non-startable entry in sorted order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(2))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(2)), None);
    // What:     Assert startable key ten entered and non-startable key nine did not.
    // Why:      Only a startable arrival may take a non-startable slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(10))).toBe(1.0); expect(reader.gain(key(9))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(10)), Some(1.0));
    // What:     Check the skipped non-startable key nine is absent.
    // Why:      It arrived at the full table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(9))).toBeUndefined();
    // ```
    assert_eq!(reader.gain(key_for_index(9)), None);
    // What:     Assert both startable original keys and the remaining non-startable key four survived.
    // Why:      Only key two left the table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(1))).toBe(0.5); expect(reader.gain(key(3))).toBe(0.5); expect(reader.gain(key(4))).toBe(0.5);
    // ```
    assert_eq!(reader.gain(key_for_index(1)), Some(0.5));
    // What:     Check the second startable original key stayed.
    // Why:      Startable entries are kept ahead of non-startable ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(3))).toBe(0.5);
    // ```
    assert_eq!(reader.gain(key_for_index(3)), Some(0.5));
    // What:     Check the non-startable key four survived because only one victim was needed.
    // Why:      The mixed batch evicted only key two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(4))).toBe(0.5);
    // ```
    assert_eq!(reader.gain(key_for_index(4)), Some(0.5));
    // What:     Assert the table stayed at four entries.
    // Why:      One entry left and one entered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(4);
    // ```
    assert_eq!(table.entry_count(), 4);
}

/// A batch replaces gains already stored and an empty batch changes nothing.
/// What:
///     `a_batch_replaces_existing_gains_and_an_empty_batch_changes_nothing` records an entry,
/// sends an empty batch,
/// then sends a batch updating that key and adding another.
/// Why:
///     Existing entries must be replaced through the batch path and an empty batch must leave the published snapshot alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.recordBatch([]); expect(reader.gain(key)).toBe(0.5);
/// table.recordBatch([[key, 0.25], [other, 0.75]]); expect(reader.gain(key)).toBe(0.25);
/// ```
#[test]
fn a_batch_replaces_existing_gains_and_an_empty_batch_changes_nothing() {
    // What:     Create a small table and reader handle.
    // Why:      The test needs one stored key updated by a later batch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    // What:     Take the reader handle for checking the stored gain.
    // Why:      The gain is read through the normal lock-free path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader = table.reader();
    // What:     Store the initial key and gain.
    // Why:      The later batch must replace this stored entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = keyForIndex(1); table.record(key, 0.5);
    // ```
    let key: TrackGainKey = key_for_index(1);
    // What:     Record the initial gain.
    // Why:      It becomes the existing entry the batch replaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.record(key, 0.5);
    // ```
    table.record(key, 0.5);
    // What:     Send an empty batch.
    // Why:      An empty batch must not change the table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.recordBatch([]);
    // ```
    table.record_batch(&[]);
    // What:     Assert the initial gain and count stayed unchanged.
    // Why:      No snapshot change was needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key)).toBe(0.5); expect(table.entryCount()).toBe(1);
    // ```
    assert_eq!(reader.gain(key), Some(0.5));
    // What:     Check the empty batch left the count at one.
    // Why:      It added and removed nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(1);
    // ```
    assert_eq!(table.entry_count(), 1);
    // What:     Send a batch that updates the existing key and adds a new key.
    // Why:      This covers the batch replacement and insertion paths together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.recordBatch([[key, 0.25], [keyForIndex(2), 0.75]]);
    // ```
    let batch: [(TrackGainKey, f32); 2] = [(key, 0.25), (key_for_index(2), 0.75)];
    // What:     Apply the two-pair batch.
    // Why:      The existing key is replaced and the absent key enters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.recordBatch(batch);
    // ```
    table.record_batch(&batch);
    // What:     Assert the existing key holds its replacement gain.
    // Why:      A batch replacement overwrites the old gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key)).toBe(0.25);
    // ```
    assert_eq!(reader.gain(key), Some(0.25));
    // What:     Assert the new key entered and the count is two.
    // Why:      The update added no entry and the new key added one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(keyForIndex(2))).toBe(0.75); expect(table.entryCount()).toBe(2);
    // ```
    assert_eq!(reader.gain(key_for_index(2)), Some(0.75));
    // What:     Check the final entry count is two.
    // Why:      One existing update plus one new insertion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(2);
    // ```
    assert_eq!(table.entry_count(), 2);
}

/// A batch that merges past the part limit splits the result into balanced parts without losing keys.
/// What:
///     `a_batch_splits_a_part_when_its_merged_entries_pass_the_part_limit` fills almost one part,
///     adds eight more keys in one batch,
///     and then fills an empty table past two parts in one batch.
/// Why:
///     The batch merge must keep every key when an affected part or an empty table grows past `PART_ENTRIES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.recordBatch(keys); expect(table.entryCount()).toBe(keys.length);
/// ```
#[test]
fn a_batch_splits_a_part_when_its_merged_entries_pass_the_part_limit() {
    // What:     Fill one part just below its maximum and add the rest in a batch.
    // Why:      The merge of old entries and batch changes overflows one part and must split it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filled = PART_ENTRIES - 2;
    // ```
    let filled_tracks: usize = PART_ENTRIES - 2;
    // What:     Create a table with room for the filled part plus the batch.
    // Why:      The test isolates splitting from eviction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(PART_ENTRIES + 8);
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(PART_ENTRIES + 8);
    // What:     Record the entries that nearly fill the first part.
    // Why:      The batch will push this part past its fixed maximum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < filled; index++) table.record(keyForIndex(index), 0.5);
    // ```
    for index in 0..filled_tracks {
        // What:     Store one fill entry.
        // Why:      It belongs to the part the batch will split.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table.record(keyForIndex(index), 0.5);
        // ```
        table.record(key_for_index(index), 0.5);
    }
    // What:     Build the eight-key batch that overflows the part.
    // Why:      The batch merge must split the combined sorted entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const batch = Array.from({ length: 8 }, (_, offset) => [key(filled + offset), 0.5]);
    // ```
    let mut batch: Vec<(TrackGainKey, f32)> = Vec::new();
    // What:     Append eight keys immediately after the filled range.
    // Why:      All eight land in the same affected part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let offset = 0; offset < 8; offset++) batch.push([keyForIndex(filled + offset), 0.5]);
    // ```
    for offset in 0..8 {
        // What:     Add one overflowing batch key.
        // Why:      The merged part will exceed `PART_ENTRIES`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // batch.push([keyForIndex(filled_tracks + offset), 0.5]);
        // ```
        batch.push((key_for_index(filled_tracks + offset), 0.5));
    }
    // What:     Apply the overflowing batch.
    // Why:      The merged part is split into two balanced parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.recordBatch(batch);
    // ```
    table.record_batch(&batch);
    // What:     Assert every filled and batch key is readable and the count matches.
    // Why:      Splitting must preserve every key and its gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader(); for (let index = 0; index < filled + 8; index++) expect(reader.gain(keyForIndex(index))).toBe(0.5);
    // ```
    let reader = table.reader();
    // What:     Check the table count covers all filled and batch entries.
    // Why:      No entry may be lost in the split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(filled + 8);
    // ```
    assert_eq!(table.entry_count(), filled_tracks + 8);
    // What:     Read every key to confirm its presence after the split.
    // Why:      Both old entries and new batch entries must survive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < filled + 8; index++) expect(reader.gain(keyForIndex(index))).toBe(0.5);
    // ```
    for index in 0..filled_tracks + 8 {
        // What:     Assert one key returns its gain.
        // Why:      The split kept it in one of the resulting parts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(reader.gain(keyForIndex(index))).toBe(0.5);
        // ```
        assert_eq!(reader.gain(key_for_index(index)), Some(0.5));
    }
    // What:     Build a two-part batch for an empty table.
    // Why:      The empty-table merge branch also splits when a batch exceeds one part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const twoParts = PART_ENTRIES * 2;
    // ```
    let two_parts: usize = PART_ENTRIES * 2;
    // What:     Create an empty table with room for both parts.
    // Why:      The batch itself must create and split the first part list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const emptyTable = GainsOfTracksHeldInMemory.withMaxEntries(twoParts);
    // ```
    let mut empty_table = GainsOfTracksHeldInMemory::with_max_entries(two_parts);
    // What:     Build a batch of exactly two parts' worth of keys.
    // Why:      It exercises the empty-table split path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const largeBatch = Array.from({ length: twoParts }, (_, index) => [keyForIndex(index), 0.25]);
    // ```
    let mut large_batch: Vec<(TrackGainKey, f32)> = Vec::with_capacity(two_parts);
    // What:     Append the two parts' worth of sorted keys.
    // Why:      The batch merge must split them into balanced parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < twoParts; index++) large_batch.push([keyForIndex(index), 0.25]);
    // ```
    for index in 0..two_parts {
        // What:     Add one key to the large batch.
        // Why:      The batch exceeds one part by design.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // large_batch.push([keyForIndex(index), 0.25]);
        // ```
        large_batch.push((key_for_index(index), 0.25));
    }
    // What:     Apply the large batch to the empty table.
    // Why:      This covers the empty-snapshot merge and split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emptyTable.recordBatch(largeBatch);
    // ```
    empty_table.record_batch(&large_batch);
    // What:     Assert the empty table holds every key and both ends are known.
    // Why:      Both split parts were filled correctly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const emptyReader = emptyTable.reader(); expect(emptyTable.entryCount()).toBe(twoParts); expect(emptyReader.gain(key(0))).toBe(0.25); expect(emptyReader.gain(key(twoParts - 1))).toBe(0.25);
    // ```
    let empty_reader = empty_table.reader();
    // What:     Check the empty table's final count.
    // Why:      The batch inserted every key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(emptyTable.entryCount()).toBe(twoParts);
    // ```
    assert_eq!(empty_table.entry_count(), two_parts);
    // What:     Check the first and last keys after splitting.
    // Why:      Both resulting parts are readable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(emptyReader.gain(key(0))).toBe(0.25); expect(emptyReader.gain(key(twoParts - 1))).toBe(0.25);
    // ```
    assert_eq!(empty_reader.gain(key_for_index(0)), Some(0.25));
    // What:     Check the last key of the second part.
    // Why:      The split kept the tail entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(emptyReader.gain(key(twoParts - 1))).toBe(0.25);
    // ```
    assert_eq!(empty_reader.gain(key_for_index(two_parts - 1)), Some(0.25));
}

/// A release-build measurement of filling a million keys in slices of 1,024.
/// What:
///     `measure_filling_a_million_keys_in_slices_of_1024` is ignored by normal test runs and fills a million-entry table with hashed track keys in 1,024-key batches,
/// printing the elapsed milliseconds.
/// Why:
///     The README quotes the measured release-build fill duration beside `record_batch`;
/// this measurement is not an assertion.
/// When to run it:
///     before and after a change to how the table stores or fills batches,
///     in a release build and never on every push,
/// because it builds a million keys.
/// How:
///     `cargo nextest run --release --all-features --run-ignored only --no-capture -E 'test(measure_filling_a_million_keys_in_slices_of_1024)'`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = performance.now(); for each slice table.recordBatch(slice); console.log(performance.now() - started);
/// ```
#[test]
#[ignore = "builds a million keys to time batch fills; run in release before a change to how the table stores batches"]
fn measure_filling_a_million_keys_in_slices_of_1024() {
    // What:     Create a table whose budget holds a million tracks.
    // Why:      The measurement fills the production million-track capacity without eviction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.new(MILLION_TRACKS * RESERVED_BYTES_PER_TRACK);
    // ```
    let mut table = GainsOfTracksHeldInMemory::new(MILLION_TRACKS * RESERVED_BYTES_PER_TRACK);
    // What:     Precompute a million pairs with keys hashed from distinct track paths.
    // Why:      Hashing the paths is not part of the table fill and the hashed keys scatter like real track keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pairs = Array.from({ length: 1_000_000 }, (_, index) => [trackGainKey(`/music/library/track-${index}.flac`), 0.5]);
    // ```
    let mut pairs: Vec<(TrackGainKey, f32)> = Vec::with_capacity(MILLION_TRACKS);
    // What:     Fill the precomputed pair list with distinct hashed keys and one gain.
    // Why:      Only the batch calls are timed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < MILLION_TRACKS; index++) pairs.push([trackGainKey(path), 0.5]);
    // ```
    for index in 0..MILLION_TRACKS {
        // What:     Build one distinct path string for hashing.
        // Why:      The real table keys come from track paths or addresses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = `/music/library/track-${index}.flac`;
        // ```
        let path: String = format!("/music/library/track-{index}.flac");
        // What:     Push the hashed key and gain by value.
        // Why:      The slice written to the table is precomputed before timing starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pairs.push([trackGainKey(path), 0.5]);
        // ```
        pairs.push((track_gain_key(&path), 0.5));
    }
    // What:     Read the monotonic clock before the timed batch fill.
    // Why:      The elapsed duration covers only the slices of batch writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = performance.now();
    // ```
    let started: Instant = Instant::now();
    // What:     Walk the pair list in fixed slices of 1,024 keys.
    // Why:      This is the app's slice size for filling the table after launch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let start = 0; start < pairs.length; start += 1024) table.recordBatch(pairs.slice(start, start + 1024));
    // ```
    for slice in pairs.chunks(FILL_SLICE_TRACKS) {
        // What:     Apply one 1,024-key slice in one batch write.
        // Why:      The measurement times the production batch path per slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table.recordBatch(slice);
        // ```
        table.record_batch(slice);
    }
    // What:     Read the elapsed duration after the last slice.
    // Why:      The printed figure goes into the README beside `record_batch`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elapsed = performance.now() - started;
    // ```
    let elapsed: Duration = started.elapsed();
    // What:     Assert the fill reached the full million entries.
    // Why:      A measurement below capacity would not describe the full library fill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(MILLION_TRACKS);
    // ```
    assert_eq!(table.entry_count(), MILLION_TRACKS);
    // What:     Print the measured fill duration in milliseconds.
    // Why:      The README quotes the real measured figure and this test asserts no timing threshold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`million-key fill ms=${elapsed}`);
    // ```
    eprintln!(
        "million-key fill in slices of 1024: {} ms",
        elapsed.as_millis()
    );
}

/// What:
///     `a_direct_entry_capacity_sets_the_table_bound` drives the public constructor that names the entry bound.
/// Why:
///      Callers that keep their own small bound,
/// such as the Android actor's full-table test,
///     must reach the same bounded table layout as `new`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = GainsOfTracksHeldInMemory.withEntryCapacity(2);
/// expect(table.entryCapacity()).toBe(2);
/// ```
#[test]
fn a_direct_entry_capacity_sets_the_table_bound() {
    // What:     Build a small table with the direct entry bound of two entries.
    // Why:      Its capacity must equal the argument without any byte charge in between.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withEntryCapacity(2);
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_entry_capacity(2);
    // What:     Assert the reported capacity is the requested two entries.
    // Why:      A wrong bound would make bound tests pass or fail for the wrong reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCapacity()).toBe(2);
    // ```
    assert_eq!(table.entry_capacity(), 2);
    // What:     Record three different keys to exercise the bound the direct constructor set.
    // Why:      Recording past the bound must keep the table at that same two-entry bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const path of ["a", "b", "c"]) table.record(trackGainKey(path), 0.5);
    // ```
    for path in ["/music/a.flac", "/music/b.flac", "/music/c.flac"] {
        // What:     Store one distinct key with a valid gain.
        // Why:      Only the first two fit the direct bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table.record(trackGainKey(path), 0.5);
        // ```
        table.record(track_gain_key(path), 0.5);
    }
    // What:     Assert the table kept exactly its two-entry bound.
    // Why:      The direct capacity is enforced by the same write path as the byte-derived bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCount()).toBe(2);
    // ```
    assert_eq!(table.entry_count(), 2);
}

/// Bytes that are not valid UTF-8 still receive different keys,
/// while text callers keep the byte function's key.
/// What:
///     `byte_keys_keep_invalid_utf8_paths_apart_and_match_text_keys` compares two invalid byte sequences and a text key.
/// Why:
///     Two file names whose lossy text is identical must never share one gain-table key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(trackGainKeyFromBytes([0xff])).not.toEqual(trackGainKeyFromBytes([0xfe]));
/// expect(trackGainKey("/a")).toEqual(trackGainKeyFromBytes(encode("/a")));
/// ```
#[test]
fn byte_keys_keep_invalid_utf8_paths_apart_and_match_text_keys() {
    // What:     Derive keys from two byte sequences differing only in one invalid byte.
    // Why:      Lossy text would collapse both sequences to the same replacement character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = trackGainKeyFromBytes(new Uint8Array([0x2f, 0x61, 0xff]));
    // const second = trackGainKeyFromBytes(new Uint8Array([0x2f, 0x61, 0xfe]));
    // ```
    let first: TrackGainKey = track_gain_key_from_bytes(&[b'/', b'a', 0xFF]);
    let second: TrackGainKey = track_gain_key_from_bytes(&[b'/', b'a', 0xFE]);
    // What:     Assert the two byte keys differ.
    // Why:      A track cannot start at the other file name's saved gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(first).not.toEqual(second);
    // ```
    assert_ne!(first, second);
    // What:     Compare the text key with the byte key of the same UTF-8 bytes.
    // Why:      Android and other text callers must keep the result they already had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(trackGainKey("/music/a.flac")).toEqual(trackGainKeyFromBytes(encode("/music/a.flac")));
    // ```
    assert_eq!(
        track_gain_key("/music/a.flac"),
        track_gain_key_from_bytes("/music/a.flac".as_bytes())
    );
}
