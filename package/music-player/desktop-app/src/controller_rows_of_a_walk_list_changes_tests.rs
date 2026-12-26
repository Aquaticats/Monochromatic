//! Tests that what a walk found gets listed,
//! and what happens to those rows when the folder changes or a song is pressed.

/// Import the parent test module's rig and helpers.
use super::*;

/// Every song found before the folder that does not answer gets on the list:
/// those of the first folder and the one of the folder after it.
///
/// With `each` zero the folders answer before a first batch is due.
/// With more the first folder's songs are reported on arrival,
/// and the one song after them is too few to be reported for arriving.
fn what_was_found_gets_listed(
    tag: &str,
    restart: bool,
    each: Duration,
) {
    let mut rig = Rig::new(tag);
    let drive = rig.drive_taking(each);
    if restart {
        rig.restart();
    } else {
        rig.open();
    }
    rig.poll_until(
        "a song found before the held folder is not listed",
        |seen| {
            return seen.songs_on_the_list() == FIRST_FOLDER.len() + HELD;
        },
    );
    drop(drive);
    rig.whole_list_arrives();
}

#[test]
fn an_opened_folder_lists_what_a_fast_drive_found_before_a_silent_folder() {
    what_was_found_gets_listed("found-open-at-once", false, Duration::ZERO);
}

#[test]
fn a_restart_lists_what_a_fast_drive_found_before_a_silent_folder() {
    what_was_found_gets_listed("found-restart-at-once", true, Duration::ZERO);
}

#[test]
fn an_opened_folder_lists_what_was_found_after_its_first_batch() {
    what_was_found_gets_listed(
        "found-open-later",
        false,
        2 * crate::scan_stream::FIRST_BATCH_AFTER,
    );
}

#[test]
fn a_restart_lists_what_was_found_after_its_first_batch() {
    what_was_found_gets_listed(
        "found-restart-later",
        true,
        2 * crate::scan_stream::FIRST_BATCH_AFTER,
    );
}

/// Windows opens a folder under any upper and lower case,
/// so the saved song's folder can be asked for under a name no listing gives.
#[cfg(windows)]
#[test]
fn a_restart_with_a_folder_saved_in_other_letter_case_lists_each_song_once() {
    let mut rig = Rig::new("first-songs-other-case");
    let saved: PathBuf = rig
        .root()
        .join(LATER_FOLDERS[HELD].to_uppercase())
        .join("b.flac");
    let root: PathBuf = rig.root();
    rig.controller.begin_restore_now(
        root,
        Some(saved.clone()),
        0.0,
        crate::command::PlaybackMode::InOrder,
    );
    rig.whole_list_arrives();
    rig.poll_until("the restore did not end", |seen| {
        return seen.controller.folder_questions.is_idle();
    });
    let current: Option<PathBuf> = rig.controller.queue.current_path().cloned();
    assert_eq!(
        current,
        Some(saved),
        "the saved song is still the current one, under the name it was saved with"
    );
}

/// The list goes on growing with what the walk reads after the first folder.
fn the_list_grows(
    tag: &str,
    restart: bool,
) {
    let mut rig = Rig::new(tag);
    let second: PathBuf = rig.root().join(LATER_FOLDERS[0]);
    for name in ["c.flac", "d.flac", "e.flac"] {
        std::fs::copy("fixture/tone.flac", second.join(name)).expect("copied");
    }
    let drive = rig.slow_drive();
    if restart {
        rig.restart();
    } else {
        rig.open();
    }
    rig.poll_until("the list did not grow past the first folder", |seen| {
        return seen.songs_on_the_list() >= FIRST_FOLDER.len() * 2;
    });
    drop(drive);
}

#[test]
fn an_opened_folders_list_grows_while_the_walk_reads_on() {
    the_list_grows("grows-open", false);
}

#[test]
fn a_restarted_folders_list_grows_while_the_walk_reads_on() {
    the_list_grows("grows-restart", true);
}

#[test]
fn another_folder_chosen_during_the_walk_takes_the_rows_off_the_list() {
    let mut rig = Rig::new("first-songs-left");
    let drive = rig.slow_drive();
    rig.open();
    rig.first_songs_come_while_the_walk_reads_on();
    let other: PathBuf = rig.other_folder();
    let silent = SlowDrive::new(&other, Duration::ZERO, &other);
    rig.controller.handle_command(Command::OpenRoot {
        root: other,
        select: None,
        play: false,
    });
    assert_eq!(rig.controller.queue.len(), 0);
    assert_eq!(
        rig.songs_on_the_list(),
        0,
        "no row is left that a press would not reach"
    );
    drop(silent);
    drop(drive);
}

#[test]
fn what_still_plays_from_the_folder_before_has_no_row_among_the_walked() {
    let mut rig = Rig::new("first-songs-while-playing");
    let other: PathBuf = rig.other_folder();
    rig.open_whole(other, 2);
    rig.controller.handle_command(Command::SelectIndex(1));
    rig.controller.handle_command(Command::Play);
    let drive = rig.slow_drive();
    rig.open();
    rig.first_songs_come_while_the_walk_reads_on();
    assert_eq!(rig.current_row_among_the_walked(), Some(None));
    assert_eq!(
        rig.controller.shown_row(),
        None,
        "the next song of the folder before has no row either"
    );
    assert!(rig.controller.audio.is_playing(), "what played goes on");
    drop(drive);
}

#[test]
fn the_open_folder_chosen_again_keeps_its_whole_list_while_it_is_walked() {
    let mut rig = Rig::new("first-songs-again");
    let all: usize = FIRST_FOLDER.len() + LATER_FOLDERS.len();
    let root: PathBuf = rig.root();
    rig.open_whole(root, all);
    let drive = rig.slow_drive();
    rig.open();
    rig.poll_until("the walk reported nothing", |seen| {
        return seen.controller.folder_questions.rows.len() >= FIRST_FOLDER.len();
    });
    // Time for a list of those rows to be named and given to the window, were one asked for.
    for _turn in 0..100 {
        rig.poll();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(rig.songs_on_the_list(), all);
    drop(drive);
}

#[test]
fn a_song_pressed_among_the_first_is_heard_and_goes_on_playing() {
    let mut rig = Rig::new("first-songs-press");
    let drive = rig.slow_drive();
    rig.open();
    rig.first_songs_come_while_the_walk_reads_on();
    let pressed: PathBuf = rig.root().join("00 first").join(FIRST_FOLDER[1]);
    rig.controller.handle_command(Command::SelectIndex(1));
    rig.controller.handle_command(Command::Play);
    assert!(rig.controller.audio.is_playing(), "the pressed song plays");
    assert_eq!(rig.controller.queue.current_path(), Some(&pressed));
    drop(drive);
    rig.whole_list_arrives();
    assert!(rig.controller.audio.is_playing());
    assert_eq!(rig.controller.queue.current_path(), Some(&pressed));
}
