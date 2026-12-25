//! What the session file holds when the track's name cannot be sealed:
//! no readable name,
//! and the track still comes back by its hash.

use super::*;

/// Hooks of a folder that refuses every write.
fn refusing_hooks() -> DesktopTestHooks {
    let refusal = || {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "stand-in",
        ));
    };
    return DesktopTestHooks {
        on_open_read: None,
        before_append: Some(Box::new(move |_path| return refusal())),
        before_new_file: Some(Box::new(move |_path| return refusal())),
        on_cache_operation: None,
    };
}

/// The text of the session file.
fn session_text() -> String {
    return std::fs::read_to_string(crate::session::disposable_session_path()).unwrap_or_default();
}

/// Play the second track of a folder that refuses every write,
/// with no key to seal its name,
/// then start again.
/// `seeded` says whether the folder already holds a library from a time it could be written.
fn the_track_comes_back_without_its_name(
    tag: &str,
    seeded: bool,
) {
    crate::session::disposable_session_path();
    let tree = TempTree::new(tag);
    let (root, app, home) = (tree.path("library"), tree.path("app"), tree.path("home"));
    put_fixture(&root.join("a.flac"), "tone.flac");
    write_long_wav(&root.join("b.wav"), 30);
    std::fs::create_dir_all(&home).expect("the home folder");
    if seeded {
        seed_library(&root, &app, &home, &["a.flac", "b.wav"], None);
    }
    let mut first = test_controller(
        &app,
        &home,
        CacheHandle::open_degraded(),
        Some(refusing_hooks()),
    );
    first.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: Some(root.join("b.wav")),
        play: false,
    });
    wait_until(
        &mut first,
        |state| return state.source.is_some() && state.queue.tracks().len() == 2,
        "the chosen track",
    );
    first.handle_command(Command::Seek(12.0));
    first.handle_command(Command::WindowLostFront);
    wait_until(
        &mut first,
        |_| return crate::session::Session::load().last_place.is_some(),
        "the place",
    );
    wait_until(
        &mut first,
        |state| return state.music_folder_start.wake_feed.is_none(),
        "the walk of the private cache",
    );
    assert!(
        !session_text().contains("b.wav"),
        "while open: {}",
        session_text()
    );
    first.save_session();
    assert!(
        !session_text().contains("b.wav"),
        "after the quit: {}",
        session_text()
    );
    drop(first);

    let session = crate::session::Session::load();
    let mut again = test_controller(
        &app,
        &home,
        CacheHandle::open_degraded(),
        Some(refusing_hooks()),
    );
    again.handle_command(Command::Restore {
        root: root.clone(),
        selected: session.selected,
        position: session.position_secs,
        volume: 1.0,
        playback_mode: PlaybackMode::InOrder,
    });
    let chosen: PathBuf = root.join("b.wav");
    wait_until(
        &mut again,
        |state| return state.queue.current_path() == Some(&chosen) && state.source.is_some(),
        "the track back",
    );
    assert!(
        (again.audible_secs() - 12.0).abs() < 0.01,
        "at its place: {}",
        again.audible_secs()
    );
}

#[test]
fn a_refused_sealing_writes_no_name_and_the_hash_brings_the_track_back() {
    the_track_comes_back_without_its_name("listen-refused-seeded", true);
}

#[test]
fn a_refused_sealing_in_a_folder_that_never_got_a_library_brings_the_track_back() {
    the_track_comes_back_without_its_name("listen-refused-bare", false);
}

#[test]
fn a_readable_name_a_session_already_holds_goes_at_the_next_save() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("listen-legacy-name");
    let (root, app, home) = (tree.path("library"), tree.path("app"), tree.path("home"));
    put_fixture(&root.join("a.flac"), "tone.flac");
    std::fs::create_dir_all(&home).expect("the home folder");
    let old = crate::session::Session {
        source_root: Some(root.clone()),
        selected: Some(PathBuf::from("b-that-is-named.flac")),
        position_secs: 7.0,
        position_written_at_nanos: Some(START_NS),
        ..crate::session::Session::default()
    };
    old.save().expect("the old session");
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.source_root = Some(root.clone());
    controller.save_session();
    assert!(
        !session_text().contains("b-that-is-named"),
        "after a save with no track: {}",
        session_text()
    );
    let kept = crate::session::Session::load()
        .last_place
        .expect("the place by its hash");
    assert_eq!(
        kept.track,
        crate::session::hash_of_a_track(b"b-that-is-named.flac")
    );
    assert_eq!(kept.position_secs, 7.0);
}
