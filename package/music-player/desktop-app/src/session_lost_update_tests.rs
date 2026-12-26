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
    std::fs::create_dir_all(path.parent().expect("the profile folder"))
        .expect("the profile folder is made");
    let stored: String = format!(r#"{{"playback_mode":"in_order","source_root":"{BEFORE}"}}"#);
    let made = std::process::Command::new("mkfifo")
        .arg(&path)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "the named pipe is made");

    let first = std::thread::spawn(|| return Session::save_text_sizes(chosen_sizes()));
    // Opening a named pipe for writing returns once somebody reads it: the first writer is reading now.
    let mut pipe = std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .expect("the pipe opens");
    // The reader keeps the pipe; everybody after it finds an ordinary file with the same text.
    std::fs::remove_file(&path).expect("the pipe's name is removed");
    std::fs::write(&path, &stored).expect("the stored session is written");

    let (done, second_is_done) = std::sync::mpsc::channel::<()>();
    let release = std::thread::spawn(move || {
        // A second writer that cannot finish while the first is held leaves this to time out.
        let _ = second_is_done.recv_timeout(HELD);
        pipe.write_all(stored.as_bytes())
            .expect("the held reader is given the text");
    });
    other();
    let _ = done.send(());
    release.join().expect("the release ran");
    first
        .join()
        .expect("the first writer ran")
        .expect("the sizes save");
    assert!(
        Session::finish_saves(HANG_LIMIT),
        "the saving thread is done"
    );
    assert_eq!(
        Session::load().text_sizes,
        chosen_sizes(),
        "the sizes just chosen are kept"
    );
}

#[test]
fn a_folder_chosen_while_a_setting_is_saved_is_kept() {
    let controller: Controller = controller();
    let chosen: PathBuf = PathBuf::from("/music/chosen");
    while_the_sizes_are_being_saved(|| controller.keep_a_chosen_folder(&chosen));
    assert_eq!(
        Session::load().source_root,
        Some(chosen),
        "the chosen folder is kept"
    );
}

#[test]
fn a_followed_folder_kept_while_a_setting_is_saved_is_kept() {
    let mut controller: Controller = controller();
    let now: PathBuf = PathBuf::from("/media/now");
    while_the_sizes_are_being_saved(|| {
        let _ = controller.follow_the_folder(std::path::Path::new(BEFORE), &now, None);
    });
    assert_eq!(
        Session::load().source_root,
        Some(now),
        "the new path of the folder is kept"
    );
}

#[test]
fn a_place_kept_while_a_setting_is_saved_is_kept() {
    let mut controller: Controller = controller();
    controller.source_root = Some(PathBuf::from(BEFORE));
    let state = ListeningState {
        path: b"a.flac".to_vec(),
        position_secs: 42.0,
        written_at_nanos: 1,
    };
    while_the_sizes_are_being_saved(|| controller.store_listening_state_in_session(&state));
    assert!(
        (Session::load().position_secs - 42.0).abs() < f64::EPSILON,
        "the place is kept"
    );
}

#[test]
fn the_session_saved_at_a_quit_while_a_setting_is_saved_is_kept() {
    let mut controller: Controller = controller();
    controller
        .queue
        .set_playback_mode(crate::command::PlaybackMode::Repeat);
    while_the_sizes_are_being_saved(|| controller.save_session());
    assert_eq!(
        Session::load().playback_mode,
        crate::command::PlaybackMode::Repeat,
        "what the player saved is kept"
    );
}

/// A session file that holds text and no session is kept beside the new one.
#[test]
fn settings_in_a_file_that_cannot_be_parsed_are_kept_beside_the_new_file() {
    let path: PathBuf = disposable_session_path();
    std::fs::create_dir_all(path.parent().expect("the profile folder"))
        .expect("the profile folder is made");
    // Somebody's settings with one comma too many.
    let theirs: &str = r#"{"playing_template":"$mi(title)$","playback_mode":"repeat",}"#;
    std::fs::write(&path, theirs).expect("the file is written");
    Session::save_text_sizes(chosen_sizes()).expect("the sizes are handed over");
    assert!(
        Session::finish_saves(HANG_LIMIT),
        "the saving thread is done"
    );
    assert_eq!(
        Session::load().text_sizes,
        chosen_sizes(),
        "the new setting is saved"
    );
    let aside: PathBuf = path.with_file_name("session.json.unreadable");
    assert_eq!(
        std::fs::read_to_string(aside).expect("the old text is kept"),
        theirs
    );
}

/// A session file the system refuses to read is left as it is.
/// Run as a user the system can refuse:
/// the superuser reads every file.
#[test]
fn a_file_that_cannot_be_read_is_not_written_over() {
    use std::os::unix::fs::PermissionsExt;
    let path: PathBuf = disposable_session_path();
    std::fs::create_dir_all(path.parent().expect("the profile folder"))
        .expect("the profile folder is made");
    let theirs: &str = r#"{"playback_mode":"repeat","playing_template":"$mi(title)$"}"#;
    std::fs::write(&path, theirs).expect("the file is written");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000))
        .expect("reading is taken away");
    if std::fs::read(&path).is_ok() {
        return;
    }
    Session::save_text_sizes(chosen_sizes()).expect("the sizes are handed over");
    assert!(
        Session::finish_saves(HANG_LIMIT),
        "the saving thread is done"
    );
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
        .expect("reading is given back");
    assert_eq!(
        std::fs::read_to_string(&path).expect("the file is there"),
        theirs,
        "the file is as it was"
    );
}

/// Make the session file a named pipe and hand a setting over,
/// so that the save is held on the disk.
/// Gives the pipe's writing end:
/// the save goes on when the text is written into it and it is dropped.
fn a_save_held_on_the_disk(path: &std::path::Path) -> std::fs::File {
    std::fs::create_dir_all(path.parent().expect("the profile folder"))
        .expect("the profile folder is made");
    let made = std::process::Command::new("mkfifo")
        .arg(path)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "the named pipe is made");
    let (returned, came_back) = std::sync::mpsc::channel::<()>();
    // On a thread of its own, so that a save that waits for the disk fails the test instead of holding it.
    let window = std::thread::spawn(move || {
        Session::save_text_sizes(chosen_sizes()).expect("the sizes are handed over");
        let _ = returned.send(());
    });
    let pipe = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("the pipe opens");
    came_back
        .recv_timeout(HELD)
        .expect("the window's thread is not held by the disk");
    window.join().expect("the window's part ran");
    return pipe;
}

#[test]
fn the_window_does_not_wait_for_the_disk_to_save_a_setting() {
    let path: PathBuf = disposable_session_path();
    let mut pipe: std::fs::File = a_save_held_on_the_disk(&path);
    pipe.write_all(br#"{"playback_mode":"in_order"}"#)
        .expect("the held reader is given the text");
    drop(pipe);
    assert!(
        Session::finish_saves(HANG_LIMIT),
        "the saving thread is done"
    );
    assert_eq!(
        Session::load().text_sizes,
        chosen_sizes(),
        "the setting is saved"
    );
}
