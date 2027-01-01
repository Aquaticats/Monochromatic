//! Unit tests for the actor's gain-table fill order,
//! scroll scheduling,
//! bounded library walk,
//! and preload failure handling.
//!
//! What:
//! These tests build an `ActorState` with a small gain table,
//! seed a real encrypted cache with measured tracks,
//! and drive the fill and preload with compact startable messages.
//! Why:
//! The design fixes the fill order (saved track,
//! folder,
//! open page,
//! search results,
//! then the library),
//! keeps scrolls bounded to newly visible rows,
//! stops reading the rest of the library once the table is full,
//! and keeps held gains when a preload read fails.

// What:     `use std::path::{Path, PathBuf};`. Borrowed and owned filesystem paths.
// Why:      The helper stats a borrowed path while the fixture stores owned paths.
use std::path::{
    Path,
    PathBuf,
};

// What:     `use super::actor::ActorState;`. Import the actor state under test.
// Why:      The tests call its fill methods directly.
use super::actor::ActorState;

// What:     `use super::actor_gains::key_of_path;`. Import the table key derivation.
// Why:      The tests read table entries through the same key the writer uses.
use super::actor_gains::key_of_path;

// What:     `use super::actor_gains::GAIN_FILL_SLICE;`. Import the slice row limit.
// Why:      The bounded walk test asserts the exact named slice size.
use super::actor_gains::GAIN_FILL_SLICE;

// What:     `use std::sync::Arc;`. Shared ownership for the queues and test state.
// Why:      The actor state's wake sender needs a shared queue handle.
use std::sync::Arc;

// What:     `use std::time::{SystemTime, UNIX_EPOCH};`. Unique directory names.
// Why:      Tests must not share cache folders.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

// What:     `use truepeak_core::{Decision, DecisionKind, GainsOfTracksHeldInMemory, KeystoreAnswer, PrivacyCacheLibrary};`.
// Why:      Tests seed a real encrypted library and give the actor a small gain table.
use truepeak_core::{
    Decision,
    DecisionKind,
    GainsOfTracksHeldInMemory,
    KeystoreAnswer,
    PrivacyCacheLibrary,
};

// What:     `const SEED_SECRET: [u8; 32] = [0x5C; 32];`. The test cache's keystore secret.
// Why:      The seeded generation opens with this documented test value.
const SEED_SECRET: [u8; 32] = [0x5C; 32];

// What:     `const RESERVED_BYTES_PER_TRACK: usize = 13;`. Mirror of the table's measured byte charge.
// Why:      The test asks for an exact small entry capacity through the public byte-budget constructor.
const RESERVED_BYTES_PER_TRACK: usize = 13;

// What:     `const DEFAULT_FIXTURE_TRACKS: usize = 5;`. The original small fixture size.
// Why:      The ordering tests need four startable tracks and a fifth for the library walk.
const DEFAULT_FIXTURE_TRACKS: usize = 5;

// What:     `fn temp_dir(tag: &str) -> PathBuf`. Build a fresh disposable directory.
// Why:      Tests must keep cache files out of the user's configuration.
fn temp_dir(tag: &str) -> PathBuf {
    // What:     Build a unique path from process id and wall clock.
    // Why:      Parallel test runs must not share directories.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after epoch")
        .as_nanos();
    let dir = crate::test_scratch::scratch_root().join(format!(
        "mp-actor-gains-{}-{}-{}",
        std::process::id(),
        tag,
        nanos
    ));
    std::fs::create_dir_all(&dir).expect("the test directory should be created");
    return dir;
}

// What:     `struct Fixture { actor, paths }`. One seeded actor with measured tracks.
// Why:      Each test needs the same setup with a chosen table capacity and track count.
struct Fixture {
    actor: ActorState,
    paths: Vec<PathBuf>,
}

// What:     `fn listed_row(path: &Path) -> truepeak_core::PrivacyCacheListed`. Stat one test file.
// Why:      The cache derives keys from the real listing fields.
fn listed_row(path: &Path) -> truepeak_core::PrivacyCacheListed {
    // What:     Read path metadata and convert times.
    // Why:      The seeded listing must match the later catalog listing.
    let meta = std::fs::metadata(path).expect("the track should be statable");
    let modified = meta
        .modified()
        .expect("the track should have a modification time");
    let mtime_ns = crate::peakcache::system_time_ns(modified);
    let btime_ns = meta.created().ok().map(crate::peakcache::system_time_ns);
    let name = path
        .file_name()
        .expect("the track should have a name")
        .to_string_lossy()
        .into_owned();
    return truepeak_core::PrivacyCacheListed {
        folder: vec!["Album".to_string()],
        name,
        size: meta.len(),
        mtime_ns,
        btime_ns,
    };
}

