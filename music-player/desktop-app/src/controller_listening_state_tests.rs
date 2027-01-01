//! Real-folder tests of the last track and position written with the music folder.

use super::*;
use crate::command::{
    Command,
    PlaybackMode,
};
use crate::controller::Controller;
use crate::music_folder_library_service::{
    DesktopTestHooks,
    MusicFolderEvent,
    MusicFolderLibrary,
    OpenRequest,
};
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
use monochromatic_waiting_in_tests::A_HANG;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};
use truepeak_core::appended_records::{
    FORMAT_VERSION,
    FileKind,
    ListeningState,
    file_name,
    parse_file_name,
    read_records,
};
use truepeak_core::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};

const START_NS: u64 = 1_700_000_000_000_000_000;

fn put_fixture(
    path: &Path,
    fixture: &str,
) {
    std::fs::create_dir_all(path.parent().expect("folder")).expect("folder");
    std::fs::copy(PathBuf::from("fixture").join(fixture), path).expect("fixture copied");
}

fn observe(
    root: &Path,
    relative: &str,
) -> ObservedFile {
    let path = root.join(relative);
    let meta = std::fs::metadata(&path).expect("metadata");
    return ObservedFile {
        path: relative.as_bytes().to_vec(),
        size: meta.len(),
        time_nanos: crate::peakcache::system_time_ns(meta.modified().expect("modified")),
    };
}

