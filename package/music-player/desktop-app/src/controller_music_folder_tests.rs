//! Tests of the cached start,
//! its one look,
//! the takeover and the single flush.
//!
//! What:
//! Every test uses real folders under the build directory's test scratch root and gives every path in.
//! Why:
//! the start must show the saved list before any walk,
//! keep the list and the playing track through the look,
//! and never wait for a slow cache folder.

use super::*;
use crate::command::{
    Command,
    Update,
};
use crate::folder_write_failure::FolderWriteFailureSituation;
use crate::music_folder_library_service::{
    DesktopTestHooks,
    MusicFolderEvent,
    MusicFolderLibrary,
    OpenRequest,
};
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
use std::sync::Mutex;
use std::time::{
    Duration,
    Instant,
};
use truepeak_core::Decision;
use truepeak_core::DecisionKind;
use truepeak_core::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};

#[path = "controller_evicted_level_tests.rs"]
mod evicted_level;

/// Write a real audio fixture at `path`.
fn put_fixture(
    path: &Path,
    fixture: &str,
) {
    std::fs::create_dir_all(path.parent().expect("a file has a folder")).expect("folder");
    std::fs::copy(PathBuf::from("fixture").join(fixture), path).expect("fixture copied");
}

/// Metadata of one file as the service tests record it.
fn observed_of(
    root: &Path,
    relative: &str,
) -> ObservedFile {
    let path = root.join(relative);
    let meta = std::fs::metadata(&path).expect("file metadata");
    let modified = meta.modified().expect("modified time");
    return ObservedFile {
        path: relative.as_bytes().to_vec(),
        size: meta.len(),
        time_nanos: crate::peakcache::system_time_ns(modified),
    };
}

