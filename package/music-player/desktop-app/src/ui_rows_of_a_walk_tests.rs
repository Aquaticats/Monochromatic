//! What the window does with the rows of a walk that still runs:
//! it shows them,
//! keeps the folder on screen as more arrive and when the whole list does,
//! and leaves the transport off until a song is loaded.

/// File paths.
use std::path::PathBuf;

/// The engine's messages.
use music_player::command::Update;
/// The queue that makes names and pages as the engine does.
use music_player::queue::Queue;

/// The queue the engine would hold for these tracks.
use super::ui_window_thread_cost_tests::engine_queue;
/// The window.
use crate::AppWindow;
/// Applying a message and reading what the window holds.
use crate::ui_screen::{
    apply_update,
    read_screen,
    read_state,
    write_screen,
};
/// Choosing a folder.
use crate::ui_screen_pages::select_folder_label;
/// The state the window draws.
use crate::ui_screen_view::ScreenState;
/// A window on the testing backend.
use crate::ui_test_support::{
    fresh_window_at,
    settle,
};

/// The tracks of the folder that is read first and of the one read after it.
const TRACKS: [&str; 4] = [
    "/library/A first/1.flac",
    "/library/A first/2.flac",
    "/library/B second/1.flac",
    "/library/B second/2.flac",
];

/// How many of `TRACKS` the first folder holds.
const FIRST_FOLDER: usize = 2;

/// The first `count` tracks as the rows of a walk.
fn walked(count: usize) -> Update {
    let tracks: Vec<PathBuf> = TRACKS.iter().take(count).map(PathBuf::from).collect();
    let queue: Queue = engine_queue(&tracks);
    return Update::WalkedList {
        paths: queue.shared_tracks(),
        names: queue.names(),
        current: None,
        walking: true,
    };
}

/// Apply one message and let the window settle.
fn apply(
    app: &AppWindow,
    update: &Update,
) {
    apply_update(app, update);
    settle();
}

/// The title of the folder on screen.
fn folder_on_screen(app: &AppWindow) -> String {
    return app.get_current_folder().to_string();
}

#[test]
fn the_folder_chosen_among_a_walks_rows_stays_when_more_rows_and_the_whole_list_arrive() {
    let (app, _host) = fresh_window_at(1200.0, 800.0);
    apply(
        &app,
        &Update::Reading {
            name: "library".to_string(),
        },
    );
    apply(&app, &walked(FIRST_FOLDER));
    assert_eq!(
        read_screen()
            .shown_rows
            .iter()
            .filter(|row| return row.index >= 0)
            .count(),
        FIRST_FOLDER
    );
    assert!(
        read_state(ScreenState::deck_disabled),
        "nothing is loaded to play yet"
    );
    apply(&app, &walked(FIRST_FOLDER + 1));
    let chosen: Option<Vec<usize>> = select_folder_label(&mut write_screen(), "B second");
    assert!(chosen.is_some(), "the second folder is on the list");
    apply(&app, &walked(TRACKS.len()));
    assert_eq!(folder_on_screen(&app), "B second");
    let whole: Queue = engine_queue(&TRACKS.iter().map(PathBuf::from).collect::<Vec<PathBuf>>());
    apply(&app, &Update::Library(whole.shared_tracks()));
    apply(&app, &Update::Queue(whole.names()));
    assert_eq!(
        folder_on_screen(&app),
        "B second",
        "the whole list leaves the folder on screen"
    );
}