// What:     `fn fixture(tag: &str, capacity: usize) -> Fixture`. Build the default seeded actor.
// Why:      The small tests share one five-track setup.
fn fixture(
    tag: &str,
    capacity: usize,
) -> Fixture {
    return fixture_with_count(tag, capacity, DEFAULT_FIXTURE_TRACKS);
}

// What:     `fn fixture_with_count(tag, capacity, count) -> Fixture`. Build a seeded actor with `count` tracks.
// Why:      The bounded walk test needs more tracks than one slice visits.
fn fixture_with_count(
    tag: &str,
    capacity: usize,
    count: usize,
) -> Fixture {
    // What:     Create the track files and their listing rows.
    // Why:      The actor looks up real files to seed their gains.
    let dir = temp_dir(tag);
    let cache_dir = dir.join("peak-cache");
    let mut paths: Vec<PathBuf> = Vec::with_capacity(count);
    for index in 0..count {
        let path = dir.join(format!("track{index}.flac"));
        std::fs::write(&path, format!("payload-{index}")).expect("the track should be written");
        paths.push(path);
    }
    // What:     Build the catalog rows and page chunk in walk order.
    // Why:      The actor's page clusters and the seeded record clusters must match.
    let mut rows: Vec<truepeak_core::PrivacyCacheListed> = Vec::with_capacity(paths.len());
    for path in &paths {
        rows.push(listed_row(path));
    }
    // What:     Open the encrypted library and unlock it with the test secret.
    // Why:      The seeded measurements must be written into an open generation.
    let mut library = PrivacyCacheLibrary::open(
        &cache_dir,
        crate::peakcache::cache_identity(),
        16 << 20,
        4 << 20,
    )
    .expect("the seeded cache opens");
    let opened = library
        .unlock(&rows, KeystoreAnswer::Opened(SEED_SECRET), &mut |_| {
            return None;
        })
        .expect("the seeded cache unlocks");
    assert_eq!(opened.opened, truepeak_core::PrivacyCacheOpened::Keystore);
    // What:     Seed one exact measurement per track under the page's clusters.
    // Why:      The fill looks these records up later and records their gains.
    let clusters = library.clusters(&rows);
    for (index, _path) in paths.iter().enumerate() {
        let gain = 0.1_f32 + (index as f32) * 0.1;
        library.put_measurement(
            &rows,
            &clusters,
            index,
            u128::from(index as u64 + 1),
            Decision {
                gain,
                kind: DecisionKind::FullScanExact,
                measured_peak: 0.5,
                duration_secs: 1.0,
            },
            0,
        );
    }
    library.save().expect("the seeded cache saves");
    // What:     Build the actor with an empty small gain table and an open library.
    // Why:      The test drives the fill directly without an actor thread.
    let shared = Arc::new(super::SharedQueues::new());
    let wake = super::WakeSender::from_shared(&shared);
    let budgets = capacity * RESERVED_BYTES_PER_TRACK;
    let mut actor = ActorState::new(
        Some(library),
        super::keystore_retry::constant_keystore_source(KeystoreAnswer::Opened(SEED_SECRET)),
        true,
        super::keystore_retry::RetryClock::production(),
        crate::peakcache_events::noop_keystore_notice_sink(),
        wake,
        GainsOfTracksHeldInMemory::new(budgets),
        16 << 20,
    );
    actor.unlocked = true;
    // What:     Put the listing rows in the actor's page catalog.
    // Why:      Page lookups group rows through the catalog's full-listing clusters.
    let chunks = vec![crate::peakcache::pages::PageListingChunk {
        identity: "folder:Album".to_string(),
        rows: paths
            .iter()
            .zip(rows.iter())
            .map(|(path, listed)| {
                return crate::peakcache::pages::PageListingRow {
                    path: path.clone(),
                    listed: listed.clone(),
                };
            })
            .collect(),
    }];
    actor.add_page_listing(chunks);
    return Fixture {
        actor,
        paths,
    };
}

