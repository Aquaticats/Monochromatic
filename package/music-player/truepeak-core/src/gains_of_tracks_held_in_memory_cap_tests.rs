//! Tests for changing the byte budget of an open in-memory track-gain table.
//!
//! What:
//! These tests lower and raise the table's budget,
//! check that non-startable entries leave first and one snapshot is published,
//! check capacity readers and existing reader handles across the change,
//! and read from another thread while the writer changes the budget.
//! Why:
//! The settings screen may change the memory limit while the app is running,
//! and track starts must keep reading gains without waiting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gains_of_tracks_held_in_memory_cap.unit.test.ts
//! ```

/// Import the table,
/// its reader,
/// its key type,
/// and private helpers from the parent module.
/// What:
///     `super::*` brings `GainsOfTracksHeldInMemory`,
///     `GainsOfTracksReader`,
///     `TrackGainKey`,
///     `RESERVED_BYTES_PER_TRACK`,
///     and the shared snapshot state into these tests.
/// Why:
///     Tests sit beside the module and inspect one published snapshot and the reserved per-track charge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as gainsTable from "./gains_of_tracks_held_in_memory.ts";
/// ```
use super::*;

/// Import the shared pointer type for capturing a snapshot before a budget change.
/// What:
///     `Arc` is a thread-safe reference-counted pointer,
///     sibling of single-threaded `Rc` and single-owner `Box`.
/// Why:
///     The test keeps the old snapshot alive to prove existing readers stay valid after a change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Object references are ordinary GC pointers in TS.
/// ```
use std::sync::Arc;

/// Import the channel types for coordinating the reader thread with the budget change.
/// What:
///     `mpsc` provides channels that send values between the test's threads.
/// Why:
///     The reader thread reports what it observed on another thread during the change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Promises or worker message ports coordinate threads in TS.
/// ```
use std::sync::mpsc;

/// Import the thread spawner for the concurrent reader test.
/// What:
///     `thread` spawns operating-system threads in the test process.
/// Why:
///     One thread reads the table while another changes its budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Web Workers or worker_threads run the reader concurrently.
/// ```
use std::thread;

/// Import the duration type used for a bounded channel receive.
/// What:
///     `Duration` is a non-negative time span used as a wait bound.
/// Why:
///     A reader that wrongly blocked fails the test at the timeout instead of hanging it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const timeoutMs = 10_000;
/// ```
use std::time::Duration;

/// Build a distinct sorted test key from an index.
/// What:
///     `key_for_index` turns an index into eight big-endian bytes.
///     `usize` (sibling `u32`) holds the test index without casts;
///     the returned key is `[u8; 8]`.
/// Why:
///     Big-endian bytes sort in index order so tests know which stored key is first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyForIndex(index: number): Uint8Array { return u64beBytes(BigInt(index)); }
/// ```
fn key_for_index(index: usize) -> TrackGainKey {
    // What:     Widen the index and convert it to eight big-endian bytes.
    // Why:      The key type is exactly eight bytes and these bytes compare in index order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bigEndianU64(BigInt(index));
    // ```
    return (index as u64).to_be_bytes();
}