fn wait_event(library: &MusicFolderLibrary) -> MusicFolderEvent {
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
        assert!(Instant::now() < deadline, "no worker event");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn seed_library(
    root: &Path,
    app: &Path,
    home: &Path,
    tracks: &[&str],
    state: Option<(&str, f64, i128)>,
) {
    let request = OpenRequest {
        saved_folder: None,
        opened_folder: root.to_path_buf(),
        app_folder: app.to_path_buf(),
        home_folder: home.to_path_buf(),
        identity: crate::peakcache::cache_identity(),
    };
    let library = MusicFolderLibrary::open(request, std::thread::current());
    match wait_event(&library) {
        MusicFolderEvent::Opened(Ok(_)) => {}
        other => panic!("open failed: {other:?}"),
    }
    let files: Vec<ObservedFile> = tracks
        .iter()
        .map(|name| return observe(root, name))
        .collect();
    library
        .apply_look(
            FolderLook {
                opened_folder: Vec::new(),
                files,
                ended_without_error: true,
            },
            1,
        )
        .expect("look");
    match wait_event(&library) {
        MusicFolderEvent::LookApplied(Ok(_), _) => {}
        other => panic!("look failed: {other:?}"),
    }
    library.flush_facts().expect("flush");
    match wait_event(&library) {
        MusicFolderEvent::Flushed {
            result,
            ..
        } => assert!(result.failure.is_none()),
        other => panic!("flush failed: {other:?}"),
    }
    if let Some((name, position, written)) = state {
        library
            .write_listening_state(ListeningState {
                path: name.as_bytes().to_vec(),
                position_secs: position,
                written_at_nanos: written,
            })
            .expect("state");
        match wait_event(&library) {
            MusicFolderEvent::ListeningWritten(result) => assert!(result.failure.is_none()),
            other => panic!("state failed: {other:?}"),
        }
    }
}

fn test_controller(
    app: &Path,
    home: &Path,
    cache: CacheHandle,
    hooks: Option<DesktopTestHooks>,
) -> Controller {
    let mut controller = Controller::new(Box::new(|_update| {}), None, cache);
    controller.music_folder_test_paths = Some((app.to_path_buf(), home.to_path_buf()));
    controller.music_folder_test_hooks = hooks.map(Arc::new);
    return controller;
}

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
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {what}: root={:?} tracks={:?} current={:?} queue_len={} pending={}",
            controller.source_root,
            controller.queue.tracks(),
            controller.queue.current_path(),
            controller.queue.tracks().len(),
            controller.music_folder_start.pending_open.is_some()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn wait_writes(
    controller: &mut Controller,
    writes: &AtomicUsize,
    expected: usize,
    what: &str,
) {
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while writes.load(Ordering::SeqCst) < expected {
        controller.poll_music_folder_events();
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {what}: got {}",
            writes.load(Ordering::SeqCst)
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    controller.poll_music_folder_events();
}

/// What:
///     `is_listening_file` says whether `path` names a listening-state record by its own file name.
/// Why:
///     a stand-in refuses only the file kind it means,
///     even when its folder's name holds "listening".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isListeningFile(path: string): boolean { return basename(path).startsWith("listening-"); }
/// ```
fn is_listening_file(path: &Path) -> bool {
    return path
        .file_name()
        .is_some_and(|name| return name.to_string_lossy().starts_with("listening-"));
}

fn counting_hooks(counter: Arc<AtomicUsize>) -> DesktopTestHooks {
    let append_counter = Arc::clone(&counter);
    let new_counter = Arc::clone(&counter);
    return DesktopTestHooks {
        on_open_read: None,
        before_append: Some(Box::new(move |path| {
            if is_listening_file(path) {
                append_counter.fetch_add(1, Ordering::SeqCst);
            }
            return Ok(());
        })),
        before_new_file: Some(Box::new(move |path| {
            if is_listening_file(path) {
                new_counter.fetch_add(1, Ordering::SeqCst);
            }
            return Ok(());
        })),
        on_cache_operation: None,
    };
}

fn write_long_wav(
    path: &Path,
    seconds: u32,
) {
    let rate: u32 = 8_000;
    let frames = rate * seconds;
    let data_bytes = frames * 2;
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&(rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for n in 0..frames {
        let sample = ((n as f64 * 0.01).sin() * 1000.0) as i16;
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    std::fs::write(path, bytes).expect("wav written");
}

#[test]
fn pause_stop_track_change_lost_front_and_quit_write_only_when_the_place_changed() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("listen-events");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("root");
    std::fs::create_dir_all(&home).expect("home");
    for name in ["a.flac", "b.flac", "c.flac"] {
        put_fixture(&root.join(name), "tone.flac");
    }
    seed_library(&root, &app, &home, &["a.flac", "b.flac", "c.flac"], None);
    let writes = Arc::new(AtomicUsize::new(0));
    let mut controller = test_controller(
        &app,
        &home,
        CacheHandle::open_degraded(),
        Some(counting_hooks(Arc::clone(&writes))),
    );
    controller.listening_test_now_ns = Some(START_NS);
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: Some(root.join("a.flac")),
        play: false,
    });
    wait_until(
        &mut controller,
        |c| return c.source.is_some(),
        "track selected",
    );
    controller.handle_command(Command::SetPageScope((0..3).collect()));
    controller.handle_command(Command::Play);
    assert!(controller.audio.is_playing());
    controller.handle_command(Command::Pause);
    wait_writes(&mut controller, &writes, 1, "pause write");
    assert_eq!(writes.load(Ordering::SeqCst), 1, "pause wrote once");
    controller.handle_command(Command::Pause);
    controller.handle_command(Command::WindowLostFront);
    assert_eq!(
        writes.load(Ordering::SeqCst),
        1,
        "identical place wrote nothing"
    );
    controller.handle_command(Command::Next);
    controller.handle_command(Command::Next);
    assert!(
        controller.listening_due_nanos.is_some(),
        "skips wait for the debounce"
    );
    assert_eq!(
        writes.load(Ordering::SeqCst),
        1,
        "skips wait for the debounce"
    );
    controller.listening_test_now_ns = Some(START_NS + LISTENING_DEBOUNCE_NANOS + 1);
    controller.poll_music_folder_events();
    wait_writes(&mut controller, &writes, 2, "skip write");
    assert_eq!(
        writes.load(Ordering::SeqCst),
        2,
        "a row of skips is one write"
    );
    controller.poll_music_folder_events();
    assert_eq!(writes.load(Ordering::SeqCst), 2);
    controller.listening_test_now_ns = Some(START_NS + LISTENING_DEBOUNCE_NANOS + 2_000_000_000);
    controller.save_session();
    assert_eq!(
        writes.load(Ordering::SeqCst),
        2,
        "quit with the same place wrote nothing"
    );
}

#[test]
fn two_libraries_opened_in_turn_each_come_back_to_its_own_track() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("listen-two-libs");
    let lib_a = tree.path("lib-a");
    let lib_b = tree.path("lib-b");
    let app = tree.path("app");
    let home = tree.path("home");
    for root in [&lib_a, &lib_b] {
        std::fs::create_dir_all(root).expect("root");
    }
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&lib_a.join("a1.flac"), "tone.flac");
    put_fixture(&lib_a.join("a2.flac"), "tone.flac");
    put_fixture(&lib_b.join("b1.flac"), "tone.flac");
    put_fixture(&lib_b.join("b2.flac"), "tone.flac");
    seed_library(&lib_a, &app, &home, &["a1.flac", "a2.flac"], None);
    seed_library(&lib_b, &app, &home, &["b1.flac", "b2.flac"], None);
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.listening_test_now_ns = Some(START_NS);
    controller.handle_command(Command::Restore {
        root: lib_a.clone(),
        selected: Some(lib_a.join("a2.flac")),
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |c| return c.queue.current_path() == Some(&lib_a.join("a2.flac")),
        "a2",
    );
    controller.handle_command(Command::SetPageScope((0..2).collect()));
    controller.handle_command(Command::Play);
    controller.handle_command(Command::Pause);
    controller.handle_command(Command::OpenRoot {
        root: lib_b.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |c| {
            return (c.queue.current_path().is_none() && c.queue.tracks().len() == 2)
                || c.queue.current_path() == Some(&lib_b.join("b1.flac"));
        },
        "b list",
    );
    assert_eq!(
        controller.queue.current_path(),
        None,
        "b had no saved track yet"
    );
    controller.handle_command(Command::Restore {
        root: lib_b.clone(),
        selected: Some(lib_b.join("b1.flac")),
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |c| return c.queue.current_path() == Some(&lib_b.join("b1.flac")),
        "b1",
    );
    controller.handle_command(Command::SetPageScope((0..2).collect()));
    controller.handle_command(Command::Play);
    controller.handle_command(Command::Pause);
    std::thread::sleep(Duration::from_millis(200));
    drop(controller);
    let mut again = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    again.handle_command(Command::Restore {
        root: lib_a.clone(),
        selected: None,
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut again,
        |c| return c.queue.current_path() == Some(&lib_a.join("a2.flac")),
        "a came back to a2",
    );
    drop(again);
    let mut third = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    third.handle_command(Command::OpenRoot {
        root: lib_b.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut third,
        |c| return c.queue.current_path() == Some(&lib_b.join("b1.flac")),
        "b came back to b1 when opened",
    );
}

#[test]
fn the_place_written_last_wins_wherever_it_lies() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("listen-newer-position");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("root");
    std::fs::create_dir_all(&home).expect("home");
    write_long_wav(&root.join("a.wav"), 4);
    write_long_wav(&root.join("b.wav"), 4);
    seed_library(
        &root,
        &app,
        &home,
        &["a.wav", "b.wav"],
        Some(("a.wav", 2.0, i128::from(START_NS))),
    );
    let session = crate::session::Session {
        source_root: Some(root.clone()),
        last_place: Some(crate::session::PlaceByHash {
            track: crate::session::hash_of_a_track(b"a.wav"),
            position_secs: 3.0,
            written_at_nanos: u64::try_from(START_NS + 10).expect("time"),
        }),
        position_secs: 3.0,
        position_written_at_nanos: Some(START_NS + 10),
        ..crate::session::Session::default()
    };
    session.save().expect("session saved");
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |c| return c.queue.current_path() == Some(&root.join("a.wav")) && c.source.is_some(),
        "a loaded",
    );
    assert!(
        (controller.audible_secs() - 3.0).abs() < 0.05,
        "newer session position was used, got {}",
        controller.audible_secs()
    );
    drop(controller);
    let session_other = crate::session::Session {
        source_root: Some(root.clone()),
        last_place: Some(crate::session::PlaceByHash {
            track: crate::session::hash_of_a_track(b"b.wav"),
            position_secs: 3.0,
            written_at_nanos: u64::try_from(START_NS + 20).expect("time"),
        }),
        position_secs: 3.0,
        position_written_at_nanos: Some(START_NS + 20),
        ..crate::session::Session::default()
    };
    session_other.save().expect("session saved");
    let mut second = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    second.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut second,
        |c| return c.queue.current_path() == Some(&root.join("b.wav")) && c.source.is_some(),
        "b loaded",
    );
    assert!(
        (second.audible_secs() - 3.0).abs() < 0.05,
        "the newer place of the session was used, got {}",
        second.audible_secs()
    );
    drop(second);
    let session_older = crate::session::Session {
        source_root: Some(root.clone()),
        last_place: Some(crate::session::PlaceByHash {
            track: crate::session::hash_of_a_track(b"b.wav"),
            position_secs: 3.0,
            written_at_nanos: u64::try_from(START_NS - 1).expect("time"),
        }),
        position_secs: 3.0,
        position_written_at_nanos: Some(START_NS - 1),
        ..crate::session::Session::default()
    };
    session_older.save().expect("session saved");
    let mut third = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    third.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut third,
        |c| return c.queue.current_path() == Some(&root.join("a.wav")) && c.source.is_some(),
        "a loaded again",
    );
    assert!(
        (third.audible_secs() - 2.0).abs() < 0.05,
        "the newer place of the folder was used, got {}",
        third.audible_secs()
    );
}

