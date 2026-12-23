//! Host tests of early folder time-lock attempts reported while Android lists the library.
//!
//! What:
//! Each test seeds a closed multi-folder store with both time and Opus locks,
//! drives the actor with a keystore that does not answer yet,
//! and reports folders one at a time as the listing would.
//! Why:
//! a folder lock must open the cache before the last folder is listed,
//! a folder with too few files must change nothing,
//! and an open cache must stop further lock work.

/// Import the actor state and shared types from the parent module.
use super::*;
/// Import the Android cache identity used to seed and reopen test stores.
use crate::service_run::android_identity;
/// Import the quiet keystore source and no-worker sink for the locked test actor.
use crate::service_keystore::{
    KeystoreSource,
    noop_answer_sink,
};
/// Import the Android view payload type used to register an index-listed view.
use crate::service_views::ViewPayload;
/// Import filesystem and path types for the throwaway cache folder.
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
/// Import the shared keystore answer,
/// retry clock and privacy-cache types the test drives.
use truepeak_core::{
    Decision,
    DecisionKind,
    KeystoreAnswer,
    KeystoreRetryClock,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    PrivacyCacheOpened,
};

/// Unit identity standing in for the media library's external volume.
const UNIT: &str = "external_primary";
/// Number of tracks each invented album folder holds.
const TRACKS_PER_ALBUM: usize = 10;
/// Number of invented album folders in the library.
const ALBUMS: usize = 5;
/// Secret generation one is seeded with.
const SEED_SECRET: [u8; 32] = [0x77_u8; 32];
/// Index among all seeded rows whose measurement the early unlock makes readable.
const MEASURED_ROW: usize = TRACKS_PER_ALBUM;
/// Base whole-second modification time shared by the seeded rows.
const BASE_MTIME_NS: i128 = 1_650_000_000_000_000_000;
/// Spacing between consecutive rows' modification times.
const MTIME_STEP_NS: i128 = 2_000_000_000;
/// A non-multiple of the fifteen-minute shift step,
/// so changed files miss their locks.
const STALE_SHIFT_NS: i128 = 60_000_000_000;
/// Fraction of a second added to a seeded row so its modification time is not a whole second.
const FRACTION_NS: i128 = 123_456_789;
/// Nanoseconds in one whole second,
/// used to cut times the way Android's media index reports them.
const WHOLE_SECOND_NS: i128 = 1_000_000_000;
/// Exact decision stored with the measured row.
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
            .join(format!("service-folder-locks-{label}-{}", std::process::id()));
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

/// Build one album folder's metadata rows with distinct sizes and whole-second times.
fn album_rows(album: usize) -> Vec<PrivacyCacheListed> {
    let mut rows: Vec<PrivacyCacheListed> = Vec::with_capacity(TRACKS_PER_ALBUM);
    for track in 0..TRACKS_PER_ALBUM {
        let ordinal = album * TRACKS_PER_ALBUM + track;
        rows.push(PrivacyCacheListed {
            folder: vec![format!("Album {album}")],
            name: format!("track-{track:02}.mp3"),
            size: 3_000_000 + ordinal as u64,
            mtime_ns: BASE_MTIME_NS + ordinal as i128 * MTIME_STEP_NS,
            btime_ns: None,
        });
    }
    return rows;
}

/// Cut one row's time down to its whole second,
/// as the index listing reports it.
fn whole_second_row(listed: &PrivacyCacheListed) -> PrivacyCacheListed {
    return PrivacyCacheListed {
        mtime_ns: listed.mtime_ns - listed.mtime_ns.rem_euclid(WHOLE_SECOND_NS),
        ..listed.clone()
    };
}

/// Count the generation directories under one cache root.
fn generation_count(cache_dir: &Path) -> usize {
    let mut count: usize = 0;
    let Ok(entries) = fs::read_dir(cache_dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with("gen-") {
            count += 1;
        }
    }
    return count;
}

/// Seed one cache generation with a secret,
/// one measurement and locks for every album folder and the unit root.
fn seed_cache(
    cache_root: &Path,
    rows: &[PrivacyCacheListed],
) {
    let mut library = PrivacyCacheLibrary::open(cache_root, android_identity(), 16 << 20, 4 << 20)
        .expect("seeded cache opens");
    let unlocked = library
        .unlock(rows, KeystoreAnswer::Opened(SEED_SECRET), &mut |_| return None)
        .expect("seeded cache unlocks");
    assert_eq!(unlocked.opened, PrivacyCacheOpened::Keystore);
    let measured: [PrivacyCacheListed; 1] = [rows[MEASURED_ROW].clone()];
    let clusters = library.clusters(&measured);
    library.put_measurement(
        &measured,
        &clusters,
        0,
        0x4242_u128,
        TEST_DECISION,
        0,
    );
    let fresh = vec![true; rows.len()];
    let contents = vec![None; rows.len()];
    library
        .relock(rows, &fresh, &contents)
        .expect("seeded time locks are written");
    library.save().expect("seeded generation is saved");
}

