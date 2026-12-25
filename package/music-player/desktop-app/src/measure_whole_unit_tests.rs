//! The locks of the private cache after changes of single files:
//! a renewal must cover the whole folder,
//! whatever part of it the sweep that asked was given.

/// Import the fixtures of the sweep tests,
/// which this module is a part of.
use super::*;

/// Files of the folder:
/// enough that one changed file leaves the locks open,
/// few enough that the changes of `CHANGES` files leave fewer than a lock's eight unchanged.
const FILES: usize = 12;
/// Single files changed one after the other.
const CHANGES: usize = 5;

/// A wave file of `samples` quiet samples,
/// which the sweep measures,
/// so the cache knows each track as it knows a real one.
fn wave(samples: usize) -> Vec<u8> {
    let data_bytes: u32 = u32::try_from(samples * 2).expect("the fixture is small");
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(data_bytes + 36).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&8000_u32.to_le_bytes());
    bytes.extend_from_slice(&16000_u32.to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for index in 0..samples {
        let sample: i16 = if index % 2 == 0 { 1000 } else { -1000 };
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    return bytes;
}

/// Give `path` a modification time of its own,
/// with a part of a second so the lock takes it whole.
fn set_time(
    path: &Path,
    seconds: u64,
) {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("the fixture track opens");
    file.set_modified(UNIX_EPOCH + Duration::new(seconds, 123_456_789))
        .expect("the fixture time is set");
}

/// A folder of `FILES` tracks of different lengths and fixed times.
fn folder(root: &Path) -> Vec<PathBuf> {
    std::fs::create_dir_all(root).expect("the fixture folder is made");
    let mut paths: Vec<PathBuf> = Vec::with_capacity(FILES);
    for index in 0..FILES {
        let path = root.join(format!("Track {index:02}.wav"));
        std::fs::write(&path, wave(800 + index * 7)).expect("the fixture track is written");
        set_time(&path, 1_700_000_000 + index as u64 * 1000);
        paths.push(path);
    }
    return paths;
}

/// Open the app:
/// a cache and the walk that lists the folder,
/// then the sweep over every track.
/// Whoever ends this run uses `close`,
/// not `drop`,
/// before the folder is opened again:
/// the cache saves on its own thread after the last handle is gone.
fn start(
    library_dir: &Path,
    cache_dir: &Path,
    paths: &[PathBuf],
) -> CacheHandle {
    let cache = CacheHandle::open_at(cache_dir.to_path_buf());
    scan_relock_root(library_dir, &cache);
    run_sweep_and_wait(&cache, paths.to_vec());
    wait_for_decisions(&cache, paths);
    return cache;
}

/// Whether the cache under `cache_dir` opens by the folder's sizes and times alone.
fn opens_by_time_locks(
    cache_dir: &Path,
    paths: &[PathBuf],
) -> bool {
    let listed: Vec<truepeak_core::PrivacyCacheListed> = paths
        .iter()
        .map(|path| {
            return crate::peakcache::listed_from_path(path).expect("fixture metadata is readable");
        })
        .collect();
    let mut library = truepeak_core::PrivacyCacheLibrary::open(
        cache_dir,
        crate::peakcache::cache_identity(),
        64 << 20,
        16 << 20,
    )
    .expect("the cache opens");
    let unlocked = library
        .unlock(&listed, truepeak_core::KeystoreAnswer::Lost, &mut |_| {
            return None;
        })
        .expect("the cache answers");
    return unlocked.opened == truepeak_core::PrivacyCacheOpened::TimeLock;
}

/// Changes while the app is open,
/// each looked at by a sweep of the changed file alone.
#[cfg(target_os = "linux")]
#[test]
fn single_changes_seen_while_open_leave_locks_that_open() {
    let root = relock_unique_root("whole-unit-open");
    let library_dir = root.join("library");
    let cache_dir = root.join("cache");
    let paths = folder(&library_dir);
    start(&library_dir, &cache_dir, &paths).close();
    for round in 0..CHANGES {
        let cache = start(&library_dir, &cache_dir, &paths);
        set_time(&paths[round], 1_800_000_000 + round as u64);
        cache.refresh_listings(std::slice::from_ref(&paths[round]));
        run_sweep_and_wait(&cache, vec![paths[round].clone()]);
        cache.close();
    }
    assert!(
        opens_by_time_locks(&cache_dir, &paths),
        "no lock opens the folder after {CHANGES} single changes seen while open"
    );
}

/// Changes while the app is closed,
/// each followed by a start.
#[cfg(target_os = "linux")]
#[test]
fn single_changes_between_starts_leave_locks_that_open() {
    let root = relock_unique_root("whole-unit-closed");
    let library_dir = root.join("library");
    let cache_dir = root.join("cache");
    let paths = folder(&library_dir);
    start(&library_dir, &cache_dir, &paths).close();
    for round in 0..CHANGES {
        set_time(&paths[round], 1_800_000_000 + round as u64);
        start(&library_dir, &cache_dir, &paths).close();
    }
    assert!(
        opens_by_time_locks(&cache_dir, &paths),
        "no lock opens the folder after {CHANGES} single changes between starts"
    );
}

/// A sweep after a change can name a file that did not change beside one that did,
/// as when a whole folder's permissions are set while one file is edited.
/// Here the unchanged one is the file with the smallest record,
/// so the part names the same folder of locks as the whole.
#[cfg(target_os = "linux")]
#[test]
fn a_sweep_of_part_of_the_folder_leaves_locks_that_open() {
    let root = relock_unique_root("whole-unit-part");
    let library_dir = root.join("library");
    let cache_dir = root.join("cache");
    let paths = folder(&library_dir);
    let cache = start(&library_dir, &cache_dir, &paths);
    let smallest: usize = (0..paths.len())
        .min_by_key(|index| {
            let row = crate::peakcache::listed_from_path(&paths[*index])
                .expect("fixture metadata is readable");
            let input = truepeak_core::cache_derive::stat_input(row.size, row.mtime_ns, &row.name);
            return truepeak_core::cache_record::derive(
                truepeak_core::cache_record::Kind::Stat,
                &RELOCK_TEST_SECRET,
                &input,
            )
            .id;
        })
        .expect("the fixture has files");
    let other: usize = (smallest + 1) % paths.len();
    set_time(&paths[other], 1_800_000_000);
    let part: Vec<PathBuf> = vec![paths[smallest].clone(), paths[other].clone()];
    cache.refresh_listings(&part);
    run_sweep_and_wait(&cache, part);
    cache.close();
    assert!(
        opens_by_time_locks(&cache_dir, &paths),
        "no lock opens the folder after a sweep of two of its files"
    );
}

/// A first run with a keystore that keeps nothing,
/// as a Keychain that refuses the key leaves it for the next start:
/// the sweep over `paths`,
/// returning once its writes are done.
fn run_without_keystore(
    library_dir: &Path,
    cache_dir: &Path,
    paths: &[PathBuf],
) -> CacheHandle {
    let cache = CacheHandle::open_at_with_answer(
        cache_dir.to_path_buf(),
        truepeak_core::KeystoreAnswer::Lost,
        crate::peakcache_events::noop_keystore_notice_sink(),
    );
    scan_relock_root(library_dir, &cache);
    run_sweep_and_wait(&cache, paths.to_vec());
    wait_for_decisions(&cache, paths);
    cache.wait_for_writes();
    return cache;
}

/// Without a keystore only the locks open the cache again,
/// and a lock is made of eight files,
/// so a smaller folder that stays the same is measured again.
#[cfg(target_os = "linux")]
#[test]
fn without_a_keystore_the_locks_open_from_eight_files_up() {
    let fewest: usize = truepeak_core::cache_locks::K;
    for count in [fewest / 2, fewest - 1, fewest, FILES] {
        let root = relock_unique_root(&format!("refused-{count}"));
        let library_dir = root.join("library");
        let cache_dir = root.join("cache");
        let mut paths = folder(&library_dir);
        for gone in paths.split_off(count) {
            std::fs::remove_file(gone).expect("the extra fixture track is removed");
        }
        run_without_keystore(&library_dir, &cache_dir, &paths).close();
        assert_eq!(
            opens_by_time_locks(&cache_dir, &paths),
            count >= fewest,
            "{count} files"
        );
    }
}

/// A quit that comes while the locks are not built yet,
/// and with the levels not saved yet,
/// leaves both on the disk:
/// the process ends right after it,
/// and nothing else waits for the cache's thread.
#[cfg(target_os = "linux")]
#[test]
fn a_quit_leaves_the_levels_and_the_locks_that_were_still_to_be_written() {
    crate::session::disposable_session_path();
    let root = relock_unique_root("quit");
    let library_dir = root.join("library");
    let cache_dir = root.join("cache");
    let paths = folder(&library_dir);
    let cache = CacheHandle::open_at_with_answer(
        cache_dir.clone(),
        truepeak_core::KeystoreAnswer::Lost,
        crate::peakcache_events::noop_keystore_notice_sink(),
    );
    scan_relock_root(&library_dir, &cache);
    let engine = crate::engine::Engine::spawn_with_cache_and_audio(
        |_update| {},
        cache.clone(),
        |_worker| {
            return Err(crate::error::PlayerError::Audio(
                "no device in this test".to_string(),
            ));
        },
    );
    let decision = truepeak_core::Decision {
        gain: 0.5,
        kind: truepeak_core::DecisionKind::FullScanExact,
        measured_peak: 1.2,
        duration_secs: 200.0,
    };
    // The order a sweep leaves them in, held so that none of it has run when the quit comes.
    let release = cache.hold_actor_for_test();
    for path in &paths {
        cache.upsert_path(path, decision.clone());
    }
    cache.relock_unit(&paths);
    let held = thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        drop(release);
    });
    engine.quit();
    // Nothing of the first cache is closed here: this is the disk as the process would leave it.
    assert!(
        opens_by_time_locks(&cache_dir, &paths),
        "the quit left no lock that opens the folder"
    );
    let mut library = truepeak_core::PrivacyCacheLibrary::open(
        &cache_dir,
        crate::peakcache::cache_identity(),
        64 << 20,
        16 << 20,
    )
    .expect("the cache opens");
    let listed: Vec<truepeak_core::PrivacyCacheListed> = paths
        .iter()
        .map(|path| {
            return crate::peakcache::listed_from_path(path).expect("fixture metadata is readable");
        })
        .collect();
    library
        .unlock(&listed, truepeak_core::KeystoreAnswer::Lost, &mut |_| {
            return None;
        })
        .expect("the cache answers");
    let (found, _clusters) = library
        .lookup_page(&listed)
        .expect("the levels are looked up");
    held.join().expect("the hold ends");
    assert!(
        found.iter().all(Option::is_some),
        "the quit left levels unsaved: {found:?}"
    );
}

