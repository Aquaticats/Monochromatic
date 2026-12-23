//! Host tests of the Android service's in-memory table of track gains.
//!
//! What:
//! The tests build disposable encrypted caches under the crate's target folder,
//! drive the actor through its fill slices,
//! and read the table through the same lock-free reader production's starts use.
//! Why:
//! A track start must read its saved gain without waiting for the actor,
//! while the actor fills the table from cache records in priority order and keeps it current.

/// Import the actor state and its queue types from the parent module.
use super::*;
/// Import the filesystem helpers that create and remove the test's scratch folder.
use std::fs;
/// Import the path types for the scratch folder and cache roots.
use std::path::{
    Path,
    PathBuf,
};
/// Import the bounded reply channel used by the forget request and the held-actor answer.
use std::sync::mpsc;
/// Import the thread helper for the bounded at-once answer check.
use std::thread;
/// Import the duration and instant types for bounded test waits.
use std::time::{
    Duration,
    Instant,
};
/// Import the actor construction identity and the view payload type.
use crate::service::TruePeakService;
use crate::service_run::android_identity;
use crate::service_views::ViewPayload;
/// Import the shared cache and gain-table types used by the fixtures.
use truepeak_core::{
    Decision,
    DecisionKind,
    KeystoreAnswer,
    PrivacyCacheListed,
    PrivacyCacheLibrary,
    cache_flow::Opened,
    track_gain_key,
};

/// Unit identity standing in for the media library's external volume.
const UNIT: &str = "external_primary";
/// Folder name shared by the fixture's tracks.
const FOLDER: &str = "Album";
/// Base modification time of the fixture's tracks.
const BASE_MTIME_NS: i128 = 1_650_000_000_000_000_000;
/// Spacing between the fixture's modification times.
const MTIME_STEP_NS: i128 = 2_000_000_000;
/// Base byte size of the fixture's tracks.
const BASE_SIZE: u64 = 3_000_000;
/// Library secret used by the test cache's keystore answer.
const SECRET: [u8; 32] = [7_u8; 32];
/// Binary size of the cache budget fixture, wide enough for the test library.
const TEST_CACHE_CAP: usize = 16 << 20;
/// Transient sort budget of the cache budget fixture.
const TEST_CACHE_TRANSIENT: usize = 4 << 20;
/// Base gain of the fixture's first track.
const BASE_GAIN: f32 = 0.25;
/// Gain added per track so every fixture track has a distinct expected gain.
const GAIN_STEP: f32 = 0.0001;
/// Capacity of the tiny table used by the full-table test.
const SMALL_TABLE_ENTRIES: usize = 4;
/// Wait bound in seconds for the service's first fill in the at-once answer test.
const FILL_WAIT_SECONDS: u64 = 10;
/// Wait bound in seconds for the table answer while the actor is held busy.
const ANSWER_WAIT_SECONDS: u64 = 5;
/// Poll interval in milliseconds while waiting for the service's first fill.
const POLL_MILLIS: u64 = 5;
/// Longest number of idle fill steps one fixture may need.
const MAX_FILL_STEPS: usize = 10_000;

/// Disposable scratch folder under the crate's target directory.
struct Scratch(PathBuf);