/// A write while the drive is leaving keeps every gain and stores nothing.
/// What:
/// `a_write_while_the_drive_is_leaving_keeps_the_gain_and_stores_nothing` parks a batch during a leaving drive.
/// Why:
/// a refused look is not a vanished file;
/// those few levels are measured again at the next start.
#[test]
fn a_write_while_the_drive_is_leaving_keeps_the_gain_and_stores_nothing() {
    let mut fixture = fixture("leaving-write", DEFAULT_FIXTURE_TRACKS);
    let path = fixture.paths[0].clone();
    let key = key_of_path(&path);
    fixture.actor.record_measured_gain(&path, 0.5);
    fixture
        .actor
        .refreshed_listings
        .insert(path.clone(), listed_row(&path));
    let decision = Decision {
        gain: 0.9,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.5,
        duration_secs: 1.0,
    };
    crate::sweep_gate::SweepGate::shared().set_drive_leaving(true);
    fixture.actor.put_batch(vec![super::queues::Upsert {
        path: path.clone(),
        decision,
    }]);
    crate::sweep_gate::SweepGate::shared().set_drive_leaving(false);
    assert_eq!(
        fixture.actor.gains.reader().gain(key),
        Some(0.5),
        "a write while the drive is leaving kept the old gain"
    );
    assert!(
        !fixture.actor.dirty.contains_key(&path),
        "a write while the drive is leaving stored nothing"
    );
    assert!(
        fixture.actor.refreshed_listings.contains_key(&path),
        "a write while the drive is leaving kept the fresh listing"
    );
    assert!(
        fixture.actor.relock_changed.is_empty(),
        "a write while the drive is leaving touched no lock"
    );
}

/// A called-off eject keeps the old gains and goes on storing new measurements.
/// What:
/// `a_called_off_eject_goes_on_storing_its_measured_levels` parks a batch,
/// clears the leaving flag,
/// then stores again.
/// Why:
/// an eject that is called off must lose no gain and must accept later measurements.
#[test]
fn a_called_off_eject_goes_on_storing_its_measured_levels() {
    let mut fixture = fixture("called-off-write", DEFAULT_FIXTURE_TRACKS);
    let path = fixture.paths[0].clone();
    let key = key_of_path(&path);
    fixture.actor.record_measured_gain(&path, 0.5);
    fixture
        .actor
        .refreshed_listings
        .insert(path.clone(), listed_row(&path));
    let parked = Decision {
        gain: 0.9,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.5,
        duration_secs: 1.0,
    };
    crate::sweep_gate::SweepGate::shared().set_drive_leaving(true);
    fixture.actor.put_batch(vec![super::queues::Upsert {
        path: path.clone(),
        decision: parked,
    }]);
    crate::sweep_gate::SweepGate::shared().set_drive_leaving(false);
    assert_eq!(
        fixture.actor.gains.reader().gain(key),
        Some(0.5),
        "the called-off eject lost the gain kept through it"
    );
    assert!(
        fixture.actor.refreshed_listings.contains_key(&path),
        "the called-off eject kept the fresh listing"
    );
    let next = Decision {
        gain: 0.7,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.5,
        duration_secs: 1.0,
    };
    fixture.actor.put_batch(vec![super::queues::Upsert {
        path: path.clone(),
        decision: next,
    }]);
    assert_eq!(
        fixture.actor.gains.reader().gain(key),
        Some(0.7),
        "storing went on after the eject was called off"
    );
    assert!(
        fixture.actor.dirty.contains_key(&path),
        "the measurement after the called-off eject was stored"
    );
}

/// The priority fill starts with the current track and page rows,
/// then stops the library walk at the full table.
/// What:
///     `the_fill_follows_the_startable_order_and_stops_at_the_full_table` fills the compact startable order.
/// Why:
///     A compact message must still put the saved track and open page first and stop the rest walk at the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // set current and page anchor, check priority order, fill, then check full-table library stop.
/// ```
#[test]
fn the_fill_follows_the_startable_order_and_stops_at_the_full_table() {
    let mut fixture = fixture("order-full", DEFAULT_FIXTURE_TRACKS);
    let current = fixture.paths[0].clone();
    let page_anchor = fixture.paths[0].clone();
    fixture.actor.set_startable_tracks(
        Some(current.clone()),
        Some(page_anchor),
        vec![fixture.paths[2].clone()],
    );
    assert_eq!(
        fixture.actor.gain_fill.priority_paths, fixture.paths,
        "the priority fill must start with the current track then the page rows in order"
    );
    fixture.actor.run_gain_fill_slice();
    let reader = fixture.actor.gains.reader();
    for path in &fixture.paths {
        assert!(
            reader.gain(key_of_path(path)).is_some(),
            "a startable track should have its entry after the priority slice"
        );
    }
    assert_eq!(fixture.actor.gains.entry_count(), fixture.paths.len());
    fixture.actor.gain_fill.preload_ran = true;
    fixture.actor.gain_fill.library_done = false;
    assert!(
        !fixture.actor.gain_fill_wants_work(),
        "a full table must stop the rest-of-library fill"
    );
    let before = fixture.actor.read_stats();
    fixture.actor.run_gain_fill_slice();
    let after = fixture.actor.read_stats();
    assert!(fixture.actor.gain_fill.library_done);
    assert_eq!(
        after.gain_fill_rows_visited - before.gain_fill_rows_visited,
        0,
        "a full table stops before visiting any library row"
    );
}

