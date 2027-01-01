//! What the window's thread pays for the folder picker,
//! at more than one number of folders.
//!
//! What:
//! tests that a projection costs the same allocations at any number of folders while the picker is closed,
//! and that the drawn picker's allocation count does not grow with the number of folders.
//! Why:
//! all of it runs on the thread that draws the window.

use std::path::PathBuf;

use i_slint_backend_testing::ElementHandle;
use music_player::command::Update;
use music_player::keymap::{
    FocusZone,
    ShortcutAction,
};
use music_player::queue::Queue;
use slint::ComponentHandle;

use super::ui_window_thread_cost_tests::{
    Cost,
    cost_of,
    engine_queue,
};
use crate::AppWindow;
use crate::ui_host::Host;
use crate::ui_screen::{
    apply_update,
    project,
};
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    settle,
};

/// A library of `folders` artists with one track each,
/// their names spread over the letters.
fn library(folders: usize) -> Vec<PathBuf> {
    let letters: [char; 26] = std::array::from_fn(|at| return char::from(b'A' + at as u8));
    return (0..folders)
        .map(|folder| {
            let letter: char = letters[folder % letters.len()];
            return PathBuf::from(format!("/library/{letter} artist {folder:06}/track.flac"));
        })
        .collect();
}

/// The two messages a new list of `folders` artists reaches the window with.
fn updates(folders: usize) -> (Vec<PathBuf>, [Update; 2]) {
    let tracks: Vec<PathBuf> = library(folders);
    let queue: Queue = engine_queue(&tracks);
    return (
        tracks,
        [
            Update::Library(queue.shared_tracks()),
            Update::Queue(queue.names()),
        ],
    );
}

/// A library of `folders` artists with one track each,
/// every name ending in the number of folders,
/// so a name on screen says which list it came from.
fn tagged_library(folders: usize) -> Vec<PathBuf> {
    let letters: [char; 26] = std::array::from_fn(|at| return char::from(b'A' + at as u8));
    return (0..folders)
        .map(|folder| {
            let letter: char = letters[folder % letters.len()];
            return PathBuf::from(format!(
                "/library/{letter} artist {folder:06} of {folders}/track.flac"
            ));
        })
        .collect();
}

/// Waits for a picker that is made on another thread,
/// shows it,
/// and lets the frame run.
/// The wait itself is not on this thread,
/// so it adds nothing to what is counted.
fn wait_for_the_picker(app: &AppWindow) {
    advance(16);
    crate::ui_picker::finish_building(app);
    advance(64);
}

/// Shows a list and waits for the picker.
fn show_list(
    app: &AppWindow,
    list: &[Update; 2],
) {
    apply_update(app, &list[0]);
    apply_update(app, &list[1]);
    wait_for_the_picker(app);
}

/// The two messages the list of `folders` tagged artists reaches the window with,
/// made ahead as the engine makes them.
fn tagged_updates(folders: usize) -> [Update; 2] {
    let queue: Queue = engine_queue(&tagged_library(folders));
    return [
        Update::Library(queue.shared_tracks()),
        Update::Queue(queue.names()),
    ];
}

/// Fails unless a name on screen came from the list of `folders` artists.
fn assert_shows_names_of(
    app: &AppWindow,
    folders: usize,
) {
    let tag: String = format!(" of {folders}");
    let found: bool =
        ElementHandle::find_by_element_id(app, "FolderPickerPane::name-touch").any(|name| {
            return name
                .accessible_label()
                .is_some_and(|label| return label.ends_with(&tag));
        });
    assert!(
        found,
        "a name of the list of {folders} folders is on screen"
    );
}