/// Lowering the budget evicts non-startable entries first in one snapshot.
/// What:
///     `lowering_the_budget_evicts_non_startable_entries_before_startable_ones` fills six entries,
///     marks three startable,
///     lowers the budget to two entries,
///     and checks the old snapshot survived and one new snapshot holds only the kept keys.
/// Why:
///     A lower limit keeps tracks that can start next longest and all readers keep working.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.setStartableKeys([key(0), key(1), key(5)]); table.setBudget(2 * RESERVED_BYTES_PER_TRACK);
/// expect(reader.gain(key(1))).toBe(0.5); expect(reader.gain(key(0))).toBeUndefined();
/// ```
#[test]
fn lowering_the_budget_evicts_non_startable_entries_before_startable_ones() {
    // What:     Create a six-entry table and a reader handle before the change.
    // Why:      The handle created before the change must stay valid and observe the lowered table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(6); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(6);
    let reader: GainsOfTracksReader = table.reader();
    // What:     Fill all six entries with one gain.
    // Why:      A full table makes the two-entry budget force evictions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < 6; index++) table.record(key(index), 0.5);
    // ```
    for index in 0..6 {
        table.record(key_for_index(index), 0.5);
    }
    // What:     Mark keys zero, one, and five as tracks that can start next.
    // Why:      The later non-startable keys two, three, and four must leave before the earlier startable keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setStartableKeys([key(0), key(1), key(5)]);
    // ```
    table.set_startable_keys(&[key_for_index(0), key_for_index(1), key_for_index(5)]);
    // What:     Capture the published snapshot before the change.
    // Why:      Its unchanged count proves old readers keep a complete old view.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = table.shared.snapshot.load();
    // ```
    let before: Arc<TableSnapshot> = Arc::clone(&*table.shared.snapshot.load());
    // What:     Lower the budget so only two entries fit.
    // Why:      Four entries must leave, non-startable keys two, three, and four first, then startable key zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setBudget(2 * RESERVED_BYTES_PER_TRACK);
    // ```
    table.set_budget(2 * RESERVED_BYTES_PER_TRACK);
    // What:     Check the new capacity and entry count on both writer and reader handles.
    // Why:      Capacity readers must see the new bound and the table must hold exactly two entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCapacity()).toBe(2); expect(reader.entryCapacity()).toBe(2); expect(table.entryCount()).toBe(2);
    // ```
    assert_eq!(table.entry_capacity(), 2);
    assert_eq!(reader.entry_capacity(), 2);
    assert_eq!(table.entry_count(), 2);
    // What:     Check every non-startable key and the earliest startable key read as not known.
    // Why:      Non-startable entries leave first, then the earliest startable key in sorted order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const index of [0, 2, 3, 4]) expect(reader.gain(key(index))).toBeUndefined();
    // ```
    for index in [0_usize, 2, 3, 4] {
        assert_eq!(reader.gain(key_for_index(index)), None);
    }
    // What:     Check the two later startable keys survived in the reader handle made before the change.
    // Why:      Existing readers stay valid and answer from the newly published snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reader.gain(key(1))).toBe(0.5); expect(reader.gain(key(5))).toBe(0.5);
    // ```
    assert_eq!(reader.gain(key_for_index(1)), Some(0.5));
    assert_eq!(reader.gain(key_for_index(5)), Some(0.5));
    // What:     Check the captured old snapshot still holds all six entries and the old bound.
    // Why:      Readers that loaded it before the swap keep a complete immutable view.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(before.entryCount).toBe(6); expect(before.maxEntries).toBe(6);
    // ```
    assert_eq!(before.entry_count, 6);
    assert_eq!(before.max_entries, 6);
}

/// Lowering below the number of startable tracks keeps only startable entries and drops the rest.
/// What:
///     `lowering_below_the_number_of_startable_tracks_keeps_only_startable_entries` fills six entries
///     with four startable,
///     lowers the budget to two entries,
///     and checks the non-startable entries and the earliest startable entries left.
/// Why:
///     The bound must still hold when the startable set itself exceeds the new capacity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// table.setStartableKeys([key(0), key(1), key(2), key(4)]); table.setBudget(2 * RESERVED_BYTES_PER_TRACK);
/// expect(reader.gain(key(2))).toBe(0.5); expect(reader.gain(key(0))).toBeUndefined();
/// ```
#[test]
fn lowering_below_the_number_of_startable_tracks_keeps_only_startable_entries() {
    // What:     Create a six-entry table and reader handle.
    // Why:      Six slots hold two non-startable entries and four startable tracks before the lower budget.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(6); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(6);
    let reader: GainsOfTracksReader = table.reader();
    // What:     Fill six entries.
    // Why:      The new bound of two drops four of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < 6; index++) table.record(key(index), 0.5);
    // ```
    for index in 0..6 {
        table.record(key_for_index(index), 0.5);
    }
    // What:     Mark keys zero, one, two, and four startable, more than the two entries that will fit.
    // Why:      The later non-startable keys three and five leave first, then the earliest startable keys zero and one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setStartableKeys([key(0), key(1), key(2), key(4)]);
    // ```
    table.set_startable_keys(&[
        key_for_index(0),
        key_for_index(1),
        key_for_index(2),
        key_for_index(4),
    ]);
    // What:     Lower the budget to two entries.
    // Why:      Keys three and five are non-startable and leave first; keys zero and one are the earliest startable and leave next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setBudget(2 * RESERVED_BYTES_PER_TRACK);
    // ```
    table.set_budget(2 * RESERVED_BYTES_PER_TRACK);
    // What:     Check the bound, entry count, and that only the later startable keys remain.
    // Why:      Remaining entries must all be startable tracks that fit under the new bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCapacity()).toBe(2); expect(table.entryCount()).toBe(2);
    // expect(reader.gain(key(2))).toBe(0.5); expect(reader.gain(key(4))).toBe(0.5);
    // ```
    assert_eq!(table.entry_capacity(), 2);
    assert_eq!(table.entry_count(), 2);
    assert_eq!(reader.gain(key_for_index(2)), Some(0.5));
    assert_eq!(reader.gain(key_for_index(4)), Some(0.5));
    // What:     Check every dropped key reads as not known.
    // Why:      Both non-startable keys and the earlier startable keys left the table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const index of [0, 1, 3, 5]) expect(reader.gain(key(index))).toBeUndefined();
    // ```
    for index in [0_usize, 1, 3, 5] {
        assert_eq!(reader.gain(key_for_index(index)), None);
    }
}

