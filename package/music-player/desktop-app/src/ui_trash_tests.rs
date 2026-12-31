//! Tests of the trash thread and of the window while it works.
//!
//! Every test plays the trash:
//! one that answers when the test says so,
//! or never.
//! No test reaches the system's trash.

/// Imports the path types of the played calls.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the shared handle of the played trash.
use std::sync::Arc;
/// Imports the list of calls and the gate of the played trash.
use std::sync::Mutex;
/// Imports the two ends of the channel the test answers through.
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
/// Imports the clock that measures how long a call takes.
use std::time::{
    Duration,
    Instant,
};

/// Imports the command update that reports a file gone from the folder.
use music_player::command::Update;
/// Imports the menu action under test.
use music_player::track_menu::TrackMenuAction;
/// Imports the model reading of the messages.
use slint::{
    ComponentHandle,
    Model,
};

use crate::ui_test_shortcuts::press;
use music_player::keymap::ShortcutAction;

/// Imports what is under test.
use super::{
    QUIT_WAIT,
    Trash,
    ask_to_move,
    ask_to_put_back,
    close_the_line,
    deliver,
    finish_within,
    replace_trash,
    wait_for_the_line_to_end,
};
/// Imports the window.
use crate::AppWindow;
/// Imports the failure the played trash answers with.
use crate::ui_files::FileActionError;
/// Imports the window drawn in software,
/// so a frame can be drawn while the trash is away.
use crate::ui_render_support::Rendered;
/// Imports the host of the menu actions and the library the window lists.
use crate::ui_test_support::{
    LIBRARY,
    RecordingHost,
};

/// How long a played call waits for the test's answer before it gives up,
/// so a test of a window that does wait ends and fails instead of hanging.
const PLAYED_PATIENCE: Duration = monochromatic_waiting_in_tests::A_HANG;

/// How long a test leaves a request that must stay in line the chance to start:
/// a thread starts in well under a millisecond on an idle machine.
const OVERTAKING_TIME: Duration = Duration::from_millis(200);

/// What the test tells one played call to do.
enum Played {
    /// Do what was asked.
    Works,
    /// Answer with a failure.
    Fails,
    /// End in a panic.
    Panics,
}

/// A trash whose every call waits for the test.
struct PlayedTrash {
    /// The calls,
    /// each written when it starts and when it ends.
    calls: Mutex<Vec<String>>,
    /// The test's answers.
    answers: Mutex<Receiver<Played>>,
}

/// The played calls.
impl PlayedTrash {
    /// One call:
    /// written down,
    /// then held until the test answers.
    fn call(
        &self,
        what: &str,
        path: &Path,
    ) -> bool {
        let name = path
            .file_name()
            .map(|file| return file.to_string_lossy().into_owned());
        let asked = format!("{what} {}", name.unwrap_or_default());
        self.note(format!("{asked} starts"));
        let answer = self
            .answers
            .lock()
            .expect("the answers are readable")
            .recv_timeout(PLAYED_PATIENCE);
        self.note(format!("{asked} ends"));
        return match answer {
            Ok(Played::Works) => true,
            Ok(Played::Panics) => panic!("the played trash panics"),
            Ok(Played::Fails) | Err(_) => false,
        };
    }

    /// Writes one line down.
    fn note(
        &self,
        line: String,
    ) {
        self.calls
            .lock()
            .expect("the calls are writable")
            .push(line);
    }

    /// The lines so far.
    fn calls(&self) -> Vec<String> {
        return self.calls.lock().expect("the calls are readable").clone();
    }
}

/// The played trash as the trash thread sees it.
impl Trash for PlayedTrash {
    /// A played move.
    fn move_to_trash(
        &self,
        path: &Path,
    ) -> Result<bool, FileActionError> {
        if self.call("move", path) {
            return Ok(true);
        }
        return Err(FileActionError::Trash("the played move failed".to_string()));
    }

    /// A played way back.
    fn put_back(
        &self,
        path: &Path,
    ) -> Result<PathBuf, FileActionError> {
        if self.call("put back", path) {
            return Ok(path.to_path_buf());
        }
        return Err(FileActionError::Restore(
            "the played way back failed".to_string(),
        ));
    }
}