/// The music folder became read-only,
/// so the session holds the newer track,
/// sealed.
/// The older one of the folder is not taken for it.
#[test]
fn a_newer_sealed_track_in_the_session_is_asked_from_the_keystore() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("listen-newer-sealed");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("root");
    std::fs::create_dir_all(&home).expect("home");
    write_long_wav(&root.join("a.wav"), 4);
    write_long_wav(&root.join("b.wav"), 4);
    seed_library(
        &root,
        &app,
        &home,
        &["a.wav", "b.wav"],
        Some(("a.wav", 2.0, i128::from(START_NS))),
    );
    let session = crate::session::Session {
        source_root: Some(root.clone()),
        selected_sealed: Some(String::from("00")),
        position_secs: 3.0,
        position_written_at_nanos: Some(START_NS + 10),
        ..crate::session::Session::default()
    };
    session.save().expect("session saved");
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 3.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |c| return c.queue.tracks().len() == 2,
        "the list shown",
    );
    assert!(
        controller.queue.current_path().is_none(),
        "the older track of the folder was not taken"
    );
    assert!(
        controller.restore_run.is_some(),
        "the keystore is asked for the sealed one"
    );
}

/// The session file is saved a moment after the music folder's file and must not look newer for that.
#[test]
fn after_a_normal_end_both_places_carry_one_time() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("listen-one-time");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("root");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_library(&root, &app, &home, &["a.flac"], None);
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.listening_test_now_ns = Some(START_NS);
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: Some(root.join("a.flac")),
        play: false,
    });
    wait_until(
        &mut controller,
        |c| return c.source.is_some(),
        "track loaded",
    );
    controller.handle_command(Command::Play);
    controller.handle_command(Command::Pause);
    controller.listening_test_now_ns = Some(START_NS + 1_000);
    controller.save_session();
    assert_eq!(
        crate::session::Session::load().position_written_at_nanos,
        Some(START_NS)
    );
}