/// Wait for one worker event.
fn wait_worker_event(library: &MusicFolderLibrary) -> MusicFolderEvent {
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    loop {
        // The answer a folder without a cache sends before it is ready is passed over.
        if let Some(event) = library
            .take_events()
            .into_iter()
            .find(|sent| return !matches!(sent, MusicFolderEvent::NoCacheFolder(_)))
        {
            return event;
        }
        assert!(
            Instant::now() < deadline,
            "the worker sent no event in time"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Seed the cache folder of `root` with the given relative paths and optional gains.
fn seed_cache(
    root: &Path,
    app: &Path,
    home: &Path,
    relative: &[(&str, Option<f32>)],
) {
    seed_cache_with_duration(root, app, home, relative, 1.0);
}

/// Seed the cache folder with a chosen measured duration for each level.
fn seed_cache_with_duration(
    root: &Path,
    app: &Path,
    home: &Path,
    relative: &[(&str, Option<f32>)],
    duration_secs: f64,
) {
    let request = OpenRequest {
        saved_folder: None,
        opened_folder: root.to_path_buf(),
        app_folder: app.to_path_buf(),
        home_folder: home.to_path_buf(),
        identity: crate::peakcache::cache_identity(),
    };
    let library = MusicFolderLibrary::open(request, std::thread::current());
    match wait_worker_event(&library) {
        MusicFolderEvent::Opened(Ok(_)) => {}
        other => panic!("seed open failed: {other:?}"),
    }
    let observed: Vec<ObservedFile> = relative
        .iter()
        .map(|(name, _)| return observed_of(root, name))
        .collect();
    let files_for_look = observed.clone();
    library
        .apply_look(
            FolderLook {
                opened_folder: Vec::new(),
                files: files_for_look,
                ended_without_error: true,
            },
            1,
        )
        .expect("seed look");
    match wait_worker_event(&library) {
        MusicFolderEvent::LookApplied(Ok(_), _) => {}
        other => panic!("seed look failed: {other:?}"),
    }
    for (entry, (_, saved_gain)) in observed.iter().zip(relative.iter()) {
        let Some(gain) = saved_gain else {
            continue;
        };
        library
            .record_measurement(
                entry.clone(),
                Decision {
                    gain: *gain,
                    kind: DecisionKind::FullScanExact,
                    measured_peak: 0.8,
                    duration_secs,
                },
                None,
            )
            .expect("seed measurement");
        match wait_worker_event(&library) {
            MusicFolderEvent::Measured(Ok(_)) => {}
            other => panic!("seed measurement failed: {other:?}"),
        }
    }
    library.flush_facts().expect("seed flush");
    match wait_worker_event(&library) {
        MusicFolderEvent::Flushed {
            result,
            ..
        } => assert!(result.failure.is_none(), "seed flush failed"),
        other => panic!("seed flush failed: {other:?}"),
    }
}

/// Build a silent controller with the test paths and an update recorder.
fn test_controller(
    app: &Path,
    home: &Path,
) -> (Controller, Arc<Mutex<Vec<Update>>>) {
    let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&updates);
    let mut controller = Controller::new(
        Box::new(move |update| {
            sink.lock().expect("update sink").push(update);
        }),
        None,
        CacheHandle::open_degraded(),
    );
    controller.music_folder_test_paths = Some((app.to_path_buf(), home.to_path_buf()));
    return (controller, updates);
}

/// Poll the controller until `condition` holds.
fn wait_until(
    controller: &mut Controller,
    mut condition: impl FnMut(&Controller) -> bool,
    what: &str,
) {
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    loop {
        controller.poll_music_folder_events();
        if condition(controller) {
            return;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Open the gate the hanging cache folder waits behind.
fn release_gate(gate: &(Mutex<bool>, std::sync::Condvar)) {
    let (lock, wake) = gate;
    *lock.lock().expect("gate lock") = true;
    wake.notify_all();
}

/// Open the folder with the cache and wait until the saved list is shown.
fn open_cached_folder(
    controller: &mut Controller,
    root: &Path,
) {
    controller.handle_command(Command::OpenRoot {
        root: root.to_path_buf(),
        select: None,
        play: false,
    });
    wait_until(
        controller,
        |state| return !state.queue.tracks().is_empty(),
        "the saved list",
    );
}

/// Wait for the look and its integration to finish.
fn wait_look_done(
    controller: &mut Controller,
    start_count: u64,
) {
    wait_until(
        controller,
        |state| return state.music_folder_start.integrated_looks > start_count,
        "the look integration",
    );
}

/// Snapshot each file's bytes and modified time under `folder`.
fn cache_snapshot(folder: &Path) -> Vec<(String, Vec<u8>, std::time::SystemTime)> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .expect("cache folder")
        .filter_map(|entry| return entry.ok())
        .filter(|entry| return entry.path().is_file())
        .map(|entry| return entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut out: Vec<(String, Vec<u8>, std::time::SystemTime)> = Vec::new();
    for name in names {
        let path = folder.join(&name);
        let bytes = std::fs::read(&path).expect("cache bytes");
        let modified = std::fs::metadata(&path)
            .expect("cache metadata")
            .modified()
            .expect("modified time");
        out.push((name, bytes, modified));
    }
    return out;
}

#[test]
fn a_start_with_a_device_file_shows_the_list_before_the_look_and_opens_no_music_file() {
    let tree = TempTree::new("mf-start-before-look");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    put_fixture(&root.join("b.flac"), "tone.flac");
    seed_cache(
        &root,
        &app,
        &home,
        &[("a.flac", Some(0.5)), ("b.flac", Some(0.4))],
    );
    let (mut controller, _updates) = test_controller(&app, &home);
    let gate = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
    let look_gate = Arc::clone(&gate);
    controller.music_folder_start.look_gate = Some(Arc::new(move || {
        let (lock, wake) = &*look_gate;
        let mut opened = lock.lock().expect("gate lock");
        while !*opened {
            opened = wake.wait(opened).expect("gate wait");
        }
    }));
    crate::folder_listing::reset_listing_counts();
    crate::decode::reset_audio_opens();
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.queue.tracks().len() == 2,
        "the cached list",
    );
    assert_eq!(controller.queue.tracks().len(), 2);
    assert_eq!(
        crate::folder_listing::listed_folders(),
        0,
        "no folder was walked before the list was shown"
    );
    assert_eq!(crate::decode::audio_opens(), 0, "no music file was opened");
    assert_eq!(
        controller.known_gain(&root.join("a.flac")),
        Some(0.5),
        "the gain table was filled before a track could start"
    );
    let (lock, wake) = &*gate;
    *lock.lock().expect("gate lock") = true;
    wake.notify_all();
    wait_look_done(&mut controller, 0);
    assert_eq!(
        crate::folder_listing::listed_folders(),
        1,
        "one look walked the folder once"
    );
    assert_eq!(
        crate::folder_listing::listed_metadata(),
        2,
        "the look read the two files' size and time once each"
    );
    assert_eq!(
        crate::decode::audio_opens(),
        0,
        "the look opens no music file"
    );
}

#[test]
fn a_look_that_is_left_asks_no_more_folders_of_its_folder() {
    let tree = TempTree::new("mf-look-left-folders");
    let root_a = tree.path("a");
    let root_b = tree.path("b");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&app).expect("app");
    std::fs::create_dir_all(&home).expect("home");
    let mut seeded = Vec::new();
    for folder in ["first", "second", "third", "fourth"] {
        let relative = format!("{folder}/track.flac");
        put_fixture(&root_a.join(&relative), "tone.flac");
        seeded.push((relative, Some(0.5_f32)));
    }
    let seeded_refs: Vec<(&str, Option<f32>)> = seeded
        .iter()
        .map(|(name, gain)| return (name.as_str(), *gain))
        .collect();
    seed_cache(&root_a, &app, &home, &seeded_refs);
    put_fixture(&root_b.join("b.flac"), "tone.flac");
    seed_cache(&root_b, &app, &home, &[("b.flac", Some(0.5))]);
    let (mut controller, _updates) = test_controller(&app, &home);
    let (finished_in, finished) = mpsc::channel::<u64>();
    controller.music_folder_start.look_finished = Some(finished_in);
    let gate =
        crate::folder_question::hung_drive::ListingGate::hold_after_listing(&root_a.join("first"));
    controller.handle_command(Command::OpenRoot {
        root: root_a.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.look.is_some(),
        "the look of A started",
    );
    let a_id: u64 = controller
        .music_folder_start
        .look
        .as_ref()
        .expect("look of A")
        .id;
    assert!(
        gate.wait_until_held() > 0,
        "the look of A reached its first subfolder"
    );
    controller.handle_command(Command::OpenRoot {
        root: root_b.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.integrated_looks > 0,
        "the look of B finished",
    );
    let b_id: u64 = controller.music_folder_start.look_id;
    let mut a_finished: bool = false;
    loop {
        let id = finished
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the look of B ended");
        if id == a_id {
            a_finished = true;
        }
        if id == b_id {
            break;
        }
    }
    crate::folder_listing::reset_listing_counts();
    gate.release();
    if !a_finished {
        assert_eq!(
            finished
                .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
                .expect("the look of A ended"),
            a_id,
            "the look of A ended"
        );
    }
    assert_eq!(
        crate::folder_listing::listed_folders(),
        0,
        "no further folder of A was asked for"
    );
}

#[test]
fn a_look_that_is_left_sends_nothing_more_to_the_private_cache() {
    let tree = TempTree::new("mf-look-left-cache");
    let root_a = tree.path("a");
    let root_b = tree.path("b");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&app).expect("app");
    std::fs::create_dir_all(&home).expect("home");
    let mut seeded = Vec::new();
    for folder in ["first", "second", "third", "fourth"] {
        let relative = format!("{folder}/track.flac");
        put_fixture(&root_a.join(&relative), "tone.flac");
        seeded.push((relative, Some(0.5_f32)));
    }
    let seeded_refs: Vec<(&str, Option<f32>)> = seeded
        .iter()
        .map(|(name, gain)| return (name.as_str(), *gain))
        .collect();
    seed_cache(&root_a, &app, &home, &seeded_refs);
    put_fixture(&root_b.join("b.flac"), "tone.flac");
    seed_cache(&root_b, &app, &home, &[("b.flac", Some(0.5))]);
    crate::refusing_folders::remember(&root_a, true);
    crate::refusing_folders::remember(&root_b, true);
    let (mut controller, _updates) = test_controller(&app, &home);
    let (finished_in, finished) = mpsc::channel::<u64>();
    controller.music_folder_start.look_finished = Some(finished_in);
    let gate =
        crate::folder_question::hung_drive::ListingGate::hold_after_listing(&root_a.join("first"));
    controller.handle_command(Command::OpenRoot {
        root: root_a.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| {
            return state.music_folder_start.look.is_some() && !state.peaks.is_asleep();
        },
        "the look of A started with the private cache awake",
    );
    let a_id: u64 = controller
        .music_folder_start
        .look
        .as_ref()
        .expect("look of A")
        .id;
    assert!(
        gate.wait_until_held() > 0,
        "the look of A reached its first subfolder"
    );
    controller.handle_command(Command::OpenRoot {
        root: root_b.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.integrated_looks > 0,
        "the look of B finished",
    );
    let b_id: u64 = controller.music_folder_start.look_id;
    let mut a_finished: bool = false;
    loop {
        let id = finished
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .expect("the look of B ended");
        if id == a_id {
            a_finished = true;
        }
        if id == b_id {
            break;
        }
    }
    let b_track = root_b.join("b.flac");
    let b_calls = controller.peaks.listing_calls();
    assert!(
        b_calls.iter().any(|call| return matches!(call, crate::peakcache::ListingCall::Page(paths) if paths.contains(&b_track))),
        "B's rows reached the private cache"
    );
    assert!(
        b_calls
            .iter()
            .any(|call| return matches!(call, crate::peakcache::ListingCall::Finish)),
        "B's listing ended"
    );
    controller.peaks.clear_listing_calls();
    gate.release();
    if !a_finished {
        assert_eq!(
            finished
                .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
                .expect("the look of A ended"),
            a_id,
            "the look of A ended"
        );
    }
    assert_eq!(
        controller.peaks.listing_calls(),
        Vec::new(),
        "nothing of A reached the private cache after B was opened"
    );
}

#[test]
fn files_added_changed_and_removed_while_closed_edit_the_list_in_place_and_clear_changed_levels() {
    let tree = TempTree::new("mf-changes");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    put_fixture(&root.join("b.flac"), "tone.flac");
    seed_cache(
        &root,
        &app,
        &home,
        &[("a.flac", Some(0.5)), ("b.flac", Some(0.4))],
    );
    put_fixture(&root.join("a.flac"), "tone.wav");
    std::fs::remove_file(root.join("b.flac")).expect("remove b");
    put_fixture(&root.join("c.flac"), "tone.mp3");
    let (mut controller, updates) = test_controller(&app, &home);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: Some(root.join("a.flac")),
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |state| return state.queue.tracks().len() == 2,
        "the cached restore list",
    );
    wait_look_done(&mut controller, 0);
    let names: Vec<PathBuf> = controller.queue.tracks().to_vec();
    assert_eq!(
        names,
        vec![root.join("a.flac"), root.join("c.flac")],
        "the look edited the list in place"
    );
    assert_eq!(
        controller.queue.current_path(),
        Some(&root.join("a.flac")),
        "the playing track stayed selected"
    );
    assert_eq!(
        controller.known_gain(&root.join("a.flac")),
        None,
        "the changed file's old level stopped counting"
    );
    assert_eq!(controller.known_gain(&root.join("b.flac")), None);
    assert_eq!(controller.known_gain(&root.join("c.flac")), None);
    assert!(
        !updates
            .lock()
            .expect("updates")
            .iter()
            .any(|update| return matches!(update, Update::Reading { .. })),
        "no loading text was shown for the follow-up look"
    );
    assert!(
        updates
            .lock()
            .expect("updates")
            .iter()
            .any(|update| return matches!(update, Update::Reconciled { .. })),
        "the list changed in place through Reconciled"
    );
    drop(controller);
    let (reopened, updates_reopen) = test_controller(&app, &home);
    let _ = updates_reopen;
    let request = OpenRequest {
        saved_folder: None,
        opened_folder: root.clone(),
        app_folder: app.clone(),
        home_folder: home.clone(),
        identity: crate::peakcache::cache_identity(),
    };
    let library = MusicFolderLibrary::open(request, std::thread::current());
    let answer = match wait_worker_event(&library) {
        MusicFolderEvent::Opened(Ok(answer)) => answer,
        other => panic!("reopen failed: {other:?}"),
    };
    let paths: Vec<Vec<u8>> = answer
        .library
        .list
        .tracks
        .iter()
        .map(|path| {
            return path
                .file_name()
                .expect("a track has a name")
                .as_encoded_bytes()
                .to_vec();
        })
        .collect();
    assert!(paths.contains(&b"a.flac".to_vec()));
    assert!(paths.contains(&b"c.flac".to_vec()));
    assert!(!paths.contains(&b"b.flac".to_vec()));
    drop(library);
    drop(reopened);
}

#[test]
fn a_restored_track_gone_from_the_saved_list_is_not_loaded() {
    let tree = TempTree::new("mf-restored-gone");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_cache(&root, &app, &home, &[("a.flac", Some(0.5))]);
    let (mut controller, _updates) = test_controller(&app, &home);
    crate::decode::reset_audio_opens();
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: Some(root.join("gone.flac")),
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |state| return state.queue.tracks().len() == 1,
        "the saved list",
    );
    wait_look_done(&mut controller, 0);
    assert_eq!(controller.queue.current_path(), None);
    assert_eq!(crate::decode::audio_opens(), 0);
}

/// A saved list and facts from before that hold a song of a trash folder lose it at the next look.
#[test]
fn a_saved_song_of_a_trash_folder_leaves_the_list_at_the_next_look() {
    let tree = TempTree::new("mf-saved-trash");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    put_fixture(&root.join(".Trash-1000/files/old.flac"), "tone.flac");
    seed_cache(
        &root,
        &app,
        &home,
        &[
            ("a.flac", Some(0.5)),
            (".Trash-1000/files/old.flac", Some(0.4)),
        ],
    );
    let (mut controller, _updates) = test_controller(&app, &home);
    open_cached_folder(&mut controller, &root);
    wait_look_done(&mut controller, 0);
    assert_eq!(controller.queue.tracks(), &[root.join("a.flac")]);
}

#[test]
fn another_devices_level_arrives_after_the_look_and_fills_the_gain_table_and_own_file() {
    let tree = TempTree::new("mf-other-device");
    let root = tree.path("library");
    let app = tree.path("app");
    let other_app = tree.path("other-app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_cache(&root, &app, &home, &[("a.flac", None)]);
    seed_cache(&root, &other_app, &home, &[("a.flac", Some(0.42))]);
    let (mut controller, _updates) = test_controller(&app, &home);
    open_cached_folder(&mut controller, &root);
    wait_look_done(&mut controller, 0);
    assert_eq!(
        controller.known_gain(&root.join("a.flac")),
        Some(0.42),
        "the other device's level reached the gain table"
    );
    drop(controller);
    let request = OpenRequest {
        saved_folder: None,
        opened_folder: root.clone(),
        app_folder: app.clone(),
        home_folder: home.clone(),
        identity: crate::peakcache::cache_identity(),
    };
    let library = MusicFolderLibrary::open(request, std::thread::current());
    match wait_worker_event(&library) {
        MusicFolderEvent::Opened(Ok(answer)) => {
            assert_eq!(
                answer.library.gains.len(),
                1,
                "the taken-over level reached the own file"
            );
            assert_eq!(answer.library.gains[0].1, 0.42);
        }
        other => panic!("reopen failed: {other:?}"),
    }
}

#[test]
fn a_hanging_cache_folder_never_stops_playing_skipping_opening_or_quitting() {
    let tree = TempTree::new("mf-hang");
    let first = tree.path("first");
    let second = tree.path("second");
    let third = tree.path("third");
    let app = tree.path("app");
    let home = tree.path("home");
    for root in [&first, &second, &third] {
        std::fs::create_dir_all(root).expect("library folder");
    }
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&first.join("a.flac"), "tone.flac");
    put_fixture(&first.join("b.flac"), "tone.flac");
    put_fixture(&third.join("c.flac"), "tone.flac");
    seed_cache(
        &first,
        &app,
        &home,
        &[("a.flac", Some(0.5)), ("b.flac", Some(0.5))],
    );
    std::fs::create_dir_all(second.join(crate::music_folder_cache::CACHE_FOLDER_NAME))
        .expect("second cache folder");
    let (mut controller, _updates) = test_controller(&app, &home);
    controller.handle_command(Command::OpenRoot {
        root: first.clone(),
        select: Some(first.join("a.flac")),
        play: true,
    });
    wait_until(
        &mut controller,
        |state| return state.queue.tracks().len() == 2 && state.source.is_some(),
        "the playing first library",
    );
    assert!(controller.audio.is_playing());
    let (entered_tx, entered_rx) = std::sync::mpsc::channel::<()>();
    let gate = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
    let hook_gate = Arc::clone(&gate);
    let wrote = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let wrote_after_release = Arc::clone(&wrote);
    controller.music_folder_test_hooks = Some(Arc::new(DesktopTestHooks {
        on_open_read: None,
        before_append: None,
        before_new_file: None,
        on_cache_operation: Some(Box::new(move |_name| {
            let _ = entered_tx.send(());
            let (lock, wake) = &*hook_gate;
            let mut opened = lock.lock().expect("gate lock");
            while !*opened {
                opened = wake.wait(opened).expect("gate wait");
            }
            wrote_after_release.store(true, std::sync::atomic::Ordering::SeqCst);
        })),
    }));
    let gate_for_guard_opening = Arc::clone(&gate);
    monochromatic_waiting_in_tests::returns_while_held(
        "opening another library waited for the hanging folder operation",
        move || release_gate(&gate_for_guard_opening),
        || {
            controller.handle_command(Command::OpenRoot {
                root: second.clone(),
                select: None,
                play: false,
            });
        },
    );
    assert!(
        entered_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .is_ok(),
        "the second worker reached the hanging folder operation"
    );
    assert!(
        !wrote.load(std::sync::atomic::Ordering::SeqCst),
        "the hanging folder operation was still held after opening another library"
    );
    let gate_for_guard_playing = Arc::clone(&gate);
    monochromatic_waiting_in_tests::returns_while_held(
        "playing and skipping waited for the hanging folder operation",
        move || release_gate(&gate_for_guard_playing),
        || {
            controller.handle_command(Command::TogglePlay);
            controller.handle_command(Command::Next);
        },
    );
    assert!(
        !wrote.load(std::sync::atomic::Ordering::SeqCst),
        "the hanging folder operation was still held after playing and skipping"
    );
    let gate_for_guard_third = Arc::clone(&gate);
    monochromatic_waiting_in_tests::returns_while_held(
        "opening a library without a cache waited for the hanging folder operation",
        move || release_gate(&gate_for_guard_third),
        || {
            controller.handle_command(Command::OpenRoot {
                root: third.clone(),
                select: None,
                play: false,
            });
        },
    );
    assert!(
        !wrote.load(std::sync::atomic::Ordering::SeqCst),
        "the hanging folder operation was still held after opening a library without a cache"
    );
    let gate_for_guard_quitting = Arc::clone(&gate);
    monochromatic_waiting_in_tests::returns_while_held(
        "quitting waited for the hanging folder operation",
        move || release_gate(&gate_for_guard_quitting),
        || {
            drop(controller);
        },
    );
    assert!(
        !wrote.load(std::sync::atomic::Ordering::SeqCst),
        "the hanging folder operation was still held after quitting"
    );
    release_gate(&gate);
}

#[test]
fn a_folder_that_cannot_be_written_keeps_the_failed_flush_logged_for_the_next_task() {
    let tree = TempTree::new("mf-readonly");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_cache(&root, &app, &home, &[("a.flac", Some(0.5))]);
    let cache_folder = root.join(crate::music_folder_cache::CACHE_FOLDER_NAME);
    let before = cache_snapshot(&cache_folder);
    put_fixture(&root.join("b.flac"), "tone.flac");
    let (mut controller, _updates) = test_controller(&app, &home);
    controller.music_folder_test_hooks = Some(Arc::new(DesktopTestHooks {
        on_open_read: None,
        before_append: Some(Box::new(|_path| {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "stand-in for a folder that cannot be written",
            ));
        })),
        before_new_file: Some(Box::new(|_path| {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "stand-in for a folder that cannot be written",
            ));
        })),
        on_cache_operation: None,
    }));
    open_cached_folder(&mut controller, &root);
    wait_look_done(&mut controller, 0);
    let failure = controller
        .music_folder_start
        .last_flush_failure
        .as_ref()
        .expect("the failed flush kept its notice");
    assert_eq!(
        failure.situation,
        FolderWriteFailureSituation::FolderCouldBeWrittenBefore
    );
    assert_eq!(
        cache_snapshot(&cache_folder),
        before,
        "the cache file did not change"
    );
}

