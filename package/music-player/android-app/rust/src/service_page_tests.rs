//! Host tests of the Android service's page reads for the track screen.
//!
//! The tests build a disposable encrypted cache under the crate's target folder,
//! write a page's measurements under the page's clusters,
//! and count the store reads when the screen asks for its rows.

/// Import the actor state and its view payload types from the parent module.
use super::*;
/// Import the actor construction identity and view payload type.
use crate::service_run::android_identity;
use crate::service_views::ViewPayload;
/// Import the filesystem helpers that create and remove the test's scratch folder.
use std::fs;
/// Import path types for the scratch folder and cache root.
use std::path::{
    Path,
    PathBuf,
};
/// Import the bounded reply channel used by one read-ahead request.
use std::sync::mpsc;
/// Import shared cache types and the opened state used by the fixture.
use truepeak_core::{
    KeystoreAnswer,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    cache_flow::Opened,
};

/// Number of tracks in the test page.
const PAGE_TRACKS: usize = 20;
/// Folder name shared by the test page's tracks.
const PAGE_FOLDER: &str = "Album";
/// Unit identity standing in for the media library's external volume.
const UNIT: &str = "external_primary";
/// Base modification time of the test page's tracks.
const BASE_MTIME_NS: i128 = 1_650_000_000_000_000_000;
/// Spacing between the test page's modification times.
const MTIME_STEP_NS: i128 = 2_000_000_000;
/// Number of tracks in the wide single-folder page of the read-ahead test.
const WIDE_FOLDER_TRACKS: usize = 12_000;
/// Number of visible rows in one screen of the read-ahead test.
const AHEAD_SCREEN_ROWS: usize = 10;
/// First visible row of the read-ahead test's first screen.
const AHEAD_FIRST_SCREEN: usize = AHEAD_SCREEN_ROWS;
/// Rows a screen scrolls by two screens on from the first screen.
const AHEAD_TWO_SCREENS_ON: usize = AHEAD_FIRST_SCREEN + 2 * AHEAD_SCREEN_ROWS;
/// Rows a screen scrolls back by one screen from the two-screens-on screen.
const AHEAD_ONE_SCREEN_BACK: usize = AHEAD_FIRST_SCREEN + AHEAD_SCREEN_ROWS;
/// Rows a screen scrolls past the read-ahead rows.
const AHEAD_PAST_WINDOW: usize = AHEAD_FIRST_SCREEN + 3 * AHEAD_SCREEN_ROWS;
/// Library secret used by the test cache's keystore answer.
const SECRET: [u8; 32] = [7_u8; 32];
/// Exact decision stored for each test track.
const TEST_DECISION: Decision = Decision {
    gain: 0.75,
    kind: DecisionKind::FullScanExact,
    measured_peak: 0.9,
    duration_secs: 210.5,
};

/// Disposable scratch folder under the crate's target directory.
struct Scratch(PathBuf);

