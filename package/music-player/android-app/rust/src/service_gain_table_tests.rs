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
/// Import the thread helper for the at-once answer check while the actor is held.
use std::thread;
/// Import the duration and instant types for bounded test waits.
use std::time::{
    Duration,
    Instant,
};
/// Import the compact startable message and the service handle.
use crate::service::{
    StartableRequest,
    TruePeakService,
};
/// Import the actor construction identity and the view payload type.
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
/// Page identity of the fixture's playing-folder rows.
const PLAYING_PAGE: &str = "folder:Album";
/// Page identity of the fixture's open-page rows.
const OPEN_PAGE: &str = "folder:Later";
/// Page identity of the fixture's rest-of-library rows.
const REST_PAGE: &str = "folder:Rest";
/// Base modification time of the fixture's tracks.
const BASE_MTIME_NS: i128 = 1_650_000_000_000_000_000;
/// Spacing between the fixture's modification times.
const MTIME_STEP_NS: i128 = 2_000_000_000;
/// Base byte size of the fixture's tracks.
const BASE_SIZE: u64 = 3_000_000;
/// Library secret used by the test cache's keystore answer.
const SECRET: [u8; 32] = [7_u8; 32];
/// Binary size of the cache budget fixture,
/// wide enough for the test library.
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
    /// Page identities aligned with `listed`.
    pages: Vec<String>,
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

/// Build one track's test address;
/// every fixture track shares the last path segment so only the whole
/// address keeps two tracks' entries apart.
fn uri_for(track: usize) -> String {
    return format!("content://test/audio/track-00000?track={track}");
}

/// Build one track's page identity for the fixture's three groups.
fn page_for(
    track: usize,
    playing_rows: usize,
    open_rows: usize,
) -> String {
    if track < playing_rows {
        return PLAYING_PAGE.to_owned();
    }
    if track < playing_rows + open_rows {
        return OPEN_PAGE.to_owned();
    }
    return REST_PAGE.to_owned();
}