#[test]
fn a_library_opened_below_one_with_a_cache_uses_the_ancestor_cache_list_and_levels() {
    let tree = TempTree::new("mf-below-cache");
    let library = tree.path("library");
    let child = library.join("Artist");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&child).expect("child folder");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&child.join("song.flac"), "tone.flac");
    seed_cache(&child, &app, &home, &[("song.flac", Some(0.55))]);
    let (mut controller, _updates) = test_controller(&app, &home);
    open_cached_folder(&mut controller, &child);
    assert_eq!(controller.queue.tracks(), &[child.join("song.flac")]);
    assert_eq!(controller.known_gain(&child.join("song.flac")), Some(0.55));
    wait_look_done(&mut controller, 0);
    assert_eq!(controller.queue.tracks(), &[child.join("song.flac")]);
}

#[test]
fn two_starts_of_an_unchanged_library_write_nothing_and_open_no_music_file() {
    let tree = TempTree::new("mf-unchanged");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_cache(&root, &app, &home, &[("a.flac", Some(0.5))]);
    let cache_folder = root.join(crate::music_folder_cache::CACHE_FOLDER_NAME);
    let before = cache_snapshot(&cache_folder);
    crate::decode::reset_audio_opens();
    for run in 0..2_u64 {
        crate::folder_listing::reset_listing_counts();
        let (mut controller, _updates) = test_controller(&app, &home);
        open_cached_folder(&mut controller, &root);
        wait_look_done(&mut controller, 0);
        assert_eq!(crate::folder_listing::listed_folders(), 1);
        assert_eq!(crate::decode::audio_opens(), 0);
        assert_eq!(
            cache_snapshot(&cache_folder),
            before,
            "run {run} wrote the cache folder"
        );
        drop(controller);
    }
}

