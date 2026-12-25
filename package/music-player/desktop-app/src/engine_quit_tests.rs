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
/// Import the flag the window sets.
use std::sync::atomic::AtomicBool;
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

/// The window saves on a thread of its own,
/// which ends with the process:
/// a quit returns only once that thread has saved what it was given.
#[cfg(unix)]
#[test]
fn a_quit_waits_for_the_setting_the_window_saved_last() {
    let path: PathBuf = crate::session::disposable_session_path();
    std::fs::create_dir_all(path.parent().expect("the profile folder")).expect("the profile folder is made");
    // A named pipe holds the save while it reads, as a slow disk does.
    let made = std::process::Command::new("mkfifo").arg(&path).status().expect("mkfifo runs");
    assert!(made.success(), "the named pipe is made");
    // Handed over on a thread of its own, so that a save done on the calling thread fails here instead of hanging.
    let window = std::thread::spawn(|| Session::update_later("the volume", (), |session, ()| session.volume = 0.25));
    let mut pipe = std::fs::OpenOptions::new().write(true).open(&path).expect("the pipe opens");
    let release = std::thread::spawn(move || {
        // The disk answers after the quit has begun.
        std::thread::sleep(Duration::from_millis(100));
        std::io::Write::write_all(&mut pipe, br#"{"playback_mode":"in_order"}"#).expect("the reader gets the text");
    });
    // The end of a quit whose engine thread has already put everything away.
    let (stages, reached) = mpsc::channel();
    stages.send(QuitStage::Finished).expect("the stage is sent");
    wait_for_the_engine(&reached, None, &CacheHandle::open_degraded());
    // Looked at without waiting: what the quit leaves is what a process that ends now leaves.
    let saved: bool = std::fs::symlink_metadata(&path).expect("the session is there").is_file();
    release.join().expect("the release ran");
    window.join().expect("the window's part ran");
    assert!(saved, "the save is finished when the quit returns");
    assert!((Session::load().volume - 0.25).abs() < f32::EPSILON);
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

/// What:
///     The name of an environment variable that only the child process of one test carries.
///     `&str` is borrowed text built into the program;
///     its sibling `String` owns a growable copy.
/// Why:
///     The test reads it to tell whether it is the process that is to be ended.
///     The text never changes,
///     so nothing needs to own a copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROCESS_TO_BE_ENDED = 'MP_TEST_PROCESS_TO_BE_ENDED';
/// ```
const PROCESS_TO_BE_ENDED: &str = "MP_TEST_PROCESS_TO_BE_ENDED";

/// The process that is ended runs as a child of this test:
/// this test program again,
/// told to run this one test.
/// The exit is a success,
/// so ending the test's own process would pass whatever ran in it,
/// and under `cargo test`,
/// which runs every test in one process,
/// it ended the whole run without a result line while cargo exited with success.
#[test]
fn a_process_that_does_not_finish_closing_is_ended() {
    // What:     `var_os(...)` reads an environment variable and gives `Some(value)` or `None`;
    //           `.is_some()` asks only whether it is there.
    // Why:      The child carries it and the parent does not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env[PROCESS_TO_BE_ENDED] !== undefined) { ... }
    // ```
    if std::env::var_os(PROCESS_TO_BE_ENDED).is_some() {
        end_the_process_after(Duration::from_millis(50));
        std::thread::sleep(Duration::from_secs(5));
        panic!("the process was not ended");
    }
    // What:     `module_path!()` is the path of this module, with the crate's name first.
    //           `split_once("::")` cuts at the first `::` and gives `Some((before, after))` or `None`;
    //           `map_or` takes `after`, or the whole path when there was nothing to cut.
    // Why:      The test program names its tests without the crate's name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const module = modulePath.slice(modulePath.indexOf('::') + 2);
    // ```
    let module: &str = module_path!()
        .split_once("::")
        .map_or(module_path!(), |(_crate_name, rest)| return rest);
    // `format!` fills the braces, as a template literal does.
    let name: String = format!("{module}::a_process_that_does_not_finish_closing_is_ended");
    // What:     `current_exe()` is the path of the running program;
    //           `Command` (the standard library's, not the player's) starts it,
    //           and `.output()` waits for it to end and gives its exit status and what it printed.
    //           `.expect(...)` unwraps the success or fails the test with this text.
    // Why:      The child is the process that may be ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawnSync(process.execPath, [name, '--exact'], { env: { ...process.env, [PROCESS_TO_BE_ENDED]: '1' } });
    // ```
    let child: std::process::Output = std::process::Command::new(
        std::env::current_exe().expect("the test program has a path"),
    )
    .args([name.as_str(), "--exact", "--nocapture"])
    .env(PROCESS_TO_BE_ENDED, "1")
    .output()
    .expect("the test program starts again");
    // What:     `from_utf8_lossy(&child.stdout)` lends the printed bytes and reads them as text,
    //           replacing bytes that are no text.
    // Why:      What the child printed says whether it ran the test and whether it got to the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = child.stdout.toString('utf8');
    // ```
    let printed = String::from_utf8_lossy(&child.stdout);
    assert!(child.status.success(), "the child ended with {}: {printed}", child.status);
    assert!(printed.contains("running 1 test"), "the child ran no test: {printed}");
    assert!(!printed.contains("test result"), "the child was not ended: {printed}");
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
        away: false,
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
        away: false,
    };
    assert_eq!(session_with_place(stored.clone(), &place, None), stored);
    let sealed = session_with_place(stored, &place, Some(Some("aa".to_string())));
    assert_eq!(sealed.source_root, Some(PathBuf::from("/now")));
    assert_eq!(sealed.selected_sealed, Some("aa".to_string()));
    assert_eq!(sealed.position_secs, 7.0);
}

#[test]
fn a_quit_before_a_track_of_another_folder_leaves_nothing_of_the_folder_left() {
    let stored = Session {
        source_root: Some(PathBuf::from("/before")),
        selected_sealed: Some("aa".to_string()),
        position_secs: 41.0,
        position_written_at_nanos: Some(5),
        ..Session::default()
    };
    let place = PlaceAtQuit {
        root: Some(PathBuf::from("/now")),
        track: None,
        position_secs: 0.0,
        written_at_nanos: 9,
        volume: stored.volume,
        playback_mode: stored.playback_mode,
        away: false,
    };
    let next = session_with_place(stored, &place, Some(None));
    assert_eq!(
        next,
        Session {
            source_root: Some(PathBuf::from("/now")),
            ..Session::default()
        }
    );
}

/// Start an engine whose thread is held by its next volume change,
/// as by a drive that does not answer,
/// with a volume not yet saved;
/// returns it with the sender that lets the thread go.
fn held_engine(root: &std::path::Path) -> (Engine, mpsc::Sender<()>) {
    let (held_out, held) = mpsc::channel::<()>();
    let (release, released) = mpsc::channel::<()>();
    let (opened_out, opened) = mpsc::channel::<()>();
    let engine = Engine::spawn_with_cache_and_audio(
        move |update| {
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
        root: root.to_path_buf(),
        select: Some(root.join("tone.flac")),
        play: false,
    });
    opened.recv_timeout(Duration::from_secs(10)).expect("the folder opens");
    engine.send(Command::SetVolume(0.25));
    held.recv_timeout(Duration::from_secs(10)).expect("the engine thread is held");
    return (engine, release)
}

/// A window that answers nothing does not keep a media control's quit from ending the app,
/// even while the engine is held too,
/// and the place is saved first.
#[test]
fn a_quit_from_outside_ends_the_app_when_the_window_does_not_leave_its_event_loop() {
    static LEFT: AtomicBool = AtomicBool::new(false);
    let root = saved_library("window-stuck");
    let (engine, release) = held_engine(&root);
    let (ended_out, ended) = mpsc::channel::<Session>();
    engine.quit_handle().end_unless_the_window_leaves(Duration::from_millis(50), &LEFT, move || {
        // What a process that ends here leaves behind.
        let _ = ended_out.send(Session::load());
    });
    let saved = ended.recv_timeout(Duration::from_secs(5)).expect("the app is ended");
    let _ = release.send(());
    assert_eq!(saved.source_root, Some(root));
    assert_eq!(saved.track_rows_template, Some("kept".to_string()));
}

/// A window that left its event loop closes the app itself.
#[test]
fn a_quit_from_outside_leaves_a_window_that_left_its_event_loop_alone() {
    static LEFT: AtomicBool = AtomicBool::new(true);
    let root = saved_library("window-left");
    let (engine, release) = held_engine(&root);
    let (ended_out, ended) = mpsc::channel::<()>();
    engine.quit_handle().end_unless_the_window_leaves(Duration::from_millis(50), &LEFT, move || {
        let _ = ended_out.send(());
    });
    // The sender goes with the thread that decided not to end anything.
    let answer = ended.recv_timeout(Duration::from_secs(5));
    let _ = release.send(());
    assert_eq!(answer, Err(mpsc::RecvTimeoutError::Disconnected));
}

// A visit (D171) gives the session its settings and nothing else, also when the engine does not answer the quit.
#[test]
fn a_place_of_a_visit_gives_only_the_settings() {
    let stored = Session {
        source_root: Some(PathBuf::from("/chosen")),
        selected_sealed: Some("00ff".to_string()),
        position_secs: 41.0,
        position_written_at_nanos: Some(5),
        volume: 1.0,
        visited_since_the_place: true,
        ..Session::default()
    };
    let place = PlaceAtQuit {
        root: Some(PathBuf::from("/visited")),
        track: Some(PathBuf::from("b.flac")),
        position_secs: 7.0,
        written_at_nanos: 9,
        volume: 0.5,
        playback_mode: PlaybackMode::Repeat,
        away: true,
    };
    let next = session_with_place(stored.clone(), &place, Some(Some("aa".to_string())));
    assert_eq!(next, Session { volume: 0.5, playback_mode: PlaybackMode::Repeat, ..stored.clone() });
    // A place in the stored folder itself ends what a visit left behind.
    let here = PlaceAtQuit { root: stored.source_root.clone(), away: false, ..place };
    assert!(!session_with_place(stored, &here, Some(Some("aa".to_string()))).visited_since_the_place);
}
