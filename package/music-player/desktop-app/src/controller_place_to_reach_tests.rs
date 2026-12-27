//! Tests that the place a song is to go on from is kept while its drive gives no answer,
//! through a quit and through a later Play

/// Import the saved session,
/// the engine and the updates these tests share with the ones of a folder that is away.
use super::{
    engine,
    put_track,
    scratch,
    session_before,
    start,
    wait_for,
};
/// Import the engine's messages.
use crate::command::{
    Command,
    Update,
};
/// Import the engine.
use crate::engine::Engine;
/// Import the drive that keeps one song's bytes back.
use crate::hung_file_reads::HungFileRead;
/// Import the session record.
use crate::session::Session;
/// Import the clock.
use std::time::{
    Duration,
    Instant,
};

/// The place `session_before` saves.
const SAVED_PLACE: f64 = 1.0;

/// Wait until the engine waits for the song itself,
/// and not only a background reader.
fn until_the_song_is_waited_for(
    engine: &Engine,
    hung: &HungFileRead,
) {
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    // `Some(false)` says that the wait is an opening and not a seek.
    while hung.arrivals() == 0 || engine.wait_kind_in_a_test() != Some(false) {
        assert!(Instant::now() < deadline, "the saved song was not opened");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Closing the player while the saved song's drive hangs leaves the place as it was.
#[test]
fn a_quit_while_the_saved_songs_drive_hangs_keeps_its_place() {
    let root = scratch("hung_place").join("Music");
    put_track(&root);
    let before = session_before(&root);
    let hung = HungFileRead::hang(&root.join("tone.flac"));
    let (engine, _updates) = engine();
    start(&engine, &before);
    until_the_song_is_waited_for(&engine, &hung);
    engine.quit();
    hung.release();
    let after = Session::load();
    assert_eq!(after.position_secs, SAVED_PLACE);
    assert_eq!(
        after.last_place.map(|place| return place.position_secs),
        Some(SAVED_PLACE),
        "the place by its hash is kept too"
    );
}

/// Play goes on at the saved place once the drive answers again.
#[test]
fn play_after_the_drive_answers_goes_on_at_the_saved_place() {
    let root = scratch("hung_then_play").join("Music");
    put_track(&root);
    let before = session_before(&root);
    let hung = HungFileRead::hang(&root.join("tone.flac"));
    let (engine, updates) = engine();
    start(&engine, &before);
    until_the_song_is_waited_for(&engine, &hung);
    engine.send(Command::Pause);
    wait_for(&updates, |update| {
        return matches!(update, Update::Playing(false));
    });
    hung.release();
    engine.send(Command::Play);
    wait_for(
        &updates,
        |update| matches!(update, Update::Position(secs) if *secs == SAVED_PLACE),
    );
    engine.quit();
    assert!(Session::load().position_secs >= SAVED_PLACE);
}