/// Build a closed encrypted store holding `tracks` measured tracks.
fn prepare_store(
    scratch: &Scratch,
    label: &str,
    tracks: usize,
) -> Fixture {
    let slice: usize = super::gain_table::FILL_SLICE_TRACKS;
    let playing_rows: usize = tracks.min(slice);
    let open_rows: usize = tracks.saturating_sub(playing_rows).min(4);
    let cache_root = scratch.path().join(format!("peak-cache-{label}"));
    let mut listed: Vec<PrivacyCacheListed> = Vec::with_capacity(tracks);
    let mut uris: Vec<String> = Vec::with_capacity(tracks);
    let mut pages: Vec<String> = Vec::with_capacity(tracks);
    let mut content_ids: Vec<u128> = Vec::with_capacity(tracks);
    for track in 0..tracks {
        listed.push(listed_track(track));
        uris.push(uri_for(track));
        pages.push(page_for(track, playing_rows, open_rows));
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
    for (track, content_id) in content_ids.iter().enumerate() {
        library
            .resolve(&listed, &clusters, track, *content_id)
            .expect("test track resolves");
        library.put_measurement(
            &listed,
            &clusters,
            track,
            *content_id,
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
        pages,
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

/// Build a view payload from rows,
/// addresses,
/// and page identities.
fn payload_rows(
    listed: Vec<PrivacyCacheListed>,
    uris: Vec<String>,
    pages: Vec<String>,
) -> ViewPayload {
    return ViewPayload {
        unit: UNIT.to_owned(),
        listed,
        uris,
        pages,
        opener: None,
    };
}

/// Build the view payload for one fixture.
fn payload_of(fixture: &Fixture) -> ViewPayload {
    return payload_rows(
        fixture.listed.clone(),
        fixture.uris.clone(),
        fixture.pages.clone(),
    );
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

/// Build a startable message with the given groups.
fn startable_request(
    saved: Option<String>,
    playing_page: Option<&str>,
    open_page: Option<&str>,
    visible_page: Vec<String>,
    visible_search: Vec<String>,
) -> StartableRequest {
    return StartableRequest {
        saved,
        playing_page: playing_page.map(str::to_owned),
        open_page: open_page.map(str::to_owned),
        visible_page,
        visible_search,
    };
}

/// Run idle fill steps until no table work remains,
/// failing if the bound is exceeded.
fn fill_until_done(actor: &mut ActorState) {
    let mut steps: usize = 0;
    while actor.has_pending_gain_fill() {
        assert!(steps < MAX_FILL_STEPS, "the table fill did not finish within the bound");
        actor.run_gain_table_step();
        steps += 1;
    }
}

/// Run idle preload slices until the library reports no more slices left.
fn preload_until_done(actor: &mut ActorState) {
    let mut steps: usize = 0;
    while actor.gain_table_fill.preload_due && actor.has_pending_gain_fill() {
        assert!(steps < MAX_FILL_STEPS, "the preload did not finish within the bound");
        actor.run_gain_table_step();
        steps += 1;
    }
}

/// Snapshot of the actor's fill counters used by count assertions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FillCounts {
    /// Rows a slice visited,
    /// held or not.
    visited: usize,
    /// Rows looked up in the cache.
    looked_up: usize,
    /// Preload calls made.
    preloads: usize,
}

/// Read the actor's fill counters.
fn fill_counts(actor: &ActorState) -> FillCounts {
    return FillCounts {
        visited: actor.gain_rows_visited,
        looked_up: actor.gain_rows_looked_up,
        preloads: actor.preload_calls,
    };
}

/// Difference of two fill counter snapshots.
fn count_delta(
    before: FillCounts,
    after: FillCounts,
) -> FillCounts {
    return FillCounts {
        visited: after.visited - before.visited,
        looked_up: after.looked_up - before.looked_up,
        preloads: after.preloads - before.preloads,
    };
}

/// Collect every file under `dir` for the preload error fixture.
fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return files;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(files_under(&path));
        } else {
            files.push(path);
        }
    }
    return files;
}

/// The table fills after unlock in priority order,
/// in slices,
/// with a page read answered between them.
#[test]
fn the_gain_table_fills_after_unlock_in_priority_order_and_in_slices_with_a_page_read_between() {
    let slice: usize = super::gain_table::FILL_SLICE_TRACKS;
    let total: usize = 2 * slice + 8;
    let scratch = Scratch::new("order");
    let fixture = prepare_store(&scratch, "order", total);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(&fixture)));
    assert_eq!(actor.opened, Some(Opened::Keystore));
    assert!(
        !actor.gain_table_fill.preload_due,
        "preload waits for the first screen"
    );

    let visible_page_track: usize = 2 * slice + 1;
    let visible_search_track: usize = 2 * slice + 2;
    actor.set_startable_request(startable_request(
        Some(fixture.uris[0].clone()),
        Some(PLAYING_PAGE),
        Some(OPEN_PAGE),
        vec![fixture.uris[visible_page_track].clone()],
        vec![fixture.uris[visible_search_track].clone()],
    ));
    assert!(actor.gain_table_fill.preload_due, "the first screen schedules preload");
    assert!(actor.has_pending_gain_fill(), "the table fill has work after unlock");

    actor.run_gain_table_step();
    assert_eq!(
        table_gain(&actor, &fixture, 0),
        Some(gain_for(0)),
        "the saved track fills in the first idle slice"
    );
    assert!(table_gain(&actor, &fixture, 1).is_none(), "the playing page waits for the next slice");

    actor.run_gain_table_step();
    for track in 0..slice {
        assert_eq!(
            table_gain(&actor, &fixture, track),
            Some(gain_for(track)),
            "the playing folder page fills in one bounded slice; track {track}"
        );
    }
    assert!(
        table_gain(&actor, &fixture, slice).is_none(),
        "the open page waits for the next slice"
    );

    let page = actor.get_page_reply(UNIT, &fixture.listed, None);
    assert_eq!(page.decisions.len(), total);
    assert!(
        page.decisions
            .iter()
            .enumerate()
            .all(|(track, decision)| return *decision == Some(decision_for(track))),
        "the page read returns before the next fill slice"
    );
    assert!(actor.has_pending_gain_fill(), "the page read did not consume the remaining fill slices");

    actor.run_gain_table_step();
    assert_eq!(
        table_gain(&actor, &fixture, visible_page_track),
        Some(gain_for(visible_page_track)),
        "the visible open-page row fills before the rest of its page"
    );
    assert!(table_gain(&actor, &fixture, slice).is_none(), "the open page still waits");

    actor.run_gain_table_step();
    for track in slice..slice + 4 {
        assert_eq!(
            table_gain(&actor, &fixture, track),
            Some(gain_for(track)),
            "the open page fills after the visible row; track {track}"
        );
    }
    actor.run_gain_table_step();
    assert_eq!(
        table_gain(&actor, &fixture, visible_search_track),
        Some(gain_for(visible_search_track)),
        "the visible Search row fills before preload and the library"
    );
    for track in slice + 4..total {
        if track == visible_page_track || track == visible_search_track {
            continue;
        }
        assert!(
            table_gain(&actor, &fixture, track).is_none(),
            "the rest of the library waits for preload; track {track}"
        );
    }

    preload_until_done(&mut actor);
    for track in 0..total {
        let expected = if track < slice || (slice..slice + 4).contains(&track)
            || track == visible_page_track || track == visible_search_track
        {
            Some(gain_for(track))
        } else {
            None
        };
        assert_eq!(
            table_gain(&actor, &fixture, track),
            expected,
            "the preload steps write no entry and leave the startable entries in place; track {track}"
        );
    }

    let before_library = fill_counts(&actor);
    actor.run_gain_table_step();
    let library_counts = count_delta(before_library, fill_counts(&actor));
    assert_eq!(
        library_counts.visited, slice,
        "one library slice visits a bounded number of rows, held or not"
    );
    assert_eq!(
        library_counts.looked_up, 0,
        "rows already in the table are not looked up again"
    );
    assert!(
        table_gain(&actor, &fixture, total - 1).is_none(),
        "the last library row waits for a later slice"
    );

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
        !actor.register_view(payload_of(&fixture)),
        "a needs-you keystore leaves the cache locked"
    );
    actor.set_startable_request(startable_request(
        Some(fixture.uris[0].clone()),
        Some(PLAYING_PAGE),
        None,
        Vec::new(),
        Vec::new(),
    ));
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