/// Makes this thread's requests go to a new played trash.
fn play_a_trash() -> (Arc<PlayedTrash>, Sender<Played>) {
    let (answer, answers) = channel();
    let trash = Arc::new(PlayedTrash {
        calls: Mutex::new(Vec::new()),
        answers: Mutex::new(answers),
    });
    replace_trash(Arc::clone(&trash) as Arc<dyn Trash>);
    return (trash, answer);
}

/// The path of the library row `row`,
/// as `load_library` lists it.
fn row_path(row: usize) -> PathBuf {
    return PathBuf::from("/nonexistent-library").join(LIBRARY[row]);
}

/// Each message on screen with its action's label.
fn messages(app: &AppWindow) -> Vec<(String, String)> {
    return app
        .get_feedback_items()
        .iter()
        .map(|item| return (item.text.to_string(), item.action_label.to_string()))
        .collect();
}

/// The message a move of the first row ends with.
fn moved_message() -> (String, String) {
    return (
        crate::ui_menu_model::moved_to_trash_text("01 Waterloo.mp3"),
        "Undo".to_string(),
    );
}

/// Chooses Move to trash on the first row,
/// through the function the menu and the Delete key call.
fn choose_move_on_the_first_row(app: &AppWindow) {
    crate::ui_screen::write_screen().aim_menu(Some(0));
    crate::ui_menu::run_action(app, &RecordingHost::default(), TrackMenuAction::MoveToTrash);
}