/// The current saved track is queued first even when it is not first in the catalog page.
/// What:
///     `startable_tracks_are_filled_before_the_rest_of_the_library` checks the compact order and full-table stop.
/// Why:
///     A saved track mid-page must not wait behind every earlier row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // choose last catalog row as current, verify priority starts there, fill and stop the library walk.
/// ```
#[test]
fn startable_tracks_are_filled_before_the_rest_of_the_library() {
    let mut fixture = fixture("startable-first", DEFAULT_FIXTURE_TRACKS);
    let current = fixture.paths[4].clone();
    let page_anchor = fixture.paths[0].clone();
    fixture.actor.set_startable_tracks(
        Some(current.clone()),
        Some(page_anchor),
        vec![fixture.paths[2].clone()],
    );
    assert_eq!(
        fixture.actor.gain_fill.priority_paths[0], current,
        "the saved track must be first in the priority fill"
    );
    fixture.actor.run_gain_fill_slice();
    let reader = fixture.actor.gains.reader();
    for path in &fixture.paths {
        assert!(
            reader.gain(key_of_path(path)).is_some(),
            "a startable track should have its entry before the rest of the library"
        );
    }
    fixture.actor.gain_fill.preload_ran = true;
    fixture.actor.gain_fill.library_done = false;
    fixture.actor.run_gain_fill_slice();
    assert!(
        fixture.actor.gain_fill.library_done,
        "the rest of the library stops when the table is full"
    );
    assert_eq!(
        fixture.actor.gains.entry_count(),
        fixture.paths.len(),
        "the startable entries stay when the walk stops"
    );
}

/// A scroll over the same cached page adds only a newly visible row and never re-looks up the page.
/// What:
///     `a_scroll_adds_only_newly_visible_rows_and_never_relooks_the_page` sends two compact messages.
/// Why:
///     Rebuilding and looking up the whole page on every scroll made actor work grow with page size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // First message fills the page; second message with one new visible path queues and looks up only that path.
/// ```
#[test]
fn a_scroll_adds_only_newly_visible_rows_and_never_relooks_the_page() {
    let mut fixture = fixture("scroll-adds", DEFAULT_FIXTURE_TRACKS);
    let current = fixture.paths[0].clone();
    let page_anchor = fixture.paths[0].clone();
    fixture.actor.set_startable_tracks(
        Some(current),
        Some(page_anchor.clone()),
        vec![fixture.paths[2].clone()],
    );
    assert!(
        !fixture.actor.gain_fill.preload_pending,
        "a startable message must not request a preload"
    );
    let before_first = fixture.actor.read_stats();
    fixture.actor.run_gain_fill_slice();
    let after_first = fixture.actor.read_stats();
    assert_eq!(
        after_first.gain_fill_paths_looked_up - before_first.gain_fill_paths_looked_up,
        fixture.paths.len() as u64,
        "the first message looks up the page rows once"
    );
    let new_path = fixture.paths[0]
        .parent()
        .expect("the fixture has a parent folder")
        .join("new-visible.flac");
    std::fs::write(&new_path, b"new-visible").expect("the new visible file is written");
    let before_scroll = fixture.actor.read_stats();
    fixture.actor.set_startable_tracks(
        Some(fixture.paths[1].clone()),
        Some(page_anchor),
        vec![fixture.paths[3].clone(), new_path.clone()],
    );
    assert_eq!(
        fixture.actor.gain_fill.priority_paths,
        vec![new_path.clone()],
        "the scroll adds only the newly visible row"
    );
    assert!(
        !fixture.actor.gain_fill.preload_pending,
        "a scroll must not request another preload"
    );
    fixture.actor.run_gain_fill_slice();
    let after_scroll = fixture.actor.read_stats();
    assert_eq!(
        after_scroll.gain_fill_paths_looked_up - before_scroll.gain_fill_paths_looked_up,
        1,
        "the cached page rows are not looked up again"
    );
}

