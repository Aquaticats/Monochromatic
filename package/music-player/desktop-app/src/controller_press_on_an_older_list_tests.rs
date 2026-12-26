// What:     Controller tests for a press that was aimed at an older list than the one the engine holds, pulled in as a child of
//           `controller_refresh_tests.rs` so they share its rig.
// Why:      The window shows the engine's list only once it has applied it (at a million songs about half a second later),
//           so a row number sent in between counts in another list.

use super::*;
use crate::row_activation::RowActivation;
use monochromatic_debounced_folder_watch::{
    Change,
    DirtyPaths,
};
use std::path::PathBuf;

/// What:
/// `opened` is a folder of `a.flac` and `c.flac`,
/// open in the engine.
/// Why:
/// the window of every test shows these two rows.
fn opened(tag: &str) -> Rig {
    let mut rig = Rig::new(tag, &[("a.flac", "tone.flac"), ("c.flac", "tone.wav")]);
    rig.open();
    rig.settle();
    return rig;
}

/// What:
/// `take_one_more_in_front` adds `b.flac` between the two,
/// which the engine takes and the window does not show yet.
/// Why:
/// row 1 of the window is `c.flac` and row 1 of the engine is `b.flac` from then on.
fn take_one_more_in_front(rig: &mut Rig) {
    rig.put("b.flac", "tone.mp3");
    let change = Change::Paths(DirtyPaths::single(rig.root.join("b.flac"), true));
    rig.controller
        .handle_command(Command::SourceChanged(change));
    assert_eq!(rig.controller.queue.len(), 3);
}

/// What:
/// `selected` is the file name of the engine's selected track.
/// Why:
/// each test says which song a press reached.
fn selected(rig: &Rig) -> Option<String> {
    let path = rig.controller.queue.current_path()?;
    return Some(path.file_name()?.to_string_lossy().into_owned());
}

/// What:
/// `press` is the window's press on the row that showed `name`.
/// Why:
/// every test presses through the command the window sends.
fn press(
    rig: &mut Rig,
    row: usize,
    name: &str,
    activation: RowActivation,
) {
    let path: PathBuf = rig.root.join(name);
    rig.controller.handle_command(Command::PressRow {
        row,
        path,
        activation,
    });
}

#[test]
fn a_press_before_the_window_has_the_new_list_reaches_the_song_it_was_aimed_at() {
    let mut rig = opened("older-list-press");
    take_one_more_in_front(&mut rig);
    press(&mut rig, 1, "c.flac", RowActivation::SelectOnly);
    assert_eq!(selected(&rig).as_deref(), Some("c.flac"));
}

#[test]
fn a_press_on_a_shown_list_does_not_reach_the_rows_of_a_walk_that_is_not_shown() {
    let mut rig = opened("older-list-walk");
    let walked: Vec<PathBuf> = ["a.flac", "b.flac", "c.flac"]
        .iter()
        .map(|name| return rig.root.join(name))
        .collect();
    rig.controller.note_walked_rows(0, walked);
    press(&mut rig, 1, "c.flac", RowActivation::SelectOnly);
    assert_eq!(selected(&rig).as_deref(), Some("c.flac"));
}

#[test]
fn a_folder_chosen_before_the_window_has_the_new_list_is_that_folder() {
    let mut rig = Rig::new(
        "older-list-scope",
        &[("A/x.flac", "tone.flac"), ("B/z.flac", "tone.wav")],
    );
    rig.open();
    rig.settle();
    rig.put("A/y.flac", "tone.mp3");
    let change = Change::Paths(DirtyPaths::single(rig.root.join("A/y.flac"), true));
    rig.controller
        .handle_command(Command::SourceChanged(change));
    // Row 1 of the window's list is B/z.flac, the one song of the folder B.
    rig.controller
        .handle_command(Command::SelectPage("folder:B".to_owned()));
    assert_eq!(
        rig.controller.queue.page_scope_anchor_path(),
        Some(&rig.root.join("B/z.flac"))
    );
}

#[test]
fn a_press_on_a_song_that_is_gone_starts_nothing() {
    let mut rig = opened("older-list-gone");
    press(&mut rig, 0, "a.flac", RowActivation::SelectOnly);
    std::fs::remove_file(rig.root.join("c.flac")).expect("removed");
    let change = Change::Paths(DirtyPaths::single(rig.root.join("c.flac"), true));
    rig.controller
        .handle_command(Command::SourceChanged(change));
    for activation in [
        RowActivation::SelectOnly,
        RowActivation::SelectAndPlay,
        RowActivation::TogglePlay,
    ] {
        press(&mut rig, 1, "c.flac", activation);
        assert_eq!(selected(&rig).as_deref(), Some("a.flac"));
        assert!(!rig.controller.audio.is_playing(), "nothing starts");
    }
}

#[test]
fn a_toggle_of_the_row_shown_as_selected_starts_that_song_when_the_engine_has_moved_on() {
    let mut rig = opened("older-list-toggle");
    press(&mut rig, 0, "a.flac", RowActivation::SelectOnly);
    // The engine has moved on, as at the end of a track, and the window does not show it yet.
    rig.controller.select_row(1);
    assert_eq!(selected(&rig).as_deref(), Some("c.flac"));
    press(&mut rig, 0, "a.flac", RowActivation::TogglePlay);
    assert_eq!(selected(&rig).as_deref(), Some("a.flac"));
    assert!(rig.controller.audio.is_playing());
}

#[test]
fn a_toggle_of_the_selected_song_pauses_it() {
    let mut rig = opened("older-list-pause");
    press(&mut rig, 0, "a.flac", RowActivation::SelectAndPlay);
    assert!(rig.controller.audio.is_playing());
    press(&mut rig, 0, "a.flac", RowActivation::TogglePlay);
    assert!(!rig.controller.audio.is_playing());
}