/// Create a unique scratch folder and remove it when dropped.
impl Scratch {
    /// Create a fresh folder named after `label` and this process.
    fn new(label: &str) -> Scratch {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-scratch")
            .join(format!("service-gain-table-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch folder created");
        return Scratch(dir);
    }

    /// Borrow the scratch folder's path.
    fn path(&self) -> &Path {
        return &self.0;
    }
}

/// Remove the scratch folder when the test ends.
impl Drop for Scratch {
    /// Delete the scratch folder and its synthetic cache files.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The saved gain the fixture's track at `track` has.
fn gain_for(track: usize) -> f32 {
    return BASE_GAIN + track as f32 * GAIN_STEP;
}

/// The cached decision the fixture stores for track `track`.
fn decision_for(track: usize) -> Decision {
    return Decision {
        gain: gain_for(track),
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.9,
        duration_secs: 210.5,
    };
}

/// The content ID the fixture stores for track `track`.
fn content_for(track: usize) -> u128 {
    return ((track as u128) + 1) << 64 | 0x55;
}

/// One prepared closed cache and its view rows.
struct Fixture {
    /// Cache root holding the saved measurements.
    cache_root: PathBuf,
    /// Metadata rows of the fixture's tracks.
    listed: Vec<PrivacyCacheListed>,
    /// Track addresses aligned with `listed`.
    uris: Vec<String>,
    /// Content IDs aligned with `listed`.
    content_ids: Vec<u128>,
}

/// Build one track's metadata row.
fn listed_track(track: usize) -> PrivacyCacheListed {
    return PrivacyCacheListed {
        folder: vec![FOLDER.to_owned()],
        name: format!("track-{track:05}.mp3"),
        size: BASE_SIZE + track as u64,
        mtime_ns: BASE_MTIME_NS + track as i128 * MTIME_STEP_NS,
        btime_ns: None,
    };
}

/// Build one track's test address.
fn uri_for(track: usize) -> String {
    return format!("content://test/audio/track-{track:05}");
}

/// Build a closed encrypted store holding `tracks` measured tracks.
fn prepare_store(
    scratch: &Scratch,
    label: &str,
    tracks: usize,
) -> Fixture {
    let cache_root = scratch.path().join(format!("peak-cache-{label}"));
    let mut listed: Vec<PrivacyCacheListed> = Vec::with_capacity(tracks);
    let mut uris: Vec<String> = Vec::with_capacity(tracks);
    let mut content_ids: Vec<u128> = Vec::with_capacity(tracks);
    for track in 0..tracks {
        listed.push(listed_track(track));
        uris.push(uri_for(track));
        content_ids.push(content_for(track));
    }
    let mut library = PrivacyCacheLibrary::open(
        &cache_root,
        android_identity(),
        TEST_CACHE_CAP,
        TEST_CACHE_TRANSIENT,
    )
    .expect("privacy cache library opens");
    library
        .unlock(&[], KeystoreAnswer::Opened(SECRET), &mut |_| return None)
        .expect("test cache opens");
    let clusters = library.clusters(&listed);
    for track in 0..tracks {
        library
            .resolve(&listed, &clusters, track, content_ids[track])
            .expect("test track resolves");
        library.put_measurement(
            &listed,
            &clusters,
            track,
            content_ids[track],
            decision_for(track),
            0,
        );
    }
    library.save().expect("test page saves");
    drop(library);
    return Fixture {
        cache_root,
        listed,
        uris,
        content_ids,
    };
}

/// Open one actor over a closed test store with the given keystore answer.
fn open_actor(
    cache_root: &Path,
    keystore: KeystoreAnswer,
) -> ActorState {
    let library = PrivacyCacheLibrary::open(
        cache_root,
        android_identity(),
        TEST_CACHE_CAP,
        TEST_CACHE_TRANSIENT,
    )
    .expect("privacy cache library reopens");
    return ActorState::new(
        Some(library),
        keystore,
        true,
        KeystoreSource::constant(keystore),
        KeystoreRetryClock::manual(),
        crate::service_keystore::noop_answer_sink(),
    );
}

/// Build the view payload for one fixture.
fn payload_of(
    _fixture: &Fixture,
    listed: Vec<PrivacyCacheListed>,
    uris: Vec<String>,
) -> ViewPayload {
    return ViewPayload {
        unit: UNIT.to_owned(),
        listed,
        uris,
        opener: None,
    };
}

/// Read the table gain for one fixture track through the lock-free reader.
fn table_gain(
    actor: &ActorState,
    fixture: &Fixture,
    track: usize,
) -> Option<f32> {
    return actor
        .gain_table_reader
        .gain(track_gain_key(&fixture.uris[track]));
}

/// Run idle fill steps until no table work remains, failing if the bound is exceeded.
fn fill_until_done(actor: &mut ActorState) {
    let mut steps: usize = 0;
    while actor.has_pending_gain_fill() {
        assert!(steps < MAX_FILL_STEPS, "the table fill did not finish within the bound");
        actor.run_gain_table_step();
        steps += 1;
    }
}

/// Total lock and record store reads the actor's library has performed.
fn total_reads(actor: &ActorState) -> (u64, u64, u64) {
    let library = actor.library.as_ref().expect("test library");
    let locks = library.lock_reads();
    let stores = library.store_reads();
    return (
        locks.0 + stores.0,
        locks.1 + stores.1,
        locks.2 + stores.2,
    );
}

/// Difference of two read counter triples.
fn delta(
    before: (u64, u64, u64),
    after: (u64, u64, u64),
) -> (u64, u64, u64) {
    return (
        after.0 - before.0,
        after.1 - before.1,
        after.2 - before.2,
    );
}

/// The table fills after unlock in priority order, in slices, with a page read answered between them.
#[test]
fn the_gain_table_fills_after_unlock_in_priority_order_and_in_slices_with_a_page_read_between() {
    let slice: usize = super::gain_table::FILL_SLICE_TRACKS;
    let total: usize = 2 * slice + 8;
    let scratch = Scratch::new("order");
    let fixture = prepare_store(&scratch, "order", total);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(
        &fixture,
        fixture.listed.clone(),
        fixture.uris.clone(),
    )));
    assert_eq!(actor.opened, Some(Opened::Keystore));