#[test]
fn the_watcher_ignores_the_hidden_cache_folder_and_its_files() {
    let tree = TempTree::new("mf-hidden-watch");
    let patience = monochromatic_waiting_in_tests::A_HANG;
    let (sender, changes) =
        std::sync::mpsc::channel::<monochromatic_debounced_folder_watch::Change>();
    let mut watcher = monochromatic_debounced_folder_watch::FolderWatcher::new(
        crate::folders_the_watcher_ignores::IGNORED_BY_THE_WATCHER,
        move |change| {
            let _sent = sender.send(change);
        },
    )
    .expect("the watcher starts");
    watcher.watch(&tree.root);
    assert!(
        watcher.wait_until_handled(1, patience),
        "the watch is registered"
    );
    assert_eq!(
        changes.recv_timeout(patience),
        Ok(monochromatic_debounced_folder_watch::Change::Everything),
        "the catch-up of a new watch"
    );
    let hidden = crate::music_folder_cache::CACHE_FOLDER_NAME;
    tree.write(
        &format!("{hidden}/facts-0000000000000001-0000000000000001"),
        "a name only",
    );
    // A visible file written after the hidden one: changes arrive in order, so anything told of the hidden folder has
    // arrived by the time the song is named.
    let song = tree.write("song.flac", "a name only");
    let mut named: Vec<PathBuf> = Vec::new();
    while !named.contains(&song) {
        let change = changes.recv_timeout(patience).expect("a new song is told");
        let monochromatic_debounced_folder_watch::Change::Paths(dirty) = change else {
            panic!("expected named paths, got everything");
        };
        named.extend(
            dirty
                .sorted()
                .into_iter()
                .map(|(path, _structural)| return path),
        );
    }
    assert!(
        named
            .iter()
            .all(|path| return !path.starts_with(tree.root.join(hidden))),
        "making and writing the hidden folder is no library change: {named:?}"
    );
}

