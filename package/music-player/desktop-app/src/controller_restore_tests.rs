//! Restore tests for the desktop player.
//! Pulled in by `#[cfg(test)] #[path = "controller_restore_tests.rs"] mod restore_tests;` at the bottom of `src/controller.rs`.
//! What:
//! They drive the real engine with a saved session.
//! The rest walk is held back by the scan pause.
//! Why:
//! The saved track must be ready before the rest of the opened folder is walked.
//! The wait must not grow with the size of the tree.

use crate::command::{
    Command,
    PlaybackMode,
    Update,
};
use crate::controller::Controller;
use crate::engine::Engine;
use crate::error::PlayerError;
use crate::peakcache::CacheHandle;
/// Imports the restore worker event type the order tests replay.
/// What:
///     `RestoreEvent` is one message from the restore walk or keystore worker to the controller.
/// Why:
///     the order test collects the real worker events and feeds them back with the walk's end before the keystore's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RestoreEvent } from "./controller_restore";
/// ```
use super::controller_restore::RestoreEvent;
use truepeak_core::{
    KeystoreAnswer,
    KeystoreNoticeDecider,
    KeystoreNoticeEvent,
};
/// What:
///     `use ringbuf::traits::{Consumer, Split};` brings the ring buffer's two traits.
///     `Split` makes a single ring into a write end and a read end;
///     `Consumer` is the read end's `try_pop`.
/// Why:
///     The new volume test reads back the samples the controller pushed into a ring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createRing, type Consumer, type Split } from 'ringbuf';
/// ```
use ringbuf::traits::{
    Consumer,
    Split,
};
use std::path::{
    Path,
    PathBuf,
};
use std::sync::mpsc;
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// Unique test root under the build scratch folder.
fn test_root(tag: &str) -> PathBuf {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after the Unix epoch")
        .as_nanos();
    return crate::test_scratch::scratch_root().join(format!(
        "music-player-restore-{}-{nanos}-{tag}",
        std::process::id()
    ));
}

/// Count of files in the rest folder.
/// The count makes the walk report a batch and pause before the saved page.
const REST_FILES: usize = 5001;
/// How long the walk pauses after the rest batch in milliseconds.
const REST_PAUSE_MS: u64 = 3000;
/// Bound on the saved track becoming ready while that pause runs.
const READY_LIMIT_MS: u64 = 1500;

/// Fill the folder that pauses the scan before it reaches the saved track.
/// The walk needs distinct names only.
/// Linking all of them to one file exceeded the Windows link limit before either restore test started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(folder, { recursive: true });
/// for (let n = 0; n < REST_FILES; n++)
///   writeFileSync(join(folder, String(n).padStart(5, "0") + ".mp3"), "x");
/// ```
fn write_rest_tracks(folder: &Path) {
    std::fs::create_dir_all(folder).expect("the rest fixture folder is created");
    for number in 0..REST_FILES {
        let path: PathBuf = folder.join(format!("{number:05}.mp3"));
        std::fs::write(path, b"x").expect("the rest fixture file is written");
    }
}

#[test]
fn a_restore_loads_the_saved_track_before_the_rest_of_the_tree_is_walked() {
    crate::session::disposable_session_path();
    let root: PathBuf = test_root("early");
    write_rest_tracks(&root.join("A Rest"));
    let page_dir: PathBuf = root.join("Z Album");
    std::fs::create_dir_all(&page_dir).expect("the saved track's folder is created");
    let saved_track: PathBuf = page_dir.join("track.flac");
    std::fs::copy("fixture/tone.flac", &saved_track).expect("the saved track fixture is copied");
    let cache_path: PathBuf = crate::test_scratch::scratch_root().join(format!(
        "mp-restore-cache-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("the clock is after the Unix epoch")
            .as_nanos()
    ));

    // The scan pause holds the rest folder's walk after its batch; nextest runs
    // each test in its own process, so the variable cannot slow another test.
    unsafe {
        std::env::set_var(crate::scan_stream::SCAN_PAUSE_ENV, REST_PAUSE_MS.to_string());
    }
    let (updates_tx, updates_rx) = mpsc::channel::<Update>();
    let engine = Engine::spawn_with_cache_and_audio(
        move |update| {
            let _ = updates_tx.send(update);
        },
        CacheHandle::open_at(cache_path.clone()),
        move |_worker| {
            return Err(PlayerError::Audio("no audio device in this test".to_string()));
        },
    );
    let started: Instant = Instant::now();
    engine.send(Command::Restore {
        root: root.clone(),
        selected: Some(saved_track.clone()),
        position: 0.2,
        playback_mode: PlaybackMode::InOrder,
    });
    let deadline: Instant = started + Duration::from_secs(10);
    let mut paused: bool = false;
    let mut ready_at: Option<Duration> = None;
    while Instant::now() < deadline {
        let remaining: Duration = deadline.saturating_duration_since(Instant::now());
        let update: Update = match updates_rx.recv_timeout(remaining) {
            Ok(update) => update,
            Err(_) => break,
        };
        match update {
            Update::Playing(false) => paused = true,
            Update::Position(secs) if (secs - 0.2).abs() < 0.05 => {
                ready_at = Some(started.elapsed());
                break;
            }
            _ => {}
        }
    }
    unsafe {
        std::env::remove_var(crate::scan_stream::SCAN_PAUSE_ENV);
    }
    let ready: Duration = ready_at.expect("the saved track became ready at its saved position");
    assert!(paused, "the restored track is paused");
    assert!(
        ready < Duration::from_millis(READY_LIMIT_MS),
        "the saved track became ready after {ready:?}, while the rest walk holds for {REST_PAUSE_MS} ms"
    );
    drop(engine);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&cache_path);
}

/// Builds a silent controller that records update tags.
fn recording_controller(cache: CacheHandle) -> (Controller, mpsc::Receiver<String>) {
    let (log, log_rx) = mpsc::channel::<String>();
    let controller = Controller::new(
        Box::new(move |update| {
            let tag = match update {
                Update::Queue(names) => format!("queue:{}", names.join("|")),
                Update::Reconciled {
                    index,
                    names,
                    ..
                } => format!("reconciled:{index:?}:{}", names.join("|")),
                Update::NowPlaying {
                    index,
                    ..
                } => format!("now:{index:?}"),
                Update::Position(secs) => format!("position:{secs:.3}"),
                Update::Playing(on) => format!("playing:{on}"),
                _ => return,
            };
            let _ = log.send(tag);
        }),
        None,
        cache,
    );
    return (controller, log_rx);
}

