//! Tests for quiet keystore retries after an unreachable answer.
//!
//! What:
//! Each test opens a throwaway cache beside a fixture folder,
//! scripts the quiet keystore answers,
//! and moves a manual clock through the retry window.
//! Why:
//! design section 8a retries an unreachable keystore quietly before treating it as lost,
//! and these tests prove the retry window,
//! the lock override and lookups during retries without sleeping.

use super::CacheHandle;
use super::service::keystore_retry::{
    KEYSTORE_RETRY_SPACING,
    KEYSTORE_RETRY_WINDOW,
    KeystoreSource,
    RetryClock,
};
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::Barrier;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::sync::mpsc;
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};
use truepeak_core::{
    Decision,
    DecisionKind,
    KeystoreAnswer,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    PrivacyCacheOpened,
};

/// What:
///     `fixture_root` names a fresh scratch folder for one test.
/// Why:
///     each test builds its own files and cache store so nothing touches real state or another test.
fn fixture_root(tag: &str) -> PathBuf {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after the Unix epoch")
        .as_nanos();
    return crate::test_scratch::scratch_root().join(format!(
        "mp-keystore-retry-{}-{nanos}-{tag}",
        std::process::id()
    ));
}

/// What:
///     `listed_row` builds one catalog row for `path` in the album folder `folder`.
/// Why:
///     the seeded store and the actor's page catalog must use the same file size and times.
fn listed_row(
    folder: &str,
    path: &Path,
) -> PrivacyCacheListed {
    let meta = std::fs::metadata(path).expect("the fixture metadata is readable");
    let modified = meta.modified().expect("the fixture has a modified time");
    let name = path
        .file_name()
        .expect("the fixture file has a name")
        .to_string_lossy()
        .into_owned();
    return PrivacyCacheListed {
        folder: vec![folder.to_string()],
        name,
        size: meta.len(),
        mtime_ns: crate::peakcache::system_time_ns(modified),
        btime_ns: meta.created().ok().map(crate::peakcache::system_time_ns),
    };
}

/// What:
///     `seed_generation` writes generation one under `secret` with an optional exact measurement
///     and optional time locks.
/// Why:
///     the tests need an existing store that a retrying keystore can open or that a folder lock can open.
fn seed_generation(
    cache_dir: &Path,
    rows: &[PrivacyCacheListed],
    secret: [u8; 32],
    seed_measurement: bool,
    write_locks: bool,
) {
    let mut library = PrivacyCacheLibrary::open(
        cache_dir,
        crate::peakcache::cache_identity(),
        16 << 20,
        4 << 20,
    )
    .expect("the seeded cache generation opens");
    let unlocked = library
        .unlock(rows, KeystoreAnswer::Opened(secret), &mut |_| return None)
        .expect("the seeded cache unlocks with its secret");
    assert_eq!(
        unlocked.opened,
        PrivacyCacheOpened::Keystore,
        "the seeded generation opened from its secret"
    );
    if seed_measurement {
        let clusters = library.clusters(rows);
        library.put_measurement(
            rows,
            &clusters,
            0,
            0x4242_u128,
            Decision {
                gain: 0.5,
                kind: DecisionKind::FullScanExact,
                measured_peak: 0.8,
                duration_secs: 120.0,
            },
            0,
        );
    }
    if write_locks {
        let fresh = vec![true; rows.len()];
        let contents = vec![None; rows.len()];
        library
            .relock(rows, &fresh, &contents)
            .expect("the seeded album time locks are written");
    }
    library.save().expect("the seeded generation is saved");
}

/// What:
///     `generation_count` counts the `gen-` folders under one cache root.
/// Why:
///     the tests prove whether the unreachable keystore kept the old generation or started a new one.
fn generation_count(cache_dir: &Path) -> usize {
    let mut count: usize = 0;
    let Ok(entries) = std::fs::read_dir(cache_dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with("gen-") {
            count += 1;
        }
    }
    return count;
}