/// A replaced file,
/// a removed file,
/// and a forgotten measurement drop their gain-table entries.
#[test]
fn a_replaced_or_removed_file_and_a_forgotten_measurement_drop_their_gain_table_entries() {
    let scratch = Scratch::new("replaced");
    let fixture = prepare_store(&scratch, "replaced", 6);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(&fixture)));
    actor.set_startable_request(startable_request(
        None,
        Some(PLAYING_PAGE),
        None,
        Vec::new(),
        Vec::new(),
    ));
    fill_until_done(&mut actor);
    for track in 0..6 {
        assert_eq!(table_gain(&actor, &fixture, track), Some(gain_for(track)));
    }

    let mut changed_listed: Vec<PrivacyCacheListed> = Vec::new();
    let mut changed_uris: Vec<String> = Vec::new();
    let mut changed_pages: Vec<String> = Vec::new();
    let kept: [usize; 4] = [0, 1, 2, 5];
    for track in kept {
        let mut listed = fixture.listed[track].clone();
        if track == 1 {
            listed.mtime_ns += MTIME_STEP_NS;
            listed.size += 1;
        }
        changed_listed.push(listed);
        changed_uris.push(fixture.uris[track].clone());
        changed_pages.push(fixture.pages[track].clone());
    }
    assert!(actor.register_view(payload_rows(changed_listed, changed_uris, changed_pages)));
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
    assert!(actor.register_view(payload_of(&fixture)));
    actor.set_startable_request(startable_request(
        None,
        Some(PLAYING_PAGE),
        None,
        Vec::new(),
        Vec::new(),
    ));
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

/// A save schedules the cache-records preload again for the next idle step.
#[test]
fn a_save_schedules_another_preload_slice() {
    let scratch = Scratch::new("after-save");
    let fixture = prepare_store(&scratch, "after-save", 4);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(&fixture)));
    actor.set_startable_request(startable_request(
        None,
        Some(PLAYING_PAGE),
        None,
        Vec::new(),
        Vec::new(),
    ));
    fill_until_done(&mut actor);
    assert!(!actor.gain_table_fill.preload_due, "the first preload pass finished");
    let before = fill_counts(&actor);
    actor.put(Write {
        unit: UNIT.to_owned(),
        listed: fixture.listed[0].clone(),
        content_id: fixture.content_ids[0],
        decision: Decision {
            gain: gain_for(0) * 0.5,
            kind: DecisionKind::FullScanExact,
            measured_peak: 0.95,
            duration_secs: 210.5,
        },
        applied: None,
    });
    actor.flush();
    assert!(actor.gain_table_fill.preload_due, "a save makes the next idle step preload again");
    preload_until_done(&mut actor);
    assert!(!actor.gain_table_fill.preload_due, "the post-save preload pass ended");
    let after = count_delta(before, fill_counts(&actor));
    assert!(after.preloads > 0, "the save's preload called the library again");
}