/// Polls until the background restore finishes.
/// The wait is bounded by a deadline.
fn wait_for_restore(controller: &mut Controller) {
    let deadline = Instant::now() + Duration::from_secs(10);
    // The walk can end before the keystore answers; the first album's notice then waits for that answer.
    while (controller.restore_run.is_some() || controller.restore_notice_wait.is_some()) && Instant::now() < deadline {
        controller.poll_restore_events();
        std::thread::sleep(Duration::from_millis(5));
    }
    controller.poll_restore_events();
    assert!(controller.restore_run.is_none(), "the restore walk finished");
    assert!(controller.restore_notice_wait.is_none(), "the keystore answered after the walk ended");
}

/// Polls until the saved track's sealed name was opened.
/// The walk can end before the cache has opened the name,
/// and the engine then takes the answer on a later turn.
/// The wait is bounded by a deadline.
fn wait_for_sealed_selection(controller: &mut Controller) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while (controller.selection_open.is_some() || controller.folder_questions.sealed_ask.is_some())
        && Instant::now() < deadline
    {
        controller.poll_private_listing();
        controller.poll_sealed_names();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(controller.selection_open.is_none(), "the sealed name was opened");
}

/// Writes a saved track fixture at `relative` below `root`.
fn put_track(root: &std::path::Path, relative: &str) -> PathBuf {
    let path = root.join(relative);
    std::fs::create_dir_all(path.parent().expect("a track has a folder"))
        .expect("the fixture folder is created");
    std::fs::copy("fixture/tone.flac", &path).expect("the fixture is copied");
    return path;
}

#[test]
fn a_sealed_selection_opens_from_the_keystore_and_loads_at_its_position() {
    crate::session::disposable_session_path();
    let root = test_root("sealed");
    let _a = put_track(&root, "A/rest.flac");
    let saved = put_track(&root, "Z Album/track.flac");
    let cache_path = test_root("sealed-cache");
    let cache = CacheHandle::open_at(cache_path.clone());
    assert!(cache.unlock_keystore(), "the test secret unlocked the cache");
    let sealed = cache
        .seal_selected(std::path::Path::new("Z Album/track.flac"))
        .expect("the relative selected path sealed");
    let session = crate::session::Session {
        source_root: Some(root.clone()),
        selected: None,
        selected_sealed: Some(sealed),
        position_secs: 0.2,
        playback_mode: PlaybackMode::InOrder,
        ..crate::session::Session::default()
    };
    session.save().expect("the test session is saved");
    let (mut controller, log) = recording_controller(cache);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 0.2,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_for_restore(&mut controller);
    wait_for_sealed_selection(&mut controller);
    assert_eq!(controller.queue.current_path(), Some(&saved));
    assert!(!controller.playing);
    assert!((controller.audible_secs() - 0.2).abs() < 0.05);
    let updates: Vec<String> = log.try_iter().collect();
    assert!(
        updates.iter().any(|text| return text == "position:0.200"),
        "the saved position was announced: {updates:?}"
    );
    drop(controller);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&cache_path);
}

#[test]
fn the_page_listed_first_is_placed_back_in_walk_order_for_the_queue() {
    let root = test_root("order");
    let a = put_track(&root, "A/1.flac");
    let m = put_track(&root, "M/1.flac");
    let saved = put_track(&root, "Z/track.flac");
    let cache_path = test_root("order-cache");
    let cache = CacheHandle::open_at(cache_path.clone());
    let (mut controller, _log) = recording_controller(cache);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: Some(saved.clone()),
        position: 0.2,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_for_restore(&mut controller);
    assert_eq!(controller.queue.tracks(), &[a, m, saved.clone()]);
    assert_eq!(controller.queue.current_path(), Some(&saved));
    assert!(!controller.playing);
    assert!((controller.audible_secs() - 0.2).abs() < 0.05);
    drop(controller);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&cache_path);
}

/// A saved track that lies in a trash folder is not listed first,
/// nor at all.
#[test]
fn a_restore_does_not_list_a_saved_track_that_lies_in_a_trash_folder() {
    let root = test_root("trash-saved");
    let kept = put_track(&root, "A/1.flac");
    let saved = put_track(&root, ".Trash-1000/files/old.flac");
    let cache_path = test_root("trash-saved-cache");
    let cache = CacheHandle::open_at(cache_path.clone());
    let (mut controller, _log) = recording_controller(cache);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: Some(saved),
        position: 0.2,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_for_restore(&mut controller);
    assert_eq!(controller.queue.tracks(), &[kept]);
    assert_eq!(controller.queue.current_path(), None);
    drop(controller);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&cache_path);
}

#[test]
fn without_a_keystore_the_saved_track_is_loaded_before_the_walk_ends() {
    let root = test_root("no-keystore");
    let _a = put_track(&root, "A/1.flac");
    let saved = put_track(&root, "Z/track.flac");
    let (mut controller, _log) = recording_controller(CacheHandle::open_degraded());
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: Some(saved.clone()),
        position: 0.2,
        playback_mode: PlaybackMode::InOrder,
    });
    assert!(controller.restore_run.is_some());
    assert_eq!(
        controller.queue.current_path(),
        Some(&saved),
        "a track named in clear waits for neither the keystore nor the walk"
    );
    wait_for_restore(&mut controller);
    assert_eq!(controller.queue.current_path(), Some(&saved));
    assert_eq!(controller.queue.tracks().len(), 2);
    assert!(!controller.playing);
    assert!((controller.audible_secs() - 0.2).abs() < 0.05);
    drop(controller);
    let _ = std::fs::remove_dir_all(&root);
}

/// Secret the seeded store uses,
/// different from `CacheHandle::open_at`'s test keystore secret.
const SEED_SECRET: [u8; 32] = [0x11_u8; 32];
/// Tracks in the first album folder,
/// enough for that subfolder to hold a time lock (`MIN_FILES` is 8).
const LOCK_ALBUM_FILES: usize = 9;

