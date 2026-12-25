//! Tests that an answer costs the controller only what changed
//! and that the controller waits for no other thread.
//!
//! What:
//! The counts are of rows an answer carries and the controller goes through,
//! never of time.
//! The peak cache's thread is held by a test request,
//! as a slow drive would hold it.
//! Why:
//! a clock on a fast drive hides both faults.

use super::*;
use crate::controller_sealed_selection::Sealing;
use crate::music_folder_library_service::{
    DesktopTestHooks,
    FactChanges,
    MusicFolderEvent,
    MusicFolderLibrary,
    OpenRequest,
};
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
use crate::sweep_report::KnownFact;
use std::sync::Arc;
use std::time::{
    Duration,
    Instant,
};
use truepeak_core::Decision;
use truepeak_core::DecisionKind;
use truepeak_core::appended_records::ListeningState;
use truepeak_core::facts_of_a_library::{
    FolderLook,
    Level,
    ObservedFile,
};

/// Tracks measured in one batch.
const BATCH: usize = 4;

/// Wait for one worker event.
fn next_event(library: &MusicFolderLibrary) -> MusicFolderEvent {
    let deadline = Instant::now() + crate::refresh_test_support::HANG_LIMIT;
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
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// A made-up file of the library;
/// no file of it exists.
fn made_up(index: usize) -> ObservedFile {
    return ObservedFile {
        path: format!("album/track {index:05}.flac").into_bytes(),
        size: 1000,
        time_nanos: 1,
    };
}

/// The rows each answer carries,
/// for a library of `tracks` made-up tracks:
/// one look,
/// one flushed batch and one look without changes.
fn rows_carried(tracks: usize) -> (usize, usize, usize) {
    let tree = TempTree::new("answer-rows");
    let root = tree.path("library");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    let library = MusicFolderLibrary::open(
        OpenRequest {
            saved_folder: None,
            opened_folder: root,
            app_folder: tree.path("app"),
            home_folder: home,
            identity: crate::peakcache::cache_identity(),
        },
        std::thread::current(),
    );
    assert!(matches!(
        next_event(&library),
        MusicFolderEvent::Opened(Ok(_))
    ));
    let files: Vec<ObservedFile> = (0..tracks).map(made_up).collect();
    let look = || {
        return FolderLook {
            opened_folder: Vec::new(),
            files: files.clone(),
            ended_without_error: true,
        };
    };
    library.look(look(), 1).expect("first look");
    let MusicFolderEvent::Looked(Ok(first)) = next_event(&library) else {
        panic!("the first look was not answered");
    };
    for file in files.iter().take(BATCH) {
        library
            .record_measurement(
                file.clone(),
                Decision {
                    gain: 0.5,
                    kind: DecisionKind::FullScanExact,
                    measured_peak: 0.5,
                    duration_secs: 1.0,
                },
                None,
            )
            .expect("measurement");
        assert!(matches!(
            next_event(&library),
            MusicFolderEvent::Measured(Ok(_))
        ));
    }
    library.flush_facts().expect("flush");
    let MusicFolderEvent::Flushed {
        changes: batch,
        ..
    } = next_event(&library)
    else {
        panic!("the flush was not answered");
    };
    library.look(look(), 1).expect("second look");
    let MusicFolderEvent::Looked(Ok(second)) = next_event(&library) else {
        panic!("the second look was not answered");
    };
    assert!(
        second.look.known.is_empty(),
        "unchanged tracks are not listed to the controller"
    );
    let rows = |changes: &FactChanges| return changes.facts.len() + changes.ended.len();
    return (
        rows(&first.changes),
        rows(&batch),
        rows(&second.changes) + second.look.known.len(),
    );
}

#[test]
fn an_answer_carries_the_changed_rows_and_no_more_in_a_larger_library() {
    let small = rows_carried(20);
    let large = rows_carried(400);
    // A file seen for the first time has no level yet, so the first look hands over no row of its own:
    // it would otherwise be every track of the library, taken in on the controller's thread.
    assert_eq!(small, (0, BATCH, 0));
    assert_eq!(large, (0, BATCH, 0));
}

/// A silent controller over one cache handle.
fn controller_over(cache: CacheHandle) -> Controller {
    return Controller::new(Box::new(|_| {}), None, cache);
}

/// One measured row.
fn measured(
    path: &Path,
    gain: f32,
) -> FactChanges {
    let level = Level {
        gain,
        measured_peak: 0.5,
        kind: DecisionKind::FullScanExact,
    };
    return FactChanges {
        facts: vec![(
            path.to_path_buf(),
            KnownFact {
                duration_secs: Some(1.0),
                level: Some(level),
            },
        )],
        ended: Vec::new(),
        gains: vec![(path.to_path_buf(), gain, level.kind)],
    };
}

/// Hold the cache's thread,
/// and let it go after a while so that a wait for it fails the test instead of hanging it.
fn hold(cache: &CacheHandle) -> (std::sync::mpsc::Sender<()>, Instant) {
    let release = cache.hold_actor_for_test();
    let later = release.clone();
    let _detached = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        let _ = later.send(());
    });
    return (release, Instant::now());
}

