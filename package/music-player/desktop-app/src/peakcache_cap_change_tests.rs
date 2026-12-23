//! Tests of the cache actor's memory-limit change (D144):
//! a higher limit schedules another idle preload,
//! a lower limit evicts at once and starts no preload,
//! the gain table takes its new share,
//! a locked cache stays empty and takes no preload,
//! and a chosen limit opens at start.

use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

use truepeak_core::{
    Decision,
    DecisionKind,
    GainsOfTracksHeldInMemory,
    KeystoreAnswer,
    PrivacyCacheLibrary,
};

use super::actor::ActorState;
use super::actor_gains::key_of_path;
use super::keystore_retry::{
    RetryClock,
    constant_keystore_source,
};

/// What:
/// `SEED_SECRET` is the secret the seeded cache opens with.
/// Why:
/// the test cache uses a known keystore answer instead of the machine's keyring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEED_SECRET = new Uint8Array(32).fill(0x5C);
/// ```
const SEED_SECRET: [u8; 32] = [0x5C; 32];

/// What:
/// `OPENING_CAP` is the cap the test's seeded library opens with.
/// Why:
/// it is large enough for the few tracks the tests write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENING_CAP = 16 << 20;
/// ```
const OPENING_CAP: usize = 16 << 20;

/// What:
/// `temp_dir` builds a fresh disposable directory for one test.
/// Why:
/// tests must keep cache files out of the user's configuration.
fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the system clock is after the epoch")
        .as_nanos();
    let dir = crate::test_scratch::scratch_root().join(format!(
        "mp-cap-change-{}-{}-{}",
        std::process::id(),
        tag,
        nanos
    ));
    std::fs::create_dir_all(&dir).expect("the test directory is created");
    return dir;
}

/// What:
/// `Fixture` is one seeded actor with measured tracks and an open library.
/// Why:
/// the cap-change tests need the same library and catalog setup.
struct Fixture {
    actor: ActorState,
    paths: Vec<PathBuf>,
}