/// Builds the listing rows for `album_dir`'s audio files as direct children of the opened folder.
fn locked_album_listing(album_dir: &Path) -> Vec<truepeak_core::PrivacyCacheListed> {
    let folder_name: String = album_dir
        .file_name()
        .expect("the album folder has a name")
        .to_string_lossy()
        .into_owned();
    let mut listed: Vec<truepeak_core::PrivacyCacheListed> = Vec::new();
    for entry in std::fs::read_dir(album_dir).expect("the album folder is readable") {
        let path: PathBuf = entry.expect("the album entry is readable").path();
        let name: String = match path.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => continue,
        };
        let meta = std::fs::metadata(&path).expect("the album track's metadata is readable");
        let modified = meta.modified().expect("the album track has a modified time");
        listed.push(truepeak_core::PrivacyCacheListed {
            folder: vec![folder_name.clone()],
            name,
            size: meta.len(),
            mtime_ns: crate::peakcache::system_time_ns(modified),
            btime_ns: meta.created().ok().map(crate::peakcache::system_time_ns),
        });
    }
    return listed;
}

/// Seeds an encrypted store whose only secret is held by `album_dir`'s time lock,
/// and returns the hex sealed selection for `sealed_relative`.
fn seed_cache_with_album_lock(
    cache_path: &Path,
    album_dir: &Path,
    sealed_relative: &[u8],
) -> String {
    let mut library = truepeak_core::PrivacyCacheLibrary::open(
        cache_path,
        crate::peakcache::cache_identity(),
        16 << 20,
        4 << 20,
    )
    .expect("the seeded store opens");
    let listed = locked_album_listing(album_dir);
    let unlocked = library
        .unlock(&listed, truepeak_core::KeystoreAnswer::Opened(SEED_SECRET), &mut |_| return None)
        .expect("the seeded store unlocks with its keystore secret");
    assert_eq!(unlocked.opened, truepeak_core::PrivacyCacheOpened::Keystore);
    let fresh: Vec<bool> = vec![true; listed.len()];
    let contents: Vec<Option<u128>> = vec![None; listed.len()];
    library
        .relock(&listed, &fresh, &contents)
        .expect("the album time locks are written");
    let sealed = library
        .seal_session_selected(sealed_relative)
        .expect("the selected relative path seals under the seeded secret");
    return crate::peakcache::encode_hex(&sealed);
}

#[test]
fn a_restore_without_a_keystore_loads_the_saved_track_when_a_listed_folders_lock_opens() {
    crate::session::disposable_session_path();
    let root: PathBuf = test_root("lock-early");
    let album_dir: PathBuf = root.join("A Album");
    std::fs::create_dir_all(&album_dir).expect("the lock album folder is created");
    for number in 0..LOCK_ALBUM_FILES {
        std::fs::copy(
            "fixture/tone.flac",
            album_dir.join(format!("track_{number:02}.flac")),
        )
        .expect("the lock album track is copied");
    }
    write_rest_tracks(&root.join("B Rest"));
    let page_dir: PathBuf = root.join("Z Album");
    std::fs::create_dir_all(&page_dir).expect("the saved track's folder is created");
    let saved_track: PathBuf = page_dir.join("track.flac");
    std::fs::copy("fixture/tone.flac", &saved_track).expect("the saved track fixture is copied");
    let cache_path: PathBuf = test_root("lock-early-cache");
    let sealed_hex: String =
        seed_cache_with_album_lock(&cache_path, &album_dir, b"Z Album/track.flac");
    let session = crate::session::Session {
        source_root: Some(root.clone()),
        selected: None,
        selected_sealed: Some(sealed_hex),
        position_secs: 0.2,
        playback_mode: PlaybackMode::InOrder,
        ..crate::session::Session::default()
    };
    session.save().expect("the test session is saved");

    unsafe {
        std::env::set_var(crate::scan_stream::SCAN_PAUSE_ENV, REST_PAUSE_MS.to_string());
    }
    let (updates_tx, updates_rx) = mpsc::channel::<Update>();
    let engine = Engine::spawn_with_cache_and_audio(
        move |update| {
            let _ = updates_tx.send(update);
        },
        CacheHandle::open_at(cache_path.clone()),
        move |_worker| {
            return Err(PlayerError::Audio("no audio device in this test".to_string()));
        },
    );
    let started: Instant = Instant::now();
    engine.send(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 0.2,
        playback_mode: PlaybackMode::InOrder,
    });
    let deadline: Instant = started + Duration::from_secs(10);
    let mut paused: bool = false;
    let mut ready_at: Option<Duration> = None;
    while Instant::now() < deadline {
        let remaining: Duration = deadline.saturating_duration_since(Instant::now());
        let update: Update = match updates_rx.recv_timeout(remaining) {
            Ok(update) => update,
            Err(_) => break,
        };
        match update {
            Update::Playing(false) => paused = true,
            Update::Position(secs) if (secs - 0.2).abs() < 0.05 => {
                ready_at = Some(started.elapsed());
                break;
            }
            _ => {}
        }
    }
    unsafe {
        std::env::remove_var(crate::scan_stream::SCAN_PAUSE_ENV);
    }
    let ready: Duration = match ready_at {
        Some(ready) => ready,
        None => panic!("the saved track did not become ready before the deadline"),
    };
    println!(
        "restore lock test: ready_ms={:.3}",
        ready.as_secs_f64() * 1000.0
    );
    assert!(paused, "the restored track is paused");
    assert!(
        ready < Duration::from_millis(READY_LIMIT_MS),
        "the saved track became ready after {ready:?}, while the rest walk holds for {REST_PAUSE_MS} ms"
    );
    drop(engine);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&cache_path);
}

/// Builds a controller whose updates and keystore events go to one receiver.
/// What:
///     `notice_controller` returns the controller and receiver sharing one `Update` channel,
///     with `answer` as the cache's test keystore answer.
/// Why:
///     these tests check the order of the keystore answer and the last-track event from the restore path.
fn notice_controller(
    cache_path: PathBuf,
    answer: KeystoreAnswer,
) -> (Controller, mpsc::Receiver<Update>) {
    let (updates_tx, updates_rx) = mpsc::channel::<Update>();
    let event_updates = updates_tx.clone();
    let events = crate::peakcache_events::keystore_notice_sink_from(move |event: KeystoreNoticeEvent| {
        let _ = event_updates.send(Update::KeystoreEvent(event));
    });
    let cache = CacheHandle::open_at_with_answer(cache_path, answer, events);
    let controller = Controller::new(
        Box::new(move |update| {
            let _ = updates_tx.send(update);
        }),
        None,
        cache,
    );
    return (controller, updates_rx);
}