    let startable_indices: Vec<usize> = (slice..slice + slice + 4).rev().collect();
    let startable_uris: Vec<String> = startable_indices
        .iter()
        .map(|track| return fixture.uris[*track].clone())
        .collect();
    actor.set_startable_tracks(startable_uris);
    let first_slice: &[usize] = &startable_indices[..slice];
    let rest_of_startable: &[usize] = &startable_indices[slice..];

    actor.run_gain_table_step();
    for track in 0..total {
        let expected = if first_slice.contains(&track) {
            Some(gain_for(track))
        } else {
            None
        };
        assert_eq!(
            table_gain(&actor, &fixture, track),
            expected,
            "after the first idle slice only the first startable slice is filled; track {track}"
        );
    }
    assert!(actor.has_pending_gain_fill(), "the table fill has more slices to run");

    let page = actor.get_page_reply(UNIT, &fixture.listed, None);
    assert_eq!(page.decisions.len(), total);
    assert!(
        page.decisions
            .iter()
            .enumerate()
            .all(|(track, decision)| return *decision == Some(decision_for(track))),
        "the page read returns before the next fill slice"
    );
    assert!(
        actor.has_pending_gain_fill(),
        "the page read did not consume the remaining fill slices"
    );

    actor.run_gain_table_step();
    for track in rest_of_startable {
        assert_eq!(table_gain(&actor, &fixture, *track), Some(gain_for(*track)));
    }
    for track in 0..slice {
        assert_eq!(
            table_gain(&actor, &fixture, track),
            None,
            "the rest of the library waits for the preload and its own slices; track {track}"
        );
    }

    actor.run_gain_table_step();
    for track in 0..total {
        let expected = if startable_indices.contains(&track) {
            Some(gain_for(track))
        } else {
            None
        };
        assert_eq!(
            table_gain(&actor, &fixture, track),
            expected,
            "the preload step writes no entry and leaves the startable entries in place; track {track}"
        );
    }

    actor.run_gain_table_step();
    for track in 0..slice {
        assert_eq!(
            table_gain(&actor, &fixture, track),
            Some(gain_for(track)),
            "the first library slice is filled after the preload"
        );
    }
    for track in 2 * slice + 4..total {
        assert_eq!(
            table_gain(&actor, &fixture, track),
            None,
            "the later library slice waits for the next idle step"
        );
    }

    fill_until_done(&mut actor);
    for track in 0..total {
        assert_eq!(
            table_gain(&actor, &fixture, track),
            Some(gain_for(track)),
            "the finished table holds every measured track; track {track}"
        );
    }
    assert!(actor.gain_table_fill.logged, "the fill logged once the pass ended");
}