#[test]
fn the_walk_does_not_enter_the_hidden_cache_folder() {
    let tree = TempTree::new("mf-hidden-walk");
    let root = tree.path("library");
    let hidden = root.join(crate::music_folder_cache::CACHE_FOLDER_NAME);
    std::fs::create_dir_all(&hidden).expect("hidden folder");
    put_fixture(&root.join("a.flac"), "tone.flac");
    put_fixture(&hidden.join("inside.flac"), "tone.flac");
    let listing = crate::folder_listing::read_folder_listing(&root, &root)
        .folder
        .expect("listing");
    assert_eq!(listing.paths, vec![root.join("a.flac")]);
    assert!(listing.subdirs.is_empty());
}

/// Invented track count for the start measurement the brief asks for.
const MEASURED_TRACKS: usize = 5_000;

#[test]
#[ignore = "measurement run for the report"]
fn measure_start_with_5000_tracks_with_and_without_the_file() {
    let tree = TempTree::new("mf-measure-5000");
    let with_file = tree.path("with-file");
    let without_file = tree.path("without-file");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&home).expect("home");
    let names: Vec<String> = (0..MEASURED_TRACKS)
        .map(|index| return format!("artist-{:02}/track-{index:05}.flac", index % 50))
        .collect();
    for root in [&with_file, &without_file] {
        for name in &names {
            let path = root.join(name);
            std::fs::create_dir_all(path.parent().expect("folder")).expect("folder");
            std::fs::write(&path, b"x").expect("invented file");
        }
    }
    let entries: Vec<(&str, Option<f32>)> = names
        .iter()
        .map(|name| return (name.as_str(), Some(0.5_f32)))
        .collect();
    seed_cache(&with_file, &app, &home, &entries);
    for run in 0..3_u64 {
        let (mut controller, _updates) = test_controller(&app, &home);
        let started = Instant::now();
        controller.handle_command(Command::OpenRoot {
            root: with_file.clone(),
            select: None,
            play: false,
        });
        let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
        while controller.queue.tracks().len() < MEASURED_TRACKS {
            controller.poll_music_folder_events();
            assert!(Instant::now() < deadline, "cached start timed out");
            std::thread::yield_now();
        }
        let elapsed = started.elapsed();
        println!(
            "with_file run={run} elapsed_ms={:.3}",
            elapsed.as_secs_f64() * 1000.0
        );
        wait_until(
            &mut controller,
            |state| return state.music_folder_start.integrated_looks > 0,
            "measurement look",
        );
        drop(controller);
    }
    for run in 0..3_u64 {
        let (mut controller, _updates) = test_controller(&app, &home);
        let started = Instant::now();
        controller.handle_command(Command::OpenRoot {
            root: without_file.clone(),
            select: None,
            play: false,
        });
        let elapsed = started.elapsed();
        assert_eq!(controller.queue.tracks().len(), MEASURED_TRACKS);
        println!(
            "without_file run={run} elapsed_ms={:.3}",
            elapsed.as_secs_f64() * 1000.0
        );
        drop(controller);
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[test]
fn a_library_without_a_device_file_gets_its_cache_from_its_one_plain_walk() {
    let tree = TempTree::new("mf-first-file");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    let (mut controller, _updates) = test_controller(&app, &home);
    crate::folder_listing::reset_listing_counts();
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.queue.tracks().len() == 1,
        "the plain opened list",
    );
    wait_look_done(&mut controller, 0);
    let cache_folder = root.join(crate::music_folder_cache::CACHE_FOLDER_NAME);
    assert!(
        cache_folder.is_dir(),
        "the walk's flush created the hidden folder"
    );
    let snapshot = cache_snapshot(&cache_folder);
    assert!(
        snapshot
            .iter()
            .any(|(name, _, _)| return name.starts_with("facts-")),
        "the walk's flush created the device facts file"
    );
    assert_eq!(
        crate::folder_listing::listed_folders(),
        1,
        "no second walk was made"
    );
}

#[test]
fn a_start_from_the_file_measures_a_new_file_and_not_one_with_a_saved_level() {
    let tree = TempTree::new("mf-measure-new");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_cache(&root, &app, &home, &[("a.flac", Some(0.5))]);
    put_fixture(&root.join("b.flac"), "tone.flac");
    let (mut controller, _updates) = test_controller(&app, &home);
    crate::decode::reset_audio_opens();
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.queue.tracks().len() == 1,
        "the saved list",
    );
    wait_look_done(&mut controller, 0);
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while crate::decode::audio_opens() == 0 && Instant::now() < deadline {
        controller.poll_music_folder_events();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        crate::decode::audio_opens() >= 1,
        "the new file was measured"
    );
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(
        crate::decode::audio_opens(),
        1,
        "the file whose level came from the music folder was not measured again"
    );
}

#[test]
fn an_incomplete_look_keeps_unlisted_tracks_and_their_levels() {
    let tree = TempTree::new("mf-incomplete-look");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    put_fixture(&root.join("b.flac"), "tone.flac");
    seed_cache(
        &root,
        &app,
        &home,
        &[("a.flac", Some(0.5)), ("b.flac", Some(0.4))],
    );
    let (mut controller, _updates) = test_controller(&app, &home);
    let gate = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
    let look_gate = Arc::clone(&gate);
    controller.music_folder_start.look_gate = Some(Arc::new(move || {
        let (lock, wake) = &*look_gate;
        let mut opened = lock.lock().expect("gate lock");
        while !*opened {
            opened = wake.wait(opened).expect("gate wait");
        }
    }));
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.queue.tracks().len() == 2,
        "the saved list",
    );
    let id = controller
        .music_folder_start
        .look
        .as_ref()
        .expect("the look started")
        .id;
    controller.handle_look_event(LookEvent::Done {
        id,
        root: root.clone(),
        tracks: vec![root.join("a.flac")],
        listed: controller.queue.shared_tracks(),
        plan: super::look::plan_of_a_look(
            controller.queue.tracks(),
            &[root.join("a.flac")],
            &[root.join("b.flac")],
        ),
        list: crate::prepared_track_list::PreparedList::edited(
            controller.queue.tracks(),
            &root,
            &super::look::plan_of_a_look(
                controller.queue.tracks(),
                &[root.join("a.flac")],
                &[root.join("b.flac")],
            ),
        ),
        observed: vec![observed_of(&root, "a.flac")],
        unanswered: vec![root.join("b.flac")],
        gaps: crate::drive_answer::Gaps::of(&root, &[root.join("b.flac")], &[]),
    });
    wait_look_done(&mut controller, 0);
    assert_eq!(
        controller.queue.tracks(),
        &[root.join("a.flac"), root.join("b.flac")],
        "the track of the folder that could not be listed stayed shown"
    );
    assert_eq!(
        controller.known_gain(&root.join("b.flac")),
        Some(0.4),
        "its saved level stayed too"
    );
    let (lock, wake) = &*gate;
    *lock.lock().expect("gate lock") = true;
    wake.notify_all();
}