/// Stores a sealed last track that no keystore of a test opens.
fn keep_a_sealed_name_that_stays_sealed() {
    let stored: crate::session::Session = crate::session::Session {
        selected_sealed: Some("00ff".to_owned()),
        ..crate::session::Session::default()
    };
    stored.save().expect("the sealed name is stored");
}

/// Runs a restore and replays its worker events with the walk's end before the keystore's answer.
/// What:
///     `replay_restore_with_walk_done_before_keystore` starts a restore,
///     collects the events its real workers send,
///     and sends them back to the controller with every keystore answer after the walk's end.
/// Why:
///     the last-track notice must not depend on whether the walk's end or the keystore's answer reaches the controller first.
fn replay_restore_with_walk_done_before_keystore(
    controller: &mut Controller,
    root: &Path,
    saved: Option<&Path>,
    poll_before_keystore: bool,
) {
    controller.handle_command(Command::Restore {
        root: root.to_path_buf(),
        selected: saved.map(Path::to_path_buf),
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    // What:     Take the running restore's receiver so the test can hold its events back.
    // Why:      Reordering needs the real worker events before the controller sees any of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = controller.restoreRun; controller.restoreRun = null;
    // ```
    let mut run = controller
        .restore_run
        .take()
        .expect("the restore started a run");
    let old_events = run.events;
    // What:     Give the run a fresh receiver the test controls.
    // Why:      The controller must read only the replayed order, not the workers' arrival order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [eventsTx, eventsRx] = channel(); run.events = eventsRx;
    // ```
    let (events_tx, events_rx) = mpsc::channel::<RestoreEvent>();
    run.events = events_rx;
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    let mut collected: Vec<RestoreEvent> = Vec::new();
    let mut saw_walk_done: bool = false;
    let mut saw_keystore: bool = false;
    while !saw_walk_done || !saw_keystore {
        let remaining: Duration = deadline.saturating_duration_since(Instant::now());
        let event: RestoreEvent = old_events
            .recv_timeout(remaining)
            .expect("the restore workers send their walk end and keystore answer");
        // What:     Note which of the two events arrived so the wait ends once both are seen.
        // Why:      The replay needs both events before it can put the walk's end first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (event.kind === "walkDone") sawWalkDone = true;
        // if (event.kind === "keystore") sawKeystore = true;
        // ```
        match &event {
            RestoreEvent::WalkDone {
                ..
            } => saw_walk_done = true,
            RestoreEvent::Keystore {
                ..
            } => saw_keystore = true,
            _ => {}
        }
        collected.push(event);
    }
    drop(old_events);
    // What:     Send every event except the keystore answer, then the keystore answer last.
    // Why:      This forces the walk's end before the keystore's answer for the controller to handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keystores = []; for (const event of collected) event.kind === "keystore" ? keystores.push(event) : eventsTx.send(event);
    // for (const event of keystores) eventsTx.send(event);
    // ```
    let mut keystores: Vec<RestoreEvent> = Vec::new();
    for event in collected {
        // What:     Hold the keystore answer back while every other event is forwarded.
        // Why:      The keystore answer must be the last event the controller handles.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (event.kind === "keystore") { keystores.push(event); continue; }
        // ```
        if matches!(event, RestoreEvent::Keystore {
            ..
        }) {
            keystores.push(event);
            continue;
        }
        events_tx
            .send(event)
            .expect("the replay channel accepts a restore event");
    }
    // What:     Put the run back and either poll the walk's end now or with the keystore answer in the same batch.
    // Why:      One case covers a keystore answer already queued beside the walk's end, the other a later answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pollBeforeKeystore) { controller.restoreRun = run; controller.pollRestoreEvents(); }
    // ```
    if poll_before_keystore {
        controller.restore_run = Some(run);
        controller.poll_restore_events();
    } else {
        controller.restore_run = Some(run);
    }
    for event in keystores {
        events_tx
            .send(event)
            .expect("the replay channel accepts the keystore answer");
    }
    controller.poll_restore_events();
    assert!(
        controller.restore_run.is_none(),
        "the replayed restore walk finished"
    );
    assert!(
        controller.restore_notice_wait.is_none(),
        "the replayed restore settled its last-track notice"
    );
}

/// Collects the keystore answer and the last-track event and feeds the notice decider.
/// What:
///     `observe_notice_events` returns whether an Opened answer arrived,
///     whether NeedsYou arrived,
///     whether the last track was reported as staying sealed,
///     whether the answer preceded that report,
///     and the decider after all events.
/// Why:
///     the last-track notice depends on the report arriving after the keystore's answer.
fn observe_notice_events(
    updates: mpsc::Receiver<Update>,
) -> (bool, bool, bool, bool, KeystoreNoticeDecider) {
    let mut decider = KeystoreNoticeDecider::new();
    decider.observe(KeystoreNoticeEvent::LaunchFolderReopened, Duration::ZERO);
    // What:     Wait for the keystore's answer, then take whatever else has arrived.
    // Why:      The cache reports the answer from its own thread.
    //           A restore with no sealed last track does not wait for it,
    //           so the walk of a small folder can end first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrived = [];
    // do arrived.push(await updates.next(10_000)); while (!isAnswer(arrived.at(-1)));
    // ```
    let mut arrived: Vec<Update> = Vec::new();
    loop {
        let update: Update = updates
            .recv_timeout(Duration::from_secs(10))
            .expect("the keystore's answer arrives");
        let is_answer: bool =
            matches!(update, Update::KeystoreEvent(KeystoreNoticeEvent::KeystoreAnswered(_)));
        arrived.push(update);
        if is_answer {
            break;
        }
    }
    arrived.extend(updates.try_iter());
    let mut opened = false;
    let mut needs_you = false;
    let mut stayed_sealed = false;
    let mut answer_before_report = false;
    let mut answer_seen = false;
    for update in arrived {
        let Update::KeystoreEvent(event) = update else {
            continue;
        };
        match event {
            KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::Opened(_)) => {
                opened = true;
                answer_seen = true;
            }
            KeystoreNoticeEvent::KeystoreAnswered(KeystoreAnswer::NeedsYou) => {
                needs_you = true;
                answer_seen = true;
            }
            KeystoreNoticeEvent::LastTrackStayedSealed => {
                stayed_sealed = true;
                if answer_seen {
                    answer_before_report = true;
                }
            }
            _ => {}
        }
        decider.observe(event, Duration::ZERO);
    }
    return (
        opened,
        needs_you,
        stayed_sealed,
        answer_before_report,
        decider,
    );
}

#[test]
fn a_restore_whose_keystore_needs_the_person_reports_the_sealed_last_track() {
    crate::session::disposable_session_path();
    keep_a_sealed_name_that_stays_sealed();
    let root = test_root("notice-needs-you");
    put_track(&root, "Z Album/track.flac");
    let cache_path = test_root("notice-needs-you-cache");
    let (mut controller, updates) = notice_controller(cache_path.clone(), KeystoreAnswer::NeedsYou);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_for_restore(&mut controller);
    let (opened, needs_you, told, answer_before_report, mut decider) =
        observe_notice_events(updates);
    assert!(needs_you, "the restore reported the NeedsYou answer");
    assert!(!opened, "no Opened answer was reported for NeedsYou");
    assert!(told, "the restore reported its last track as staying sealed");
    assert!(
        answer_before_report,
        "the keystore answer arrived before the report"
    );
    assert!(
        decider
            .decide(Duration::ZERO)
            .last_track_not_reopened,
        "the last-track notice shows when the keystore needs the person"
    );
    drop(controller);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&cache_path);
}