/// Open one actor whose quiet keystore source never answers yet.
fn locked_actor(cache_root: &Path) -> ActorState {
    let library = PrivacyCacheLibrary::open(cache_root, android_identity(), 16 << 20, 4 << 20)
        .expect("test cache reopens");
    return ActorState::new(
        Some(library),
        KeystoreAnswer::Unreachable,
        false,
        KeystoreSource::constant(KeystoreAnswer::Unreachable),
        KeystoreRetryClock::manual(),
        noop_answer_sink(),
    );
}

/// A library of many folders whose keystore does not answer opens with the first folder that carries a lock,
/// before the last folder is listed.
#[test]
fn a_locked_keystore_opens_on_the_first_folder_carrying_a_lock_before_the_last_is_listed() {
    let scratch = Scratch::new("early-open");
    let cache_root = scratch.path().join("peak-cache");
    let albums: Vec<Vec<PrivacyCacheListed>> = (0..ALBUMS).map(album_rows).collect();
    let all_rows: Vec<PrivacyCacheListed> = albums.iter().flatten().cloned().collect();
    seed_cache(&cache_root, &all_rows);
    let mut actor = locked_actor(&cache_root);

    // What:     A folder with too few files opens nothing and leaves the store closed.
    // Why:      A listing must report small folders without the lock code doing harm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // actor.tryFolderLocksReport(["Small"], tooSmall);
    // assert(!actor.unlocked);
    // ```
    let too_small: Vec<PrivacyCacheListed> = albums[0][..3].to_vec();
    actor.try_folder_locks_report(&["Small".to_owned()], &too_small);
    assert!(!actor.unlocked, "a folder with too few files opens nothing");

    // What:     A folder whose files changed does not open the store either.
    // Why:      Listing order must reach the first folder whose lock still matches the stored one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stale = rows.map(r => ({ ...r, mtimeNs: r.mtimeNs + SHIFT }));
    // actor.tryFolderLocksReport(["Album 0"], stale);
    // assert(!actor.unlocked);
    // ```
    let stale: Vec<PrivacyCacheListed> = albums[0]
        .iter()
        .map(|listed| {
            return PrivacyCacheListed {
                mtime_ns: listed.mtime_ns + STALE_SHIFT_NS,
                ..listed.clone()
            };
        })
        .collect();
    actor.try_folder_locks_report(&["Album 0".to_owned()], &stale);
    assert!(!actor.unlocked, "a folder whose files changed opens nothing");

    // What:     The second album's lock opens the store while later folders are still unlisted.
    // Why:      The cache opens during the listing instead of after its last folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // actor.tryFolderLocksReport(["Album 1"], albums[1]);
    // assert(actor.unlocked && actor.opened === "timeLock");
    // ```
    actor.try_folder_locks_report(&["Album 1".to_owned()], &albums[1]);
    assert!(actor.unlocked, "the first matching folder lock opens the store");
    assert_eq!(actor.opened, Some(PrivacyCacheOpened::TimeLock));
    assert_eq!(
        actor.pending_reseal,
        Some(SEED_SECRET),
        "an early lock opening queues the same reseal a late one does"
    );

    // What:     The measured row of the folder just listed is readable from the now-open cache.
    // Why:      Tracks listed so far have their levels as soon as a folder lock opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertEq(actor.get("external_primary", albums[1][0]), TEST_DECISION);
    // ```
    assert_eq!(
        actor.get(UNIT, &albums[1][0]),
        Some(TEST_DECISION),
        "the now-open cache answers the listed track's level"
    );

    // What:     Report every remaining folder, including the last one, and count attempts.
    // Why:      An open cache must not try any more folder locks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = actor.folder_lock_attempts;
    // for (let a = 2; a < ALBUMS; a++) actor.tryFolderLocksReport([`Album ${a}`], albums[a]);
    // assertEq(actor.folder_lock_attempts, before);
    // ```
    let attempts_after_open: usize = actor.folder_lock_attempts;
    for (album, rows) in albums.iter().enumerate().skip(2) {
        actor.try_folder_locks_report(&[format!("Album {album}")], rows);
    }
    assert_eq!(
        actor.folder_lock_attempts, attempts_after_open,
        "an open cache is not asked again"
    );
}