/// What the four steps of a person ask of the allocator on this thread,
/// each with the frame it makes and the wait for the picker:
/// opening the folded picker,
/// a new list on two panes,
/// a change of track,
/// and a typed letter.
fn drawn_costs(folders: usize) -> [u64; 4] {
    let start = std::time::Instant::now();
    let (folded, _host) = fresh_window_at(400.0, 800.0);
    let fresh_folded = start.elapsed();
    let t = std::time::Instant::now();
    let folded_updates = tagged_updates(folders);
    let tagged_folded = t.elapsed();
    let t = std::time::Instant::now();
    show_list(&folded, &folded_updates);
    let show_folded = t.elapsed();
    let t = std::time::Instant::now();
    let open: Cost = cost_of(|| {
        folded.invoke_toggle_picker(false);
        settle();
        wait_for_the_picker(&folded);
        let _built: usize = names_built(&folded);
    });
    let open_time = t.elapsed();
    let t = std::time::Instant::now();
    assert_shows_names_of(&folded, folders);
    let assert_folded = t.elapsed();
    let t = std::time::Instant::now();
    drop(folded);
    let drop_folded = t.elapsed();
    let (wide, host) = fresh_window_at(1280.0, 800.0);
    // A small list before it, so the step is the new list's and the test makes each large one once.
    let t = std::time::Instant::now();
    show_list(&wide, &tagged_updates(50));
    let show_small_wide = t.elapsed();
    let t = std::time::Instant::now();
    let list: [Update; 2] = tagged_updates(folders);
    let tagged_wide = t.elapsed();
    let t = std::time::Instant::now();
    let new_list: Cost = cost_of(|| {
        show_list(&wide, &list);
        let _built: usize = names_built(&wide);
    });
    let new_list_time = t.elapsed();
    let t = std::time::Instant::now();
    assert_shows_names_of(&wide, folders);
    let assert_wide = t.elapsed();
    let t = std::time::Instant::now();
    let change: Cost = cost_of(|| {
        apply_update(
            &wide,
            &Update::NowPlaying {
                index: Some(1),
                name: format!("B artist 000001 of {folders}/track.flac"),
                duration: 100.0,
            },
        );
        settle();
        advance(64);
        let _built: usize = names_built(&wide);
    });
    let change_time = t.elapsed();
    let t = std::time::Instant::now();
    let letter: Cost = cost_of(|| {
        let _taken: bool = crate::ui_lists::apply(
            &wide,
            host.as_ref() as &dyn Host,
            FocusZone::FolderList,
            ShortcutAction::ListLetter('m'),
        );
        settle();
        advance(64);
        let _built: usize = names_built(&wide);
    });
    let letter_time = t.elapsed();
    eprintln!(
        "DRAWN {folders}: fresh_folded={fresh_folded:?} tagged_folded={tagged_folded:?} show_folded={show_folded:?} open={open_time:?} assert_folded={assert_folded:?} drop_folded={drop_folded:?} show_small_wide={show_small_wide:?} tagged_wide={tagged_wide:?} new_list={new_list_time:?} assert_wide={assert_wide:?} change={change_time:?} letter={letter_time:?} total={:?}",
        start.elapsed()
    );
    return [
        open.allocations,
        new_list.allocations,
        change.allocations,
        letter.allocations,
    ];
}

#[test]
fn the_drawn_picker_costs_the_same_at_any_number_of_folders() {
    let _first: [u64; 4] = drawn_costs(100);
    let few: [u64; 4] = drawn_costs(100);
    let steps: [&str; 4] = [
        "opening the picker",
        "a new list",
        "a track change",
        "a typed letter",
    ];
    for folders in [1_000, 100_000] {
        let many: [u64; 4] = drawn_costs(folders);
        println!("100: {few:?}, {folders}: {many:?}");
        for (at, step) in steps.iter().enumerate() {
            assert!(
                many[at] < few[at] * 2 + 64,
                "{step}: {} allocations at 100 folders, {} at {folders}",
                few[at],
                many[at]
            );
        }
    }
}

/// How many folder names the window has built.
fn names_built(app: &AppWindow) -> usize {
    return ElementHandle::find_by_element_id(app, "FolderPickerPane::name-touch").count();
}

/// What a projection with the picker closed asks of the allocator,
/// once the list of `folders` artists has been shown.
fn closed_projections(
    app: &AppWindow,
    folders: usize,
) -> [u64; 2] {
    let (_tracks, list): (Vec<PathBuf>, [Update; 2]) = updates(folders);
    let new_list: Cost = cost_of(|| {
        apply_update(app, &list[0]);
        apply_update(app, &list[1]);
    });
    settle();
    let again: Cost = cost_of(|| project(app));
    return [new_list.allocations, again.allocations];
}

#[test]
fn a_projection_with_the_picker_closed_costs_the_same_at_any_number_of_folders() {
    let (app, _host) = fresh_window_at(400.0, 800.0);
    let _first: [u64; 2] = closed_projections(&app, 100);
    let few: [u64; 2] = closed_projections(&app, 100);
    let many: [u64; 2] = closed_projections(&app, 100_000);
    for (step, (small, large)) in ["a new list", "a projection"]
        .iter()
        .zip(few.iter().zip(many.iter()))
    {
        assert!(
            *large < small * 2 + 64,
            "{step}: {small} allocations at 100 folders, {large} at 100,000"
        );
    }
    assert_eq!(
        names_built(&app),
        0,
        "no folder name is built while the picker is closed"
    );
}