/// What:
///     `single_page_chunk` builds the page catalog chunk holding `rows`.
/// Why:
///     finishing a listing reads its fallback view from the page catalog.
fn single_page_chunk(
    rows: Vec<(PathBuf, PrivacyCacheListed)>
) -> Vec<crate::peakcache::pages::PageListingChunk> {
    let mut page_rows: Vec<crate::peakcache::pages::PageListingRow> =
        Vec::with_capacity(rows.len());
    for (path, listed) in rows {
        page_rows.push(crate::peakcache::pages::PageListingRow {
            path,
            listed,
        });
    }
    return vec![crate::peakcache::pages::PageListingChunk {
        identity: "folder:Album".to_string(),
        rows: page_rows,
    }];
}

/// What:
///     `opening_source` returns `Unreachable` on the first quiet call and `secret` on every later call.
/// Why:
///     the first test models a keystore that is unreachable at launch and opens during the retry window.
fn opening_source(
    secret: [u8; 32],
    calls: Arc<AtomicUsize>,
) -> KeystoreSource {
    let source: KeystoreSource = KeystoreSource::scripted(move || {
        let call = calls.fetch_add(1, Ordering::SeqCst);
        if call == 0 {
            return KeystoreAnswer::Unreachable;
        }
        return KeystoreAnswer::Opened(secret);
    });
    return source;
}

/// The secret generation one is seeded with.
const SEED_SECRET: [u8; 32] = [0x33_u8; 32];