/// A full table stops reading the rest of the library,
/// while startable tracks still enter.
#[test]
fn a_full_gain_table_stops_reading_the_library_but_still_takes_startable_tracks() {
    let slice: usize = super::gain_table::FILL_SLICE_TRACKS;
    let total: usize = 2 * slice;
    let scratch = Scratch::new("full");
    let fixture = prepare_store(&scratch, "full", total);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(&fixture)));
    actor.replace_gain_table_for_test(SMALL_TABLE_ENTRIES);
    let late_startable: usize = slice + 1;
    actor.set_startable_request(startable_request(
        Some(fixture.uris[late_startable].clone()),
        None,
        None,
        Vec::new(),
        Vec::new(),
    ));

    actor.run_gain_table_step();
    assert_eq!(
        table_gain(&actor, &fixture, late_startable),
        Some(gain_for(late_startable)),
        "the startable track filled before the library"
    );
    preload_until_done(&mut actor);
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

    let before = fill_counts(&actor);
    actor.run_gain_table_step();
    let after = count_delta(before, fill_counts(&actor));
    assert_eq!(
        after,
        FillCounts {
            visited: 0,
            looked_up: 0,
            preloads: 0,
        },
        "a full table reads nothing for the rest of the library; counts={after:?}"
    );
    assert!(!actor.has_pending_gain_fill(), "no rest-of-library fill work remains");

    let next_startable: usize = slice + 2;
    actor.set_startable_request(startable_request(
        Some(fixture.uris[next_startable].clone()),
        None,
        None,
        Vec::new(),
        Vec::new(),
    ));
    assert!(actor.has_pending_gain_fill(), "a new startable address schedules fill work");
    actor.run_gain_table_step();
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
    assert!(service.register_view(payload_of(&fixture)));
    let uri = fixture.uris[0].clone();
    let expected = gain_for(0);
    service.set_startable_request(startable_request(
        Some(uri.clone()),
        None,
        None,
        Vec::new(),
        Vec::new(),
    ));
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

/// A repeated startable message looks up no page row again and never restarts preload.
#[test]
fn a_startable_message_names_pages_and_does_not_relookup_a_filled_page_or_restart_preload() {
    let slice: usize = super::gain_table::FILL_SLICE_TRACKS;
    let scratch = Scratch::new("repeat-message");
    let fixture = prepare_store(&scratch, "repeat-message", slice + 8);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(&fixture)));
    let first_request: StartableRequest = startable_request(
        Some(fixture.uris[0].clone()),
        Some(PLAYING_PAGE),
        None,
        vec![fixture.uris[1].clone()],
        vec![fixture.uris[2].clone()],
    );
    actor.set_startable_request(first_request.clone());
    fill_until_done(&mut actor);
    assert!(actor.gain_table_fill.logged, "the first fill pass ended");
    let before = fill_counts(&actor);

    actor.set_startable_request(first_request.clone());
    assert!(!actor.has_pending_gain_fill(), "the repeated message schedules no work");
    actor.run_gain_table_step();
    let repeated = count_delta(before, fill_counts(&actor));
    assert_eq!(
        repeated,
        FillCounts {
            visited: 0,
            looked_up: 0,
            preloads: 0,
        },
        "a page already in the table is not looked up again and preload does not restart; counts={repeated:?}"
    );
    assert!(!actor.gain_table_fill.preload_due, "the second message did not schedule preload");
}