/// A locked cache leaves the gain table empty and never records a track as unmeasured.
#[test]
fn a_locked_cache_leaves_the_gain_table_empty() {
    let scratch = Scratch::new("locked");
    let fixture = prepare_store(&scratch, "locked", 8);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::NeedsYou);
    assert!(
        !actor.register_view(payload_of(
            &fixture,
            fixture.listed.clone(),
            fixture.uris.clone(),
        )),
        "a needs-you keystore leaves the cache locked"
    );
    actor.set_startable_tracks(vec![fixture.uris[0].clone()]);
    for _ in 0..3 {
        actor.run_gain_table_step();
    }
    assert!(!actor.has_pending_gain_fill(), "a locked cache schedules no fill work");
    assert_eq!(actor.gain_table.entry_count(), 0, "the locked table stays empty");
    for track in 0..fixture.uris.len() {
        assert_eq!(
            table_gain(&actor, &fixture, track),
            None,
            "a locked cache never answers a gain; track {track}"
        );
    }
}

/// A replaced file, a removed file, and a forgotten measurement drop their gain-table entries.
#[test]
fn a_replaced_or_removed_file_and_a_forgotten_measurement_drop_their_gain_table_entries() {
    let scratch = Scratch::new("replaced");
    let fixture = prepare_store(&scratch, "replaced", 6);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(
        &fixture,
        fixture.listed.clone(),
        fixture.uris.clone(),
    )));
    fill_until_done(&mut actor);
    for track in 0..6 {
        assert_eq!(table_gain(&actor, &fixture, track), Some(gain_for(track)));
    }

    let mut changed_listed: Vec<PrivacyCacheListed> = Vec::new();
    let mut changed_uris: Vec<String> = Vec::new();
    let kept: [usize; 4] = [0, 1, 2, 5];
    for track in kept {
        let mut listed = fixture.listed[track].clone();
        if track == 1 {
            listed.mtime_ns += MTIME_STEP_NS;
            listed.size += 1;
        }
        changed_listed.push(listed);
        changed_uris.push(fixture.uris[track].clone());
    }
    assert!(actor.register_view(payload_of(&fixture, changed_listed, changed_uris)));
    assert_eq!(
        table_gain(&actor, &fixture, 1),
        None,
        "the replaced file's stale gain is dropped"
    );
    for removed in [3, 4] {
        assert_eq!(
            table_gain(&actor, &fixture, removed),
            None,
            "the removed file's gain is dropped; track {removed}"
        );
    }
    for track in [0, 2, 5] {
        assert_eq!(
            table_gain(&actor, &fixture, track),
            Some(gain_for(track)),
            "an unchanged file keeps its gain; track {track}"
        );
    }
    fill_until_done(&mut actor);
    assert_eq!(
        table_gain(&actor, &fixture, 1),
        None,
        "the replaced file has no record for its new metadata yet"
    );

    let (reply_tx, _reply_rx) = mpsc::sync_channel(1);
    let forgotten = actor.forget(&Forget {
        unit: UNIT.to_owned(),
        listed: fixture.listed[2].clone(),
        content_id: fixture.content_ids[2],
        reply: reply_tx,
    });
    assert!(forgotten, "the forgotten measurement applies");
    assert_eq!(
        table_gain(&actor, &fixture, 2),
        None,
        "the forgotten measurement drops its gain-table entry"
    );
}

/// A new measurement replaces its entry in the gain table at once.
#[test]
fn a_new_measurement_replaces_its_gain_table_entry() {
    let scratch = Scratch::new("new-measurement");
    let fixture = prepare_store(&scratch, "new-measurement", 4);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(
        &fixture,
        fixture.listed.clone(),
        fixture.uris.clone(),
    )));
    fill_until_done(&mut actor);
    assert_eq!(table_gain(&actor, &fixture, 0), Some(gain_for(0)));
    let before_entries = actor.gain_table.entry_count();

    let updated_gain: f32 = gain_for(0) * 0.5;
    actor.put(Write {
        unit: UNIT.to_owned(),
        listed: fixture.listed[0].clone(),
        content_id: fixture.content_ids[0],
        decision: Decision {
            gain: updated_gain,
            kind: DecisionKind::FullScanExact,
            measured_peak: 0.95,
            duration_secs: 210.5,
        },
        applied: None,
    });
    assert_eq!(
        table_gain(&actor, &fixture, 0),
        Some(updated_gain),
        "the new measurement replaces the table entry"
    );
    assert_eq!(
        actor.gain_table.entry_count(),
        before_entries,
        "replacing an entry adds no second entry"
    );
}