/// Raising the budget evicts nothing,
/// updates capacity,
/// and keeps existing readers valid.
/// What:
///     `raising_the_budget_evicts_nothing_and_updates_capacity_for_readers` fills three entries in a four-entry table,
///     raises the budget to eight entries,
///     and checks every entry and shared part stayed while capacity grew.
/// Why:
///     A higher limit must only make room for later writes;
/// it never drops a stored gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = table.shared.snapshot.load(); table.setBudget(8 * RESERVED_BYTES_PER_TRACK);
/// expect(reader.entryCapacity()).toBe(8); expect(reader.gain(key(0))).toBe(0.5);
/// ```
#[test]
fn raising_the_budget_evicts_nothing_and_updates_capacity_for_readers() {
    // What:     Create a four-entry table and reader handle, then store three entries.
    // Why:      The raised budget has room to spare and must keep every stored gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(4); const reader = table.reader();
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(4);
    let reader: GainsOfTracksReader = table.reader();
    // What:     Fill three entries.
    // Why:      A non-full table proves raising the budget changes only capacity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < 3; index++) table.record(key(index), 0.5);
    // ```
    for index in 0..3 {
        table.record(key_for_index(index), 0.5);
    }
    // What:     Capture the snapshot before the raise.
    // Why:      Comparing its part pointers shows the raise shared the stored entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = table.shared.snapshot.load();
    // ```
    let before: Arc<TableSnapshot> = Arc::clone(&*table.shared.snapshot.load());
    // What:     Raise the budget from four entries to eight entries.
    // Why:      Capacity readers must see the new bound with no evictions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setBudget(8 * RESERVED_BYTES_PER_TRACK);
    // ```
    table.set_budget(8 * RESERVED_BYTES_PER_TRACK);
    // What:     Check both writer and reader see the new capacity and count.
    // Why:      Existing reader handles observe capacity changes with the same table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.entryCapacity()).toBe(8); expect(reader.entryCapacity()).toBe(8); expect(table.entryCount()).toBe(3);
    // ```
    assert_eq!(table.entry_capacity(), 8);
    assert_eq!(reader.entry_capacity(), 8);
    assert_eq!(table.entry_count(), 3);
    // What:     Check every stored gain is still known.
    // Why:      A higher budget evicts nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < 3; index++) expect(reader.gain(key(index))).toBe(0.5);
    // ```
    for index in 0..3 {
        assert_eq!(reader.gain(key_for_index(index)), Some(0.5));
    }
    // What:     Check the new snapshot still shares every part allocation with the old snapshot.
    // Why:      Raising capacity copies no stored entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const after = table.shared.snapshot.load(); expect(after.parts.length).toBe(before.parts.length);
    // for (let i = 0; i < before.parts.length; i++) expect(Arc.ptrEq(after.parts[i], before.parts[i])).toBe(true);
    // ```
    let after: Arc<TableSnapshot> = Arc::clone(&*table.shared.snapshot.load());
    assert_eq!(after.parts.len(), before.parts.len());
    for index in 0..before.parts.len() {
        assert!(Arc::ptr_eq(&before.parts[index], &after.parts[index]));
    }
}