#[test]
fn a_folder_that_cannot_be_written_keeps_the_sealed_state_in_the_session_and_moves_it_when_writable()
 {
    crate::session::disposable_session_path();
    let tree = TempTree::new("listen-readonly");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("root");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_library(&root, &app, &home, &["a.flac"], None);
    let fail = Arc::new(AtomicBool::new(true));
    let append_flag = Arc::clone(&fail);
    let new_flag = Arc::clone(&fail);
    let hooks = DesktopTestHooks {
        on_open_read: None,
        before_append: Some(Box::new(move |path| {
            if is_listening_file(path) && append_flag.load(Ordering::SeqCst) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "stand-in",
                ));
            }
            return Ok(());
        })),
        before_new_file: Some(Box::new(move |path| {
            if is_listening_file(path) && new_flag.load(Ordering::SeqCst) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "stand-in",
                ));
            }
            return Ok(());
        })),
        on_cache_operation: None,
    };
    let cache = CacheHandle::open_at(tree.path("peak-cache"));
    let mut controller = test_controller(&app, &home, cache, Some(hooks));
    controller.listening_test_now_ns = Some(START_NS);
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: Some(root.join("a.flac")),
        play: false,
    });
    wait_until(
        &mut controller,
        |c| return c.source.is_some(),
        "track loaded",
    );
    controller.handle_command(Command::Play);
    controller.handle_command(Command::Pause);
    // The failed write wakes the private cache, which seals the name once it has its listing.
    wait_until(
        &mut controller,
        |_| return crate::session::Session::load().selected_sealed.is_some(),
        "the sealed state",
    );
    let stored = crate::session::Session::load();
    assert_eq!(stored.source_root, Some(root.clone()));
    assert!(
        stored.selected_sealed.is_some(),
        "the state was sealed in the app folder"
    );
    assert_eq!(stored.position_written_at_nanos, Some(START_NS));
    let cache_folder = root.join(crate::music_folder_cache::CACHE_FOLDER_NAME);
    let has_listening = match std::fs::read_dir(&cache_folder) {
        Ok(entries) => entries.filter_map(Result::ok).any(|entry| {
            return entry
                .file_name()
                .to_string_lossy()
                .starts_with("listening-");
        }),
        Err(_) => false,
    };
    assert!(
        !has_listening,
        "no listening file was left in the unwritable folder"
    );
    fail.store(false, Ordering::SeqCst);
    controller.handle_command(Command::WindowLostFront);
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    let mut moved = false;
    while Instant::now() < deadline {
        controller.poll_music_folder_events();
        if std::fs::read_dir(&cache_folder)
            .ok()
            .map(|entries| {
                return entries.filter_map(Result::ok).any(|entry| {
                    return entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with("listening-");
                });
            })
            .unwrap_or(false)
        {
            moved = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        moved,
        "the kept state moved to the folder once it could be written"
    );
}

#[test]
fn another_devices_state_is_never_read_and_a_gone_track_is_not_restored() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("listen-other-gone");
    let root = tree.path("library");
    let app = tree.path("app");
    let other_app = tree.path("other-app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("root");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    put_fixture(&root.join("b.flac"), "tone.flac");
    seed_library(&root, &app, &home, &["a.flac", "b.flac"], None);
    seed_library(
        &root,
        &other_app,
        &home,
        &["a.flac", "b.flac"],
        Some(("b.flac", 0.0, 5)),
    );
    let session = crate::session::Session {
        source_root: Some(root.clone()),
        last_place: Some(crate::session::PlaceByHash {
            track: crate::session::hash_of_a_track(b"a.flac"),
            position_secs: 0.0,
            written_at_nanos: 1,
        }),
        ..crate::session::Session::default()
    };
    session.save().expect("session");
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: Some(root.join("a.flac")),
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |c| return c.queue.current_path() == Some(&root.join("a.flac")),
        "own session track",
    );
    drop(controller);
    seed_library(
        &root,
        &app,
        &home,
        &["a.flac", "b.flac"],
        Some(("gone.flac", 0.0, 99)),
    );
    let mut second = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    second.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut second,
        |c| return c.queue.tracks().len() == 2,
        "list from cache",
    );
    std::thread::sleep(Duration::from_millis(150));
    second.poll_music_folder_events();
    assert_eq!(
        second.queue.current_path(),
        None,
        "the gone track was not restored"
    );
}