#[test]
fn a_restore_whose_walk_ends_before_the_keystore_needs_the_person_reports_the_sealed_last_track() {
    crate::session::disposable_session_path();
    keep_a_sealed_name_that_stays_sealed();
    let root = test_root("notice-walk-first-needs-you");
    put_track(&root, "Z Album/track.flac");
    let cache_path = test_root("notice-walk-first-needs-you-cache");
    let (mut controller, updates) = notice_controller(cache_path.clone(), KeystoreAnswer::NeedsYou);
    replay_restore_with_walk_done_before_keystore(&mut controller, &root, None, true);
    let (opened, needs_you, told, answer_before_report, mut decider) =
        observe_notice_events(updates);
    assert!(needs_you, "the restore reported the NeedsYou answer");
    assert!(!opened, "no Opened answer was reported for NeedsYou");
    assert!(
        told,
        "the restore reported its last track after the walk ended first"
    );
    assert!(
        answer_before_report,
        "the keystore answer arrived before the report"
    );
    assert!(
        decider
            .decide(Duration::ZERO)
            .last_track_not_reopened,
        "the last-track notice shows when the walk ends before the keystore needs the person"
    );
    drop(controller);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&cache_path);
}

#[test]
fn a_restore_whose_walk_ends_before_the_keystore_opens_hides_the_last_track_notice() {
    crate::session::disposable_session_path();
    let root = test_root("notice-walk-first-opens");
    let saved = put_track(&root, "Z Album/track.flac");
    let cache_path = test_root("notice-walk-first-opens-cache");
    let (mut controller, updates) =
        notice_controller(cache_path.clone(), KeystoreAnswer::Opened([0xA5_u8; 32]));
    replay_restore_with_walk_done_before_keystore(&mut controller, &root, Some(&saved), false);
    let (opened, needs_you, told, _answer_before_report, mut decider) =
        observe_notice_events(updates);
    assert!(opened, "the restore reported the Opened answer");
    assert!(!needs_you, "no NeedsYou answer was reported when the keystore opened");
    assert!(!told, "a track that comes back is not reported");
    assert!(
        !decider
            .decide(Duration::ZERO)
            .last_track_not_reopened,
        "the last-track notice stays hidden when the walk ends before the keystore opens"
    );
    drop(controller);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&cache_path);
}

#[test]
fn a_restore_whose_keystore_opens_reports_no_last_track() {
    let root = test_root("notice-opens");
    let saved = put_track(&root, "Z Album/track.flac");
    let cache_path = test_root("notice-opens-cache");
    let (mut controller, updates) =
        notice_controller(cache_path.clone(), KeystoreAnswer::Opened([0xA5_u8; 32]));
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: Some(saved.clone()),
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_for_restore(&mut controller);
    assert_eq!(controller.queue.current_path(), Some(&saved));
    let (opened, needs_you, told, _answer_before_report, mut decider) =
        observe_notice_events(updates);
    assert!(opened, "the restore reported the Opened answer");
    assert!(!needs_you, "no NeedsYou answer was reported when the keystore opened");
    assert!(!told, "a track that comes back is not reported");
    assert!(
        !decider
            .decide(Duration::ZERO)
            .last_track_not_reopened,
        "the last-track notice stays hidden when the keystore opened"
    );
    drop(controller);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&cache_path);
}