#[test]
fn a_cached_restore_selects_the_sealed_track_when_the_keystore_answers_and_a_save_before_keeps_it()
{
    crate::session::disposable_session_path();
    let tree = TempTree::new("mf-sealed-restore");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    let saved = root.join("Z Album/track.flac");
    put_fixture(&saved, "tone.flac");
    seed_cache(
        &root,
        &app,
        &home,
        &[("a.flac", Some(0.5)), ("Z Album/track.flac", Some(0.4))],
    );
    let cache = CacheHandle::open_at(tree.path("peak-cache"));
    let sealed = cache
        .seal_selected(Path::new("Z Album/track.flac"))
        .expect("the saved track seals");
    let session = crate::session::Session {
        source_root: Some(root.clone()),
        selected_sealed: Some(sealed.clone()),
        position_secs: 0.0,
        playback_mode: PlaybackMode::InOrder,
        ..crate::session::Session::default()
    };
    session.save().expect("the session saves");
    let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&updates);
    let mut controller = Controller::new(
        Box::new(move |update| {
            sink.lock().expect("update sink").push(update);
        }),
        None,
        cache,
    );
    controller.music_folder_test_paths = Some((app.clone(), home.clone()));
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |state| return state.queue.tracks().len() == 2,
        "the cached restore list",
    );
    controller.save_session();
    assert_eq!(
        crate::session::Session::load().selected_sealed,
        Some(sealed),
        "a save before the answer kept the stored selection"
    );
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while controller.queue.current_path().is_none() && Instant::now() < deadline {
        controller.poll_restore_events();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        controller.queue.current_path(),
        Some(&saved),
        "the saved track was selected after the keystore answered"
    );
    assert!(
        !controller.audio.is_playing(),
        "the restored track stays paused"
    );
}

#[test]
fn a_blocked_cache_folder_never_stops_opening_or_commands_even_without_a_hidden_folder() {
    let tree = TempTree::new("mf-blocked-no-hidden");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    let (mut controller, _updates) = test_controller(&app, &home);
    let (entered_tx, entered_rx) = std::sync::mpsc::channel::<()>();
    let gate = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
    let hook_gate = Arc::clone(&gate);
    let wrote = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let wrote_after_release = Arc::clone(&wrote);
    controller.music_folder_test_hooks = Some(Arc::new(DesktopTestHooks {
        on_open_read: None,
        before_append: None,
        before_new_file: None,
        on_cache_operation: Some(Box::new(move |_name| {
            let _ = entered_tx.send(());
            let (lock, wake) = &*hook_gate;
            let mut opened = lock.lock().expect("gate lock");
            while !*opened {
                opened = wake.wait(opened).expect("gate wait");
            }
            wrote_after_release.store(true, std::sync::atomic::Ordering::SeqCst);
        })),
    }));
    let gate_for_guard_blocked_opening = Arc::clone(&gate);
    monochromatic_waiting_in_tests::returns_while_held(
        "opening waited for the blocked cache folder",
        move || release_gate(&gate_for_guard_blocked_opening),
        || {
            controller.handle_command(Command::OpenRoot {
                root: root.clone(),
                select: None,
                play: false,
            });
        },
    );
    assert!(
        entered_rx
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .is_ok(),
        "the worker reached the folder"
    );
    assert!(
        !wrote.load(std::sync::atomic::Ordering::SeqCst),
        "the folder operation was still held after opening"
    );
    let gate_for_guard_commands = Arc::clone(&gate);
    monochromatic_waiting_in_tests::returns_while_held(
        "commands waited for the blocked cache folder",
        move || release_gate(&gate_for_guard_commands),
        || {
            controller.handle_command(Command::TogglePlay);
            controller.handle_command(Command::Next);
        },
    );
    assert!(
        !wrote.load(std::sync::atomic::Ordering::SeqCst),
        "the folder operation was still held after the commands"
    );
    release_gate(&gate);
}

#[test]
fn a_change_during_the_look_restarts_it_and_keeps_the_new_file() {
    let tree = TempTree::new("mf-look-retry");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_cache(&root, &app, &home, &[("a.flac", Some(0.5))]);
    let (mut controller, _updates) = test_controller(&app, &home);
    let gate = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
    let look_gate = Arc::clone(&gate);
    controller.music_folder_start.look_gate = Some(Arc::new(move || {
        let (lock, wake) = &*look_gate;
        let mut opened = lock.lock().expect("gate lock");
        while !*opened {
            opened = wake.wait(opened).expect("gate wait");
        }
    }));
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.look.is_some(),
        "the look started",
    );
    put_fixture(&root.join("new.flac"), "tone.mp3");
    crate::folder_listing::reset_listing_counts();
    controller.handle_source_changed(monochromatic_debounced_folder_watch::Change::Paths(
        monochromatic_debounced_folder_watch::DirtyPaths::single(root.join("new.flac"), false),
    ));
    let (lock, wake) = &*gate;
    *lock.lock().expect("gate lock") = true;
    wake.notify_all();
    wait_look_done(&mut controller, 0);
    assert!(
        crate::folder_listing::listed_folders() >= 2,
        "the stale look was started again, so the folder was walked a second time"
    );
    assert!(
        controller
            .music_folder_start
            .last_observed
            .iter()
            .any(|file| return file.path == b"new.flac"),
        "the retried look took the file that came while it ran"
    );
}

#[test]
fn a_read_only_folder_tells_settings_and_a_write_after_it_is_writable_clears_it() {
    if crate::folder_rights_and_links_for_tests::writing_cannot_be_taken_away() {
        return;
    }
    let tree = TempTree::new("mf-read-only");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_cache(&root, &app, &home, &[("a.flac", Some(0.5))]);
    let (mut controller, updates) = test_controller(&app, &home);
    open_cached_folder(&mut controller, &root);
    wait_look_done(&mut controller, 0);
    let cache_folder = root.join(".monochromatic-music-player");
    crate::folder_rights_and_links_for_tests::take_writing_away(&cache_folder);
    let observed = observed_of(&root, "a.flac");
    controller
        .music_folder_start
        .library
        .as_ref()
        .expect("worker")
        .record_measurement(
            observed,
            Decision {
                gain: 0.7,
                kind: DecisionKind::FullScanExact,
                measured_peak: 0.7,
                duration_secs: 1.0,
            },
            None,
        )
        .expect("record request");
    std::thread::sleep(Duration::from_millis(50));
    controller
        .music_folder_start
        .library
        .as_ref()
        .expect("worker")
        .flush_facts()
        .expect("flush request");
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.last_flush_failure.is_some(),
        "the failed flush",
    );
    {
        let seen = updates.lock().expect("updates");
        assert!(
            seen.iter()
                .any(|update| return matches!(update, Update::FolderWriteNotice(Some(_)))),
            "Settings was told about the folder"
        );
    }
    crate::folder_rights_and_links_for_tests::give_writing_back(&cache_folder);
    controller
        .music_folder_start
        .library
        .as_ref()
        .expect("worker")
        .flush_facts()
        .expect("flush request");
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.last_flush_failure.is_none(),
        "the working flush",
    );
    {
        let seen = updates.lock().expect("updates");
        assert!(
            seen.iter()
                .any(|update| return matches!(update, Update::FolderWriteNotice(None))),
            "Settings was told the folder can be written again"
        );
    }
}