#[test]
fn a_newer_format_or_damaged_start_is_left_alone_and_the_session_fallback_counts() {
    crate::session::disposable_session_path();
    for (tag, bytes) in [
        ("newer", {
            let mut b = b"MONOAPND".to_vec();
            b.extend_from_slice(&(FORMAT_VERSION + 1).to_le_bytes());
            b
        }),
        ("damaged", b"broken-start".to_vec()),
    ] {
        let tree = TempTree::new(&format!("listen-{tag}"));
        let root = tree.path("library");
        let app = tree.path("app");
        let home = tree.path("home");
        std::fs::create_dir_all(&root).expect("root");
        std::fs::create_dir_all(&home).expect("home");
        put_fixture(&root.join("a.flac"), "tone.flac");
        put_fixture(&root.join("b.flac"), "tone.flac");
        seed_library(&root, &app, &home, &["a.flac", "b.flac"], None);
        let cache_folder = root.join(crate::music_folder_cache::CACHE_FOLDER_NAME);
        let probe_state = {
            let mut c = test_controller(&app, &home, CacheHandle::open_degraded(), None);
            c.handle_command(Command::OpenRoot {
                root: root.clone(),
                select: Some(root.join("a.flac")),
                play: false,
            });
            wait_until(&mut c, |x| return x.source.is_some(), "probe open");
            let session = crate::session::Session::load();
            let _ = session;
            // Find the writer number already present in the app folder's lock file names.
            let mut number = None;
            for entry in std::fs::read_dir(&app).expect("app folder") {
                let item = entry.expect("entry");
                let name = item.file_name().to_string_lossy().into_owned();
                if let Some(rest) = name
                    .strip_prefix("writer-number-")
                    .and_then(|r| return r.strip_suffix(".lock"))
                    && let Ok(value) = u64::from_str_radix(rest, 16)
                {
                    number = Some(value);
                }
            }
            number.expect("writer number lock")
        };
        let file = cache_folder.join(file_name(FileKind::ListeningState, probe_state, 1));
        std::fs::write(&file, &bytes).expect("bad listening file");
        let session = crate::session::Session {
            source_root: Some(root.clone()),
            last_place: Some(crate::session::PlaceByHash {
                track: crate::session::hash_of_a_track(b"b.flac"),
                position_secs: 0.0,
                written_at_nanos: 1,
            }),
            ..crate::session::Session::default()
        };
        session.save().expect("session");
        let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
        controller.handle_command(Command::Restore {
            root: root.clone(),
            selected: Some(root.join("b.flac")),
            position: 0.0,
            playback_mode: PlaybackMode::InOrder,
        });
        wait_until(
            &mut controller,
            |c| return c.source.is_some(),
            "session fallback loaded",
        );
        assert_eq!(
            controller.queue.current_path(),
            Some(&root.join("b.flac")),
            "{tag} fell back to session"
        );
        controller.listening_test_now_ns = Some(START_NS);
        controller.handle_command(Command::Play);
        controller.handle_command(Command::Pause);
        let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
        let mut new_file = false;
        while Instant::now() < deadline {
            controller.poll_music_folder_events();
            if std::fs::read_dir(&cache_folder)
                .ok()
                .map(|entries| {
                    return entries.filter_map(Result::ok).any(|entry| {
                        return entry.file_name() != file.file_name().expect("name")
                            && entry
                                .file_name()
                                .to_string_lossy()
                                .starts_with("listening-");
                    });
                })
                .unwrap_or(false)
            {
                new_file = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(new_file, "{tag} wrote its own file above the protected one");
        assert_eq!(
            std::fs::read(&file).expect("protected file"),
            bytes,
            "{tag} file was left as it was"
        );
    }
}

#[test]
fn a_clock_set_back_still_ranks_the_newer_write_later() {
    let tree = TempTree::new("listen-clock-back");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("root");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    put_fixture(&root.join("b.flac"), "tone.flac");
    seed_library(&root, &app, &home, &["a.flac", "b.flac"], None);
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.listening_test_now_ns = Some(START_NS);
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: Some(root.join("a.flac")),
        play: false,
    });
    wait_until(&mut controller, |c| return c.source.is_some(), "a loaded");
    controller.handle_command(Command::Play);
    controller.handle_command(Command::Pause);
    controller.handle_command(Command::SetPageScope((0..2).collect()));
    controller.listening_test_now_ns = Some(1_000_000_000);
    controller.listening_last_sent = None;
    controller.handle_command(Command::Play);
    controller.handle_command(Command::Next);
    controller.listening_test_now_ns = Some(2_000_000_000);
    controller.poll_music_folder_events();
    controller.handle_command(Command::Pause);
    let cache_folder = root.join(crate::music_folder_cache::CACHE_FOLDER_NAME);
    // The folder's library writes on a thread of its own, and a busy machine may take a while,
    // so the test looks until the newer write is there instead of waiting a fixed time.
    let deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    let mut times: Vec<i128> = Vec::new();
    while times.len() < 2 || times.last().copied() <= Some(i128::from(1_000_000_000)) {
        assert!(
            std::time::Instant::now() < deadline,
            "the newer write did not arrive; read so far: {times:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
        controller.poll_music_folder_events();
        times.clear();
        for entry in std::fs::read_dir(&cache_folder).expect("cache") {
            let item = entry.expect("entry");
            let name = item.file_name();
            if let Some(parsed) = parse_file_name(&name)
                && parsed.kind == FileKind::ListeningState
            {
                let file = std::fs::File::open(item.path()).expect("open");
                let outcome = read_records(&file, |record| {
                    if let truepeak_core::appended_records::Record::ListeningState(state) = record {
                        times.push(state.written_at_nanos);
                    }
                });
                assert!(outcome.is_ok());
            }
        }
        times.sort();
    }
    assert!(times.len() >= 2, "two listening records were written");
    assert!(times.windows(2).all(|pair| return pair[0] <= pair[1]));
    assert!(
        times.last().copied().unwrap() > i128::from(1_000_000_000),
        "the newer write is stamped later"
    );
}

#[test]
fn an_hour_of_an_album_writes_once_for_each_track_and_not_once_a_second() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("listen-hour");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("root");
    std::fs::create_dir_all(&home).expect("home");
    for name in ["a.wav", "b.wav", "c.wav"] {
        write_long_wav(&root.join(name), 4);
    }
    seed_library(&root, &app, &home, &["a.wav", "b.wav", "c.wav"], None);
    let writes = Arc::new(AtomicUsize::new(0));
    let mut controller = test_controller(
        &app,
        &home,
        CacheHandle::open_degraded(),
        Some(counting_hooks(Arc::clone(&writes))),
    );
    controller.listening_test_now_ns = Some(START_NS);
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: Some(root.join("a.wav")),
        play: false,
    });
    wait_until(&mut controller, |c| return c.source.is_some(), "a loaded");
    controller.handle_command(Command::SetPageScope((0..3).collect()));
    controller.handle_command(Command::Play);
    for second in 1..=3600_u64 {
        controller.listening_test_now_ns = Some(START_NS + second * 1_000_000_000);
        if second == 1200 || second == 2400 {
            controller.handle_command(Command::Next);
        }
        controller.poll_music_folder_events();
    }
    controller.handle_command(Command::Seek(2.0));
    controller.listening_test_now_ns = Some(START_NS + 3600 * 1_000_000_000);
    controller.save_session();
    wait_writes(&mut controller, &writes, 3, "three track writes");
    assert_eq!(
        writes.load(Ordering::SeqCst),
        3,
        "one write per track in the hour, none per second"
    );
}