/// Preload runs after the first screen and after a save,
/// not after every startable message.
/// What:
///     `preload_runs_after_the_first_screen_and_a_save_not_every_message` checks the pending flag and a real flush.
/// Why:
///     Requesting preload on each scroll made the actor preload repeatedly after every message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // startable message leaves pending false; first screen sets true; done; scroll false; dirty flush sets true.
/// ```
#[test]
fn preload_runs_after_the_first_screen_and_a_save_not_every_message() {
    let mut fixture = fixture("preload-timing", DEFAULT_FIXTURE_TRACKS);
    let page_anchor = fixture.paths[0].clone();
    fixture.actor.set_startable_tracks(
        Some(fixture.paths[0].clone()),
        Some(page_anchor.clone()),
        vec![fixture.paths[2].clone()],
    );
    fixture.actor.set_startable_tracks(
        Some(fixture.paths[1].clone()),
        Some(page_anchor.clone()),
        vec![fixture.paths[3].clone()],
    );
    assert!(
        !fixture.actor.gain_fill.preload_pending,
        "startable messages do not schedule a preload"
    );
    let _ = fixture
        .actor
        .lookup_page(std::slice::from_ref(&fixture.paths[0]), true);
    assert!(fixture.actor.gain_fill.first_screen_seen);
    assert!(
        fixture.actor.gain_fill.preload_pending,
        "the first screen schedules the preload"
    );
    fixture.actor.run_gain_fill_slice();
    let mut guard = 0;
    while fixture.actor.gain_fill.preload_pending {
        fixture.actor.run_gain_preload();
        guard += 1;
        assert!(guard < 100, "the preload should finish in a few slices");
    }
    assert!(fixture.actor.gain_fill.preload_ran);
    fixture.actor.set_startable_tracks(
        Some(fixture.paths[2].clone()),
        Some(page_anchor),
        vec![fixture.paths[4].clone()],
    );
    assert!(
        !fixture.actor.gain_fill.preload_pending,
        "a later scroll does not schedule another preload"
    );
    fixture.actor.put_batch(vec![super::queues::Upsert {
        path: fixture.paths[2].clone(),
        decision: Decision {
            gain: 0.33,
            kind: DecisionKind::FullScanExact,
            measured_peak: 0.5,
            duration_secs: 1.0,
        },
    }]);
    fixture.actor.flush();
    assert!(
        fixture.actor.gain_fill.preload_pending,
        "a save schedules the idle preload again"
    );
}

/// One library slice visits a bounded number of rows whether they are held or not.
/// What:
///     `one_library_slice_visits_bounded_rows_whether_held_or_not` seeds every row as held and runs two slices.
/// Why:
///     Counting only missing rows let a full table walk the whole library in one actor turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Seed 100 held rows; first slice visits 64 rows and stops; second visits the remaining 36 and ends.
/// ```
#[test]
fn one_library_slice_visits_bounded_rows_whether_held_or_not() {
    const BOUNDED_TRACKS: usize = 100;
    const BOUNDED_CAPACITY: usize = 200;
    let mut fixture = fixture_with_count("bounded", BOUNDED_CAPACITY, BOUNDED_TRACKS);
    for path in &fixture.paths {
        fixture.actor.record_measured_gain(path, 0.5);
    }
    assert_eq!(fixture.actor.gains.entry_count(), BOUNDED_TRACKS);
    fixture.actor.gain_fill.preload_ran = true;
    fixture.actor.gain_fill.library_page = 0;
    fixture.actor.gain_fill.library_row = 0;
    fixture.actor.gain_fill.library_done = false;
    let before = fixture.actor.read_stats();
    fixture.actor.run_gain_fill_slice();
    let after = fixture.actor.read_stats();
    assert_eq!(
        after.gain_fill_rows_visited - before.gain_fill_rows_visited,
        GAIN_FILL_SLICE as u64,
        "one slice visits exactly its bounded row count even when all rows are held"
    );
    assert_eq!(fixture.actor.gain_fill.library_row, GAIN_FILL_SLICE);
    assert!(!fixture.actor.gain_fill.library_done);
    fixture.actor.run_gain_fill_slice();
    let after_second = fixture.actor.read_stats();
    assert_eq!(
        after_second.gain_fill_rows_visited - after.gain_fill_rows_visited,
        (BOUNDED_TRACKS - GAIN_FILL_SLICE) as u64,
        "the second slice visits only the remaining rows"
    );
    assert!(fixture.actor.gain_fill.library_done);
}