/// A full table stops reading the rest of the library, while startable tracks still enter.
#[test]
fn a_full_gain_table_stops_reading_the_library_but_still_takes_startable_tracks() {
    let slice: usize = super::gain_table::FILL_SLICE_TRACKS;
    let total: usize = 2 * slice;
    let scratch = Scratch::new("full");
    let fixture = prepare_store(&scratch, "full", total);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(
        &fixture,
        fixture.listed.clone(),
        fixture.uris.clone(),
    )));
    actor.replace_gain_table_for_test(SMALL_TABLE_ENTRIES);
    let late_startable: usize = slice + 1;
    actor.set_startable_tracks(vec![fixture.uris[late_startable].clone()]);

    actor.run_gain_table_step();
    assert_eq!(
        table_gain(&actor, &fixture, late_startable),
        Some(gain_for(late_startable)),
        "the startable slice filled before the library"
    );
    actor.run_gain_table_step();
    actor.run_gain_table_step();
    assert_eq!(
        actor.gain_table.entry_count(),
        SMALL_TABLE_ENTRIES,
        "the table is full at its bound"
    );
    assert_eq!(
        table_gain(&actor, &fixture, late_startable),
        Some(gain_for(late_startable)),
        "the startable entry stays at the bound"
    );

    let before = total_reads(&actor);
    actor.run_gain_table_step();
    let reads = delta(before, total_reads(&actor));
    assert_eq!(
        reads,
        (0, 0, 0),
        "a full table reads nothing for the rest of the library; reads={reads:?}"
    );
    assert!(!actor.has_pending_gain_fill(), "no rest-of-library fill work remains");

    let next_startable: usize = slice + 2;
    actor.set_startable_tracks(vec![fixture.uris[next_startable].clone()]);
    assert!(actor.has_pending_gain_fill(), "a new startable address schedules fill work");
    let before_startable = total_reads(&actor);
    actor.run_gain_table_step();
    let startable_reads = delta(before_startable, total_reads(&actor));
    assert!(
        startable_reads.0 > 0 || startable_reads.1 > 0,
        "a startable track still reads at the bound; reads={startable_reads:?}"
    );
    assert_eq!(
        table_gain(&actor, &fixture, next_startable),
        Some(gain_for(next_startable)),
        "the startable track enters the full table"
    );
    assert_eq!(actor.gain_table.entry_count(), SMALL_TABLE_ENTRIES);
}

/// The table answers a track's gain at once while the actor thread is held busy.
#[test]
fn the_at_once_answer_returns_the_gain_while_the_actor_is_held_busy() {
    let scratch = Scratch::new("at-once");
    let fixture = prepare_store(&scratch, "at-once", 4);
    let service = TruePeakService::open(
        fixture.cache_root.to_string_lossy().into_owned(),
        KeystoreAnswer::Opened(SECRET),
    );
    assert!(service.register_view(payload_of(
        &fixture,
        fixture.listed.clone(),
        fixture.uris.clone(),
    )));
    let uri = fixture.uris[0].clone();
    let expected = gain_for(0);
    let deadline: Instant = Instant::now() + Duration::from_secs(FILL_WAIT_SECONDS);
    while service.gain_of_track(&uri).is_none() {
        assert!(Instant::now() < deadline, "the service did not fill the table in time");
        thread::sleep(Duration::from_millis(POLL_MILLIS));
    }
    assert_eq!(service.gain_of_track(&uri), Some(expected));

    let release = service.hold_actor_for_test();
    let (answer_tx, answer_rx) = mpsc::sync_channel(1);
    thread::scope(|scope| {
        let service_ref = &service;
        let uri_ref = &uri;
        scope.spawn(move || {
            let _ = answer_tx.send(service_ref.gain_of_track(uri_ref));
        });
        let answer = answer_rx.recv_timeout(Duration::from_secs(ANSWER_WAIT_SECONDS));
        drop(release);
        match answer {
            Ok(got) => assert_eq!(got, Some(expected), "the held actor still answers from the table"),
            Err(_) => panic!("the table answer waited for the held actor"),
        }
    });
}