/// A changed visible row looks up only that row and never schedules preload.
#[test]
fn a_changed_visible_row_looks_up_only_that_row_before_the_library_walk() {
    let slice: usize = super::gain_table::FILL_SLICE_TRACKS;
    let scratch = Scratch::new("visible-row");
    let fixture = prepare_store(&scratch, "visible-row", slice + 8);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(&fixture)));
    actor.set_startable_request(startable_request(
        None,
        Some(PLAYING_PAGE),
        None,
        Vec::new(),
        Vec::new(),
    ));
    preload_until_done(&mut actor);
    assert!(actor.gain_table_fill.preload_ran, "the first screen's preload finished");
    assert!(
        table_gain(&actor, &fixture, slice + 1).is_none(),
        "the rest-of-library track is not held yet"
    );
    let before = fill_counts(&actor);
    actor.set_startable_request(startable_request(
        None,
        Some(PLAYING_PAGE),
        None,
        Vec::new(),
        vec![fixture.uris[slice + 1].clone()],
    ));
    assert!(actor.has_pending_gain_fill(), "a new visible row schedules its one lookup");
    actor.run_gain_table_step();
    let next = count_delta(before, fill_counts(&actor));
    assert_eq!(
        next.visited, 1,
        "only the new visible row is visited, not the page or library; counts={next:?}"
    );
    assert_eq!(next.looked_up, 1, "only the new visible row is looked up; counts={next:?}");
    assert_eq!(next.preloads, 0, "a changed visible row does not schedule preload");
    assert_eq!(
        table_gain(&actor, &fixture, slice + 1),
        Some(gain_for(slice + 1)),
        "the new visible row's gain enters the table"
    );
}

/// One library slice visits a bounded number of rows,
/// and the walk reruns only after a listing or lock change.
#[test]
fn one_library_slice_visits_bounded_rows_and_walks_again_only_after_listing_change_or_lock() {
    let slice: usize = super::gain_table::FILL_SLICE_TRACKS;
    let total: usize = slice + 8;
    let scratch = Scratch::new("walk");
    let fixture = prepare_store(&scratch, "walk", total);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(&fixture)));
    actor.set_startable_request(startable_request(
        Some(fixture.uris[0].clone()),
        None,
        None,
        Vec::new(),
        Vec::new(),
    ));
    fill_until_done(&mut actor);
    assert!(actor.gain_table_fill.library_walk_done, "the library walk finished");

    let done_before = fill_counts(&actor);
    assert!(actor.register_view(payload_of(&fixture)));
    assert!(!actor.has_pending_gain_fill(), "an unchanged listing does not restart the walk");
    actor.run_gain_table_step();
    let unchanged = count_delta(done_before, fill_counts(&actor));
    assert_eq!(
        unchanged,
        FillCounts {
            visited: 0,
            looked_up: 0,
            preloads: 0,
        },
        "the walk does not run again for an unchanged listing; counts={unchanged:?}"
    );

    let mut added_listed = fixture.listed.clone();
    let mut added_uris = fixture.uris.clone();
    let mut added_pages = fixture.pages.clone();
    added_listed.push(PrivacyCacheListed {
        folder: vec![FOLDER.to_owned()],
        name: "track-added.mp3".to_owned(),
        size: BASE_SIZE + total as u64,
        mtime_ns: BASE_MTIME_NS + total as i128 * MTIME_STEP_NS,
        btime_ns: None,
    });
    added_uris.push("content://test/audio/track-added".to_owned());
    added_pages.push(REST_PAGE.to_owned());
    assert!(actor.register_view(payload_rows(added_listed, added_uris, added_pages)));
    assert!(actor.has_pending_gain_fill(), "a changed listing restarts the walk");
    let changed_before = fill_counts(&actor);
    actor.run_gain_table_step();
    let changed = count_delta(changed_before, fill_counts(&actor));
    assert_eq!(
        changed.visited, slice,
        "one library slice visits one bounded slice of rows even when most are held; counts={changed:?}"
    );
    assert!(
        changed.looked_up <= slice,
        "lookups stay bounded by the slice; counts={changed:?}"
    );
    assert!(
        changed.looked_up < changed.visited,
        "rows already in the table are not looked up again; counts={changed:?}"
    );
    fill_until_done(&mut actor);

    actor.note_cache_locked();
    assert_eq!(actor.gain_table.entry_count(), 0, "a lock empties the table");
    assert!(!actor.has_pending_gain_fill(), "a locked cache schedules no fill work");
    assert!(actor.ensure_unlocked(Some(UNIT), &[]), "the cache unlocks again");
    assert!(actor.has_pending_gain_fill(), "a lock in between restarts the fill");
    fill_until_done(&mut actor);
    assert_eq!(
        actor.gain_table.entry_count(),
        total,
        "the walk refilled every measured track after unlock"
    );
}