/// Create a unique scratch folder and remove it when dropped.
impl Scratch {
    /// Create a fresh folder named after `label` and this process.
    fn new(label: &str) -> Scratch {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-scratch")
            .join(format!("service-page-{label}-{}", std::process::id()));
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
    /// Delete the scratch folder and any synthetic cache files.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Build one page of synthetic metadata in walk order.
fn page_listing() -> Vec<PrivacyCacheListed> {
    let mut listed: Vec<PrivacyCacheListed> = Vec::with_capacity(PAGE_TRACKS);
    for track in 0..PAGE_TRACKS {
        listed.push(PrivacyCacheListed {
            folder: vec![PAGE_FOLDER.to_owned()],
            name: format!("track-{track:02}.mp3"),
            size: 3_000_000 + track as u64,
            mtime_ns: BASE_MTIME_NS + track as i128 * MTIME_STEP_NS,
            btime_ns: None,
        });
    }
    return listed;
}

/// Build one folder of `tracks` synthetic tracks.
/// The folder is wide enough that it does not fit one read.
fn wide_folder_listing(tracks: usize) -> Vec<PrivacyCacheListed> {
    let mut listed: Vec<PrivacyCacheListed> = Vec::with_capacity(tracks);
    for track in 0..tracks {
        listed.push(PrivacyCacheListed {
            folder: vec![PAGE_FOLDER.to_owned()],
            name: format!("track-{track:05}.mp3"),
            size: 3_000_000 + track as u64,
            mtime_ns: BASE_MTIME_NS + track as i128 * MTIME_STEP_NS,
            btime_ns: None,
        });
    }
    return listed;
}

/// Build a balanced page of two folders with `per_folder` synthetic tracks each.
fn split_page_listing(per_folder: usize) -> Vec<PrivacyCacheListed> {
    let mut listed: Vec<PrivacyCacheListed> = Vec::with_capacity(per_folder * 2);
    for folder in ["Album A", "Album B"] {
        for track in 0..per_folder {
            let index = listed.len();
            listed.push(PrivacyCacheListed {
                folder: vec![folder.to_owned()],
                name: format!("track-{track:04}.mp3"),
                size: 3_000_000 + index as u64,
                mtime_ns: BASE_MTIME_NS + index as i128 * MTIME_STEP_NS,
                btime_ns: None,
            });
        }
    }
    return listed;
}

/// Build a closed cache whose page measurements sit under the page's clusters.
fn prepare_closed_store(
    scratch: &Scratch,
    label: &str,
    page: Vec<PrivacyCacheListed>,
) -> (PathBuf, Vec<PrivacyCacheListed>) {
    let cache_root = scratch.path().join(format!("peak-cache-{label}"));
    let mut library = PrivacyCacheLibrary::open(&cache_root, android_identity(), 16 << 20, 4 << 20)
        .expect("privacy cache library opens");
    library
        .unlock(&[], KeystoreAnswer::Opened(SECRET), &mut |_| return None)
        .expect("test cache opens");
    let clusters = library.clusters(&page);
    for (index, _listed) in page.iter().enumerate() {
        let content: u128 = ((index as u128) + 1) << 64 | 0x55;
        library
            .resolve(&page, &clusters, index, content)
            .expect("test track resolves");
        library.put_measurement(&page, &clusters, index, content, TEST_DECISION, 0);
    }
    library.save().expect("test page saves");
    drop(library);
    return (cache_root, page);
}

/// Open one actor over a closed test store with the same keystore secret.
fn open_actor(cache_root: &Path) -> ActorState {
    let library = PrivacyCacheLibrary::open(cache_root, android_identity(), 16 << 20, 4 << 20)
        .expect("privacy cache library reopens");
    return ActorState::new(
        Some(library),
        KeystoreAnswer::Opened(SECRET),
        true,
        KeystoreSource::constant(KeystoreAnswer::Opened(SECRET)),
        KeystoreRetryClock::manual(),
        crate::service_keystore::noop_answer_sink(),
    );
}

/// Total lock and record store reads the actor's library has performed.
fn total_reads(actor: &ActorState) -> (u64, u64, u64) {
    let library = actor.library.as_ref().expect("test library");
    let locks = library.lock_reads();
    let stores = library.store_reads();
    return (locks.0 + stores.0, locks.1 + stores.1, locks.2 + stores.2);
}

/// Difference of two read counter triples.
fn delta(
    before: (u64, u64, u64),
    after: (u64, u64, u64),
) -> (u64, u64, u64) {
    return (after.0 - before.0, after.1 - before.1, after.2 - before.2);
}

/// Register the prepared page as the actor's view and return the unlocked actor.
fn open_page_actor(
    cache_root: &Path,
    page: &[PrivacyCacheListed],
) -> ActorState {
    let mut actor = open_actor(cache_root);
    let payload = ViewPayload {
        unit: UNIT.to_owned(),
        listed: page.to_vec(),
        uris: vec![String::new(); page.len()],
        pages: vec!["folder:Album".to_owned(); page.len()],
        opener: None,
        walk_follows: false,
    };
    assert!(actor.register_view(payload));
    assert_eq!(actor.opened, Some(Opened::Keystore));
    return actor;
}

/// A page whose records fit one read fills its screen with one read and scrolling reads nothing more.
#[test]
fn a_page_that_fits_one_read_fills_its_screen_with_one_read() {
    let scratch = Scratch::new("fit");
    let (cache_root, page) = prepare_closed_store(&scratch, "fit", page_listing());
    let mut actor = open_page_actor(&cache_root, &page);
    let before = total_reads(&actor);
    let got = actor.get_page(UNIT, &page, Some((0, 10)));
    let reads = delta(before, total_reads(&actor));
    println!("page screen lookup reads: {reads:?}");
    assert_eq!(
        got.len(),
        PAGE_TRACKS,
        "the page lookup returns every page row"
    );
    assert!(
        got.iter()
            .all(|decision| return *decision == Some(TEST_DECISION)),
        "every page row returns its cached exact decision"
    );
    assert_eq!(
        reads.0, 1,
        "the screen rows come from one store read; reads={reads:?}"
    );
    assert_eq!(
        actor.track_lookups, 0,
        "the page path makes no per-track lookup"
    );

    let scroll_before = total_reads(&actor);
    let scrolled = actor.get_page(UNIT, &page, Some((10, 10)));
    let scroll_reads = delta(scroll_before, total_reads(&actor));
    println!("scroll within the page reads: {scroll_reads:?}");
    assert!(
        scrolled
            .iter()
            .all(|decision| return *decision == Some(TEST_DECISION)),
        "scrolling within the page returns the same decisions"
    );
    assert_eq!(
        scroll_reads.0, 0,
        "scrolling within the page reads nothing; reads={scroll_reads:?}"
    );
    assert_eq!(
        actor.track_lookups, 0,
        "scrolling makes no per-track lookup either"
    );

    let single_before = total_reads(&actor);
    let single = actor.get(UNIT, &page[12]);
    let single_reads = delta(single_before, total_reads(&actor));
    assert_eq!(single, Some(TEST_DECISION));
    assert_eq!(
        single_reads.0, 0,
        "a playing-track lookup after the page reads nothing; reads={single_reads:?}"
    );
    assert_eq!(
        actor.track_lookups, 1,
        "the single-track path still makes one lookup"
    );
}

/// A page too wide for one read looks up only the rows on screen and leaves the rest of the page alone.
#[test]
fn a_page_too_wide_for_one_read_looks_up_only_the_screen_rows() {
    let scratch = Scratch::new("wide");
    let per_folder: usize = 6_000;
    let listing = split_page_listing(per_folder);
    let total_stat_bytes: u64 = listing.len() as u64 * 47;
    let (cache_root, page) = prepare_closed_store(&scratch, "wide", listing);
    let mut actor = open_page_actor(&cache_root, &page);
    let before = total_reads(&actor);
    let got = actor.get_page(UNIT, &page, Some((0, 10)));
    let reads = delta(before, total_reads(&actor));
    println!("wide page screen reads: {reads:?}");
    assert!(
        got[..10]
            .iter()
            .all(|decision| return *decision == Some(TEST_DECISION)),
        "the ten screen rows return their cached decisions"
    );
    assert!(
        got[per_folder..]
            .iter()
            .all(|decision| return decision.is_none()),
        "the other folder on the page is not read"
    );
    assert!(
        reads.1 < total_stat_bytes,
        "the screen read is smaller than the whole page; reads={reads:?} page={total_stat_bytes}"
    );
    assert_eq!(
        actor.track_lookups, 0,
        "the wide page path makes no per-track lookup"
    );
}

/// A page too wide for one read reads around its screen rows.
/// Scrolling into those rows then reads nothing more.
#[test]
fn a_wide_page_reads_two_screens_ahead_and_one_behind_then_further_scrolling_reads_again() {
    let scratch = Scratch::new("ahead");
    let listing = wide_folder_listing(WIDE_FOLDER_TRACKS);
    let (cache_root, page) = prepare_closed_store(&scratch, "ahead", listing);
    let mut actor = open_page_actor(&cache_root, &page);

    let screen_before = total_reads(&actor);
    let screen = actor.get_page(UNIT, &page, Some((AHEAD_FIRST_SCREEN, AHEAD_SCREEN_ROWS)));
    let screen_reads = delta(screen_before, total_reads(&actor));
    assert!(
        screen[AHEAD_FIRST_SCREEN..AHEAD_FIRST_SCREEN + AHEAD_SCREEN_ROWS]
            .iter()
            .all(|decision| return *decision == Some(TEST_DECISION)),
        "the screen rows return their cached decisions"
    );

    let ahead_before = total_reads(&actor);
    let _repeat = actor.get_page(UNIT, &page, Some((AHEAD_FIRST_SCREEN, AHEAD_SCREEN_ROWS)));
    let ahead_reads = delta(ahead_before, total_reads(&actor));

    let on_before = total_reads(&actor);
    let two_on = actor.get_page(UNIT, &page, Some((AHEAD_TWO_SCREENS_ON, AHEAD_SCREEN_ROWS)));
    let on_reads = delta(on_before, total_reads(&actor));
    assert!(
        two_on[AHEAD_TWO_SCREENS_ON..AHEAD_TWO_SCREENS_ON + AHEAD_SCREEN_ROWS]
            .iter()
            .all(|decision| return *decision == Some(TEST_DECISION)),
        "two screens on returns the read-ahead decisions"
    );

    let back_before = total_reads(&actor);
    let _back = actor.get_page(
        UNIT,
        &page,
        Some((AHEAD_ONE_SCREEN_BACK, AHEAD_SCREEN_ROWS)),
    );
    let back_reads = delta(back_before, total_reads(&actor));

    let past_before = total_reads(&actor);
    let _past = actor.get_page(UNIT, &page, Some((AHEAD_PAST_WINDOW, AHEAD_SCREEN_ROWS)));
    let past_reads = delta(past_before, total_reads(&actor));

    println!(
        "wide read ahead reads: screen={screen_reads:?} ahead={ahead_reads:?} two_on={on_reads:?} back={back_reads:?} past={past_reads:?}"
    );
    assert!(
        ahead_reads.0 > 0 || ahead_reads.1 > 0,
        "the read ahead read rows around the screen; reads={ahead_reads:?}"
    );
    assert_eq!(
        on_reads.0, 0,
        "scrolling two screens on reads nothing; reads={on_reads:?}"
    );
    assert_eq!(
        back_reads.0, 0,
        "scrolling one screen back reads nothing; reads={back_reads:?}"
    );
    assert!(
        past_reads.0 > 0 || past_reads.1 > 0,
        "scrolling past the read-ahead rows reads again; reads={past_reads:?}"
    );
}

/// A read-ahead request answers the rows around the screen and a scroll into them reads nothing.
#[test]
fn the_android_read_ahead_request_fills_the_rows_around_the_screen() {
    let scratch = Scratch::new("ahead-request");
    let listing = wide_folder_listing(WIDE_FOLDER_TRACKS);
    let (cache_root, page) = prepare_closed_store(&scratch, "ahead-request", listing);
    let mut actor = open_page_actor(&cache_root, &page);
    let _screen = actor.get_page(UNIT, &page, Some((AHEAD_FIRST_SCREEN, AHEAD_SCREEN_ROWS)));
    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    actor.queue_read_ahead(
        UNIT,
        &page,
        Some((AHEAD_FIRST_SCREEN, AHEAD_SCREEN_ROWS)),
        reply_tx,
    );
    let before = total_reads(&actor);
    while actor.has_pending_read_ahead() {
        actor.run_read_ahead_step();
    }
    let ahead_reads = delta(before, total_reads(&actor));
    let reply = reply_rx.recv().expect("read-ahead reply arrives");
    assert_eq!(reply.decisions.len(), WIDE_FOLDER_TRACKS);
    assert!(
        !reply.whole_page,
        "a page too wide for one read did not fit"
    );
    let ahead_start = AHEAD_FIRST_SCREEN + AHEAD_SCREEN_ROWS;
    assert!(
        reply.decisions[ahead_start..ahead_start + AHEAD_SCREEN_ROWS]
            .iter()
            .all(|decision| return *decision == Some(TEST_DECISION)),
        "the rows two screens ahead return their cached decisions"
    );
    assert!(
        ahead_reads.0 > 0 || ahead_reads.1 > 0,
        "the read-ahead request read the rows around the screen; reads={ahead_reads:?}"
    );
    let scroll_before = total_reads(&actor);
    let _two_on = actor.get_page(UNIT, &page, Some((AHEAD_TWO_SCREENS_ON, AHEAD_SCREEN_ROWS)));
    let scroll_reads = delta(scroll_before, total_reads(&actor));
    assert_eq!(
        scroll_reads.0, 0,
        "scrolling into the answered read-ahead rows reads nothing; reads={scroll_reads:?}"
    );
}