/// The variable that tells the child run its folder.
const CHILD_ROOT: &str = "MUSIC_PLAYER_TEST_SIGTERM_ROOT";

/// The run the SIGTERM test starts as a process of its own and ends by the signal.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "run by the SIGTERM test as a process of its own"]
fn a_run_that_waits_for_the_signal() {
    let Some(root) = std::env::var_os(CHILD_ROOT).map(PathBuf::from) else {
        return;
    };
    let library_dir = root.join("library");
    let paths = folder(&library_dir);
    let _cache = run_without_keystore(&library_dir, &root.join("cache"), &paths);
    std::fs::write(root.join("written"), b"").expect("the mark is written");
    thread::sleep(Duration::from_secs(60));
}

/// The locks of a run ended by SIGTERM are on the disk:
/// they are written at the renewal,
/// not held until the app closes.
#[cfg(target_os = "linux")]
#[test]
fn a_run_ended_by_sigterm_had_written_the_locks() {
    use std::os::unix::process::ExitStatusExt;

    let root = relock_unique_root("sigterm");
    let test_binary = std::env::current_exe().expect("the test binary is known");
    let mut child = std::process::Command::new(test_binary)
        .args([
            "--exact",
            "measure::tests::whole_unit::a_run_that_waits_for_the_signal",
            "--ignored",
        ])
        .env(CHILD_ROOT, &root)
        .spawn()
        .expect("the run starts");
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while !root.join("written").exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "the run did not write in time"
        );
        thread::sleep(Duration::from_millis(20));
    }
    let sent = std::process::Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .expect("kill runs");
    assert!(sent.success(), "the signal is sent");
    let ended = child.wait().expect("the run ends");
    assert_eq!(ended.signal(), Some(15), "the run ended by the signal");
    let library_dir = root.join("library");
    let paths: Vec<PathBuf> = (0..FILES)
        .map(|index| return library_dir.join(format!("Track {index:02}.wav")))
        .collect();
    assert!(
        opens_by_time_locks(&root.join("cache"), &paths),
        "the locks were written"
    );
}