/// A preload I/O error keeps held gains,
/// walks the library with ordinary lookups,
/// and retries the preload at the next save.
#[test]
fn a_preload_io_error_keeps_held_gains_walks_the_library_and_retries_at_next_save() {
    let scratch = Scratch::new("preload-error");
    let fixture = prepare_store(&scratch, "preload-error", 4);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(&fixture)));
    actor.gain_table.record(track_gain_key(&fixture.uris[0]), gain_for(0));
    assert_eq!(table_gain(&actor, &fixture, 0), Some(gain_for(0)), "the saved track is held");
    actor.note_first_screen();
    assert!(actor.gain_table_fill.preload_due, "the first screen schedules preload");

    let files: Vec<PathBuf> = files_under(&fixture.cache_root);
    let mut saved_bytes: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    for path in files {
        let bytes = fs::read(&path).expect("cache file readable");
        fs::write(&path, []).expect("cache file truncated");
        saved_bytes.push((path, bytes));
    }
    actor.run_gain_table_step();
    assert_eq!(
        table_gain(&actor, &fixture, 0),
        Some(gain_for(0)),
        "the preload I/O error keeps the held gain"
    );
    assert!(actor.preload_calls >= 1, "the preload ran and reported the I/O error");
    assert!(
        !actor.gain_table_fill.preload_due,
        "the failed preload waits for the next save rather than retrying every idle step"
    );
    assert!(
        actor.gain_table_fill.preload_ran,
        "a failed first preload still lets the rest-of-library walk proceed"
    );
    assert!(
        actor.has_pending_gain_fill(),
        "the failed preload leaves the library walk pending"
    );
    // What:     Take one idle step and count the rows visited after the failed preload.
    // Why:      The library walk must continue with ordinary lookups instead of waiting for the next save.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = fillCounts(actor); actor.runGainTableStep();
    // const delta = countDelta(before, fillCounts(actor)); expect(delta.visited).toBeGreaterThan(0);
    // ```
    let before_walk: FillCounts = fill_counts(&actor);
    actor.run_gain_table_step();
    let walked: FillCounts = count_delta(before_walk, fill_counts(&actor));
    assert!(
        walked.visited > 0,
        "rows are visited by the library walk after a failed preload; counts={walked:?}"
    );

    for (path, bytes) in saved_bytes {
        fs::write(&path, bytes).expect("cache file restored");
    }
    actor.put(Write {
        unit: UNIT.to_owned(),
        listed: fixture.listed[2].clone(),
        content_id: fixture.content_ids[2],
        decision: decision_for(2),
        applied: None,
    });
    actor.flush();
    assert!(actor.gain_table_fill.preload_due, "a save retries the preload");
    let before_retry = fill_counts(&actor);
    preload_until_done(&mut actor);
    let retried = count_delta(before_retry, fill_counts(&actor));
    assert!(retried.preloads >= 1, "the save's idle step calls preload again");
    assert_eq!(
        table_gain(&actor, &fixture, 0),
        Some(gain_for(0)),
        "the held gain survives the retry"
    );
}

/// Two tracks with the same file name keep separate entries from their whole addresses.
#[test]
fn tracks_sharing_a_file_name_keep_separate_table_entries_from_their_whole_addresses() {
    let scratch = Scratch::new("whole-address");
    let cache_root = scratch.path().join("peak-cache-whole-address");
    let listed_one: PrivacyCacheListed = PrivacyCacheListed {
        folder: vec!["AlbumOne".to_owned()],
        name: "same.mp3".to_owned(),
        size: BASE_SIZE,
        mtime_ns: BASE_MTIME_NS,
        btime_ns: None,
    };
    let listed_two: PrivacyCacheListed = PrivacyCacheListed {
        folder: vec!["AlbumTwo".to_owned()],
        name: "same.mp3".to_owned(),
        size: BASE_SIZE + 1,
        mtime_ns: BASE_MTIME_NS + MTIME_STEP_NS,
        btime_ns: None,
    };
    let listed: Vec<PrivacyCacheListed> = vec![listed_one, listed_two];
    let uris: Vec<String> = vec![
        "content://test/audio/dir-one/same.mp3".to_owned(),
        "content://test/audio/dir-two/same.mp3".to_owned(),
    ];
    let pages: Vec<String> = vec![PLAYING_PAGE.to_owned(), PLAYING_PAGE.to_owned()];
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
    for (track, decision) in [decision_for(0), decision_for(1)].into_iter().enumerate() {
        library
            .resolve(&listed, &clusters, track, content_for(track))
            .expect("test track resolves");
        library.put_measurement(&listed, &clusters, track, content_for(track), decision, 0);
    }
    library.save().expect("test page saves");
    drop(library);
    let mut actor = open_actor(&cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_rows(listed, uris.clone(), pages)));
    actor.set_startable_request(startable_request(
        None,
        Some(PLAYING_PAGE),
        None,
        Vec::new(),
        Vec::new(),
    ));
    fill_until_done(&mut actor);
    assert_ne!(track_gain_key(&uris[0]), track_gain_key(&uris[1]));
    assert_eq!(
        actor.gain_table_reader.gain(track_gain_key(&uris[0])),
        Some(gain_for(0)),
        "the first whole address keeps its own gain"
    );
    assert_eq!(
        actor.gain_table_reader.gain(track_gain_key(&uris[1])),
        Some(gain_for(1)),
        "the second whole address keeps its own gain"
    );
}