/// A folder with too few files opens nothing and does no harm.
#[test]
fn a_folder_with_too_few_files_opens_nothing_and_does_no_harm() {
    let scratch = Scratch::new("few-files");
    let cache_root = scratch.path().join("peak-cache");
    let albums: Vec<Vec<PrivacyCacheListed>> = (0..ALBUMS).map(album_rows).collect();
    let all_rows: Vec<PrivacyCacheListed> = albums.iter().flatten().cloned().collect();
    seed_cache(&cache_root, &all_rows);
    let mut actor = locked_actor(&cache_root);
    let too_small: Vec<PrivacyCacheListed> = albums[0][..3].to_vec();
    actor.try_folder_locks_report(&["Album 0".to_owned()], &too_small);
    assert!(!actor.unlocked, "three files carry no folder lock");
    assert_eq!(actor.opened, None);
    assert_eq!(actor.pending_reseal, None);
    assert_eq!(actor.folder_lock_attempts, 1, "the folder was asked once");
    actor.try_folder_locks_report(&["Album 0".to_owned()], &too_small);
    assert!(!actor.unlocked, "a repeated small folder still opens nothing");
    assert_eq!(actor.folder_lock_attempts, 2, "the repeated ask was counted and did no harm");
}

/// A cache that is open is not asked again.
#[test]
fn an_open_cache_is_not_asked_again() {
    let scratch = Scratch::new("open-not-asked");
    let cache_root = scratch.path().join("peak-cache");
    let albums: Vec<Vec<PrivacyCacheListed>> = (0..ALBUMS).map(album_rows).collect();
    let all_rows: Vec<PrivacyCacheListed> = albums.iter().flatten().cloned().collect();
    seed_cache(&cache_root, &all_rows);
    let mut actor = locked_actor(&cache_root);
    actor.try_folder_locks_report(&["Album 0".to_owned()], &albums[0]);
    assert!(actor.unlocked, "the first album opens the store");
    let attempts_after_open: usize = actor.folder_lock_attempts;
    actor.try_folder_locks_report(&["Album 1".to_owned()], &albums[1]);
    actor.try_folder_locks_report(&[], &all_rows);
    assert_eq!(
        actor.folder_lock_attempts, attempts_after_open,
        "neither a subfolder nor the root asks the open cache again"
    );
}

/// A cache written under millisecond times opens from the walk after an index listing with whole seconds registered
/// first,
/// starts no new generation before the walk ends,
/// and measures no track again.
#[test]
fn an_index_listing_with_whole_seconds_then_the_walk_with_milliseconds_opens_without_remeasuring() {
    let scratch = Scratch::new("index-then-walk");
    let cache_root = scratch.path().join("peak-cache");
    let albums_ms: Vec<Vec<PrivacyCacheListed>> = (0..ALBUMS)
        .map(|album| {
            return album_rows(album)
                .into_iter()
                .map(|listed| {
                    return PrivacyCacheListed {
                        mtime_ns: listed.mtime_ns + FRACTION_NS,
                        ..listed
                    };
                })
                .collect();
        })
        .collect();
    let all_ms: Vec<PrivacyCacheListed> = albums_ms.iter().flatten().cloned().collect();
    seed_cache(&cache_root, &all_ms);
    let mut actor = locked_actor(&cache_root);
    let index_rows: Vec<PrivacyCacheListed> = all_ms.iter().map(whole_second_row).collect();
    let payload = ViewPayload {
        unit: UNIT.to_owned(),
        listed: index_rows.clone(),
        uris: vec![String::new(); index_rows.len()],
        pages: vec!["folder:Album".to_owned(); index_rows.len()],
        opener: None,
    };
    assert!(!actor.register_view(payload), "the whole-second index view opens no lock");
    assert_eq!(generation_count(&cache_root), 1, "no new generation starts on the index listing");
    assert!(!actor.unlocked, "the cache stays closed while the index listing is alone");
    actor.try_folder_locks_report(&["Album 1".to_owned()], &albums_ms[1]);
    assert!(actor.unlocked, "the walk's millisecond folder times open the old store");
    assert_eq!(actor.opened, Some(PrivacyCacheOpened::TimeLock));
    assert_eq!(generation_count(&cache_root), 1, "the walk opened the existing generation");
    assert_eq!(
        actor.get(UNIT, &albums_ms[1][0]),
        Some(TEST_DECISION),
        "the opened cache still answers the old measurement"
    );
}