/// Preload success after a save keeps the walk cursor,
/// while a new listing or a locked cache rewinds it.
/// What:
///     `preload_keeps_the_walk_cursor_and_only_listing_change_or_lock_rewinds_it` checks both transitions.
/// Why:
///     Resetting the cursor on every preload made the walk rerun the library after each save.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Set page 1 row 2 done true; preload and save preload keep it; beginListing and clearGains rewind.
/// ```
#[test]
fn preload_keeps_the_walk_cursor_and_only_listing_change_or_lock_rewinds_it() {
    let mut fixture = fixture("walk-state", DEFAULT_FIXTURE_TRACKS);
    fixture.actor.gain_fill.preload_ran = true;
    fixture.actor.gain_fill.library_page = 1;
    fixture.actor.gain_fill.library_row = 2;
    fixture.actor.gain_fill.library_done = true;
    fixture.actor.run_gain_preload();
    assert_eq!(fixture.actor.gain_fill.library_page, 1);
    assert_eq!(fixture.actor.gain_fill.library_row, 2);
    assert!(fixture.actor.gain_fill.library_done);
    fixture.actor.gain_fill.startable_received = true;
    fixture.actor.request_gain_preload_after_save();
    assert!(fixture.actor.gain_fill.preload_pending);
    fixture.actor.run_gain_preload();
    assert_eq!(
        fixture.actor.gain_fill.library_page, 1,
        "a preload after a save must not rewind the walk"
    );
    assert_eq!(fixture.actor.gain_fill.library_row, 2);
    assert!(fixture.actor.gain_fill.library_done);
    fixture.actor.begin_listing();
    assert_eq!(fixture.actor.gain_fill.library_page, 0);
    assert_eq!(fixture.actor.gain_fill.library_row, 0);
    assert!(!fixture.actor.gain_fill.library_done);
    fixture.actor.gain_fill.library_page = 1;
    fixture.actor.gain_fill.library_row = 3;
    fixture.actor.gain_fill.library_done = true;
    fixture.actor.clear_gains();
    assert_eq!(fixture.actor.gain_fill.library_page, 0);
    assert_eq!(fixture.actor.gain_fill.library_row, 0);
    assert!(!fixture.actor.gain_fill.library_done);
}

/// A failed preload read keeps the held gains and retries only at the next save.
/// What:
///     `a_failed_preload_keeps_held_gains_and_retries_at_the_next_save` injects one read error.
/// Why:
///     Treating a read error like a locked cache cleared the table and re-requested preload in a loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Seed held gains; fail next preload; check entries stay and pending clears; request after save retries.
/// ```
#[test]
fn a_failed_preload_keeps_held_gains_and_retries_at_the_next_save() {
    let mut fixture = fixture("preload-error", DEFAULT_FIXTURE_TRACKS);
    for path in &fixture.paths {
        fixture.actor.record_measured_gain(path, 0.4);
    }
    let held = fixture.actor.gains.entry_count();
    assert_eq!(held, fixture.paths.len());
    fixture.actor.gain_fill.startable_received = true;
    fixture.actor.gain_fill.first_screen_seen = true;
    fixture.actor.gain_fill.preload_pending = true;
    fixture.actor.gain_fill.preload_ran = false;
    fixture.actor.gain_fill.library_page = 1;
    fixture.actor.gain_fill.library_row = 2;
    fixture.actor.gain_fill.library_done = false;
    fixture.actor.fail_next_preload_for_test();
    fixture.actor.run_gain_preload();
    assert_eq!(
        fixture.actor.gains.entry_count(),
        held,
        "a failed preload keeps the held gains"
    );
    assert!(
        !fixture.actor.gain_fill.preload_pending,
        "a failed preload does not retry in a loop"
    );
    assert!(!fixture.actor.gain_fill.preload_ran);
    assert!(
        !fixture.actor.preload_wants_work(),
        "the failed preload waits for the next save"
    );
    assert_eq!(fixture.actor.gain_fill.library_page, 1);
    assert_eq!(fixture.actor.gain_fill.library_row, 2);
    assert!(!fixture.actor.gain_fill.library_done);
    fixture.actor.request_gain_preload_after_save();
    assert!(
        fixture.actor.gain_fill.preload_pending,
        "the next save requests the preload retry"
    );
    let mut guard = 0;
    while fixture.actor.gain_fill.preload_pending {
        fixture.actor.run_gain_preload();
        guard += 1;
        assert!(
            guard < 100,
            "the retried preload should finish in a few slices"
        );
    }
    assert_eq!(fixture.actor.gains.entry_count(), held);
    assert!(fixture.actor.gain_fill.preload_ran);
}