/// A scroll on the same page builds no startable keys again,
/// while changing the saved track,
/// Search rows,
/// or the open page does.
#[test]
fn a_scroll_on_the_same_page_builds_no_startable_keys_again() {
    let slice: usize = super::gain_table::FILL_SLICE_TRACKS;
    let total: usize = slice + 8;
    let scratch = Scratch::new("scroll-keys");
    let fixture = prepare_store(&scratch, "scroll-keys", total);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(&fixture)));
    // What:     Send the first message with a saved track, both named pages, and visible rows.
    // Why:      This builds the two page caches once and gives the scroll test a baseline build count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // actor.setStartableRequest({ saved: uris[0], playingPage: PLAYING_PAGE, openPage: OPEN_PAGE, visiblePage: [uris[slice]], visibleSearch: [uris[slice + 5]] });
    // ```
    actor.set_startable_request(startable_request(
        Some(fixture.uris[0].clone()),
        Some(PLAYING_PAGE),
        Some(OPEN_PAGE),
        vec![fixture.uris[slice].clone()],
        vec![fixture.uris[slice + 5].clone()],
    ));
    let built_before_scroll: usize = actor.startable_keys_built;
    assert!(built_before_scroll > 0, "the first message derives startable keys");
    // What:     Scroll the same open page by sending a different visible row with the same pages.
    // Why:      On-screen rows belong to the open page's preference, so no page row is hashed again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // actor.setStartableRequest({ ...same, visiblePage: [uris[slice + 1]] });
    // const delta = actor.startable_keys_built - built_before_scroll; expect(delta).toBe(0);
    // ```
    actor.set_startable_request(startable_request(
        Some(fixture.uris[0].clone()),
        Some(PLAYING_PAGE),
        Some(OPEN_PAGE),
        vec![fixture.uris[slice + 1].clone()],
        vec![fixture.uris[slice + 5].clone()],
    ));
    assert_eq!(
        actor.startable_keys_built - built_before_scroll,
        0,
        "a scroll on the same page derives no startable keys again"
    );
    // What:     Change the saved track while keeping the same pages and visible rows.
    // Why:      Only the saved track's one key should be derived for a saved-track change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beforeSaved = actor.startable_keys_built;
    // actor.setStartableRequest({ ...same, saved: uris[slice + 6] });
    // expect(actor.startable_keys_built - beforeSaved).toBe(1);
    // ```
    let before_saved: usize = actor.startable_keys_built;
    actor.set_startable_request(startable_request(
        Some(fixture.uris[slice + 6].clone()),
        Some(PLAYING_PAGE),
        Some(OPEN_PAGE),
        vec![fixture.uris[slice + 1].clone()],
        vec![fixture.uris[slice + 5].clone()],
    ));
    assert_eq!(
        actor.startable_keys_built - before_saved,
        1,
        "changing the saved track derives one new key"
    );
    // What:     Change one visible Search row while keeping the pages and saved track.
    // Why:      Only the changed Search list needs new keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beforeSearch = actor.startable_keys_built;
    // actor.setStartableRequest({ ...same, visibleSearch: [uris[slice + 7]] });
    // expect(actor.startable_keys_built - beforeSearch).toBe(1);
    // ```
    let before_search: usize = actor.startable_keys_built;
    actor.set_startable_request(startable_request(
        Some(fixture.uris[slice + 6].clone()),
        Some(PLAYING_PAGE),
        Some(OPEN_PAGE),
        vec![fixture.uris[slice + 1].clone()],
        vec![fixture.uris[slice + 7].clone()],
    ));
    assert_eq!(
        actor.startable_keys_built - before_search,
        1,
        "changing visible Search rows derives one new key"
    );
    // What:     Change the open page to the rest-of-library page.
    // Why:      A new page identity derives keys for that page's rows once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beforeOpen = actor.startable_keys_built;
    // actor.setStartableRequest({ ...same, openPage: REST_PAGE });
    // expect(actor.startable_keys_built - beforeOpen).toBe(restRows);
    // ```
    let before_open: usize = actor.startable_keys_built;
    let rest_rows: usize = (slice + 4..total).len();
    actor.set_startable_request(startable_request(
        Some(fixture.uris[slice + 6].clone()),
        Some(PLAYING_PAGE),
        Some(REST_PAGE),
        vec![fixture.uris[slice + 1].clone()],
        vec![fixture.uris[slice + 7].clone()],
    ));
    assert_eq!(
        actor.startable_keys_built - before_open,
        rest_rows,
        "changing the open page derives keys for the new page's rows only"
    );
    // What:     Re-register the identical listing and then a listing with one row moved to another page.
    // Why:      The cached page keys survive an unchanged listing and rebuild once when the listing changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beforeSameListing = actor.startable_keys_built;
    // actor.registerView(identicalPayload); expect(actor.startable_keys_built - beforeSameListing).toBe(0);
    // const beforeChangedListing = actor.startable_keys_built;
    // actor.registerView(changedPayload); expect(actor.startable_keys_built - beforeChangedListing).toBe(expectedRows);
    // ```
    let before_same_listing: usize = actor.startable_keys_built;
    assert!(actor.register_view(payload_of(&fixture)));
    assert_eq!(
        actor.startable_keys_built - before_same_listing,
        0,
        "an identical listing keeps the cached page keys"
    );
    let mut changed_pages: Vec<String> = fixture.pages.clone();
    changed_pages[0] = OPEN_PAGE.to_owned();
    let expected_rebuilt: usize = changed_pages
        .iter()
        .filter(|page| return page.as_str() == PLAYING_PAGE || page.as_str() == REST_PAGE)
        .count();
    let before_changed_listing: usize = actor.startable_keys_built;
    assert!(actor.register_view(payload_rows(
        fixture.listed.clone(),
        fixture.uris.clone(),
        changed_pages,
    )));
    assert_eq!(
        actor.startable_keys_built - before_changed_listing,
        expected_rebuilt,
        "a changed listing rebuilds the cached page keys once"
    );
}