#[test]
fn a_position_past_the_end_starts_the_track_at_its_beginning() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("listen-past-end");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("root");
    std::fs::create_dir_all(&home).expect("home");
    write_long_wav(&root.join("a.wav"), 4);
    seed_library(&root, &app, &home, &["a.wav"], Some(("a.wav", 99.0, 10)));
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |c| return c.queue.current_path() == Some(&root.join("a.wav")) && c.source.is_some(),
        "a loaded",
    );
    assert!(
        controller.audible_secs() < 0.05,
        "past-end position starts at zero, got {}",
        controller.audible_secs()
    );
}

/// Runs a listening write and then lingers so the parent test can kill it right after.
#[test]
fn child_writes_listening_state_after_a_track_change_and_lingers() {
    let Ok(marker) = std::env::var("MUSIC_PLAYER_CHILD_LISTENING_MARKER") else {
        return;
    };
    let marker_path = PathBuf::from(marker);
    let root = marker_path.join("library");
    let app = marker_path.join("app");
    let home = marker_path.join("home");
    std::fs::create_dir_all(&root).expect("root");
    std::fs::create_dir_all(&home).expect("home");
    let request = OpenRequest {
        saved_folder: None,
        opened_folder: root,
        app_folder: app,
        home_folder: home,
        identity: crate::peakcache::cache_identity(),
    };
    let library = MusicFolderLibrary::open(request, std::thread::current());
    match wait_event(&library) {
        MusicFolderEvent::Opened(Ok(_)) => {}
        other => panic!("child open failed: {other:?}"),
    }
    library
        .write_listening_state(ListeningState {
            path: b"next.flac".to_vec(),
            position_secs: 1.0,
            written_at_nanos: 1,
        })
        .expect("write");
    loop {
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn a_kill_right_after_a_track_change_keeps_the_last_state() {
    let tree = TempTree::new("listen-kill");
    let marker = tree.path("marker");
    std::fs::create_dir_all(&marker).expect("marker");
    let mut child = std::process::Command::new(std::env::current_exe().expect("exe"))
        .arg("--exact")
        .arg("controller_listening_state::tests::child_writes_listening_state_after_a_track_change_and_lingers")
        .arg("--nocapture")
        .env("MUSIC_PLAYER_CHILD_LISTENING_MARKER", &marker)
        .spawn()
        .expect("child spawned");
    let cache_folder = marker
        .join("library")
        .join(crate::music_folder_cache::CACHE_FOLDER_NAME);
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    let mut saw = false;
    while Instant::now() < deadline {
        if std::fs::read_dir(&cache_folder)
            .ok()
            .map(|entries| {
                return entries.filter_map(Result::ok).any(|entry| {
                    return entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with("listening-");
                });
            })
            .unwrap_or(false)
        {
            saw = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = child.kill();
    let _ = child.wait();
    assert!(saw, "the child wrote its listening state before the kill");
    let request = OpenRequest {
        saved_folder: None,
        opened_folder: marker.join("library"),
        app_folder: marker.join("app"),
        home_folder: marker.join("home"),
        identity: crate::peakcache::cache_identity(),
    };
    let library = MusicFolderLibrary::open(request, std::thread::current());
    match wait_event(&library) {
        MusicFolderEvent::Opened(Ok(answer)) => {
            let state = answer
                .last_listening_state
                .expect("state survived the kill");
            assert_eq!(state.path, b"next.flac".to_vec());
            assert_eq!(state.position_secs, 1.0);
        }
        other => panic!("reopen failed: {other:?}"),
    }
}

#[test]
fn session_fallback_loads_without_the_keystore_when_the_music_folder_holds_the_track() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("listen-no-keystore");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("root");
    std::fs::create_dir_all(&home).expect("home");
    put_fixture(&root.join("a.flac"), "tone.flac");
    seed_library(&root, &app, &home, &["a.flac"], Some(("a.flac", 0.0, 10)));
    let session = crate::session::Session {
        source_root: Some(root.clone()),
        selected_sealed: Some("00000000000000000000000000000000".to_string()),
        ..crate::session::Session::default()
    };
    session.save().expect("session");
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |c| return c.queue.current_path() == Some(&root.join("a.flac")),
        "music folder track without keystore",
    );
    assert!(!controller.audio.is_playing());
}

/// The order that leaves a restart without its track:
/// the folder's saved place is there when the library is opened,
/// while the list kept in it does not hold that track yet,
/// as when the facts were not written before the player closed,
/// or the file was added since.
/// Only the walk that follows finds it.
#[test]
fn a_saved_track_the_kept_list_does_not_hold_yet_is_chosen_once_the_walk_finds_it() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("place-after-look");
    let (root, app, home) = (tree.path("library"), tree.path("app"), tree.path("home"));
    put_fixture(&root.join("a.flac"), "tone.flac");
    write_long_wav(&root.join("b.wav"), 30);
    std::fs::create_dir_all(&home).expect("the home folder");
    seed_library(
        &root,
        &app,
        &home,
        &["a.flac"],
        Some(("b.wav", 12.0, i128::from(START_NS))),
    );
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.integrated_looks > 0,
        "the look",
    );
    assert_eq!(controller.queue.tracks().len(), 2);
    assert_eq!(
        controller.queue.current_path(),
        Some(&root.join("b.wav")),
        "the saved track is chosen"
    );
    assert!(
        (controller.audible_secs() - 12.0).abs() < 0.01,
        "at its place: {}",
        controller.audible_secs()
    );
    assert!(!controller.audio.is_playing());
}