#[test]
fn the_controller_goes_through_the_rows_of_an_answer_only() {
    let tree = TempTree::new("answer-visited");
    let mut controller = controller_over(CacheHandle::open_at(tree.path("cache")));
    let track = tree.path("a.flac");
    controller.apply_fact_changes(measured(&track, 0.5));
    assert_eq!(controller.music_folder_start.entries_visited, 2);
}

#[test]
fn a_level_that_just_came_is_known_while_the_cache_thread_is_held() {
    let tree = TempTree::new("answer-level-held");
    let cache = CacheHandle::open_at(tree.path("cache"));
    let mut controller = controller_over(cache.clone());
    let track = tree.path("a.flac");
    let (release, held_at) = hold(&cache);
    controller.apply_fact_changes(measured(&track, 0.5));
    assert_eq!(controller.known_gain(&track), Some(0.5));
    assert!(
        held_at.elapsed() < Duration::from_secs(2),
        "the controller waited for the cache's thread"
    );
    release.send(()).expect("the cache's thread is held");
}

#[test]
fn a_forgotten_level_does_not_come_back_from_the_table_while_the_cache_thread_is_held() {
    let tree = TempTree::new("answer-forgotten");
    let cache = CacheHandle::open_at(tree.path("cache"));
    let track = tree.path("a.flac");
    cache.record_gains(vec![(track.clone(), 0.5, DecisionKind::FullScanExact)]);
    let _ = cache.read_stats();
    assert_eq!(cache.gain_of_path(&track), Some(0.5));
    let (release, held_at) = hold(&cache);
    cache.forget_gains(vec![track.clone()]);
    assert_eq!(cache.gain_of_path(&track), None);
    assert!(
        held_at.elapsed() < Duration::from_secs(2),
        "forgetting waited for the cache's thread"
    );
    release.send(()).expect("the cache's thread is held");
    let _ = cache.read_stats();
    assert_eq!(cache.gain_of_path(&track), None);
}

#[test]
fn a_quit_with_a_held_cache_thread_stores_no_other_tracks_name() {
    let tree = TempTree::new("answer-quit-held");
    let cache = CacheHandle::open_at(tree.path("cache"));
    let mut controller = controller_over(cache.clone());
    let root = tree.path("library");
    controller.source_root = Some(root.clone());
    controller.queue.set_tracks(vec![root.join("b.flac")]);
    controller.queue.play_index(0);
    let stored = crate::session::Session {
        selected_sealed: Some("sealed name of another track".to_string()),
        ..crate::session::Session::default()
    };
    let (release, held_at) = hold(&cache);
    let saved = controller.session_over(stored);
    let waited = held_at.elapsed();
    assert_eq!(saved.selected, None);
    assert_eq!(saved.selected_sealed, None);
    assert!(
        waited < Duration::from_secs(2),
        "the quit waited {waited:?}"
    );
    release.send(()).expect("the cache's thread is held");
}

#[test]
fn a_state_stored_while_the_cache_thread_is_held_is_stored_again_with_its_sealed_name() {
    let tree = TempTree::new("answer-pause-held");
    crate::session::disposable_session_path();
    let cache = CacheHandle::open_at(tree.path("cache"));
    let mut controller = controller_over(cache.clone());
    controller.source_root = Some(tree.path("library"));
    let state = ListeningState {
        path: b"a.flac".to_vec(),
        position_secs: 3.0,
        written_at_nanos: 7,
    };
    let (release, held_at) = hold(&cache);
    controller.store_listening_state_in_session(&state);
    assert!(
        held_at.elapsed() < Duration::from_secs(2),
        "the pause waited for the cache's thread"
    );
    let while_held = crate::session::Session::load();
    assert_eq!(while_held.selected, None, "the plain name is not stored");
    assert_eq!(while_held.selected_sealed, None);
    release.send(()).expect("the cache's thread is held");
    let _ = cache.read_stats();
    controller.poll_sealed_names();
    assert!(crate::session::Session::load().selected_sealed.is_some());
    assert!(matches!(
        controller
            .sealed_selection
            .take(&cache, Path::new("a.flac"), Duration::ZERO),
        Sealing::Sealed(_)
    ));
}