/// Re-registering a view with a row moved to another page drops that row's gain and keeps both unchanged gains.
#[test]
fn re_registering_a_view_drops_a_row_moved_to_another_page_without_copying_rows() {
    let scratch = Scratch::new("moved-page");
    let fixture = prepare_store(&scratch, "moved-page", 4);
    let mut actor = open_actor(&fixture.cache_root, KeystoreAnswer::Opened(SECRET));
    assert!(actor.register_view(payload_of(&fixture)));
    actor.set_startable_request(startable_request(
        None,
        Some(PLAYING_PAGE),
        None,
        Vec::new(),
        Vec::new(),
    ));
    fill_until_done(&mut actor);
    // What:     Re-register the same rows after changing track two's page identity only.
    // Why:      The old view is compared directly with the new one, and a re-paged row loses its stale gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pages = [...fixture.pages]; pages[2] = OPEN_PAGE;
    // actor.registerView({ ...fixture, pages });
    // ```
    let mut moved_pages: Vec<String> = fixture.pages.clone();
    moved_pages[2] = OPEN_PAGE.to_owned();
    assert!(actor.register_view(payload_rows(
        fixture.listed.clone(),
        fixture.uris.clone(),
        moved_pages,
    )));
    assert_eq!(
        table_gain(&actor, &fixture, 2),
        None,
        "the row moved to another page loses its old gain"
    );
    assert_eq!(
        table_gain(&actor, &fixture, 0),
        Some(gain_for(0)),
        "an unchanged row keeps its gain across the direct old/new comparison"
    );
    assert_eq!(
        actor.view_rows_copied,
        0,
        "re-registering compares the old view in the map without copying its rows"
    );
    assert!(
        actor.has_pending_gain_fill(),
        "a changed page assignment restarts the fill"
    );
}
