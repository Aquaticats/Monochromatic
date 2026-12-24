//! Tests of the quit:
//! a responsive engine saves,
//! and an engine held by a call that never returns loses nothing of the place

/// Imports the channels that hold a thread and let it go.
/// What:
///     `mpsc` is the standard library's module of channels with many senders and one receiver.
/// Why:
///     A test holds the engine for as long as it wants to see what a quit does meanwhile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Promise and its resolve function.
/// ```
use std::sync::mpsc;
/// Import the module under test.
use super::*;
/// Import the engine and its messages.
use crate::command::{
    Command,
    Update,
};
/// Import the engine.
use crate::engine::Engine;
/// Import the clock.
use std::time::{
    Duration,
    Instant,
};

/// Make a folder with one track and a session that names another folder,
/// with a template that must survive.
fn saved_library(label: &str) -> PathBuf {
    crate::session::disposable_session_path();
    let root: PathBuf = crate::test_scratch::scratch_root().join(format!(
        "mp_quit_{label}_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("the clock is after the Unix epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).expect("the scratch folder is created");
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::copy(manifest.join("fixture").join("tone.flac"), root.join("tone.flac"))
        .expect("the fixture track is copied");
    Session {
        source_root: Some(PathBuf::from("/the/folder/before")),
        track_rows_template: Some("kept".to_string()),
        ..Session::default()
    }
    .save()
    .expect("the session before is written");
    return root
}

#[test]
fn an_engine_held_by_a_drive_does_not_hold_the_quit_and_the_place_is_saved() {
    let root = saved_library("held");
    let (held_out, held) = mpsc::channel::<()>();
    let (release, released) = mpsc::channel::<()>();
    let (opened_out, opened) = mpsc::channel::<()>();
    let engine = Engine::spawn_with_cache_and_audio(
        move |update| {
            // The callback runs on the engine thread,
            // so blocking here holds that thread as an unanswered file call does.
            if matches!(update, Update::Volume(volume) if volume < 0.5) {
                let _ = held_out.send(());
                let _ = released.recv_timeout(Duration::from_secs(30));
            }
            if matches!(update, Update::Queue(_)) {
                let _ = opened_out.send(());
            }
        },
        CacheHandle::open_degraded(),
        |_worker| return Err(crate::error::PlayerError::Audio("no device in this test".to_string())),
    );
    engine.send(Command::OpenRoot {
        root: root.clone(),
        select: Some(root.join("tone.flac")),
        play: false,
    });
    opened.recv_timeout(Duration::from_secs(10)).expect("the folder opens");
    engine.send(Command::SetVolume(0.25));
    held.recv_timeout(Duration::from_secs(10)).expect("the engine thread is held");
    let started = Instant::now();
    engine.quit();
    let quit_took = started.elapsed();
    let saved = Session::load();
    let _ = release.send(());
    assert!(quit_took < Duration::from_secs(5), "the quit took {quit_took:?}");
    assert_eq!(saved.source_root, Some(root));
    assert_eq!(saved.track_rows_template, Some("kept".to_string()));
}

/// nextest gives every test a process of its own,
/// so a test that ends its process from outside passes,
/// and one that is left running fails.
#[test]
fn a_process_that_does_not_finish_closing_is_ended() {
    end_the_process_after(Duration::from_millis(50));
    std::thread::sleep(Duration::from_secs(5));
    panic!("the process was not ended");
}

#[test]
fn a_place_with_no_folder_leaves_the_saved_folder_and_position() {
    let stored = Session {
        source_root: Some(PathBuf::from("/away")),
        selected: Some(PathBuf::from("a.flac")),
        position_secs: 41.0,
        ..Session::default()
    };
    let place = PlaceAtQuit {
        root: None,
        track: None,
        position_secs: 0.0,
        written_at_nanos: 9,
        volume: 0.5,
        playback_mode: PlaybackMode::Repeat,
    };
    let next = session_with_place(stored.clone(), &place, Some(None));
    assert_eq!(
        next,
        Session {
            volume: 0.5,
            playback_mode: PlaybackMode::Repeat,
            ..stored
        }
    );
}

#[test]
fn a_name_that_cannot_be_sealed_in_time_keeps_the_stored_place_together() {
    let stored = Session {
        source_root: Some(PathBuf::from("/before")),
        selected: Some(PathBuf::from("a.flac")),
        position_secs: 41.0,
        ..Session::default()
    };
    let place = PlaceAtQuit {
        root: Some(PathBuf::from("/now")),
        track: Some(PathBuf::from("b.flac")),
        position_secs: 7.0,
        written_at_nanos: 9,
        volume: stored.volume,
        playback_mode: stored.playback_mode,
    };
    assert_eq!(session_with_place(stored.clone(), &place, None), stored);
    let sealed = session_with_place(stored, &place, Some(Some("aa".to_string())));
    assert_eq!(sealed.source_root, Some(PathBuf::from("/now")));
    assert_eq!(sealed.selected_sealed, Some("aa".to_string()));
    assert_eq!(sealed.position_secs, 7.0);
}