/// The order the release's x64 Windows job met:
/// the walk of a one-file folder ends before the keystore has answered.
/// The answer is held back until the restore is over,
/// and let go a moment after the test has begun to look for it.
#[test]
fn a_restore_that_ends_before_the_keystore_answers_reports_no_last_track() {
    let root = test_root("notice-opens-late");
    let saved = put_track(&root, "Z Album/track.flac");
    let cache_path = test_root("notice-opens-late-cache");
    let (updates_tx, updates) = mpsc::channel::<Update>();
    let event_updates = updates_tx.clone();
    // What:     A second channel as a gate, its receiving end behind a `Mutex`.
    // Why:      The cache's thread waits on it before it passes the answer on,
    //           and the callback must be shareable between threads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gate = Promise.withResolvers<void>();
    // ```
    let (let_go, gate) = mpsc::channel::<()>();
    let shared_gate = std::sync::Mutex::new(gate);
    let events = crate::peakcache_events::keystore_notice_sink_from(move |event: KeystoreNoticeEvent| {
        if matches!(event, KeystoreNoticeEvent::KeystoreAnswered(_)) {
            let _ = shared_gate.lock().expect("the gate").recv_timeout(Duration::from_secs(10));
        }
        let _ = event_updates.send(Update::KeystoreEvent(event));
    });
    let cache = CacheHandle::open_at_with_answer(
        cache_path.clone(),
        KeystoreAnswer::Opened([0xA5_u8; 32]),
        events,
    );
    let mut controller = Controller::new(
        Box::new(move |update| {
            let _ = updates_tx.send(update);
        }),
        None,
        cache,
    );
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: Some(saved.clone()),
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_for_restore(&mut controller);
    assert_eq!(controller.queue.current_path(), Some(&saved));
    let releaser = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        return let_go.send(());
    });
    let (opened, needs_you, told, _, mut decider) = observe_notice_events(updates);
    releaser.join().expect("the releaser ends").expect("the cache still waits");
    assert!(opened, "the restore reported the Opened answer");
    assert!(!needs_you && !told, "a track that comes back is not reported");
    assert!(!decider.decide(Duration::ZERO).last_track_not_reopened);
    drop(controller);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&cache_path);
}

/// Builds a tree with `rest_files` tracks beside the selected page's track.
#[test]
fn a_folder_opened_while_the_keystore_answer_is_waited_for_reports_no_last_track() {
    crate::session::disposable_session_path();
    keep_a_sealed_name_that_stays_sealed();
    let root = test_root("notice-left-while-waiting");
    put_track(&root, "Z Album/track.flac");
    let cache_path = test_root("notice-left-while-waiting-cache");
    let (mut controller, updates) = notice_controller(cache_path.clone(), KeystoreAnswer::NeedsYou);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    let run = controller.restore_run.take().expect("the restore started a run");
    let (events_tx, events_rx) = mpsc::channel::<RestoreEvent>();
    controller.restore_notice_wait = Some(super::controller_restore::RestoreNoticeWait {
        id: run.id,
        events: events_rx,
    });
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    let answered = events_tx.send(RestoreEvent::Keystore {
        id: run.id,
        opened: false,
        selected: None,
    });
    controller.poll_restore_events();
    assert!(answered.is_err(), "the wait of the left launch is dropped");
    let (_, _, told, _, _) = observe_notice_events(updates);
    assert!(!told, "a folder the person opened has no lost track");
    drop(controller);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&cache_path);
}

fn measurement_tree(tag: &str, rest_files: usize) -> (PathBuf, PathBuf) {
    let root = test_root(tag);
    let rest_dir = root.join("A Rest");
    std::fs::create_dir_all(&rest_dir).expect("the rest folder is created");
    let dummy = rest_dir.join("00000.mp3");
    std::fs::write(&dummy, b"x").expect("the dummy track is written");
    for number in 1..rest_files {
        let path = rest_dir.join(format!("{number:05}.mp3"));
        std::fs::hard_link(&dummy, &path).expect("the dummy hard link is created");
    }
    let saved = put_track(&root, "Z Album/track.flac");
    return (root, saved);
}