/// What:
///     `a_scroll_on_the_open_page_rebuilds_no_startable_keys` sends two scrolls that keep the listing,
///     the current track and the open page.
/// Why:
///     Rebuilding and sorting every page key on each scroll cost the actor a page-sized sort for a preference
///     that was already right.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // first message builds once; a second message with another visible row of the same page builds nothing.
/// ```
#[test]
fn a_scroll_on_the_open_page_rebuilds_no_startable_keys() {
    let mut fixture = fixture("scroll-no-rebuild", DEFAULT_FIXTURE_TRACKS);
    let current = fixture.paths[0].clone();
    let page_anchor = fixture.paths[0].clone();
    fixture.actor.set_startable_tracks(
        Some(current.clone()),
        Some(page_anchor.clone()),
        vec![fixture.paths[1].clone()],
    );
    let before_second = fixture.actor.read_stats();
    // What:     A scroll that shows other rows of the same open page and changes nothing else.
    // Why:      Every visible row lies on the open page the first message already scheduled in full.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // actor.setStartableTracks(current, pageAnchor, [paths[2], paths[3]]);
    // ```
    fixture.actor.set_startable_tracks(
        Some(current),
        Some(page_anchor),
        vec![fixture.paths[2].clone(), fixture.paths[3].clone()],
    );
    let after_second = fixture.actor.read_stats();
    assert_eq!(
        after_second.startable_keys_built, before_second.startable_keys_built,
        "a scroll over the already open page must not rebuild the startable keys"
    );
    // What:     A message that changes the current track still rebuilds the preference.
    // Why:      The table keeps startable entries in the new order and the current track changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // actor.setStartableTracks(paths[1], pageAnchor, [paths[2]]);
    // ```
    fixture.actor.set_startable_tracks(
        Some(fixture.paths[1].clone()),
        Some(fixture.paths[0].clone()),
        vec![fixture.paths[2].clone()],
    );
    let after_change = fixture.actor.read_stats();
    assert_eq!(
        after_change.startable_keys_built,
        before_second.startable_keys_built + 1,
        "a changed current track must rebuild the startable keys once"
    );
}

/// What:
///     `add_solo_catalog_track` writes a track on a page of its own and seeds its measurement.
/// Why:
///     The helper needs a startable track whose page holds no library-only row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addSoloCatalogTrack(fixture: Fixture): string {
///   const solo = writeTrack(dir, "solo"); const row = listedRow(solo);
///   library.putMeasurement([row], library.clusters([row]), 0, id, decision, 0); library.save();
///   actor.addPageListing([{ identity: "folder:Solo", rows: [{ path: solo, listed: row }] }]);
///   return solo;
/// }
/// ```
fn add_solo_catalog_track(fixture: &mut Fixture) -> PathBuf {
    let solo = fixture.paths[0]
        .parent()
        .expect("the fixture has a parent folder")
        .join("solo.flac");
    std::fs::write(&solo, b"solo-payload").expect("the solo track is written");
    let solo_listed = listed_row(&solo);
    {
        let library = fixture
            .actor
            .library
            .as_mut()
            .expect("the fixture library is open");
        let clusters = library.clusters(std::slice::from_ref(&solo_listed));
        library.put_measurement(
            std::slice::from_ref(&solo_listed),
            &clusters,
            0,
            u128::from(fixture.paths.len() as u64 + 1),
            Decision {
                gain: 0.4,
                kind: DecisionKind::FullScanExact,
                measured_peak: 0.5,
                duration_secs: 1.0,
            },
            0,
        );
        library.save().expect("the solo measurement saves");
    }
    fixture
        .actor
        .add_page_listing(vec![crate::peakcache::pages::PageListingChunk {
            identity: "folder:Solo".to_string(),
            rows: vec![crate::peakcache::pages::PageListingRow {
                path: solo.clone(),
                listed: solo_listed,
            }],
        }]);
    return solo;
}