/// What:
/// `listed_row` stats one test file as a cache listing row.
/// Why:
/// the seeded cache derives keys and clusters from the real metadata.
fn listed_row(path: &Path) -> truepeak_core::PrivacyCacheListed {
    let meta = std::fs::metadata(path).expect("the track is statable");
    let modified = meta.modified().expect("the track has a modification time");
    let mtime_ns = crate::peakcache::system_time_ns(modified);
    let btime_ns = meta.created().ok().map(crate::peakcache::system_time_ns);
    let name = path
        .file_name()
        .expect("the track has a name")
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

/// What:
/// `fixture` builds an actor with five seeded measured tracks and an opened library.
/// Why:
/// the tests seed gains,
/// enable preload state and then apply a cap change.
fn fixture(tag: &str) -> Fixture {
    // What:     Create five track files under a disposable directory.
    // Why:      The library records and the page catalog need real files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dir = tempDir(tag); const paths = [0..5].map((i) => writeTrack(dir, i));
    // ```
    let dir = temp_dir(tag);
    let cache_dir = dir.join("peak-cache");
    let mut paths: Vec<PathBuf> = Vec::with_capacity(5);
    for index in 0..5 {
        let path = dir.join(format!("track{index}.flac"));
        std::fs::write(&path, format!("payload-{index}")).expect("the track is written");
        paths.push(path);
    }
    // What:     Build the listing rows in catalog order.
    // Why:      The cache inserts measurement records keyed by their listing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = paths.map(listedRow);
    // ```
    let mut rows: Vec<truepeak_core::PrivacyCacheListed> = Vec::with_capacity(paths.len());
    for path in &paths {
        rows.push(listed_row(path));
    }
    // What:     Open and unlock the encrypted library with the test secret.
    // Why:      Seeded records must go into an unlocked working generation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const library = PrivacyCacheLibrary.open(cacheDir, identity, OPENING_CAP, OPENING_CAP / 4);
    // library.unlock(rows, KeystoreAnswer.Opened(SEED_SECRET), () => undefined);
    // ```
    let mut library = PrivacyCacheLibrary::open(
        &cache_dir,
        crate::peakcache::cache_identity(),
        OPENING_CAP,
        OPENING_CAP / 4,
    )
    .expect("the seeded cache opens");
    let opened = library
        .unlock(&rows, KeystoreAnswer::Opened(SEED_SECRET), &mut |_| return None)
        .expect("the seeded cache unlocks");
    assert_eq!(opened.opened, truepeak_core::PrivacyCacheOpened::Keystore);
    // What:     Seed one measurement per track under the page's clusters.
    // Why:      Preload and lookups then find real records for these tracks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clusters = library.clusters(rows);
    // paths.forEach((_, i) => library.putMeasurement(rows, clusters, i, i + 1, { gain: 0.5, kind: "FullScanExact" }, 0));
    // ```
    let clusters = library.clusters(&rows);
    for (index, _path) in paths.iter().enumerate() {
        library.put_measurement(
            &rows,
            &clusters,
            index,
            u128::from(index as u64 + 1),
            Decision {
                gain: 0.5,
                kind: DecisionKind::FullScanExact,
                measured_peak: 0.5,
                duration_secs: 1.0,
            },
            0,
        );
    }
    library.save().expect("the seeded cache saves");
    // What:     Build the actor over that library and a gain table sized for the opening cap.
    // Why:      The cap-change tests drive the actor directly without its thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actor = new ActorState(library, ..., GainsOfTracksHeldInMemory.new(split(OPENING_CAP).gainTable));
    // ```
    let shared = Arc::new(super::SharedQueues::new());
    let wake = super::WakeSender::from_shared(&shared);
    let gain_table_budget: usize = truepeak_core::cache_budget::split(OPENING_CAP).gain_table;
    let mut actor = ActorState::new(
        Some(library),
        constant_keystore_source(KeystoreAnswer::Opened(SEED_SECRET)),
        true,
        RetryClock::production(),
        crate::peakcache_events::noop_keystore_notice_sink(),
        wake,
        GainsOfTracksHeldInMemory::new(gain_table_budget),
        OPENING_CAP,
    );
    actor.unlocked = true;
    // What:     Put the listing rows in the actor's page catalog.
    // Why:      Startable messages resolve the open page through this catalog.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // actor.addPageListing([{ identity: "folder:Album", rows: rows.map((listed, i) => ({ path: paths[i], listed })) }]);
    // ```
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

/// What:
/// `seed_table_and_preload_state` gives the actor held gains,
/// a finished preload and startable tracks.
/// Why:
/// the tests then watch what a cap change does to the table and the preload flag.
fn seed_table_and_preload_state(fixture: &mut Fixture) {
    for path in &fixture.paths {
        fixture.actor.record_measured_gain(path, 0.4);
    }
    fixture.actor.gain_fill.startable_received = true;
    fixture.actor.gain_fill.first_screen_seen = true;
    fixture.actor.gain_fill.preload_pending = false;
    fixture.actor.gain_fill.preload_ran = true;
    fixture.actor.gain_fill.library_done = true;
}

/// A higher cap makes the actor preload again at idle and keeps every held gain.
#[test]
fn a_higher_cap_schedules_a_preload_again_and_keeps_held_gains() {
    let mut fixture = fixture("higher");
    seed_table_and_preload_state(&mut fixture);
    let held = fixture.actor.gains.entry_count();
    let reader = fixture.actor.gains.reader();
    let higher: usize = OPENING_CAP * 2;
    fixture
        .actor
        .set_memory_cap(higher, higher / 4);
    assert_eq!(fixture.actor.memory_cap, higher);
    assert_eq!(
        fixture
            .actor
            .library
            .as_ref()
            .expect("the library stays open")
            .resident_cap(),
        higher,
        "the open library took the new cap"
    );
    assert!(
        fixture.actor.gain_fill.preload_pending,
        "a higher cap must schedule another idle preload"
    );
    assert!(
        !fixture.actor.gain_fill.library_done,
        "the library walk may fill the new room"
    );
    assert_eq!(fixture.actor.gains.entry_count(), held);
    assert_eq!(
        fixture.actor.gains.entry_capacity(),
        higher / 8 / 13,
        "the table took the gain-table share of the new cap"
    );
    assert_eq!(
        reader.entry_capacity(),
        higher / 8 / 13,
        "a reader held while the app plays sees the new capacity without a lock"
    );
    assert!(
        fixture.actor.preload_wants_work(),
        "the idle actor sees the preload as due"
    );
}

/// A lower cap evicts at once,
/// starts no preload and keeps every startable gain.
#[test]
fn a_lower_cap_evicts_at_once_and_starts_no_preload() {
    let mut fixture = fixture("lower");
    seed_table_and_preload_state(&mut fixture);
    assert_eq!(fixture.actor.gains.entry_count(), fixture.paths.len());
    let lower: usize = 1 << 20;
    // What:     Mark the open page, current track and every visible row as startable.
    // Why:      A lower cap must keep the entries that can start next and drop the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // actor.setStartableTracks(paths[0], paths[0], [paths[1]]);
    // ```
    fixture.actor.set_startable_tracks(
        Some(fixture.paths[0].clone()),
        Some(fixture.paths[0].clone()),
        vec![fixture.paths[1].clone()],
    );
    fixture
        .actor
        .set_memory_cap(lower, lower / 4);
    assert_eq!(fixture.actor.memory_cap, lower);
    assert_eq!(
        fixture
            .actor
            .library
            .as_ref()
            .expect("the library stays open")
            .resident_cap(),
        lower,
        "the open library took the lower cap and evicted its chunks"
    );
    assert!(
        !fixture.actor.gain_fill.preload_pending,
        "a lower cap must not start a preload that cannot fit"
    );
    assert_eq!(
        fixture.actor.gains.entry_capacity(),
        truepeak_core::cache_budget::split(lower).gain_table / 13,
        "the table took the gain-table share of the lower cap"
    );
    assert!(
        fixture.actor.gains.entry_count() <= fixture.actor.gains.entry_capacity(),
        "the table evicted down to the new bound at once"
    );
    let reader = fixture.actor.gains.reader();
    assert!(
        reader.gain(key_of_path(&fixture.paths[0])).is_some(),
        "the current track stays after a lowered cap"
    );
}

/// What:
/// `a_lower_cap_evicts_non_startable_entries_and_keeps_the_open_page` fills the table past one MB's share,
/// marks the open page startable and lowers the cap to one MB.
/// Why:
/// the table must evict at once,
/// keeping the tracks that can start next longest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fill 10095 entries, set startable keys, lower to 1 MB, check 10082 kept and the page's entries present.
/// ```
#[test]
fn a_lower_cap_evicts_non_startable_entries_and_keeps_the_open_page() {
    let mut fixture = fixture("evict");
    let lower: usize = 1 << 20;
    let capacity_after: usize = truepeak_core::cache_budget::split(lower).gain_table / 13;
    // What:     Mark the open page's five tracks as startable before the table fills.
    // Why:      At the bound the eviction scan keeps startable entries first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fixture.actor.setStartableTracks(paths[0], paths[0], []);
    // ```
    fixture.actor.set_startable_tracks(
        Some(fixture.paths[0].clone()),
        Some(fixture.paths[0].clone()),
        Vec::new(),
    );
    // What:     Seed the page's own five gains plus enough other tracks to exceed the lower cap's share.
    // Why:      Only a table over the new bound shows eviction at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const batch: [Uint8Array, number][] = paths.map((p) => [keyOfPath(p), 0.4]);
    // for (let i = 0; i < capacityAfter + 20; i++) batch.push([keyOf(i), 0.3]);
    // fixture.actor.gains.recordBatch(batch);
    // ```
    let mut batch: Vec<(truepeak_core::TrackGainKey, f32)> = Vec::new();
    for path in &fixture.paths {
        batch.push((key_of_path(path), 0.4));
    }
    for index in 0..(capacity_after + 20) {
        let key: truepeak_core::TrackGainKey = (index as u64).to_le_bytes();
        batch.push((key, 0.3));
    }
    fixture.actor.gains.record_batch(&batch);
    assert_eq!(fixture.actor.gains.entry_count(), capacity_after + 25);
    fixture
        .actor
        .set_memory_cap(lower, lower / 4);
    assert_eq!(
        fixture.actor.gains.entry_count(),
        capacity_after,
        "the table evicted down to the lower cap's bound at once"
    );
    let reader = fixture.actor.gains.reader();
    for path in &fixture.paths {
        assert!(
            reader.gain(key_of_path(path)).is_some(),
            "a startable open-page track stayed through the eviction"
        );
    }
}

/// A locked cache stays empty after a cap change and takes no preload.
#[test]
fn a_locked_cache_takes_a_new_cap_and_starts_no_preload() {
    let mut fixture = fixture("locked");
    seed_table_and_preload_state(&mut fixture);
    fixture.actor.unlocked = false;
    let higher: usize = OPENING_CAP * 2;
    fixture
        .actor
        .set_memory_cap(higher, higher / 4);
    assert_eq!(fixture.actor.memory_cap, higher);
    assert_eq!(
        fixture
            .actor
            .library
            .as_ref()
            .expect("the library stays open")
            .resident_cap(),
        higher,
        "the locked library stores the new cap for its next opening"
    );
    assert_eq!(
        fixture.actor.gains.entry_count(),
        0,
        "a locked cache leaves the table empty"
    );
    assert!(
        !fixture.actor.gain_fill.preload_pending,
        "a locked cache has no records to preload"
    );
    assert_eq!(
        fixture.actor.gains.entry_capacity(),
        higher / 8 / 13,
        "the locked table still took its new capacity"
    );
}

/// The actor takes a cap change through its own read request list the same way.
#[test]
fn the_set_memory_cap_request_reaches_the_actor_state() {
    let mut fixture = fixture("request");
    seed_table_and_preload_state(&mut fixture);
    let higher: usize = OPENING_CAP * 2;
    let request = super::Read::SetMemoryCap {
        cap: higher,
        transient: higher / 4,
    };
    match request {
        super::Read::SetMemoryCap {
            cap,
            transient,
        } => fixture.actor.set_memory_cap(cap, transient),
        _ => panic!("the request is SetMemoryCap"),
    }
    assert_eq!(fixture.actor.memory_cap, higher);
    assert!(fixture.actor.gain_fill.preload_pending);
}

/// A chosen limit at start opens the library under that cap before anything is filled.
#[test]
fn a_chosen_limit_opens_the_cache_under_the_chosen_cap() {
    let dir = temp_dir("start");
    let identity = crate::peakcache::cache_identity();
    // What:     Open the library at the cap the automatic memory limit would give.
    // Why:      The start test needs a real opened library to apply a chosen limit to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [autoCap, transient] = cache_budget.current();
    // const library = PrivacyCacheLibrary.open(cacheDir, identity, autoCap, transient);
    // ```
    let chosen: usize = truepeak_core::cache_budget::chosen_cap(1);
    let transient: usize = truepeak_core::cache_budget::transient_for_cap(chosen);
    // What:     Open the library through the actor's own opening function under the chosen cap.
    // Why:      A chosen limit must hold from the first opening before anything is filled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const library = openLibrary(cacheDir, false, identity, chosen, transient);
    // ```
    let library = super::run::open_library(
        Some(dir.join("chosen-cache")),
        false,
        identity,
        chosen,
        transient,
    )
    .expect("the library opens at the chosen cap");
    assert_eq!(
        library.resident_cap(),
        chosen,
        "the first opening holds the chosen cap before any record is filled"
    );
    // What:     Spawn the real actor with a one-MB choice and read the returned table capacity.
    // Why:      The gain table takes its share of the same chosen cap at start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [, , gains] = spawn(Some(cacheDir), false, Some(SEED_SECRET), Some(1));
    // ```
    let (_read_tx, _write_tx, gains) = super::spawn(
        Some(dir.join("actor-cache")),
        false,
        Some(SEED_SECRET),
        Some(1),
    );
    assert_eq!(
        gains.entry_capacity(),
        truepeak_core::cache_budget::split(chosen).gain_table / 13,
        "the gain table starts with the chosen cap's share"
    );
    // What:     Spawn another actor with Automatic and compare its table capacity.
    // Why:      The chosen limit, not the automatic size, governed the first actor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [, , autoGains] = spawn(Some(autoCacheDir), false, Some(SEED_SECRET), None);
    // ```
    let (_auto_read, _auto_write, auto_gains) = super::spawn(
        Some(dir.join("auto-cache")),
        false,
        Some(SEED_SECRET),
        None,
    );
    assert_eq!(
        auto_gains.entry_capacity(),
        truepeak_core::cache_budget::split(truepeak_core::cache_budget::automatic_cap()).gain_table / 13,
        "Automatic opens at the automatic cap"
    );
}

/// What:
/// `CAP_BYTES_PER_GAIN_ENTRY` is the resident-cap bytes that pay for one gain-table entry.
/// Why:
/// the tests choose small caps whose table shares hold an exact entry count without writing a table that big.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CAP_BYTES_PER_GAIN_ENTRY = 8 * 13;
/// ```
const CAP_BYTES_PER_GAIN_ENTRY: usize = 8 * 13;

/// Raising the limit after lowering it holds again what fits,
/// fills the startable evicted track first,
/// and never looks a still-held track up again.
/// What:
///     `a_raise_after_a_lower_limit_holds_again_what_fits_with_startable_tracks_first` lowers,
///     then raises the cap over a table whose lower bound evicted one startable track and three library tracks.
/// Why:
///     The raise must rewind the library walk,
///     requeue the startable track ahead of the listing,
///     and leave the track that stayed held unlooked-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // hold five tracks, lower to one entry, raise to five, run preload and fill slices.
/// ```
#[test]
fn a_raise_after_a_lower_limit_holds_again_what_fits_with_startable_tracks_first() {
    let mut fixture = fixture("raise-refill");
    let lower_cap: usize = CAP_BYTES_PER_GAIN_ENTRY;
    // What:     Put the current track on a page of its own, so only it and one visible row are startable.
    // Why:      A shared page would make every library row startable and hide the startable-first order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const solo = writeTrack(dir, "solo"); const soloRow = listedRow(solo);
    // actor.addPageListing([{ identity: "folder:Solo", rows: [{ path: solo, listed: soloRow }] }]);
    // library.putMeasurement([soloRow], library.clusters([soloRow]), 0, ...); library.save();
    // ```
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
    fixture.actor.add_page_listing(vec![crate::peakcache::pages::PageListingChunk {
        identity: "folder:Solo".to_string(),
        rows: vec![crate::peakcache::pages::PageListingRow {
            path: solo.clone(),
            listed: solo_listed,
        }],
    }]);
    let all_paths: Vec<PathBuf> = fixture
        .paths
        .iter()
        .cloned()
        .chain(std::iter::once(solo.clone()))
        .collect();
    let higher_cap: usize = all_paths.len() * CAP_BYTES_PER_GAIN_ENTRY;
    for path in &all_paths {
        fixture.actor.record_measured_gain(path, 0.4);
    }
    let current = solo.clone();
    let visible = fixture.paths[0].clone();
    fixture.actor.set_startable_tracks(
        Some(current.clone()),
        None,
        vec![visible.clone()],
    );
    fixture.actor.gain_fill.preload_ran = true;
    fixture.actor.gain_fill.preload_pending = false;
    fixture.actor.gain_fill.library_done = true;
    fixture.actor.gain_fill.library_page = fixture.actor.pages.page_count();
    fixture.actor.gain_fill.library_row = 0;
    fixture
        .actor
        .set_memory_cap(lower_cap, lower_cap / 4);
    assert_eq!(
        fixture.actor.gains.entry_count(),
        1,
        "the lower limit holds one entry"
    );
    let reader = fixture.actor.gains.reader();
    // What:     Collect the tracks the lower limit evicted and pick the evicted startable track.
    // Why:      The raise must refill these, startable first, and skip the one still-held track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evicted = paths.filter((path) => reader.gain(keyOfPath(path)) === undefined);
    // const evictedStartable = [current, visible].find((path) => reader.gain(keyOfPath(path)) === undefined);
    // ```
    let mut evicted_paths: Vec<PathBuf> = Vec::new();
    for path in &all_paths {
        if reader.gain(key_of_path(path)).is_none() {
            evicted_paths.push(path.clone());
        }
    }
    let evicted_startable: PathBuf = match reader.gain(key_of_path(&current)).is_none() {
        true => current.clone(),
        false => visible.clone(),
    };
    assert!(
        evicted_paths.contains(&evicted_startable),
        "the lower limit evicted one of the two startable tracks"
    );
    let evicted_library: PathBuf = fixture
        .paths
        .iter()
        .find(|path| {
            return **path != visible && reader.gain(key_of_path(path)).is_none();
        })
        .cloned()
        .expect("the lower limit evicted a library-only track");
    fixture
        .actor
        .set_memory_cap(higher_cap, higher_cap / 4);
    assert!(
        fixture.actor.gain_fill.preload_pending,
        "the raise schedules the preload"
    );
    assert!(
        !fixture.actor.gain_fill.library_done,
        "the raise reopens the library walk"
    );
    let mut guard: usize = 0;
    while fixture.actor.gain_fill.preload_pending {
        fixture.actor.run_gain_preload();
        guard += 1;
        assert!(guard < 100, "the preload finishes in a few slices");
    }
    let before_fill = fixture.actor.read_stats();
    fixture.actor.run_gain_fill_slice();
    let after_first = fixture.actor.read_stats();
    assert!(
        reader.gain(key_of_path(&evicted_startable)).is_some(),
        "the first fill slice after the raise fills the evicted startable track"
    );
    assert!(
        reader.gain(key_of_path(&evicted_library)).is_none(),
        "the first fill slice after the raise looks up no library-only track before the startable one"
    );
    assert_eq!(
        after_first.gain_fill_paths_looked_up - before_fill.gain_fill_paths_looked_up,
        1,
        "the first slice looks up only the one missing startable track"
    );
    let mut slices: usize = 0;
    while fixture.actor.gain_fill_wants_work() {
        fixture.actor.run_gain_fill_slice();
        slices += 1;
        assert!(slices < 100, "the rest of the fill finishes in a few slices");
    }
    for path in &all_paths {
        assert!(
            reader.gain(key_of_path(path)).is_some(),
            "every track that fits is held again after the raise"
        );
    }
    let after_all = fixture.actor.read_stats();
    assert_eq!(
        after_all.gain_fill_paths_looked_up - before_fill.gain_fill_paths_looked_up,
        evicted_paths.len() as u64,
        "only the evicted tracks are looked up again after the raise"
    );
}

/// A limit change while the cache is locked keeps the pending preload for the unlock,
/// and the unlock then preloads and walks the library.
/// What:
///     `a_limit_change_while_locked_keeps_the_pending_preload_for_the_unlock` changes the cap while locked.
/// Why:
///     The first screen already scheduled the preload while the cache was locked;
///     the change must not drop it before the unlock runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // seed firstScreenSeen and preloadPending while locked; setMemoryCap; assert pending survives; unlock; run preload and walk.
/// ```
#[test]
fn a_limit_change_while_locked_keeps_the_pending_preload_for_the_unlock() {
    let mut fixture = fixture("locked-pending-preload");
    seed_table_and_preload_state(&mut fixture);
    fixture.actor.unlocked = false;
    fixture.actor.gain_fill.preload_pending = true;
    fixture.actor.gain_fill.preload_ran = false;
    let higher_cap: usize = OPENING_CAP * 2;
    fixture
        .actor
        .set_memory_cap(higher_cap, higher_cap / 4);
    assert!(
        fixture.actor.gain_fill.preload_pending,
        "a locked cap change keeps the pending preload for the unlock"
    );
    // What:     Unlock through the keystore answer path production uses.
    // Why:      The unlock helper must see a real transition from locked to unlocked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unlocked = actor.applyKeystoreAnswer(Opened(SEED_SECRET), null);
    // ```
    let unlocked = fixture
        .actor
        .apply_keystore_answer(KeystoreAnswer::Opened(SEED_SECRET), None);
    assert!(unlocked, "the keystore answer unlocks the cache");
    assert!(fixture.actor.unlocked, "the actor records the unlock");
    // What:     Drain the startable priority queue first, then check the preload is due.
    // Why:      The design fills the tracks that can start next before the idle preload runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (actor.gainFill.priorityCursor < actor.gainFill.priorityPaths.length) actor.runGainFillSlice();
    // assert(actor.preloadWantsWork());
    // ```
    let mut priority_guard: usize = 0;
    while fixture.actor.gain_fill.priority_cursor < fixture.actor.gain_fill.priority_paths.len()
        || fixture.actor.gain_fill.startable_requeue_pending
    {
        fixture.actor.run_gain_fill_slice();
        priority_guard += 1;
        assert!(priority_guard < 100, "the priority fill finishes in a few slices");
    }
    assert!(
        fixture.actor.preload_wants_work(),
        "the unlock lets the pending preload run"
    );
    let mut guard: usize = 0;
    while fixture.actor.gain_fill.preload_pending {
        fixture.actor.run_gain_preload();
        guard += 1;
        assert!(guard < 100, "the preload finishes in a few slices");
    }
    assert!(fixture.actor.gain_fill.preload_ran);
    let reader = fixture.actor.gains.reader();
    assert!(
        reader.gain(key_of_path(&fixture.paths[0])).is_none(),
        "the locked cap change emptied the table before the unlock"
    );
    let mut slices: usize = 0;
    while fixture.actor.gain_fill_wants_work() {
        fixture.actor.run_gain_fill_slice();
        slices += 1;
        assert!(slices < 100, "the walk finishes in a few slices");
    }
    for path in &fixture.paths {
        assert!(
            reader.gain(key_of_path(path)).is_some(),
            "the library walk fills every track after the unlock"
        );
    }
}

/// A raised limit while the cache is locked schedules the preload and the walk for the unlock.
/// What:
///     `a_raise_while_locked_runs_the_preload_and_the_walk_after_the_unlock` raises the cap while locked
///     after the first preload already ran.
/// Why:
///     The unlock must still preload again and walk the library as a raise on an unlocked cache would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // seed firstScreenSeen with preloadRan true while locked; setMemoryCap higher; unlock; check preload and walk.
/// ```
#[test]
fn a_raise_while_locked_runs_the_preload_and_the_walk_after_the_unlock() {
    let mut fixture = fixture("locked-raise-preload");
    seed_table_and_preload_state(&mut fixture);
    fixture.actor.unlocked = false;
    let higher_cap: usize = OPENING_CAP * 2;
    fixture
        .actor
        .set_memory_cap(higher_cap, higher_cap / 4);
    assert!(
        !fixture.actor.gain_fill.preload_pending,
        "a locked cache still starts no preload by itself"
    );
    // What:     Unlock through the keystore answer path production uses.
    // Why:      The unlock helper must see a real transition from locked to unlocked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unlocked = actor.applyKeystoreAnswer(Opened(SEED_SECRET), null);
    // ```
    let unlocked = fixture
        .actor
        .apply_keystore_answer(KeystoreAnswer::Opened(SEED_SECRET), None);
    assert!(unlocked, "the keystore answer unlocks the cache");
    assert!(fixture.actor.unlocked, "the actor records the unlock");
    assert!(
        fixture.actor.preload_wants_work(),
        "the unlock schedules the raised limit's preload"
    );
    let mut guard: usize = 0;
    while fixture.actor.gain_fill.preload_pending {
        fixture.actor.run_gain_preload();
        guard += 1;
        assert!(guard < 100, "the preload finishes in a few slices");
    }
    assert!(fixture.actor.gain_fill.preload_ran);
    let mut slices: usize = 0;
    while fixture.actor.gain_fill_wants_work() {
        fixture.actor.run_gain_fill_slice();
        slices += 1;
        assert!(slices < 100, "the walk finishes in a few slices");
    }
    let reader = fixture.actor.gains.reader();
    for path in &fixture.paths {
        assert!(
            reader.gain(key_of_path(path)).is_some(),
            "the walk after the unlock holds every track again"
        );
    }
}

/// The cache handle queues the limit message and the actor's table takes it without a reply.
#[test]
fn the_cache_handle_sends_the_limit_message_without_waiting() {
    let dir = temp_dir("handle-limit");
    let cache_dir = dir.join("peak-cache");
    let handle = crate::peakcache::CacheHandle::open_at(cache_dir);
    let chosen: usize = truepeak_core::cache_budget::chosen_cap(1);
    handle.set_memory_limit(Some(1));
    // What:     Read the read counters after the queued limit message to wait for the actor to handle it.
    // Why:      The actor serves queued reads first, so the stats answer follows the cap change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // handle.readStats();
    // ```
    let _ = handle.read_stats();
    assert_eq!(
        handle.gain_capacity_for_test(),
        truepeak_core::cache_budget::split(chosen).gain_table / 13,
        "the actor's gain table took the one-MB share after the message"
    );
    handle.set_memory_limit(None);
    let _ = handle.read_stats();
    assert_eq!(
        handle.gain_capacity_for_test(),
        truepeak_core::cache_budget::split(truepeak_core::cache_budget::automatic_cap()).gain_table / 13,
        "Automatic restores the automatic share"
    );
}