/// Waits until the played trash has written `count` lines.
fn wait_for_calls(
    trash: &PlayedTrash,
    count: usize,
) {
    let since = Instant::now();
    while trash.calls().len() < count {
        assert!(
            since.elapsed() < PLAYED_PATIENCE,
            "calls so far: {:?}",
            trash.calls()
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Delivers answers until the window shows `wanted` among its messages.
/// The testing platforms run no event loop,
/// so the test delivers what the wake would;
/// `an_answer_reaches_the_window_by_itself` covers the wake.
fn deliver_until_shown(
    app: &AppWindow,
    wanted: &(String, String),
) {
    let since = Instant::now();
    loop {
        deliver(app);
        if messages(app).contains(wanted) {
            return;
        }
        assert!(
            since.elapsed() < PLAYED_PATIENCE,
            "messages: {:?}",
            messages(app)
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn the_window_answers_while_a_late_trash_moves_a_file() {
    let rendered = Rendered::new(1000, 700);
    let (trash, answer) = play_a_trash();
    choose_move_on_the_first_row(&rendered.app);
    wait_for_calls(&trash, 1);
    assert_eq!(
        trash.calls(),
        ["move 01 Waterloo.mp3 starts"],
        "the window thread returned while the trash still held the move"
    );
    let before = rendered.frame();
    crate::ui_overlays::show_notice(&rendered.app, "Still here");
    let after = rendered.frame();
    assert!(
        before.differing_box(&after).is_some(),
        "the window draws what happens meanwhile"
    );
    deliver(&rendered.app);
    // Nothing claims the move before the trash has answered, and the row stays.
    assert_eq!(
        messages(&rendered.app),
        [("Still here".to_string(), String::new())]
    );
    assert_eq!(
        crate::ui_screen::read_screen()
            .menu_target()
            .map(|target| return target.2),
        Some(row_path(0))
    );
    assert_eq!(trash.calls(), ["move 01 Waterloo.mp3 starts"]);
    answer.send(Played::Works).expect("the trash waits");
    deliver_until_shown(&rendered.app, &moved_message());
}

#[test]
fn a_trash_that_never_answers_holds_neither_the_window_nor_the_end() {
    let rendered = Rendered::new(1000, 700);
    let (trash, _answer) = play_a_trash();
    choose_move_on_the_first_row(&rendered.app);
    wait_for_calls(&trash, 1);
    assert_eq!(
        trash.calls(),
        ["move 01 Waterloo.mp3 starts"],
        "the window thread returned while the trash still held the move"
    );
    rendered.frame();
    deliver(&rendered.app);
    assert_eq!(messages(&rendered.app), []);
    assert!(!finish_within(QUIT_WAIT), "the trash is still at work");
    assert_eq!(
        trash.calls(),
        ["move 01 Waterloo.mp3 starts"],
        "the end returned while the trash still held the move"
    );
}

#[test]
fn the_end_waits_for_a_move_that_answers_late() {
    let rendered = Rendered::new(1000, 700);
    let (trash, answer) = play_a_trash();
    choose_move_on_the_first_row(&rendered.app);
    wait_for_calls(&trash, 1);
    assert_eq!(
        trash.calls(),
        ["move 01 Waterloo.mp3 starts"],
        "the move is still under way when the end begins"
    );
    let ended = close_the_line();
    let (go_tx, go_rx) = std::sync::mpsc::channel::<()>();
    let late = std::thread::spawn(move || {
        go_rx.recv().expect("the end started waiting");
        answer.send(Played::Works).expect("the trash waits");
    });
    go_tx
        .send(())
        .expect("the answering thread waits for the end");
    assert!(
        wait_for_the_line_to_end(ended, monochromatic_waiting_in_tests::A_HANG),
        "the move was finished"
    );
    assert_eq!(
        trash.calls(),
        ["move 01 Waterloo.mp3 starts", "move 01 Waterloo.mp3 ends"]
    );
    late.join().expect("the answering thread ends");
}

#[test]
fn an_undo_never_overtakes_a_move_asked_before_it() {
    let rendered = Rendered::new(1000, 700);
    let (trash, answer) = play_a_trash();
    ask_to_move(&rendered.app, LIBRARY[0], &row_path(0));
    wait_for_calls(&trash, 1);
    ask_to_put_back(&rendered.app, &row_path(1));
    assert_eq!(
        trash.calls(),
        ["move 01 Waterloo.mp3 starts"],
        "asking for Undo returned while the move still held the trash"
    );
    // A way back that did not wait in line would have started long before this time is over.
    std::thread::sleep(OVERTAKING_TIME);
    assert_eq!(trash.calls(), ["move 01 Waterloo.mp3 starts"]);
    answer.send(Played::Works).expect("the trash waits");
    answer.send(Played::Works).expect("the trash waits");
    wait_for_calls(&trash, 4);
    assert_eq!(
        trash.calls(),
        [
            "move 01 Waterloo.mp3 starts",
            "move 01 Waterloo.mp3 ends",
            "put back 02 Fernando.mp3 starts",
            "put back 02 Fernando.mp3 ends",
        ]
    );
}

#[test]
fn a_track_asked_for_twice_is_moved_once() {
    let rendered = Rendered::new(1000, 700);
    let (trash, answer) = play_a_trash();
    choose_move_on_the_first_row(&rendered.app);
    choose_move_on_the_first_row(&rendered.app);
    // Two answers stand ready, so a second call would be made and written down.
    answer.send(Played::Works).expect("the trash waits");
    answer.send(Played::Works).expect("the trash waits");
    assert!(finish_within(PLAYED_PATIENCE), "the line ends");
    assert_eq!(
        trash.calls(),
        ["move 01 Waterloo.mp3 starts", "move 01 Waterloo.mp3 ends"]
    );
}

#[test]
fn a_move_asked_behind_the_undo_of_the_same_track_is_made() {
    let rendered = Rendered::new(1000, 700);
    let (trash, answer) = play_a_trash();
    ask_to_move(&rendered.app, LIBRARY[0], &row_path(0));
    ask_to_put_back(&rendered.app, &row_path(0));
    ask_to_move(&rendered.app, LIBRARY[0], &row_path(0));
    for _ in 0..3 {
        answer.send(Played::Works).expect("the trash waits");
    }
    assert!(finish_within(PLAYED_PATIENCE), "the line ends");
    assert_eq!(trash.calls().len(), 6, "{:?}", trash.calls());
}

#[test]
fn a_move_that_fails_says_why_when_the_answer_comes() {
    let rendered = Rendered::new(1000, 700);
    let (_trash, answer) = play_a_trash();
    choose_move_on_the_first_row(&rendered.app);
    answer.send(Played::Fails).expect("the trash waits");
    deliver_until_shown(
        &rendered.app,
        &("the played move failed".to_string(), String::new()),
    );
}

#[test]
fn undo_returns_at_once_and_says_why_it_failed_when_the_answer_comes() {
    let rendered = Rendered::new(1000, 700);
    let (trash, answer) = play_a_trash();
    choose_move_on_the_first_row(&rendered.app);
    answer.send(Played::Works).expect("the trash waits");
    deliver_until_shown(&rendered.app, &moved_message());
    let id = rendered
        .app
        .get_feedback_items()
        .row_data(0)
        .expect("the message")
        .id;
    crate::ui_overlays::run_feedback_action(&rendered.app, id.as_str());
    wait_for_calls(&trash, 3);
    assert_eq!(
        trash.calls(),
        [
            "move 01 Waterloo.mp3 starts",
            "move 01 Waterloo.mp3 ends",
            "put back 01 Waterloo.mp3 starts"
        ],
        "Undo returned while the way back still held the trash"
    );
    rendered.frame();
    deliver(&rendered.app);
    assert_eq!(messages(&rendered.app), []);
    answer.send(Played::Fails).expect("the trash waits");
    deliver_until_shown(
        &rendered.app,
        &("the played way back failed".to_string(), String::new()),
    );
}

#[test]
fn a_file_that_leaves_while_its_move_is_under_way_is_not_reported() {
    let rendered = Rendered::new(1000, 700);
    let reports = crate::ui_system_notices::record();
    let (trash, answer) = play_a_trash();
    choose_move_on_the_first_row(&rendered.app);
    wait_for_calls(&trash, 1);
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::FileGone {
            path: row_path(0),
            was_playing: true,
        },
    );
    assert_eq!(*reports.borrow(), []);
    // The control: another file that leaves is reported.
    crate::ui_screen::apply_update(
        &rendered.app,
        &Update::FileGone {
            path: row_path(1),
            was_playing: true,
        },
    );
    assert_eq!(reports.borrow().len(), 1);
    answer.send(Played::Works).expect("the trash waits");
}

#[test]
fn a_call_that_panics_says_the_file_stays_and_the_next_one_is_answered() {
    let rendered = Rendered::new(1000, 700);
    let (_trash, answer) = play_a_trash();
    choose_move_on_the_first_row(&rendered.app);
    answer.send(Played::Panics).expect("the trash waits");
    let stays = crate::ui_files::move_broke_off(&row_path(0)).to_string();
    deliver_until_shown(&rendered.app, &(stays, String::new()));
    choose_move_on_the_first_row(&rendered.app);
    answer.send(Played::Works).expect("the trash waits");
    deliver_until_shown(&rendered.app, &moved_message());
}

#[test]
fn an_answer_reaches_the_window_by_itself() {
    // The one platform of the testing backend that runs an event loop.
    i_slint_backend_testing::init_integration_test_with_system_time();
    crate::ui_test_support::keep_records_in_scratch();
    let app = AppWindow::new().expect("the window builds");
    let (_trash, answer) = play_a_trash();
    ask_to_move(&app, LIBRARY[0], &row_path(0));
    answer.send(Played::Works).expect("the trash waits");
    let weak = app.as_weak();
    let since = Instant::now();
    let watch = slint::Timer::default();
    watch.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(5),
        move || {
            let shown = weak
                .upgrade()
                .is_some_and(|window| return messages(&window).contains(&moved_message()));
            if shown || since.elapsed() > PLAYED_PATIENCE {
                slint::quit_event_loop().expect("the loop stops");
            }
        },
    );
    slint::run_event_loop().expect("the loop runs");
    assert_eq!(messages(&app), [moved_message()]);
}

#[test]
fn the_systems_trash_is_what_the_app_asks() {
    // Neither path exists, so nothing can be moved and nothing is in the trash from here.
    let never = Path::new("/nonexistent-library/never-there.mp3");
    assert!(super::SystemTrash.move_to_trash(never).is_err());
    assert!(super::SystemTrash.put_back(never).is_err());
}

/// What:
/// `newer_names` is `LIBRARY` with one song more in front,
/// what the engine's next list holds.
/// Why:
/// every row number counts one further from it on.
fn newer_names() -> Vec<String> {
    let mut names: Vec<String> = vec!["Abba/00 Intro.mp3".to_owned()];
    names.extend(LIBRARY.iter().map(|name| return (*name).to_owned()));
    return names;
}

/// What:
/// `apply_newer_paths` gives the window the newer list's paths and not yet its names,
/// the first of the two messages the engine sends for a list.
/// Why:
/// a press can be answered between the two.
fn apply_newer_paths(app: &AppWindow) {
    let paths: Vec<PathBuf> = newer_names()
        .iter()
        .map(|name| return PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(app, &Update::Library(paths.into()));
}

/// What:
/// `apply_newer_list` gives the window the whole newer list.
/// Why:
/// a menu stays open while it arrives.
fn apply_newer_list(app: &AppWindow) {
    apply_newer_paths(app);
    crate::ui_screen::apply_update(app, &Update::Queue(newer_names().into()));
}

/// What:
/// `trashed_after` asks for the second row's menu and lets `arrive` happen,
/// before or after the menu is asked for,
/// then chooses Move to trash and returns what the trash was asked.
/// Why:
/// the wrong file in the trash is the worst a stale row number does.
fn trashed_after(
    arrive: fn(&AppWindow),
    before_the_menu: bool,
) -> Vec<String> {
    let rendered = Rendered::new(1000, 700);
    let (trash, _answer) = play_a_trash();
    if before_the_menu {
        arrive(&rendered.app);
    }
    rendered.app.invoke_menu_request(1);
    if !before_the_menu {
        arrive(&rendered.app);
    }
    crate::ui_menu::run_action(
        &rendered.app,
        &RecordingHost::default(),
        TrackMenuAction::MoveToTrash,
    );
    wait_for_calls(&trash, 1);
    return trash.calls();
}

#[test]
fn a_menu_left_open_over_a_newer_list_trashes_the_song_it_was_opened_on() {
    let calls = trashed_after(apply_newer_list, false);
    assert_eq!(calls[0], "move 02 Fernando.mp3 starts");
}

#[test]
fn a_menu_opened_between_the_two_messages_of_a_newer_list_trashes_the_song_on_screen() {
    let calls = trashed_after(apply_newer_paths, true);
    assert_eq!(calls[0], "move 02 Fernando.mp3 starts");
}

// What:     A window wired for keys, with a library and one file of it moved to the played trash, its message showing.
// Why:      D163 binds the Undo chord to that message, so every test of the chord starts from it.
//
// In TS you'd write (pseudocode):
// ```ts
// function movedWithMessage(): [AppWindow, PlayedTrash, Sender<Played>] { const app = windowWithLibrary(); ask_to_move(app); return [app, trash, answer]; }
// ```
fn moved_with_message() -> (AppWindow, Arc<PlayedTrash>, Sender<Played>) {
    let (app, _host) = crate::ui_test_support::fresh_window_at(1280.0, 800.0);
    crate::ui_overlays::wire_messages(&app);
    crate::ui_test_support::load_library(&app);
    let (trash, answer) = play_a_trash();
    ask_to_move(&app, LIBRARY[0], &row_path(0));
    answer.send(Played::Works).expect("the trash waits");
    deliver_until_shown(&app, &moved_message());
    return (app, trash, answer);
}

/// The calls a move that worked leaves in the played trash.
const MOVED: [&str; 2] = ["move 01 Waterloo.mp3 starts", "move 01 Waterloo.mp3 ends"];

// What:     The Control+Z press as the window reports it to the classifier.
// Why:      `dispatch` answers whether the player used the key, which is what tells a swallowed key from a passed one.
fn undo_chord() -> crate::ui_keys::KeyInput {
    return crate::ui_keys::KeyInput {
        key: "z".to_string(),
        ctrl: true,
        meta: false,
        alt: false,
        shift: false,
        repeat: false,
        in_popup: false,
    };
}

#[test]
fn the_undo_chord_does_what_the_button_does_and_a_held_one_does_it_once() {
    crate::ui_test_shortcuts::on_each_keyboard(|| {
        let (app, trash, answer) = moved_with_message();
        let held = crate::ui_test_shortcuts::modifier_keys(ShortcutAction::Undo);
        crate::ui_test_support::key_down(&app, held[0]);
        crate::ui_test_support::key_down(&app, "z");
        app.window()
            .dispatch_event(slint::platform::WindowEvent::KeyPressRepeated {
                text: "z".into(),
            });
        crate::ui_test_support::key_up(&app, "z");
        crate::ui_test_support::key_up(&app, held[0]);
        assert!(
            !messages(&app).contains(&moved_message()),
            "the message goes as with the button"
        );
        answer.send(Played::Works).expect("the trash waits");
        wait_for_calls(&trash, 4);
        std::thread::sleep(OVERTAKING_TIME);
        assert_eq!(
            trash.calls()[MOVED.len()..],
            [
                "put back 01 Waterloo.mp3 starts",
                "put back 01 Waterloo.mp3 ends"
            ]
        );
    });
}

#[test]
fn without_the_message_the_undo_chord_does_nothing_and_is_not_swallowed() {
    let (app, trash, _answer) = moved_with_message();
    let host = RecordingHost::default();
    let id = crate::ui_overlays::offered_undo().expect("the message offers Undo");
    app.invoke_feedback_dismiss(id.into());
    assert!(!crate::ui_keys::dispatch(&app, &host, &undo_chord()));
    std::thread::sleep(OVERTAKING_TIME);
    assert_eq!(trash.calls(), MOVED);
}

#[test]
fn a_text_field_keeps_its_own_undo_while_the_message_shows() {
    let (app, trash, _answer) = moved_with_message();
    let typed = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
    let seen = std::rc::Rc::clone(&typed);
    app.on_search_query_edited(move |query| seen.borrow_mut().push(query.to_string()));
    press(&app, ShortcutAction::Search);
    crate::ui_test_support::settle();
    crate::ui_test_support::tap(&app, "a");
    press(&app, ShortcutAction::Undo);
    assert_eq!(
        typed.borrow().last().map(String::as_str),
        Some(""),
        "the field undid its typing"
    );
    assert!(messages(&app).contains(&moved_message()));
    std::thread::sleep(OVERTAKING_TIME);
    assert_eq!(trash.calls(), MOVED);
}

/// Rows,
/// keys and clicks read one list,
/// so a song lent by the document portal is offered neither the trash nor the file manager by any of them.
#[cfg(target_os = "linux")]
#[test]
fn a_lent_song_is_offered_neither_the_trash_nor_the_file_manager_by_the_menu_and_its_keys() {
    // Without a runtime folder no portal can lend anything; the whole check sets one.
    let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") else {
        println!("no runtime folder here, so no song can be lent");
        return;
    };
    let song: PathBuf = PathBuf::from(runtime).join("doc/1a2b3c4d/lent.flac");
    let (app, _host) = crate::ui_test_support::fresh_window_at(850.0, 900.0);
    crate::ui_screen::apply_update(&app, &Update::Library(vec![song.clone()].into()));
    crate::ui_screen::apply_update(&app, &Update::Queue(vec!["lent.flac".to_string()].into()));
    crate::ui_screen::apply_update(&app, &Update::OpenedSongs(true));
    crate::ui_test_support::settle();
    app.invoke_menu_request(0);
    crate::ui_test_support::settle();
    let offered = music_player::track_menu::track_menu_actions_for_lent_song();
    assert_eq!(
        crate::ui_screen::read_screen().menu_actions,
        offered,
        "the open menu holds the lent song's list"
    );
    assert_eq!(
        app.get_menu_items().iter().count(),
        offered.len(),
        "the rows are drawn from that list"
    );
    assert_eq!(
        crate::ui_menu::actions_offered_for(&song),
        offered,
        "a shortcut without a menu asks the same place"
    );
}

/// A song of a folder chosen in the dialog lies deeper under the document portal than a lent song,
/// so the menu and its keys offer the trash for it.
#[cfg(target_os = "linux")]
#[test]
fn a_chosen_folders_song_still_offers_the_trash() {
    let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") else {
        println!("no runtime folder here, so no chosen folder can be lent");
        return;
    };
    let song: PathBuf = PathBuf::from(runtime).join("doc/1a2b3c4d/Chosen Tunes/01 Morning.flac");
    let (app, _host) = crate::ui_test_support::fresh_window_at(850.0, 900.0);
    crate::ui_screen::apply_update(&app, &Update::Library(vec![song.clone()].into()));
    crate::ui_screen::apply_update(
        &app,
        &Update::Queue(vec!["01 Morning.flac".to_string()].into()),
    );
    crate::ui_test_support::settle();
    app.invoke_menu_request(0);
    crate::ui_test_support::settle();
    let trash_label: &str = music_player::system_trash_name::move_to_trash_label(
        music_player::system_trash_name::THIS_SYSTEM,
    );
    let labels: Vec<String> = app
        .get_menu_items()
        .iter()
        .map(|item| return item.label.to_string())
        .collect();
    assert!(
        labels.iter().any(|label| return label == trash_label),
        "a chosen folder's song offers the trash: {labels:?}"
    );
    assert!(
        crate::ui_menu::actions_offered_for(&song).contains(&TrackMenuAction::MoveToTrash),
        "the Delete chord asks the same list"
    );
}

#[test]
fn a_song_whose_folder_answer_is_no_has_no_trash_row() {
    let folder: PathBuf = PathBuf::from("/music/nowhere/a-folder");
    let song: PathBuf = folder.join("a.flac");
    let (app, _host) = crate::ui_test_support::fresh_window_at(850.0, 900.0);
    crate::ui_screen::apply_update(&app, &Update::Library(vec![song.clone()].into()));
    crate::ui_screen::apply_update(&app, &Update::Queue(vec!["a.flac".to_string()].into()));
    crate::ui_screen::apply_update(&app, &Update::OpenedSongs(true));
    crate::ui_test_support::settle();
    let trash_label: &str = music_player::system_trash_name::move_to_trash_label(
        music_player::system_trash_name::THIS_SYSTEM,
    );
    app.invoke_menu_request(0);
    crate::ui_test_support::settle();
    let labels_unknown: Vec<String> = app
        .get_menu_items()
        .iter()
        .map(|item| return item.label.to_string())
        .collect();
    assert!(
        labels_unknown
            .iter()
            .any(|label| return label == trash_label),
        "a folder not answered yet still offers the trash entry: {labels_unknown:?}"
    );
    crate::ui_screen::apply_update(
        &app,
        &Update::OpenedFolderWritable {
            folder: folder.clone(),
            writable: false,
        },
    );
    app.invoke_menu_request(0);
    crate::ui_test_support::settle();
    let labels_no: Vec<String> = app
        .get_menu_items()
        .iter()
        .map(|item| return item.label.to_string())
        .collect();
    assert!(
        !labels_no.iter().any(|label| return label == trash_label),
        "no trash entry is offered where the folder answer says no: {labels_no:?}"
    );
    assert_eq!(
        labels_no.len(),
        5,
        "the other five entries stay: {labels_no:?}"
    );
    crate::ui_screen::apply_update(
        &app,
        &Update::OpenedFolderWritable {
            folder,
            writable: true,
        },
    );
    app.invoke_menu_request(0);
    crate::ui_test_support::settle();
    let labels_yes: Vec<String> = app
        .get_menu_items()
        .iter()
        .map(|item| return item.label.to_string())
        .collect();
    assert!(
        labels_yes.iter().any(|label| return label == trash_label),
        "a writable folder offers the trash entry again: {labels_yes:?}"
    );
}
