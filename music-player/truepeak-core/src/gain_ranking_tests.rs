//! What the gain table and everything kept beside it take of memory,
//! and what happens to a level after eviction.
//!
//! The memory is counted,
//! not estimated:
//! a counting allocator adds up the live bytes this test's thread asked for.
//! nextest runs each test in its own process,
//! and the count is per thread,
//! so no other test enters it.

use std::{
    alloc::{
        GlobalAlloc,
        Layout,
        System,
    },
    cell::Cell,
};

use crate::{
    DecisionKind,
    GainsOfTracksHeldInMemory,
    TrackGainKey,
    cache_budget,
    gain_ranking::GainRanking,
    track_gain_key,
};

thread_local! {
    /// Bytes this thread has allocated and not yet freed.
    static LIVE_BYTES: Cell<isize> = const { Cell::new(0) };
}

/// The system allocator with a per-thread count of live bytes.
struct CountingAllocator;

/// Add a signed byte count to this thread's total.
fn count(bytes: isize) {
    // A thread tearing down has no counter left, and nothing measures it then.
    let _ = LIVE_BYTES.try_with(|live| live.set(live.get() + bytes));
}

// SAFETY: every call is passed to the system allocator unchanged.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(
        &self,
        layout: Layout,
    ) -> *mut u8 {
        count(layout.size() as isize);
        // SAFETY: the caller's contract is the system allocator's contract.
        return unsafe { System.alloc(layout) };
    }

    unsafe fn dealloc(
        &self,
        pointer: *mut u8,
        layout: Layout,
    ) {
        count(-(layout.size() as isize));
        // SAFETY: the pointer came from the system allocator with this layout.
        unsafe { System.dealloc(pointer, layout) };
    }
}

#[global_allocator]
static COUNTING: CountingAllocator = CountingAllocator;

/// How many tracks the memory limit is designed to hold.
const MILLION_TRACKS: usize = 1_000_000;

/// How many tracks go into the table between two looks at it.
const LEVELS_GIVEN: usize = MILLION_TRACKS;

/// One track's key,
/// made the way both apps make it.
fn key(index: usize) -> TrackGainKey {
    return track_gain_key(&format!("/music/{index}.flac"));
}

#[test]
fn what_is_known_of_a_million_tracks_fits_the_gain_tables_share() {
    let share: usize = cache_budget::split(cache_budget::CAP_MAX).gain_table;
    let before: isize = LIVE_BYTES.with(Cell::get);
    let mut gains = GainsOfTracksHeldInMemory::new(share);
    let mut ranking = GainRanking::new();
    for index in 0..LEVELS_GIVEN {
        // The shape of a library whose levels stand in the music folder.
        ranking.record(
            &mut gains,
            key(index),
            0.5,
            DecisionKind::FullScanExact,
            true,
        );
    }
    let held: isize = LIVE_BYTES.with(Cell::get) - before;
    println!(
        "a million tracks: {held} bytes held, {share} bytes of share, {} entries",
        gains.entry_count()
    );
    assert_eq!(gains.entry_count(), MILLION_TRACKS);
    assert!(
        held as usize <= share,
        "{held} bytes held against a share of {share}"
    );
}

#[test]
fn a_weaker_level_is_taken_for_a_track_the_table_let_go() {
    let mut gains = GainsOfTracksHeldInMemory::with_entry_capacity(1);
    let mut ranking = GainRanking::new();
    ranking.record(&mut gains, key(1), 0.5, DecisionKind::FullScanExact, false);
    // The second track takes the only place.
    ranking.record(&mut gains, key(2), 0.25, DecisionKind::FullScanExact, false);
    assert_eq!(gains.reader().gain(key(1)), None);
    ranking.record(&mut gains, key(1), 0.75, DecisionKind::ProbeEstimate, true);
    assert_eq!(gains.reader().gain(key(1)), Some(0.75));
}

/// The read a track start makes,
/// timed over a full table of a million keys.
///
/// What it answers:
/// how many nanoseconds one gain read costs in a full million-key table.
/// When to run it:
/// before and after a change to how the table stores or looks up entries,
/// in a release build and never on every push,
/// because it builds a million keys.
/// How:
/// `cargo nextest run --release --all-features --run-ignored only --no-capture -E 'test(measure_reading_each_of_a_million_keys)'`.
/// Run the old and new builds in turns when comparing.
#[test]
#[ignore = "builds a million keys to time one gain read; run in release before a change to how the table looks up entries"]
fn measure_reading_each_of_a_million_keys() {
    let mut gains = GainsOfTracksHeldInMemory::with_entry_capacity(MILLION_TRACKS);
    let keys: Vec<TrackGainKey> = (0..MILLION_TRACKS).map(key).collect();
    let batch: Vec<(TrackGainKey, f32)> = keys.iter().map(|track| return (*track, 0.5)).collect();
    gains.record_batch(&batch);
    let reader = gains.reader();
    let started = std::time::Instant::now();
    let found = keys
        .iter()
        .filter(|track| return reader.gain(**track).is_some())
        .count();
    let elapsed = started.elapsed();
    assert_eq!(found, MILLION_TRACKS);
    println!(
        "a read in a table of a million: {} ns",
        elapsed.as_nanos() / MILLION_TRACKS as u128
    );
}

#[test]
fn a_clear_keeps_the_music_folders_levels_and_drops_the_private_caches() {
    let mut gains = GainsOfTracksHeldInMemory::with_entry_capacity(8);
    let mut ranking = GainRanking::new();
    // Held from the folder; the same in both; a differing folder level behind a whole measurement; cache only.
    ranking.record(&mut gains, key(1), 0.5, DecisionKind::ProbeEstimate, true);
    ranking.record(&mut gains, key(2), 0.5, DecisionKind::FullScanExact, true);
    ranking.record(&mut gains, key(2), 0.5, DecisionKind::FullScanExact, false);
    ranking.record(&mut gains, key(3), 0.25, DecisionKind::ProbeEstimate, true);
    ranking.record(&mut gains, key(3), 0.75, DecisionKind::FullScanExact, false);
    ranking.record(&mut gains, key(4), 0.5, DecisionKind::FullScanExact, false);
    assert_eq!(gains.reader().gain(key(3)), Some(0.75));
    gains.clear();
    assert_eq!(gains.reader().gain(key(1)), Some(0.5));
    assert_eq!(gains.reader().gain(key(2)), Some(0.5));
    assert_eq!(gains.reader().gain(key(3)), Some(0.25));
    assert_eq!(gains.reader().gain(key(4)), None);
    assert_eq!(
        ranking.music_folder_level(&gains, key(3)),
        Some((0.25, DecisionKind::ProbeEstimate))
    );
}

#[test]
fn a_differing_folder_level_is_given_up_before_any_entry() {
    let mut gains = GainsOfTracksHeldInMemory::with_entry_capacity(2);
    let mut ranking = GainRanking::new();
    ranking.record(&mut gains, key(1), 0.25, DecisionKind::ProbeEstimate, true);
    ranking.record(&mut gains, key(2), 0.25, DecisionKind::ProbeEstimate, true);
    // The table is full, so there is no room to remember what the folder said about the first.
    ranking.record(&mut gains, key(1), 0.75, DecisionKind::FullScanExact, false);
    assert_eq!(gains.entry_count(), 2);
    assert_eq!(ranking.music_folder_level(&gains, key(1)), None);
}