/// The same order when the person opens the folder rather than the player restoring it.
#[test]
fn opening_a_folder_chooses_its_saved_track_once_the_walk_finds_it() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("place-after-look-open");
    let (root, app, home) = (tree.path("library"), tree.path("app"), tree.path("home"));
    put_fixture(&root.join("a.flac"), "tone.flac");
    write_long_wav(&root.join("b.wav"), 30);
    std::fs::create_dir_all(&home).expect("the home folder");
    seed_library(
        &root,
        &app,
        &home,
        &["a.flac"],
        Some(("b.wav", 12.0, i128::from(START_NS))),
    );
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.integrated_looks > 0,
        "the look",
    );
    assert_eq!(
        controller.queue.current_path(),
        Some(&root.join("b.wav")),
        "the saved track is chosen"
    );
    assert!(
        (controller.audible_secs() - 12.0).abs() < 0.01,
        "at its place: {}",
        controller.audible_secs()
    );
}

/// The order a slow stick or share makes when the player is closed and started again within seconds:
/// the closed player's last listening state is still on its way to the folder
/// when the new one reads the folder.
/// The worker that writes it is held,
/// so nothing is left to chance.
fn the_last_place_comes_back_while_its_write_is_still_on_the_way(
    tag: &str,
    restore: bool,
) {
    crate::session::disposable_session_path();
    let tree = TempTree::new(tag);
    let (root, app, home) = (tree.path("library"), tree.path("app"), tree.path("home"));
    put_fixture(&root.join("a.flac"), "tone.flac");
    write_long_wav(&root.join("b.wav"), 30);
    std::fs::create_dir_all(&home).expect("the home folder");
    // The folder's own record still says the first track.
    seed_library(
        &root,
        &app,
        &home,
        &["a.flac", "b.wav"],
        Some(("a.flac", 0.0, i128::from(START_NS))),
    );
    let held: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
    let mut first = test_controller(
        &app,
        &home,
        CacheHandle::open_degraded(),
        Some(holding_hooks(&held)),
    );
    first.listening_test_now_ns = Some(START_NS + 1_000_000_000);
    first.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut first,
        |state| return state.music_folder_start.integrated_looks > 0,
        "the first look",
    );
    first.handle_command(Command::SelectIndex(1));
    first.handle_command(Command::Seek(12.0));
    first.handle_command(Command::WindowLostFront);
    first.save_session();
    // Closing waits for the drive only so long, and leaves the write on its way.
    drop(first);

    let mut again = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    let session = crate::session::Session::load();
    if restore {
        again.handle_command(Command::Restore {
            root: root.clone(),
            selected: None,
            position: session.position_secs,
            playback_mode: PlaybackMode::InOrder,
        });
    } else {
        again.handle_command(Command::OpenRoot {
            root: root.clone(),
            select: None,
            play: false,
        });
    }
    wait_until(
        &mut again,
        |state| return state.music_folder_start.integrated_looks > 0,
        "the second look",
    );
    held.store(false, Ordering::SeqCst);
    assert_eq!(
        again.queue.current_path(),
        Some(&root.join("b.wav")),
        "the track the session knows"
    );
    assert!(
        (again.audible_secs() - 12.0).abs() < 0.01,
        "at its place: {}",
        again.audible_secs()
    );
}