#[test]
#[ignore = "timing measurement run on two tree sizes"]
fn restore_time_to_ready_measurement() {
    crate::session::disposable_session_path();
    for (label, rest_files) in [("small", 100_usize), ("large", 20_000_usize)] {
        let (root, saved) = measurement_tree(label, rest_files);
        for run in 0..3_usize {
            let cache_path = test_root(&format!("{label}-cache-{run}"));
            let cache = CacheHandle::open_at(cache_path.clone());
            let (ready_tx, ready_rx) = mpsc::channel::<Instant>();
            let started = Instant::now();
            let mut controller = Controller::new(
                Box::new(move |update| {
                    if let Update::Position(secs) = update
                        && (secs - 0.2).abs() < 0.05
                    {
                        let _ = ready_tx.send(Instant::now());
                    }
                }),
                None,
                cache,
            );
            let command_started = Instant::now();
            controller.handle_command(Command::Restore {
                root: root.clone(),
                selected: Some(saved.clone()),
                position: 0.2,
                playback_mode: PlaybackMode::InOrder,
            });
            let deadline = started + Duration::from_secs(30);
            let mut ready = None;
            while Instant::now() < deadline {
                controller.poll_restore_events();
                if let Ok(instant) = ready_rx.try_recv() {
                    ready = Some(instant);
                    break;
                }
                std::thread::yield_now();
            }
            let ready_instant = ready.expect("the saved track became ready");
            let elapsed = ready_instant.duration_since(command_started);
            println!(
                "measurement size={label} rest_files={rest_files} run={run} ready_ms={:.3}",
                elapsed.as_secs_f64() * 1000.0
            );
            while controller.restore_run.is_some() && Instant::now() < deadline {
                controller.poll_restore_events();
                std::thread::sleep(Duration::from_millis(5));
            }
            drop(controller);
            let _ = std::fs::remove_dir_all(&cache_path);
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}

// The walk of a restore could not ask about the saved track (its link leads in a circle): it stays listed.
#[test]
fn a_restore_keeps_the_saved_track_the_walk_could_not_ask_about() {
    let tree = crate::refresh_test_support::TempTree::new("restore-silent");
    tree.write("a.flac", "not audio, only a name");
    let saved = tree.path("b.flac");
    crate::folder_rights_and_links_for_tests::link_to(&saved, &saved);
    let (mut controller, _states) = recording_controller(CacheHandle::open_at(tree.path("cache.db")));
    controller.handle_command(Command::Restore {
        root: tree.root.clone(),
        selected: Some(saved.clone()),
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_for_restore(&mut controller);
    assert_eq!(controller.queue.tracks(), &[tree.path("a.flac"), saved]);
}

// A saved folder that is not there gives no track of its own name, and the saved track stays listed.
#[test]
fn a_restore_of_a_folder_that_is_gone_keeps_only_the_saved_track() {
    let tree = crate::refresh_test_support::TempTree::new("restore-gone");
    let root = tree.path("gone");
    let saved = root.join("b.flac");
    let (mut controller, _states) = recording_controller(CacheHandle::open_at(tree.path("cache.db")));
    controller.handle_command(Command::Restore {
        root,
        selected: Some(saved.clone()),
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_for_restore(&mut controller);
    assert_eq!(controller.queue.tracks(), &[saved]);
}

// The walk got no answer about the saved track, and its sealed name opens only after the walk's end.
// Without the silence the same track is taken for one that is gone.
#[test]
fn a_saved_track_whose_name_opens_late_is_listed_when_the_drive_was_silent_about_it() {
    crate::session::disposable_session_path();
    for silent in [true, false] {
        let tree = crate::refresh_test_support::TempTree::new("restore-late-name");
        tree.write("a.flac", "not audio, only a name");
        let listed = tree.path("a.flac");
        let saved = tree.path("b.flac");
        let (mut controller, _states) = recording_controller(CacheHandle::open_at(tree.path("cache.db")));
        controller.handle_command(Command::Restore {
            root: tree.root.clone(),
            selected: None,
            position: 0.0,
            playback_mode: PlaybackMode::InOrder,
        });
        wait_for_restore(&mut controller);
        let (answer, opened) = mpsc::channel();
        answer.send(Some(b"b.flac".to_vec())).expect("the cache answers");
        controller.selection_open = Some(crate::controller_sealed_selection::PendingSelection {
            generation: controller.restore_generation,
            position: 0.0,
            unanswered: if silent { [saved.clone()].into() } else { Default::default() },
            opened,
        });
        assert!(controller.poll_sealed_names());
        let expected = if silent { vec![listed, saved] } else { vec![listed] };
        assert_eq!(controller.queue.tracks(), expected.as_slice(), "silent: {silent}");
    }
}

/// What:
///     `an_old_volume_field_is_ignored_by_playback_and_dropped_by_the_next_save` writes a session file
///     that still holds `"volume": 0.3`,
///     restores it,
///     and checks the pumped samples and the next save.
/// Why:
///     A value saved before D43 must not keep the music quiet,
///     and the removed field must leave the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an old volume field is ignored by playback and dropped by the next save', () => { ... });
/// ```
#[test]
fn an_old_volume_field_is_ignored_by_playback_and_dropped_by_the_next_save() {
    // What:     `disposable_session_path();` fails unless the config home is the test profile.
    // Why:      The test writes and reads the real session entry points.
    // In TS you'd write (pseudocode):
    // ```ts
    // expectSessionPathInTestProfile();
    // ```
    crate::session::disposable_session_path();
    // What:     `test_root("old-volume")` builds a unique folder path under the test scratch root.
    // Why:      The restored folder needs its own place on disk.
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = testRoot('old-volume');
    // ```
    let root = test_root("old-volume");
    // What:     `put_track(&root, "track.flac")` copies the audio fixture and returns its path.
    // Why:      The player needs a real file to decode.
    // In TS you'd write (pseudocode):
    // ```ts
    // const track = putTrack(root, 'track.flac');
    // ```
    let track = put_track(&root, "track.flac");
    // What:     `test_root("old-volume-cache")` names a fresh peak cache folder.
    // Why:      The seeded track gain must not come from the user's cache.
    // In TS you'd write (pseudocode):
    // ```ts
    // const cachePath = testRoot('old-volume-cache');
    // ```
    let cache_path = test_root("old-volume-cache");
    // What:     `CacheHandle::open_at(cache_path.clone())` opens a cache handle at that folder.
    // Why:      The controller reads and stores track gains through it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const cache = CacheHandle.openAt(cachePath.clone());
    // ```
    let cache = CacheHandle::open_at(cache_path.clone());
    // What:     `track_gain: f32 = 0.5` is the normalization gain seeded for the track.
    // Why:      A value below one shows a multiplied volume at once.
    // In TS you'd write (pseudocode):
    // ```ts
    // const trackGain: number = 0.5;
    // ```
    let track_gain: f32 = 0.5;
    // What:     `cache.seed_gain_for_test(&track, track_gain)` stores that gain in the cache table.
    // Why:      The restored track then starts at a known level instead of waiting for measurement.
    // In TS you'd write (pseudocode):
    // ```ts
    // cache.seedGainForTest(track, trackGain);
    // ```
    cache.seed_gain_for_test(&track, track_gain);
    // What:     `Session { ... }` builds the current record without any volume key.
    // Why:      Only the inserted old key is under test.
    // In TS you'd write (pseudocode):
    // ```ts
    // const stored = { ...Session.default(), sourceRoot: root, selected: track, positionSecs: 0 };
    // ```
    let stored = crate::session::Session {
        source_root: Some(root.clone()),
        selected: Some(track.clone()),
        position_secs: 0.0,
        playback_mode: PlaybackMode::InOrder,
        ..crate::session::Session::default()
    };
    // What:     `serde_json::to_value(&stored)` turns the record into JSON values.
    // Why:      The old key is inserted beside the current fields.
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = JSON.parse(JSON.stringify(stored));
    // ```
    let mut value = serde_json::to_value(&stored).expect("the test session serializes");
    // What:     `value.as_object_mut().insert(...)` adds the old `"volume": 0.3` field.
    // Why:      This is the session shape a pre-D43 build wrote.
    // In TS you'd write (pseudocode):
    // ```ts
    // value.volume = 0.3;
    // ```
    value
        .as_object_mut()
        .expect("the session is an object")
        .insert(
            "volume".to_string(),
            serde_json::Number::from_f64(0.3).expect("0.3 is finite").into(),
        );
    // What:     `std::fs::write(...)` writes the old record to the session file.
    // Why:      The test must go through `Session::load`, not a private parser.
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(sessionPath, JSON.stringify(value));
    // ```
    std::fs::write(
        crate::session::disposable_session_path(),
        serde_json::to_vec(&value).expect("the test session writes as JSON"),
    )
    .expect("the old session file is written");
    // What:     `Session::load()` reads the file into the current record.
    // Why:      The unknown field must be ignored on read.
    // In TS you'd write (pseudocode):
    // ```ts
    // const loaded = Session.load();
    // ```
    let loaded = crate::session::Session::load();
    // What:     `recording_controller(cache)` builds a silent controller with a log receiver.
    // Why:      The test drives the controller directly.
    // In TS you'd write (pseudocode):
    // ```ts
    // const [controller, log] = recordingController(cache);
    // ```
    let (mut controller, _log) = recording_controller(cache);
    // What:     `Command::Restore { ... }` asks the controller to restore the loaded session.
    // Why:      That is the command the window sends at launch.
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.handleCommand(Command.restore(loaded));
    // ```
    controller.handle_command(Command::Restore {
        root: loaded.source_root.clone().expect("the file names a folder"),
        selected: loaded.selected.clone(),
        position: loaded.position_secs,
        playback_mode: loaded.playback_mode,
    });
    // What:     `wait_for_restore(&mut controller)` polls until the restore walk finishes.
    // Why:      The track must be loaded before pumping.
    // In TS you'd write (pseudocode):
    // ```ts
    // waitForRestore(controller);
    // ```
    wait_for_restore(&mut controller);
    // What:     `assert_eq!(...)` checks that the saved track is the current one.
    // Why:      Otherwise the samples would come from another track.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(controller.queue.currentPath()).toEqual(track);
    // ```
    assert_eq!(controller.queue.current_path(), Some(&track), "the saved track was restored");
    // What:     `controller.set_playing(true)` opens the pump.
    // Why:      `pump_audio` returns early while paused.
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.setPlaying(true);
    // ```
    controller.set_playing(true);
    // What:     `ringbuf::HeapRb::<f32>::new(1 << 20).split()` makes a big ring and its two ends.
    // Why:      One chunk of samples fits without blocking.
    // In TS you'd write (pseudocode):
    // ```ts
    // const [producer, consumer] = createRing(1 << 20).split();
    // ```
    let (producer, mut consumer) = ringbuf::HeapRb::<f32>::new(1 << 20).split();
    // What:     `controller.producer = Some(producer)` attaches the ring's write end.
    // Why:      The controller then pushes gained samples into it.
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.producer = producer;
    // ```
    controller.producer = Some(producer);
    // What:     `assert!(controller.pump_audio(), ...)` decodes and pushes one chunk.
    // Why:      The ring then holds output to compare.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(controller.pumpAudio()).toBe(true);
    // ```
    assert!(controller.pump_audio(), "the restored track gave samples");
    // What:     `let mut played: Vec<f32> = Vec::new()` collects the ring's samples.
    // Why:      Every pushed sample is compared in order.
    // In TS you'd write (pseudocode):
    // ```ts
    // const played: number[] = [];
    // ```
    let mut played: Vec<f32> = Vec::new();
    // What:     `while let Some(sample) = consumer.try_pop()` drains the ring.
    // Why:      The comparison needs the whole pushed chunk.
    // In TS you'd write (pseudocode):
    // ```ts
    // while (consumer.canPop()) played.push(consumer.pop());
    // ```
    while let Some(sample) = consumer.try_pop() {
        played.push(sample);
    }
    // What:     `crate::decode::open(&track)` opens the fixture through the real decoder.
    // Why:      The expected samples come from the same source.
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = decodeOpen(track);
    // ```
    let mut source = crate::decode::open(&track).expect("the fixture opens");
    // What:     `source.next_chunk()` decodes the reference samples.
    // Why:      They are the untouched input before the gain.
    // In TS you'd write (pseudocode):
    // ```ts
    // const reference = source.nextChunk();
    // ```
    let reference = source.next_chunk().expect("the fixture decodes");
    // What:     `assert!(!played.is_empty(), ...)` makes sure a comparison has samples.
    // Why:      An empty loop would pass without testing anything.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(played.length).toBeGreaterThan(0);
    // ```
    assert!(!played.is_empty(), "the pump buffered samples");
    // What:     `for (index, sample) in played.iter().enumerate()` checks every sample.
    // Why:      The requirement is sample for sample output at the track gain alone.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, sample] of played.entries()) { ... }
    // ```
    for (index, sample) in played.iter().enumerate() {
        // What:     `process_sample(reference[index], track_gain)` clamps the reference times the gain.
        // Why:      That is the output stage with no user volume.
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = processSample(reference[index], trackGain);
        // ```
        let expected = crate::playback::process_sample(reference[index], track_gain);
        // What:     `assert!((sample - expected).abs() < 1e-5, ...)` compares within float tolerance.
        // Why:      An old volume of 0.3 would make the sample far below this expected value.
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(Math.abs(sample - expected)).toBeLessThan(1e-5);
        // ```
        assert!(
            (sample - expected).abs() < 1e-5,
            "sample {index} was {sample}, expected {expected} at the track gain"
        );
    }
    // What:     `controller.save_session()` writes the session through the real save path.
    // Why:      The write must drop the removed field.
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.saveSession();
    // ```
    controller.save_session();
    // What:     `std::fs::read_to_string(...)` reads the file text back.
    // Why:      The check looks at the written JSON itself.
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(sessionPath, 'utf8');
    // ```
    let text = std::fs::read_to_string(crate::session::disposable_session_path())
        .expect("the saved session is readable");
    // What:     `serde_json::from_str(&text)` parses it into a JSON value.
    // Why:      Checking object keys is stricter than searching the text.
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = JSON.parse(text);
    // ```
    let written: serde_json::Value = serde_json::from_str(&text).expect("the saved session is JSON");
    // What:     `assert!(!...contains_key("volume"), ...)` checks the key is absent.
    // Why:      The next save must no longer hold the old field.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect('volume' in written).toBe(false);
    // ```
    assert!(
        !written
            .as_object()
            .expect("the saved session is an object")
            .contains_key("volume"),
        "the next save drops the old field: {text}"
    );
    // What:     `drop(controller)` closes the controller before cleanup.
    // Why:      The temporary folders are removed afterwards.
    // In TS you'd write (pseudocode):
    // ```ts
    // controller[Symbol.dispose]();
    // ```
    drop(controller);
    // What:     `let _ = std::fs::remove_dir_all(&root);` removes the restored folder.
    // Why:      Tests leave no scratch folders behind.
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(root, { recursive: true, force: true });
    // ```
    let _ = std::fs::remove_dir_all(&root);
    // What:     `let _ = std::fs::remove_dir_all(&cache_path);` removes the cache folder.
    // Why:      Tests leave no scratch folders behind.
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(cachePath, { recursive: true, force: true });
    // ```
    let _ = std::fs::remove_dir_all(&cache_path);
}