#[test]
fn a_measured_batch_goes_to_the_facts_with_one_write() {
    let tree = TempTree::new("mf-measured-batch");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    put_fixture(&root.join("b.flac"), "tone.wav");
    seed_cache(&root, &app, &home, &[("a.flac", None), ("b.flac", None)]);
    let (mut controller, _updates) = test_controller(&app, &home);
    open_cached_folder(&mut controller, &root);
    wait_look_done(&mut controller, 0);
    let before = cache_snapshot(&root.join(".monochromatic-music-player"));
    {
        let mut measured = controller
            .music_folder_start
            .measured
            .lock()
            .expect("measured");
        let decision_a = Decision {
            gain: 0.5,
            kind: DecisionKind::FullScanExact,
            measured_peak: 0.5,
            duration_secs: 1.0,
        };
        let decision_b = Decision {
            gain: 0.4,
            kind: DecisionKind::FullScanExact,
            measured_peak: 0.4,
            duration_secs: 1.0,
        };
        let file_a = observed_of(&root, "a.flac");
        let file_b = observed_of(&root, "b.flac");
        measured.push((
            root.join("a.flac"),
            crate::sweep_report::FileStamp {
                size: file_a.size,
                time_nanos: file_a.time_nanos,
            },
            decision_a,
        ));
        measured.push((
            root.join("b.flac"),
            crate::sweep_report::FileStamp {
                size: file_b.size,
                time_nanos: file_b.time_nanos,
            },
            decision_b,
        ));
    }
    controller.poll_music_folder_events();
    let visited_before = controller.music_folder_start.entries_visited;
    controller.request_facts_flush();
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.entries_visited > visited_before,
        "the written batch",
    );
    let after = cache_snapshot(&root.join(".monochromatic-music-player"));
    let changed = after
        .iter()
        .filter(|(name, bytes, _)| {
            return !before
                .iter()
                .any(|(old, old_bytes, _)| return old == name && old_bytes == bytes);
        })
        .count();
    assert_eq!(
        changed, 1,
        "the two measured levels went out in one facts write"
    );
}

#[test]
fn a_restart_reports_known_rows_without_private_cache_or_duration_probes() {
    let tree = TempTree::new("mf-known-rows-restart");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_cache(&root, &app, &home, &[("a.flac", Some(0.5))]);
    let (mut controller, _updates) = test_controller(&app, &home);
    let reports = Arc::new(Mutex::new(Vec::new()));
    let report_sink = Arc::clone(&reports);
    controller.sweep_sink =
        Arc::new(move |report| report_sink.lock().expect("reports").push(report));
    open_cached_folder(&mut controller, &root);
    crate::duration_probe::reset_duration_probes();
    wait_look_done(&mut controller, 0);
    wait_until(
        &mut controller,
        |_state| {
            let seen = reports.lock().expect("reports");
            return seen.iter().any(|report| return matches!(report, crate::sweep_report::SweepReport::Peeked { measures, .. } if measures.iter().any(|(path, measure)| return path == &root.join("a.flac") && measure.duration_secs == Some(1.0) && measure.peak_dbtp.is_some())));
        },
        "the known row from the library file",
    );
    assert_eq!(
        crate::duration_probe::duration_probes(),
        0,
        "a known row does not open the music file"
    );
}

#[test]
fn a_level_without_a_length_is_probed_once_and_stored_in_the_file() {
    let tree = TempTree::new("mf-level-no-length");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_cache_with_duration(&root, &app, &home, &[("a.flac", Some(0.5))], 0.0);
    let (mut controller, _updates) = test_controller(&app, &home);
    let reports = Arc::new(Mutex::new(Vec::new()));
    let report_sink = Arc::clone(&reports);
    controller.sweep_sink =
        Arc::new(move |report| report_sink.lock().expect("reports").push(report));
    open_cached_folder(&mut controller, &root);
    crate::duration_probe::reset_duration_probes();
    wait_look_done(&mut controller, 0);
    wait_until(
        &mut controller,
        |_state| {
            let seen = reports.lock().expect("reports");
            return seen.iter().any(|report| return matches!(report, crate::sweep_report::SweepReport::Peeked { measures, .. } if measures.iter().any(|(path, measure)| return path == &root.join("a.flac") && measure.duration_secs.is_some())));
        },
        "the probed length",
    );
    assert_eq!(
        crate::duration_probe::duration_probes(),
        1,
        "the missing length opened the file once"
    );
    wait_until(
        &mut controller,
        |state| {
            return state
                .music_folder_start
                .known_facts
                .lock()
                .map(|facts| {
                    return facts
                        .get(&root.join("a.flac"))
                        .and_then(|fact| return fact.duration_secs)
                        .is_some();
                })
                .unwrap_or(false);
        },
        "the probed length kept in known facts",
    );
    controller.request_facts_flush();
    wait_until(
        &mut controller,
        |state| {
            return state.music_folder_start.last_flush_failure.is_none()
                && state.music_folder_start.folder_writable == Some(true);
        },
        "the flush of the probed length",
    );
    drop(controller);
    crate::duration_probe::reset_duration_probes();
    let (mut again, _updates_again) = test_controller(&app, &home);
    let reports_again = Arc::new(Mutex::new(Vec::new()));
    let report_sink_again = Arc::clone(&reports_again);
    again.sweep_sink =
        Arc::new(move |report| report_sink_again.lock().expect("reports").push(report));
    open_cached_folder(&mut again, &root);
    wait_look_done(&mut again, 0);
    wait_until(
        &mut again,
        |_state| {
            let seen = reports_again.lock().expect("reports");
            return seen.iter().any(|report| return matches!(report, crate::sweep_report::SweepReport::Peeked { measures, .. } if measures.iter().any(|(path, measure)| return path == &root.join("a.flac") && measure.duration_secs.is_some())));
        },
        "the stored length on the next start",
    );
    assert_eq!(
        crate::duration_probe::duration_probes(),
        0,
        "the stored length was not probed again"
    );
}

#[test]
fn a_second_device_measures_nothing_before_the_first_write_and_after_takeover() {
    let tree = TempTree::new("mf-second-device-file");
    let root = tree.path("library");
    let app = tree.path("app");
    let other_app = tree.path("other-app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    put_fixture(&root.join("b.wav"), "tone.wav");
    seed_cache(
        &root,
        &other_app,
        &home,
        &[("a.flac", Some(0.42)), ("b.wav", Some(0.43))],
    );
    crate::duration_probe::reset_duration_probes();
    crate::decode::reset_audio_opens();
    let (mut controller, _updates) = test_controller(&app, &home);
    let reports = Arc::new(Mutex::new(Vec::new()));
    let report_sink = Arc::clone(&reports);
    controller.sweep_sink =
        Arc::new(move |report| report_sink.lock().expect("reports").push(report));
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.folder_writable == Some(true),
        "the first write to the new device file",
    );
    wait_look_done(&mut controller, 0);
    wait_until(
        &mut controller,
        |_state| {
            let seen = reports.lock().expect("reports");
            return seen.iter().any(|report| return matches!(report, crate::sweep_report::SweepReport::Peeked { measures, .. } if measures.len() >= 2));
        },
        "the taken-over rows",
    );
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(
        crate::duration_probe::duration_probes(),
        0,
        "the taken-over levels opened no file"
    );
    assert_eq!(
        crate::decode::audio_opens(),
        0,
        "no sweep measured before the first write or after takeover"
    );
    assert_eq!(controller.known_gain(&root.join("a.flac")), Some(0.42));
}

