//! No writer of the session file undoes what another wrote.
//!
//! A writer of the session file reads it,
//! changes its own part and writes all of it back.
//! These tests hold one writer between its reading and its writing:
//! the session file is a named pipe while it reads,
//! so its reading lasts until the test hands it the text.
//! A second writer then writes,
//! and both changes have to be in the file afterwards.

use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

use super::*;
use crate::controller::Controller;
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::HANG_LIMIT;
use truepeak_core::appended_records::ListeningState;

/// How long the first writer stays held while the second is given its turn.
/// A second writer that has to wait for the first is let through by the first when this has passed.
const HELD: Duration = Duration::from_secs(1);

/// The folder the stored session names at the start of each test.
const BEFORE: &str = "/music/before";

/// The sizes the held writer saves.
fn chosen_sizes() -> TextSizes {
    return TextSizes::default().with(TextElement::TrackTitle, 30);
}

/// A controller with no sound and no cache.
fn controller() -> Controller {
    return Controller::new(Box::new(|_| {}), None, CacheHandle::open_degraded());
}

/// Save the text sizes,
/// and while that save has read the file and not yet written it,
/// run `other`.
/// The sizes have to be in the file afterwards;
/// `other` has its own change checked by its test.
fn while_the_sizes_are_being_saved(other: impl FnOnce()) {
    let path: PathBuf = disposable_session_path();
    std::fs::create_dir_all(path.parent().expect("the profile folder")).expect("the profile folder is made");
    let stored: String = format!(r#"{{"playback_mode":"in_order","source_root":"{BEFORE}"}}"#);
    let made = std::process::Command::new("mkfifo").arg(&path).status().expect("mkfifo runs");
    assert!(made.success(), "the named pipe is made");

    let first = std::thread::spawn(|| return Session::save_text_sizes(chosen_sizes()));
    // Opening a named pipe for writing returns once somebody reads it: the first writer is reading now.
    let mut pipe = std::fs::OpenOptions::new().write(true).open(&path).expect("the pipe opens");
    // The reader keeps the pipe; everybody after it finds an ordinary file with the same text.
    std::fs::remove_file(&path).expect("the pipe's name is removed");
    std::fs::write(&path, &stored).expect("the stored session is written");

    let (done, second_is_done) = std::sync::mpsc::channel::<()>();
    let release = std::thread::spawn(move || {
        // A second writer that cannot finish while the first is held leaves this to time out.
        let _ = second_is_done.recv_timeout(HELD);
        pipe.write_all(stored.as_bytes()).expect("the held reader is given the text");
    });
    other();
    let _ = done.send(());
    release.join().expect("the release ran");
    first.join().expect("the first writer ran").expect("the sizes save");
    assert!(Session::finish_saves(HANG_LIMIT), "the saving thread is done");
    assert_eq!(Session::load().text_sizes, chosen_sizes(), "the sizes just chosen are kept");
}

#[test]
fn a_folder_chosen_while_a_setting_is_saved_is_kept() {
    let controller: Controller = controller();
    let chosen: PathBuf = PathBuf::from("/music/chosen");
    while_the_sizes_are_being_saved(|| controller.keep_a_chosen_folder(&chosen));
    assert_eq!(Session::load().source_root, Some(chosen), "the chosen folder is kept");
}

#[test]
fn a_followed_folder_kept_while_a_setting_is_saved_is_kept() {
    let mut controller: Controller = controller();
    let now: PathBuf = PathBuf::from("/media/now");
    while_the_sizes_are_being_saved(|| {
        let _ = controller.follow_the_folder(std::path::Path::new(BEFORE), &now, None);
    });
    assert_eq!(Session::load().source_root, Some(now), "the new path of the folder is kept");
}

#[test]
fn a_place_kept_while_a_setting_is_saved_is_kept() {
    let mut controller: Controller = controller();
    controller.source_root = Some(PathBuf::from(BEFORE));
    let state = ListeningState { path: b"a.flac".to_vec(), position_secs: 42.0, written_at_nanos: 1 };
    while_the_sizes_are_being_saved(|| controller.store_listening_state_in_session(&state));
    assert!((Session::load().position_secs - 42.0).abs() < f64::EPSILON, "the place is kept");
}

#[test]
fn the_session_saved_at_a_quit_while_a_setting_is_saved_is_kept() {
    let mut controller: Controller = controller();
    controller.volume = 0.25;
    while_the_sizes_are_being_saved(|| controller.save_session());
    assert!((Session::load().volume - 0.25).abs() < f32::EPSILON, "what the player saved is kept");
}