/// What:
///     `locked_lookup_fills_the_startable_track_first` runs one locked lookup,
///     unlocks the cache and checks the first fill slice looks up the startable track alone.
/// Why:
///     A locked lookup emptied the fill's startable queue,
///     so after the unlock the listing walk ran first instead of the track that can start next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockedLookupFillsStartableFirst(tag: string, seedEntry: boolean) {
///   const fixture = fixture(tag, 1);
///   const current = fixture.paths[4];
///   fixture.actor.setStartableTracks(current, null, []);
///   if (seedEntry) fixture.actor.recordMeasuredGain(current, 0.4);
///   fixture.actor.unlocked = false;
///   fixture.actor.lookupPage([fixture.paths[0]], false);
///   fixture.actor.unlocked = true;
///   fixture.actor.gainFill.preloadRan = true;
///   const before = fixture.actor.readStats();
///   fixture.actor.runGainFillSlice();
///   assert(reader.gain(keyOfPath(current)) is present);
///   assert(lookedUp delta === 1);
/// }
/// ```
fn locked_lookup_fills_the_startable_track_first(
    tag: &str,
    seed_entry: bool,
) {
    let mut fixture = fixture(tag, 1);
    let current = add_solo_catalog_track(&mut fixture);
    // What:     Name only the current track as startable so the listing rows are not startable.
    // Why:      The first slice then proves whether the startable track or the listing rows were filled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fixture.actor.setStartableTracks(solo, null, []);
    // ```
    fixture
        .actor
        .set_startable_tracks(Some(current.clone()), None, Vec::new());
    if seed_entry {
        fixture.actor.record_measured_gain(&current, 0.4);
    }
    fixture.actor.unlocked = false;
    // What:     Hold the listing active so the locked lookup starts no keystore ask worker.
    // Why:      The test drives the unlock through the answer path directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fixture.actor.listingActive = true;
    // ```
    fixture.actor.listing_active = true;
    let lookup = fixture
        .actor
        .lookup_page(std::slice::from_ref(&fixture.paths[0]), false);
    assert!(
        !lookup.available,
        "the lookup answers while the cache is locked"
    );
    fixture.actor.listing_active = false;
    // What:     Unlock through the keystore answer path production uses.
    // Why:      The unlock helper runs the same transition the app does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unlocked = actor.applyKeystoreAnswer(Opened(SEED_SECRET), null);
    // ```
    let unlocked = fixture
        .actor
        .apply_keystore_answer(KeystoreAnswer::Opened(SEED_SECRET), None);
    assert!(unlocked, "the keystore answer unlocks the cache");
    fixture.actor.gain_fill.preload_ran = true;
    let before = fixture.actor.read_stats();
    fixture.actor.run_gain_fill_slice();
    let after = fixture.actor.read_stats();
    let reader = fixture.actor.gains.reader();
    assert!(
        reader.gain(key_of_path(&current)).is_some(),
        "the first fill slice after the unlock fills the track that can start next"
    );
    assert_eq!(
        after.gain_fill_paths_looked_up - before.gain_fill_paths_looked_up,
        1,
        "the first slice after the unlock looks up only the startable track"
    );
}

/// A locked lookup with an empty table keeps the startable queue for the unlock.
/// What:
///     `a_locked_lookup_keeps_the_startable_queue_when_the_table_is_empty` starts with no table entry.
/// Why:
///     Even an empty table cleared the startable queue,
/// so the unlock walked in listing order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("locked lookup with an empty table", () => lockedLookupFillsStartableFirst("locked-lookup-empty", false));
/// ```
#[test]
fn a_locked_lookup_keeps_the_startable_queue_when_the_table_is_empty() {
    locked_lookup_fills_the_startable_track_first("locked-lookup-empty", false);
}

/// A locked lookup with a held gain keeps the startable queue for the unlock.
/// What:
///     `a_locked_lookup_keeps_the_startable_queue_when_the_table_had_gains` starts with the startable entry held.
/// Why:
///     Clearing a non-empty table also forgot the startable ordering and the cached page keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("locked lookup with a held gain", () => lockedLookupFillsStartableFirst("locked-lookup-held", true));
/// ```
#[test]
fn a_locked_lookup_keeps_the_startable_queue_when_the_table_had_gains() {
    locked_lookup_fills_the_startable_track_first("locked-lookup-held", true);
}

#[test]
fn the_gain_table_ranks_music_folder_levels_against_private_cache_decisions() {
    let mut fixture = fixture("rank-file-levels", 4);
    let path = fixture.paths[0].clone();
    let key = key_of_path(&path);
    let estimate = Decision {
        gain: 0.9,
        kind: DecisionKind::ProbeEstimate,
        measured_peak: 0.5,
        duration_secs: 1.0,
    };
    let whole = Decision {
        gain: 0.3,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.5,
        duration_secs: 1.0,
    };
    fixture
        .actor
        .record_music_folder_gain(&path, 0.5, DecisionKind::FullScanExact);
    fixture
        .actor
        .record_lookup_decisions(std::slice::from_ref(&path), &[Some(estimate)], true);
    assert_eq!(
        fixture.actor.gains.reader().gain(key),
        Some(0.5),
        "a whole measurement from the file went before the private cache's estimate"
    );
    fixture.actor.forget_gain(&path);
    fixture
        .actor
        .record_music_folder_gain(&path, 0.5, DecisionKind::ProbeEstimate);
    fixture
        .actor
        .record_lookup_decisions(std::slice::from_ref(&path), &[Some(whole)], true);
    assert_eq!(
        fixture.actor.gains.reader().gain(key),
        Some(0.3),
        "a whole measurement from the private cache went before the file's estimate"
    );
    fixture.actor.forget_gain(&path);
    fixture
        .actor
        .record_music_folder_gain(&path, 0.6, DecisionKind::FullScanExact);
    fixture
        .actor
        .record_lookup_decisions(std::slice::from_ref(&path), &[None], true);
    assert_eq!(
        fixture.actor.gains.reader().gain(key),
        Some(0.6),
        "a missing private-cache decision kept the level from the file"
    );
}