/// What a track change and a second projection of the same list ask of the allocator on the two-pane layout,
/// where the picker is always drawn.
fn shown_projections(
    app: &AppWindow,
    folders: usize,
) -> [u64; 2] {
    let (_tracks, list): (Vec<PathBuf>, [Update; 2]) = updates(folders);
    apply_update(app, &list[0]);
    apply_update(app, &list[1]);
    settle();
    let changed: Cost = cost_of(|| {
        apply_update(
            app,
            &Update::NowPlaying {
                index: Some(1),
                name: "B artist 000001/track.flac".to_string(),
                duration: 100.0,
            },
        );
        settle();
    });
    let again: Cost = cost_of(|| {
        project(app);
        settle();
    });
    return [changed.allocations, again.allocations];
}

/// What the window's thread asks of the allocator to have a large list made ahead with the picker closed:
/// the rest running out,
/// which starts the other thread,
/// and showing what it made.
fn ahead_costs(
    app: &AppWindow,
    folders: usize,
) -> u64 {
    let (_tracks, list): (Vec<PathBuf>, [Update; 2]) = updates(folders);
    apply_update(app, &list[0]);
    apply_update(app, &list[1]);
    settle();
    let started: Cost = cost_of(|| advance(1_000));
    let sent = crate::ui_picker::wait_for_build();
    assert!(
        sent.is_some(),
        "a list of {folders} folders is being made ahead"
    );
    let mut waiting = Some(sent);
    let shown: Cost = cost_of(|| {
        if let Some(taken) = waiting.take() {
            crate::ui_picker::show_built(app, taken);
        }
        settle();
    });
    return started.allocations + shown.allocations;
}

#[test]
fn making_a_list_ahead_costs_the_window_the_same_at_any_number_of_folders() {
    let (app, _host) = fresh_window_at(400.0, 800.0);
    let _first: u64 = ahead_costs(&app, 1_000);
    let few: u64 = ahead_costs(&app, 1_001);
    let many: u64 = ahead_costs(&app, 100_000);
    println!("made ahead: {few} at 1,001 folders, {many} at 100,000");
    assert!(
        many < few * 2 + 64,
        "{few} allocations at 1,001 folders, {many} at 100,000"
    );
}

#[test]
fn a_projection_of_an_unchanged_list_does_not_build_the_shown_picker_again() {
    let (app, _host) = fresh_window_at(1280.0, 800.0);
    let _first: [u64; 2] = shown_projections(&app, 100);
    let few: [u64; 2] = shown_projections(&app, 100);
    let many: [u64; 2] = shown_projections(&app, 1_000);
    for (step, (small, large)) in ["a track change", "a projection"]
        .iter()
        .zip(few.iter().zip(many.iter()))
    {
        assert!(
            *large < small * 2 + 64,
            "{step}: {small} allocations at 100 folders, {large} at 1,000"
        );
    }
}

#[test]
fn a_window_widened_after_its_list_arrived_shows_the_folder_names() {
    let (app, _host) = fresh_window_at(400.0, 800.0);
    let (_tracks, list): (Vec<PathBuf>, [Update; 2]) = updates(200);
    apply_update(&app, &list[0]);
    apply_update(&app, &list[1]);
    settle();
    assert_eq!(names_built(&app), 0, "the picker is closed");
    app.window()
        .set_size(slint::LogicalSize::new(1280.0, 800.0));
    settle();
    assert!(
        names_built(&app) > 0,
        "the two-pane layout shows the picker's names"
    );
    app.window().set_size(slint::LogicalSize::new(400.0, 800.0));
    settle();
    assert_eq!(
        names_built(&app),
        0,
        "the folded window with the picker closed shows none"
    );
}

/// What showing 1,000 folder names asks of the allocator,
/// by opening the folded picker or by widening a folded window.
fn showing(widen: bool) -> u64 {
    let (app, _host) = fresh_window_at(400.0, 800.0);
    let (_tracks, list): (Vec<PathBuf>, [Update; 2]) = updates(1_000);
    apply_update(&app, &list[0]);
    apply_update(&app, &list[1]);
    settle();
    let shown: Cost = cost_of(|| {
        if widen {
            app.window()
                .set_size(slint::LogicalSize::new(1280.0, 800.0));
        } else {
            app.invoke_toggle_picker(false);
        }
        settle();
        wait_for_the_picker(&app);
        assert!(names_built(&app) > 0, "the names are shown");
    });
    return shown.allocations;
}

#[test]
fn opening_the_folded_picker_builds_the_names_of_one_layout_only() {
    let widened: u64 = showing(true);
    let opened: u64 = showing(false);
    // A second copy of the names, in the layout not shown, would double the cost.
    assert!(
        opened < widened * 3 / 2,
        "{opened} allocations to open the picker, {widened} to widen the window"
    );
}