/// A session whose track is known only by its hash restores the track and its second
/// without a keyring and without a music-folder cache.
#[test]
fn a_hash_place_in_the_session_comes_back_without_a_keyring_or_folder_cache() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("hash-plain-restore");
    let (root, app, home) = (tree.path("library"), tree.path("app"), tree.path("home"));
    std::fs::create_dir_all(&root).expect("root");
    std::fs::create_dir_all(&home).expect("home");
    write_long_wav(&root.join("b.wav"), 30);
    let session = crate::session::Session {
        source_root: Some(root.clone()),
        last_place: Some(crate::session::PlaceByHash {
            track: crate::session::hash_of_a_track(b"b.wav"),
            position_secs: 12.0,
            written_at_nanos: 5,
        }),
        position_secs: 12.0,
        position_written_at_nanos: Some(5),
        ..crate::session::Session::default()
    };
    session.save().expect("session saved");
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.handle_command(Command::Restore {
        root: root.clone(),
        selected: None,
        position: 12.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |state| {
            return state.queue.current_path() == Some(&root.join("b.wav"))
                && state.source.is_some();
        },
        "the hashed track came back",
    );
    assert!(
        (controller.audible_secs() - 12.0).abs() < 0.01,
        "at its second: {}",
        controller.audible_secs()
    );
}

/// Hooks that hold the worker before it writes a listening state,
/// as long as `held` is set.
fn holding_hooks(held: &Arc<AtomicBool>) -> DesktopTestHooks {
    let (at_append, at_new_file) = (Arc::clone(held), Arc::clone(held));
    let wait = |holding: &AtomicBool, path: &Path| {
        let deadline = Instant::now() + A_HANG;
        while is_listening_file(path) && holding.load(Ordering::SeqCst) && Instant::now() < deadline
        {
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    return DesktopTestHooks {
        on_open_read: None,
        before_append: Some(Box::new(move |path| {
            wait(&at_append, path);
            return Ok(());
        })),
        before_new_file: Some(Box::new(move |path| {
            wait(&at_new_file, path);
            return Ok(());
        })),
        on_cache_operation: None,
    };
}

#[test]
fn a_restart_takes_the_session_place_while_the_folders_write_is_on_its_way() {
    the_last_place_comes_back_while_its_write_is_still_on_the_way("place-write-held", true);
}

#[test]
fn reopening_the_folder_takes_the_session_place_while_the_folders_write_is_on_its_way() {
    the_last_place_comes_back_while_its_write_is_still_on_the_way("place-write-held-open", false);
}

#[path = "controller_refused_sealing_tests.rs"]
mod refused_sealing;

#[path = "controller_leaving_a_folder_tests.rs"]
mod leaving_a_folder;

#[path = "controller_write_warning_tests.rs"]
mod write_warnings;
