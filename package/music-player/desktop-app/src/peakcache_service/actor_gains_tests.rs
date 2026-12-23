//! Unit tests for the actor's gain-table fill order and its full-table stop.
//!
//! What:
//! These tests build an `ActorState` with a small gain table,
//! seed a real encrypted cache with measured tracks,
//! and drive the fill with the startable order the player sends.
//! Why:
//! The design fixes the fill order (saved track, folder, open page, search results, then the library)
//! and stops reading the rest of the library once the table is full.

// What:     `use super::*;`. Import the parent service module's items.
// Why:      Tests construct the actor state and call its fill methods directly.
use super::*;
// What:     `use super::actor::ActorState;`. Import the actor state under test.
// Why:      The tests call its fill methods directly.
use super::actor::ActorState;
// What:     `use super::actor_gains::key_of_path;`. Import the table key derivation.
// Why:      The tests read table entries through the same key the writer uses.
use super::actor_gains::key_of_path;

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

// What:     `struct Fixture { actor, paths, rows }`. One seeded actor with measured tracks.
// Why:      Each test needs the same setup with a chosen table capacity and startable order.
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
    let modified = meta.modified().expect("the track should have a modification time");
    let mtime_ns = crate::peakcache::system_time_ns(modified);
    let btime_ns = meta.created().ok().map(crate::peakcache::system_time_ns);
    let name = path.file_name().expect("the track should have a name").to_string_lossy().into_owned();
    return truepeak_core::PrivacyCacheListed {
        folder: vec!["Album".to_string()],
        name,
        size: meta.len(),
        mtime_ns,
        btime_ns,
    };
}

// What:     `fn fixture(tag: &str, capacity: usize) -> Fixture`. Build the seeded actor.
// Why:      The fill tests vary the table's entry bound while sharing one setup.
fn fixture(
    tag: &str,
    capacity: usize,
) -> Fixture {
    // What:     Create five track files and their listing rows.
    // Why:      One track fills each startable group and one stays in the rest of the library.
    let dir = temp_dir(tag);
    let cache_dir = dir.join("peak-cache");
    let mut paths: Vec<PathBuf> = Vec::with_capacity(5);
    for index in 0..5 {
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
        .unlock(&rows, KeystoreAnswer::Opened(SEED_SECRET), &mut |_| return None)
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
    );
    actor.unlocked = true;
    // What:     Put the listing rows in the actor's page catalog.
    // Why:      Page lookups group rows through the catalog's full-listing clusters.
    let chunks = vec![crate::peakcache::pages::PageListingChunk {
        identity: "folder:Album".to_string(),
        rows: paths
            .iter()
            .zip(rows.iter())
            .map(|(path, listed)| return crate::peakcache::pages::PageListingRow {
                path: path.clone(),
                listed: listed.clone(),
            })
            .collect(),
    }];
    actor.add_page_listing(chunks);
    return Fixture { actor, paths };
}

#[test]
fn the_fill_follows_the_startable_order_and_stops_at_the_full_table() {
    let mut fixture = fixture("order-full", 2);
    let saved = fixture.paths[0].clone();
    let folder = fixture.paths[1].clone();
    let page = fixture.paths[2].clone();
    let search = fixture.paths[3].clone();
    let rest = fixture.paths[4].clone();
    fixture.actor.set_startable_tracks(
        Some(saved.clone()),
        vec![folder.clone()],
        vec![page.clone()],
        vec![search.clone()],
    );
    assert_eq!(
        fixture.actor.gain_fill.priority_paths,
        vec![saved.clone(), folder.clone(), page.clone(), search.clone()],
        "the priority fill must be saved, folder, page, search"
    );
    fixture.actor.run_gain_fill_slice();
    let reader = fixture.actor.gains.reader();
    assert!(reader.gain(key_of_path(&saved)).is_some());
    assert!(reader.gain(key_of_path(&folder)).is_some());
    assert!(
        fixture.actor.gains.entry_count() <= fixture.actor.gains.entry_capacity(),
        "the table must respect its entry bound"
    );
    fixture.actor.gain_fill.preload_ran = true;
    fixture.actor.gain_fill.library_done = false;
    assert!(
        !fixture.actor.gain_fill_wants_work(),
        "a full table must stop the rest-of-library fill"
    );
    fixture.actor.run_gain_fill_slice();
    assert!(fixture.actor.gain_fill.library_done);
    assert!(
        reader.gain(key_of_path(&rest)).is_none(),
        "the rest of the library must not enter a full table"
    );
}

#[test]
fn startable_tracks_are_filled_before_the_rest_of_the_library() {
    let mut fixture = fixture("startable-first", 4);
    let saved = fixture.paths[0].clone();
    let folder = fixture.paths[1].clone();
    let page = fixture.paths[2].clone();
    let search = fixture.paths[3].clone();
    let rest = fixture.paths[4].clone();
    fixture.actor.set_startable_tracks(
        Some(saved.clone()),
        vec![folder.clone()],
        vec![page.clone()],
        vec![search.clone()],
    );
    fixture.actor.run_gain_fill_slice();
    let reader = fixture.actor.gains.reader();
    for path in [&saved, &folder, &page, &search] {
        assert!(
            reader.gain(key_of_path(path)).is_some(),
            "a startable track should have its entry before the rest of the library"
        );
    }
    fixture.actor.gain_fill.preload_ran = true;
    fixture.actor.gain_fill.library_done = false;
    fixture.actor.run_gain_fill_slice();
    assert!(
        reader.gain(key_of_path(&rest)).is_none(),
        "the rest of the library must not displace a full startable table"
    );
}