#[test]
fn a_visible_lookup_of_known_rows_reads_the_file_facts_not_the_private_cache() {
    let tree = TempTree::new("mf-visible-known");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_cache(&root, &app, &home, &[("a.flac", Some(0.5))]);
    let (mut controller, updates) = test_controller(&app, &home);
    open_cached_folder(&mut controller, &root);
    crate::duration_probe::reset_duration_probes();
    controller.lookup_visible_tracks(&[0]);
    wait_until(
        &mut controller,
        |_state| {
            let seen = updates.lock().expect("updates");
            return seen.iter().any(|update| return matches!(update, Update::CachedMeasures(list) if list.iter().any(|(path, measure)| return path == &root.join("a.flac") && measure.duration_secs == Some(1.0) && measure.peak_dbtp.is_some())));
        },
        "the visible known row",
    );
    assert_eq!(
        crate::duration_probe::duration_probes(),
        0,
        "the visible lookup opened no music file"
    );
    assert_eq!(
        controller.peaks.upsert_calls(),
        0,
        "the visible lookup wrote nothing to the private cache"
    );
}

/// The reports of the measuring sweeps go into the returned list.
fn listen_to_sweeps(
    controller: &mut Controller
) -> Arc<Mutex<Vec<crate::sweep_report::SweepReport>>> {
    let reports = Arc::new(Mutex::new(Vec::new()));
    let report_sink = Arc::clone(&reports);
    controller.sweep_sink =
        Arc::new(move |report| report_sink.lock().expect("reports").push(report));
    return reports;
}

/// Whether a sweep measured a track.
fn a_track_was_measured(reports: &Arc<Mutex<Vec<crate::sweep_report::SweepReport>>>) -> bool {
    return reports
        .lock()
        .expect("reports")
        .iter()
        .any(|report| return matches!(report, crate::sweep_report::SweepReport::Measures { measures, .. } if !measures.is_empty()));
}

/// Measuring waits for the first answer about a write.
/// When the library in the folder cannot be opened at all,
/// that answer never comes.
#[test]
fn a_library_that_cannot_be_opened_is_measured_all_the_same() {
    let tree = TempTree::new("mf-cannot-open");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    std::fs::write(&app, "a file where the app's own folder belongs").expect("file");
    put_fixture(&root.join("a.flac"), "tone.flac");
    let (mut controller, _updates) = test_controller(&app, &home);
    let reports = listen_to_sweeps(&mut controller);
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |_state| return a_track_was_measured(&reports),
        "a measured track",
    );
}

/// Measuring waits for the first answer about a write.
/// A hidden folder that cannot be listed at the look,
/// as on a drive with a short failure,
/// must not swallow that answer.
#[test]
fn a_hidden_folder_that_cannot_be_listed_at_the_look_stops_no_measuring() {
    let tree = TempTree::new("mf-unlisted-at-look");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_cache(&root, &app, &home, &[("a.flac", None)]);
    let cache_folder = root.join(crate::music_folder_cache::CACHE_FOLDER_NAME);
    let hidden = cache_folder.clone();
    let (mut controller, _updates) = test_controller(&app, &home);
    let reports = listen_to_sweeps(&mut controller);
    // Files in it can still be opened by name, but it cannot be listed.
    controller.music_folder_start.look_gate = Some(Arc::new(move || {
        crate::folder_rights_and_links_for_tests::take_listing_away(&hidden);
    }));
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |_state| return a_track_was_measured(&reports),
        "a measured track",
    );
    crate::folder_rights_and_links_for_tests::give_listing_back(&cache_folder);
}

// A folder the system denies keeps the levels known of the files in it, while the rest of the look stays whole.
#[test]
fn a_look_past_a_denied_folder_keeps_its_levels_and_marks_a_deleted_file_gone() {
    if crate::drive_answer::tests::rights_cannot_be_taken_away() {
        return;
    }
    let tree = TempTree::new("mf-denied");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(root.join("sub")).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    for name in ["a.flac", "b.flac", "sub/c.flac"] {
        put_fixture(&root.join(name), "tone.flac");
    }
    seed_cache(
        &root,
        &app,
        &home,
        &[
            ("a.flac", Some(0.5)),
            ("b.flac", Some(0.4)),
            ("sub/c.flac", Some(0.3)),
        ],
    );
    std::fs::remove_file(root.join("b.flac")).expect("deleted while closed");
    let locked = crate::drive_answer::tests::Locked::new(&root.join("sub"));
    let (mut controller, _updates) = test_controller(&app, &home);
    open_cached_folder(&mut controller, &root);
    wait_look_done(&mut controller, 0);
    drop(controller);
    drop(locked);
    let library = MusicFolderLibrary::open(
        OpenRequest {
            saved_folder: None,
            opened_folder: root.clone(),
            app_folder: app.clone(),
            home_folder: home.clone(),
            identity: crate::peakcache::cache_identity(),
        },
        std::thread::current(),
    );
    let MusicFolderEvent::Opened(Ok(answer)) = wait_worker_event(&library) else {
        panic!("the folder opens again");
    };
    let mut names: Vec<PathBuf> = answer
        .library
        .gains
        .iter()
        .map(|(path, _, _)| return path.clone())
        .collect();
    names.sort();
    assert_eq!(names, vec![root.join("a.flac"), root.join("sub/c.flac")]);
}

// A denied folder, as the `lost+found` at the root of an ext4 drive, leaves the rest of the look whole, so a track
// deleted while the app was closed leaves. A link that leads in a circle gives no answer, so its track stays.
#[test]
fn a_look_past_a_refused_folder_drops_what_was_deleted_and_keeps_what_gave_no_answer() {
    let tree = TempTree::new("mf-refused");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(root.join("lost+found")).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    for name in ["a.flac", "b.flac", "c.flac"] {
        put_fixture(&root.join(name), "tone.flac");
    }
    seed_cache(
        &root,
        &app,
        &home,
        &[
            ("a.flac", Some(0.5)),
            ("b.flac", Some(0.4)),
            ("c.flac", Some(0.3)),
        ],
    );
    std::fs::remove_file(root.join("b.flac")).expect("deleted while closed");
    std::fs::remove_file(root.join("c.flac")).expect("replaced");
    crate::folder_rights_and_links_for_tests::link_to(&root.join("c.flac"), &root.join("c.flac"));
    let _locked = crate::drive_answer::tests::Locked::new(&root.join("lost+found"));
    let (mut controller, _updates) = test_controller(&app, &home);
    open_cached_folder(&mut controller, &root);
    wait_look_done(&mut controller, 0);
    assert_eq!(
        controller.queue.tracks(),
        &[root.join("a.flac"), root.join("c.flac")]
    );
}