#[test]
fn an_unreachable_keystore_that_opens_within_the_window_opens_the_store_without_a_new_generation() {
    let root = fixture_root("opens-within-window");
    let cache_dir = root.join("cache");
    let album = root.join("Album");
    std::fs::create_dir_all(&album).expect("the album folder is created");
    let track = album.join("one.flac");
    std::fs::write(&track, b"fixture-audio").expect("the fixture track is written");
    let listed = listed_row("Album", &track);
    let rows = vec![listed.clone()];
    seed_generation(&cache_dir, &rows, SEED_SECRET, true, false);

    let calls = Arc::new(AtomicUsize::new(0));
    let source = opening_source(SEED_SECRET, Arc::clone(&calls));
    let clock = RetryClock::manual();
    let (events_tx, events_rx) = mpsc::channel();
    let events = crate::peakcache_events::keystore_notice_sink_from(move |event| {
        let _ = events_tx.send(event);
    });
    let cache = CacheHandle::open_at_with_keystore_source(cache_dir.clone(), source, clock, events);
    cache.begin_listing();
    cache.add_page_listing(single_page_chunk(vec![(track.clone(), listed)]));
    cache.finish_listing();
    assert_eq!(
        generation_count(&cache_dir),
        1,
        "the unreachable answer starts no new generation before the retries end"
    );
    cache.advance_keystore_retry_clock(KEYSTORE_RETRY_SPACING);
    cache.wait_unlock_settled();
    assert_eq!(
        generation_count(&cache_dir),
        1,
        "the retry answer opened the old store without starting a new generation"
    );
    assert!(
        cache.seal_selected(Path::new("Album/one.flac")).is_some(),
        "the store opened from the retry answer"
    );
    let lookup = cache.lookup_page_with_fit(std::slice::from_ref(&track));
    assert!(
        lookup.decisions.first().is_some_and(Option::is_some),
        "the opened store returns its seeded measurement"
    );
    assert!(
        calls.load(Ordering::SeqCst) >= 2,
        "the retry asked the quiet keystore again"
    );
    let reported: Vec<_> = events_rx.try_iter().collect();
    assert!(
        reported.contains(&truepeak_core::KeystoreNoticeEvent::KeystoreAnswered(
            KeystoreAnswer::Unreachable
        )),
        "the first unreachable answer reached the notice decision through the shared helper"
    );
    assert!(
        reported.contains(&truepeak_core::KeystoreNoticeEvent::KeystoreAnswered(
            KeystoreAnswer::Opened(SEED_SECRET)
        )),
        "the retry answer reached the notice decision through the shared helper"
    );
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_unreachable_keystore_for_the_whole_window_starts_a_new_generation_after_it_and_not_before() {
    let root = fixture_root("unreachable-whole-window");
    let cache_dir = root.join("cache");
    let album = root.join("Album");
    std::fs::create_dir_all(&album).expect("the album folder is created");
    let track = album.join("one.flac");
    std::fs::write(&track, b"fixture-audio").expect("the fixture track is written");
    let listed = listed_row("Album", &track);
    let rows = vec![listed.clone()];
    seed_generation(&cache_dir, &rows, SEED_SECRET, false, false);

    let calls = Arc::new(AtomicUsize::new(0));
    let source_calls = Arc::clone(&calls);
    let source: KeystoreSource = KeystoreSource::scripted(move || {
        let _ = source_calls.fetch_add(1, Ordering::SeqCst);
        return KeystoreAnswer::Unreachable;
    });
    let clock = RetryClock::manual();
    let cache = CacheHandle::open_at_with_keystore_source(
        cache_dir.clone(),
        source,
        clock,
        crate::peakcache_events::noop_keystore_notice_sink(),
    );
    cache.begin_listing();
    cache.add_page_listing(single_page_chunk(vec![(track, listed)]));
    cache.finish_listing();
    assert_eq!(
        generation_count(&cache_dir),
        1,
        "no new generation starts as soon as the keystore is unreachable"
    );
    cache.advance_keystore_retry_clock(KEYSTORE_RETRY_SPACING);
    assert_eq!(
        generation_count(&cache_dir),
        1,
        "no new generation starts during the retry window"
    );
    let before_end = KEYSTORE_RETRY_WINDOW - Duration::from_millis(1);
    cache.advance_keystore_retry_clock(before_end);
    assert_eq!(
        generation_count(&cache_dir),
        1,
        "no new generation starts before the retry window ends"
    );
    cache.advance_keystore_retry_clock(KEYSTORE_RETRY_WINDOW);
    cache.wait_unlock_settled();
    assert_eq!(
        generation_count(&cache_dir),
        2,
        "the new generation starts once the retry window ends unreachable"
    );
    assert!(
        calls.load(Ordering::SeqCst) >= 2,
        "the retry asked the quiet keystore again during the window"
    );
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

/// The secret the album's time lock recovers.
const LOCK_SECRET: [u8; 32] = [0x11_u8; 32];
/// Tracks in the lock album folder,
/// at least the minimum a folder time lock needs.
const LOCK_TRACKS: usize = 9;

#[test]
fn a_lock_that_opens_meanwhile_ends_the_retries() {
    let root = fixture_root("lock-ends-retries");
    let cache_dir = root.join("cache");
    let album = root.join("Album");
    std::fs::create_dir_all(&album).expect("the lock album folder is created");
    let mut rows: Vec<PrivacyCacheListed> = Vec::with_capacity(LOCK_TRACKS);
    let mut page_rows: Vec<(PathBuf, PrivacyCacheListed)> = Vec::with_capacity(LOCK_TRACKS);
    for number in 0..LOCK_TRACKS {
        let track = album.join(format!("track_{number:02}.flac"));
        std::fs::write(&track, format!("fixture-audio-{number}"))
            .expect("the lock track is written");
        let listed = listed_row("Album", &track);
        rows.push(listed.clone());
        page_rows.push((track, listed));
    }
    seed_generation(&cache_dir, &rows, LOCK_SECRET, false, true);

    let calls = Arc::new(AtomicUsize::new(0));
    let (call_tx, call_rx) = mpsc::channel();
    let source_calls = Arc::clone(&calls);
    let source: KeystoreSource = KeystoreSource::scripted(move || {
        let call = source_calls.fetch_add(1, Ordering::SeqCst);
        let _ = call_tx.send(call);
        return KeystoreAnswer::Unreachable;
    });
    let clock = RetryClock::manual();
    let cache = CacheHandle::open_at_with_keystore_source(
        cache_dir.clone(),
        source,
        clock,
        crate::peakcache_events::noop_keystore_notice_sink(),
    );
    cache.begin_listing();
    cache.add_page_listing(single_page_chunk(page_rows));
    cache.finish_listing();
    assert_eq!(
        generation_count(&cache_dir),
        1,
        "no new generation while retrying"
    );
    call_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the first quiet keystore call ran");
    cache.advance_keystore_retry_clock(KEYSTORE_RETRY_SPACING);
    call_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("a retry call ran before the lock opened");
    cache.try_folder_locks(vec!["Album".to_string()]);
    cache.advance_keystore_retry_clock(KEYSTORE_RETRY_SPACING + Duration::from_millis(1));
    assert!(
        cache
            .seal_selected(Path::new("Album/track_00.flac"))
            .is_some(),
        "the album time lock opened the store"
    );
    let calls_after_lock = calls.load(Ordering::SeqCst);
    cache.advance_keystore_retry_clock(KEYSTORE_RETRY_WINDOW);
    cache.wait_unlock_settled();
    assert_eq!(
        calls.load(Ordering::SeqCst),
        calls_after_lock,
        "the lock ended the retries, so no further quiet keystore call ran"
    );
    assert_eq!(
        generation_count(&cache_dir),
        1,
        "the lock opened the old store without starting a new generation"
    );
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_page_lookup_during_the_retries_answers_without_measures_and_without_waiting() {
    let root = fixture_root("lookup-during-retries");
    let cache_dir = root.join("cache");
    let album = root.join("Album");
    std::fs::create_dir_all(&album).expect("the album folder is created");
    let track = album.join("one.flac");
    std::fs::write(&track, b"fixture-audio").expect("the fixture track is written");
    let listed = listed_row("Album", &track);
    let rows = vec![listed.clone()];
    seed_generation(&cache_dir, &rows, SEED_SECRET, true, false);

    let calls = Arc::new(AtomicUsize::new(0));
    let (started_tx, started_rx) = mpsc::channel();
    let barrier = Arc::new(Barrier::new(2));
    let source_calls = Arc::clone(&calls);
    let worker_barrier = Arc::clone(&barrier);
    let source: KeystoreSource = KeystoreSource::scripted(move || {
        let call = source_calls.fetch_add(1, Ordering::SeqCst);
        if call == 0 {
            return KeystoreAnswer::Unreachable;
        }
        if call == 1 {
            let _ = started_tx.send(());
            let _ = worker_barrier.wait();
        }
        return KeystoreAnswer::Unreachable;
    });
    let clock = RetryClock::manual();
    let cache = CacheHandle::open_at_with_keystore_source(
        cache_dir.clone(),
        source,
        clock,
        crate::peakcache_events::noop_keystore_notice_sink(),
    );
    cache.begin_listing();
    cache.add_page_listing(single_page_chunk(vec![(track.clone(), listed)]));
    cache.finish_listing();
    assert_eq!(
        generation_count(&cache_dir),
        1,
        "no new generation while retrying"
    );
    cache.advance_keystore_retry_clock(KEYSTORE_RETRY_SPACING);
    started_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the retry call reached the blocking quiet keystore source");

    let lookup_cache = cache.clone();
    let lookup_path = track.clone();
    let (lookup_tx, lookup_rx) = mpsc::channel();
    let lookup_thread = std::thread::spawn(move || {
        let lookup = lookup_cache.lookup_page_with_fit(std::slice::from_ref(&lookup_path));
        let _ = lookup_tx.send(lookup);
    });
    let lookup = lookup_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("a page lookup returns while the retry's keystore call is blocked");
    assert_eq!(
        lookup.decisions.len(),
        1,
        "the lookup answers one slot per row"
    );
    assert!(
        lookup.decisions.iter().all(Option::is_none),
        "the store is not open during retries, so the lookup answers no measure"
    );
    assert!(
        !lookup.whole_page,
        "the locked store claims no whole page fit"
    );
    lookup_thread.join().expect("the lookup thread finished");
    barrier.wait();
    cache.advance_keystore_retry_clock(KEYSTORE_RETRY_WINDOW);
    cache.wait_unlock_settled();
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}