/// A reader on another thread stays valid while the writer lowers and raises the budget.
/// What:
///     `readers_on_another_thread_stay_valid_during_a_budget_change` keeps a reader handle on the test thread
///     while a writer thread alternates the budget,
///     checks every read sees a valid gain or absence,
///     and checks the final lowered capacity and entries after the join.
/// Why:
///     Track starts read the table on other threads while the settings change the memory limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reader = table.reader(); const writer = spawn(() => { for (...) { table.setBudget(low); table.setBudget(high); } return table; });
/// while (writer alive) expect(reader.gain(key)).toSatisfy(valid); const table = await writer;
/// expect(reader.entryCapacity()).toBe(lowEntries);
/// ```
#[test]
fn readers_on_another_thread_stay_valid_during_a_budget_change() {
    // What:     Create a sixteen-entry table, mark half its keys startable, and fill it.
    // Why:      Lowering to eight entries evicts eight entries while readers stay active.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = GainsOfTracksHeldInMemory.withMaxEntries(16);
    // ```
    let mut table = GainsOfTracksHeldInMemory::with_max_entries(16);
    // What:     Mark keys zero through seven startable.
    // Why:      The lowered table must keep those startable entries and drop the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.setStartableKeys(Array.from({ length: 8 }, (_, i) => key(i)));
    // ```
    let startable: Vec<TrackGainKey> = (0..8).map(key_for_index).collect();
    table.set_startable_keys(&startable);
    // What:     Fill sixteen entries.
    // Why:      Both budgets have enough entries to exercise eviction and refill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < 16; index++) table.record(key(index), 0.5);
    // ```
    for index in 0..16 {
        table.record(key_for_index(index), 0.5);
    }
    // What:     Take a reader handle that stays on the test thread.
    // Why:      The handle predates every budget change and must remain valid throughout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = table.reader();
    // ```
    let reader: GainsOfTracksReader = table.reader();
    // What:     Create the channel the writer thread uses to announce its final budget change.
    // Why:      The test reads the final state only after the writer finished both changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [doneTx, doneRx] = channel();
    // ```
    let (done_tx, done_rx) = mpsc::channel();
    // What:     Spawn the writer thread that owns the table and alternates its budget.
    // Why:      The budget changes run on another thread while the test thread reads the shared handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writer = spawn(() => { for (...) { table.setBudget(low); table.setBudget(high); } table.setBudget(low); doneTx.send(undefined); return table; });
    // ```
    let writer = thread::spawn(move || {
        // What:     Alternate between lowering and raising the budget a small number of times.
        // Why:      The reader thread overlaps the changing snapshots without synthetic host load.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let round = 0; round < 8; round++) { table.setBudget(8 * RESERVED_BYTES_PER_TRACK); table.setBudget(16 * RESERVED_BYTES_PER_TRACK); }
        // ```
        for _round in 0..8 {
            table.set_budget(8 * RESERVED_BYTES_PER_TRACK);
            table.set_budget(16 * RESERVED_BYTES_PER_TRACK);
        }
        // What:     Leave the table at the lower budget before announcing completion.
        // Why:      The queued final read must see exactly the lowered state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table.setBudget(8 * RESERVED_BYTES_PER_TRACK);
        // ```
        table.set_budget(8 * RESERVED_BYTES_PER_TRACK);
        // What:     Announce through the channel that the final change was published.
        // Why:      The test can bound its wait instead of sleeping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // doneTx.send(undefined);
        // ```
        done_tx.send(()).expect("signal writer finished");
        // What:     Return the table to the joining test thread.
        // Why:      The test checks its final state after the join.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return table;
        // ```
        return table;
    });
    // What:     Read the table on the test thread while the writer performs its changes.
    // Why:      Every read must return a known gain or absence and a capacity from the two allowed values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let read = 0; read < 32; read++) { const cap = reader.entryCapacity(); expect([8, 16]).toContain(cap); for (...) expect(reader.gain(key(i))).toBeOneOf([0.5, undefined]); }
    // ```
    for _read in 0..32 {
        let capacity: usize = reader.entry_capacity();
        assert!(
            capacity == 8 || capacity == 16,
            "unexpected capacity {capacity}"
        );
        for index in 0..16 {
            let gain: Option<f32> = reader.gain(key_for_index(index));
            assert!(
                gain == Some(0.5) || gain.is_none(),
                "unexpected gain {gain:?}"
            );
        }
    }
    // What:     Wait with a bound for the writer to finish all budget changes.
    // Why:      A writer that never finished fails instead of hanging the suite.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await withTimeout(doneRx.receive(), 10_000);
    // ```
    done_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("writer finishes the budget changes");
    // What:     Join the writer thread and recover the table.
    // Why:      Joining makes the final snapshot happen-before the test's assertions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finished = await writer;
    // ```
    let finished: GainsOfTracksHeldInMemory = writer.join().expect("writer thread joins");
    // What:     Check the writer's final capacity and entry count and the old reader handle.
    // Why:      The old handle observes the lowered capacity and the eight startable entries remain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(finished.entryCapacity()).toBe(8); expect(reader.entryCapacity()).toBe(8); expect(finished.entryCount()).toBe(8);
    // ```
    assert_eq!(finished.entry_capacity(), 8);
    assert_eq!(reader.entry_capacity(), 8);
    assert_eq!(finished.entry_count(), 8);
    // What:     Check every startable key stayed and every non-startable key left.
    // Why:      The lowered budget kept tracks that can start next before the others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < 8; index++) expect(reader.gain(key(index))).toBe(0.5);
    // for (let index = 8; index < 16; index++) expect(reader.gain(key(index))).toBeUndefined();
    // ```
    for index in 0..8 {
        assert_eq!(reader.gain(key_for_index(index)), Some(0.5));
    }
    for index in 8..16 {
        assert_eq!(reader.gain(key_for_index(index)), None);
    }
}
