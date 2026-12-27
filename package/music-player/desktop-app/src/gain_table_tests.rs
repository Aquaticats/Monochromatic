//! Actor-level tests for the in-memory table of measured track gains.
//!
//! What:
//! These tests drive the cache actor through `CacheHandle` and check what the table answers:
//! a lookup fills it,
//! a new measurement replaces its entry,
//! a replaced file misses,
//! and a locked cache leaves it empty.
//! Why:
//! The controller's start path reads this table without waiting,
//! so its contents must follow the cache's measurements and file changes.

// What:     `use super::*;`. Import the parent peak-cache module's items.
// Why:      The tests build cache handles through its submodules.
use super::*;

// What:     `use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};`. Timing and unique names.
// Why:      Tests poll the table with a deadline and build disposable directories.
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};
// What:     `use truepeak_core::{Decision, DecisionKind, KeystoreAnswer};`.
// Why:      Tests seed decisions and open a locked cache with a NeedsYou keystore answer.
use truepeak_core::{
    Decision,
    DecisionKind,
    KeystoreAnswer,
};

// What:     `fn temp_dir(tag: &str) -> PathBuf`. Build a fresh disposable cache directory.
// Why:      Tests must never touch the real peak cache.
fn temp_dir(tag: &str) -> PathBuf {
    // What:     Build a unique path from process id and wall clock.
    // Why:      Parallel tests must not share state.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after epoch")
        .as_nanos();
    let dir = crate::test_scratch::scratch_root().join(format!(
        "mp-gain-table-{}-{}-{}",
        std::process::id(),
        tag,
        nanos
    ));
    std::fs::create_dir_all(&dir).expect("the test directory should be created");
    return dir;
}

// What:     `fn decision(gain: f32) -> Decision`. Build a placeholder decision.
// Why:      Only its gain matters to the table.
fn decision(gain: f32) -> Decision {
    // What:     Return the decision with that gain. Tail expression.
    // Why:      The actor stores and reads it as a full decision.
    return Decision {
        gain,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.5,
        duration_secs: 1.0,
    };
}

// What:     `fn wait_for_gain(cache: &CacheHandle, path: &Path, want: f32) -> bool`.
// Why:      Actor writes are queued, so tests poll the lock-free reader with a deadline.
fn wait_for_gain(
    cache: &CacheHandle,
    path: &Path,
    want: f32,
) -> bool {
    // What:     Poll until the reader answers the wanted gain or the wait counts as a hang.
    // Why:      A failed table write should fail the test instead of hanging.
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    loop {
        if let Some(gain) = cache.gain_of_path(path)
            && (gain - want).abs() < 1e-6
        {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_new_measurement_reaches_and_replaces_the_table_entry() {
    let dir = temp_dir("measurement");
    let track = dir.join("track.flac");
    std::fs::write(&track, b"first payload").expect("the track should be written");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    cache.upsert_path(&track, decision(0.42));
    assert!(
        wait_for_gain(&cache, &track, 0.42),
        "the first measurement did not reach the table"
    );
    cache.upsert_path(&track, decision(0.66));
    assert!(
        wait_for_gain(&cache, &track, 0.66),
        "the replacement measurement did not replace the table entry"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_lookup_fills_the_table_from_the_actors_decisions() {
    let dir = temp_dir("lookup");
    let track = dir.join("track.flac");
    std::fs::write(&track, b"lookup payload").expect("the track should be written");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    cache.upsert_path(&track, decision(0.55));
    cache.flush();
    let lookup = cache.lookup_page_with_fit(std::slice::from_ref(&track));
    assert_eq!(lookup.decisions.len(), 1);
    assert!(
        lookup.decisions[0].is_some(),
        "the seeded decision should be found by the page lookup"
    );
    assert!(
        wait_for_gain(&cache, &track, 0.55),
        "the lookup's decision did not fill the table"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_replaced_file_misses_the_table() {
    let dir = temp_dir("replaced");
    let track = dir.join("track.flac");
    std::fs::write(&track, b"original payload").expect("the track should be written");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    cache.upsert_path(&track, decision(0.5));
    assert!(wait_for_gain(&cache, &track, 0.5));
    std::fs::write(&track, b"a completely different and longer payload")
        .expect("the replacement is written");
    cache.refresh_listings(std::slice::from_ref(&track));
    let _ = cache.read_stats();
    assert_eq!(
        cache.gain_of_path(&track),
        None,
        "a replaced file must miss the gain table"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_locked_cache_leaves_the_table_empty_and_stores_nothing() {
    let dir = temp_dir("locked");
    let track = dir.join("track.flac");
    std::fs::write(&track, b"locked payload").expect("the track should be written");
    let cache = CacheHandle::open_at_with_answer(
        dir.join("peak-cache"),
        KeystoreAnswer::NeedsYou,
        crate::peakcache_events::noop_keystore_notice_sink(),
    );
    cache.seed_gain_for_test(&track, 0.5);
    let lookup = cache.lookup_page_with_fit(std::slice::from_ref(&track));
    assert!(!lookup.available, "the locked cache reports unavailable");
    assert_eq!(
        cache.gain_of_path(&track),
        None,
        "a locked lookup must clear the table instead of answering a stale gain"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