#[test]
fn a_look_without_changes_starts_no_new_sweep() {
    let tree = TempTree::new("answer-no-sweep");
    let mut controller = controller_over(CacheHandle::open_degraded());
    controller.source_root = Some(tree.path("library"));
    let unchanged = || {
        return crate::music_folder_library_service::LookIntegration {
            look: truepeak_core::facts_of_a_library::LookReport::default(),
            takeover: None,
            flush: None,
            changes: FactChanges::default(),
        };
    };
    controller.on_look_integrated(unchanged());
    let after_first = controller.analysis_generation;
    controller.on_look_integrated(unchanged());
    assert_eq!(controller.analysis_generation, after_first);
}
/// Open a library in a fresh tree with the given hooks and wait for the opening answer.
fn open_with(
    tree: &TempTree,
    hooks: DesktopTestHooks,
) -> (MusicFolderLibrary, OpenRequest) {
    let root = tree.path("library");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    let request = OpenRequest {
        saved_folder: None,
        opened_folder: root,
        app_folder: tree.path("app"),
        home_folder: home,
        identity: crate::peakcache::cache_identity(),
    };
    let library = MusicFolderLibrary::open_with_hooks(
        request.clone(),
        std::thread::current(),
        Arc::new(hooks),
        None,
    );
    assert!(matches!(
        next_event(&library),
        MusicFolderEvent::Opened(Ok(_))
    ));
    return (library, request);
}

#[test]
fn an_unwritable_folder_hands_back_each_waiting_record_once() {
    let tree = TempTree::new("answer-kept");
    let (library, _request) = open_with(
        &tree,
        DesktopTestHooks {
            on_open_read: None,
            before_append: Some(Box::new(|_| {
                return Err(std::io::ErrorKind::PermissionDenied.into());
            })),
            before_new_file: Some(Box::new(|_| {
                return Err(std::io::ErrorKind::PermissionDenied.into());
            })),
            on_cache_operation: None,
        },
    );
    let kept_after_look = |files: Vec<ObservedFile>| {
        library
            .look(
                FolderLook {
                    opened_folder: Vec::new(),
                    files,
                    ended_without_error: true,
                },
                1,
            )
            .expect("look");
        let MusicFolderEvent::Looked(Ok(answer)) = next_event(&library) else {
            panic!("the look was not answered");
        };
        let flush = answer.flush.expect("a flush");
        assert!(flush.failure.is_some());
        return flush.kept.len();
    };
    assert_eq!(kept_after_look(vec![made_up(1), made_up(2)]), 2);
    assert_eq!(kept_after_look(vec![made_up(1), made_up(2), made_up(3)]), 1);
}

#[test]
fn the_next_library_opens_without_making_the_caller_wait_for_the_old_one() {
    let tree = TempTree::new("answer-old-worker");
    let (previous, request) = open_with(
        &tree,
        DesktopTestHooks {
            on_open_read: None,
            before_append: None,
            before_new_file: Some(Box::new(|_| {
                std::thread::sleep(Duration::from_secs(2));
                return Ok(());
            })),
            on_cache_operation: None,
        },
    );
    previous
        .look(
            FolderLook {
                opened_folder: Vec::new(),
                files: vec![made_up(1)],
                ended_without_error: true,
            },
            1,
        )
        .expect("look");
    // The old worker is now inside its slow write, or on its way there.
    let started = Instant::now();
    let next = MusicFolderLibrary::open_after(request, std::thread::current(), Some(previous));
    let waited = started.elapsed();
    // Dropping the old worker on this thread would take its whole bounded wait, a quarter of a second.
    assert!(
        waited < Duration::from_millis(150),
        "the caller waited {waited:?}"
    );
    assert!(matches!(next_event(&next), MusicFolderEvent::Opened(Ok(_))));
}
