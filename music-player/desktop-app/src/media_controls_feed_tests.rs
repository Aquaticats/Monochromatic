//! Window tests of the media controls feed (D160):
//! what is published is what the deck shows,
//! and each request does what the matching button does.
//! A list stands in for the controls,
//! so no test reaches a session bus.
//! Declared from `src/media_controls_feed.rs`.

use std::cell::{
    Cell,
    RefCell,
};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use monochromatic_media_controls::{
    NowPlaying,
    Request,
};
use music_player::command::{
    PlaybackMode,
    Update,
};
#[cfg(not(target_os = "linux"))]
use slint::ComponentHandle;

use super::{
    Publisher,
    answer,
    install,
    show,
    stop,
};
use crate::AppWindow;
use crate::ui_host::Host;
use crate::ui_screen::{
    apply_update,
    project,
    read_state,
};
use crate::ui_test_support::{
    RecordingHost,
    fresh_window_at,
};

/// Everything a window's feed was told,
/// oldest first.
type Told = Rc<RefCell<Vec<Option<NowPlaying>>>>;

struct ListOfPublications(Told);

impl Publisher for ListOfPublications {
    fn publish(
        &self,
        now_playing: Option<NowPlaying>,
    ) -> bool {
        self.0.borrow_mut().push(now_playing);
        return true;
    }
}

const TRACK: &str = "Album/Song.flac";
const LENGTH_SECONDS: f64 = 200.0;
const PLACE_SECONDS: f64 = 42.0;

/// A window whose buttons send to a recording host and whose feed writes to a list.
fn fed_window() -> (AppWindow, Rc<RecordingHost>, Told) {
    let (app, host) = fresh_window_at(1200.0, 800.0);
    let told: Told = Rc::default();
    let as_host: Rc<dyn Host> = Rc::clone(&host) as Rc<dyn Host>;
    install(
        &app,
        as_host,
        Box::new(ListOfPublications(Rc::clone(&told))),
    );
    return (app, host, told);
}

/// The engine says these tracks are listed and this one is on.
fn choose(
    app: &AppWindow,
    names: &[&str],
    index: usize,
) {
    let paths: Vec<PathBuf> = names
        .iter()
        .map(|name| return PathBuf::from("/music").join(name))
        .collect();
    let listed: Vec<String> = names.iter().map(|name| return (*name).to_owned()).collect();
    apply_update(app, &Update::Library(paths.into()));
    apply_update(app, &Update::Queue(listed.into()));
    apply_update(
        app,
        &Update::NowPlaying {
            index: Some(index),
            name: names[index].to_owned(),
            duration: LENGTH_SECONDS,
        },
    );
}

fn last(told: &Told) -> NowPlaying {
    return told
        .borrow()
        .last()
        .cloned()
        .flatten()
        .expect("a track should be published last");
}

/// A list that takes publications only once the test lets it.
struct TakesWhenOpen {
    open: Rc<Cell<bool>>,
    taken: Told,
}

impl Publisher for TakesWhenOpen {
    fn publish(
        &self,
        now_playing: Option<NowPlaying>,
    ) -> bool {
        if self.open.get() {
            self.taken.borrow_mut().push(now_playing);
        }
        return self.open.get();
    }
}

#[test]
fn a_publication_that_was_not_taken_is_offered_again_unchanged() {
    let (app, host) = fresh_window_at(1200.0, 800.0);
    let open: Rc<Cell<bool>> = Rc::default();
    let taken: Told = Rc::default();
    let publisher = TakesWhenOpen {
        open: Rc::clone(&open),
        taken: Rc::clone(&taken),
    };
    install(&app, host as Rc<dyn Host>, Box::new(publisher));
    choose(&app, &[TRACK], 0);
    open.set(true);
    // The deck has not changed since the publication that was refused.
    show(&app);
    show(&app);
    assert_eq!(taken.borrow().len(), 1, "taken once, then not repeated");
    assert_eq!(last(&taken).title, app.get_deck_title().as_str());
}

#[test]
fn nothing_chosen_publishes_nothing() {
    let (app, _host, told) = fed_window();
    project(&app);
    assert_eq!(
        *told.borrow(),
        Vec::new(),
        "a player with nothing chosen is not in the system's controls"
    );
}

#[test]
fn a_chosen_track_is_published_as_the_deck_shows_it() {
    let (app, _host, told) = fed_window();
    choose(&app, &[TRACK], 0);
    let shown = last(&told);
    assert_eq!(shown.title, app.get_deck_title().as_str());
    assert_eq!(shown.artist_line, app.get_deck_folder().as_str());
    assert_eq!(shown.artist_line, "Album");
    assert_eq!(
        shown.duration,
        Some(Duration::from_secs_f64(LENGTH_SECONDS))
    );
    assert_eq!(shown.position, Duration::ZERO);
    assert!(!shown.playing);
}

#[test]
fn a_track_directly_in_the_opened_folder_is_published_with_that_folders_name() {
    let (app, _host, told) = fed_window();
    apply_update(&app, &Update::SourceRoot(Some("Music".to_owned())));
    choose(&app, &["Loose.flac"], 0);
    assert_eq!(last(&told).artist_line, "Music");
    assert_eq!(
        app.get_deck_folder().as_str(),
        "L",
        "the deck keeps the letter of the page"
    );
}

#[test]
fn a_track_in_a_folder_keeps_its_folder_when_the_opened_folder_has_a_name() {
    let (app, _host, told) = fed_window();
    apply_update(&app, &Update::SourceRoot(Some("Music".to_owned())));
    choose(&app, &[TRACK], 0);
    assert_eq!(last(&told).artist_line, "Album");
}

#[test]
fn a_track_of_unknown_length_is_published_without_one() {
    let (app, _host, told) = fed_window();
    apply_update(
        &app,
        &Update::NowPlaying {
            index: None,
            name: TRACK.to_owned(),
            duration: 0.0,
        },
    );
    assert_eq!(last(&told).duration, None);
}

#[test]
fn a_restored_session_is_published_paused_at_its_place() {
    let (app, _host, told) = fed_window();
    choose(&app, &[TRACK], 0);
    apply_update(&app, &Update::Position(PLACE_SECONDS));
    apply_update(&app, &Update::Playing(false));
    let shown = last(&told);
    assert_eq!(shown.position, Duration::from_secs_f64(PLACE_SECONDS));
    assert!(!shown.playing);
}

#[test]
fn the_end_of_the_queue_leaves_the_track_published_paused() {
    let (app, _host, told) = fed_window();
    choose(&app, &[TRACK], 0);
    apply_update(&app, &Update::Playing(true));
    assert!(last(&told).playing);
    apply_update(&app, &Update::Playing(false));
    assert!(!last(&told).playing);
    assert_eq!(last(&told).title, app.get_deck_title().as_str());
}

#[test]
fn another_track_is_published_from_its_start_under_a_new_number() {
    let (app, _host, told) = fed_window();
    let names = [TRACK, "Album/Other.flac"];
    choose(&app, &names, 0);
    apply_update(&app, &Update::Position(PLACE_SECONDS));
    let first = last(&told);
    apply_update(
        &app,
        &Update::NowPlaying {
            index: Some(1),
            name: names[1].to_owned(),
            duration: LENGTH_SECONDS,
        },
    );
    let second = last(&told);
    assert_eq!(second.track_number, first.track_number + 1);
    let of_the_second: Vec<Duration> = told
        .borrow()
        .iter()
        .flatten()
        .filter(|published| return published.title == second.title)
        .map(|published| return published.position)
        .collect();
    assert_eq!(
        of_the_second,
        vec![Duration::ZERO],
        "no publication carries the old track's position"
    );
}

#[test]
fn a_list_that_loses_the_track_takes_the_player_out_of_the_controls() {
    let (app, _host, told) = fed_window();
    choose(&app, &[TRACK], 0);
    apply_update(
        &app,
        &Update::Reconciled {
            names: Vec::<String>::new().into(),
            index: None,
            name: String::new(),
            duration: 0.0,
        },
    );
    assert_eq!(told.borrow().last(), Some(&None));
}

#[test]
fn a_paused_player_publishes_nothing_more() {
    let (app, _host, told) = fed_window();
    choose(&app, &[TRACK], 0);
    apply_update(&app, &Update::Playing(false));
    let before = told.borrow().len();
    for _ in 0..3 {
        project(&app);
        show(&app);
        apply_update(&app, &Update::PlaybackMode(PlaybackMode::Repeat));
        apply_update(&app, &Update::Playing(false));
    }
    assert_eq!(told.borrow().len(), before);
}

#[test]
fn a_playing_player_publishes_each_position_it_is_told() {
    let (app, _host, told) = fed_window();
    choose(&app, &[TRACK], 0);
    apply_update(&app, &Update::Playing(true));
    let before = told.borrow().len();
    let positions = [1.0, 2.0, 3.0];
    for position in positions {
        apply_update(&app, &Update::Position(position));
    }
    assert_eq!(told.borrow().len(), before + positions.len());
}

#[test]
fn a_track_that_cannot_be_opened_changes_nothing_the_deck_keeps() {
    let (app, _host, told) = fed_window();
    let names = [TRACK, "Album/Broken.flac"];
    choose(&app, &names, 0);
    let before = told.borrow().len();
    apply_update(
        &app,
        &Update::TapUnplayable(PathBuf::from("/music").join(names[1])),
    );
    assert_eq!(told.borrow().len(), before);
    assert_eq!(last(&told).title, app.get_deck_title().as_str());
}

#[test]
fn each_request_does_what_its_button_does() {
    let (app, host, _told) = fed_window();
    choose(&app, &[TRACK], 0);
    let cases: [(Request, &[&str]); 7] = [
        (Request::PlayPause, &["toggle"]),
        (Request::Play, &["play"]),
        (Request::Pause, &["pause"]),
        (Request::Stop, &["pause"]),
        (Request::Next, &["next"]),
        (Request::Previous, &["prev"]),
        (Request::SeekTo(Duration::from_secs(5)), &["seek 5"]),
    ];
    for (request, sent) in cases {
        host.clear();
        answer(request);
        assert_eq!(host.sent_texts(), sent, "{request:?}");
    }
    assert!(
        read_state(|state| return state.startup_reveal_done),
        "a press counts as the person acting"
    );
}

#[test]
fn play_with_nothing_chosen_starts_in_the_shown_page() {
    let (app, host, _told) = fed_window();
    let names = [TRACK.to_owned()];
    apply_update(
        &app,
        &Update::Library(vec![PathBuf::from("/music").join(TRACK)].into()),
    );
    apply_update(&app, &Update::Queue(names.to_vec().into()));
    host.clear();
    answer(Request::Play);
    assert_eq!(host.sent_texts(), ["page folder:Album", "play"]);
}

#[test]
fn a_quit_request_takes_the_path_of_the_quit_key() {
    let (_app, host, _told) = fed_window();
    answer(Request::Quit);
    assert_eq!(host.quits.get(), 1);
}

// Wayland lets no program take its own window out of the minimized state,
// so on Linux the player asks for attention in its place (`ui_window_focus.rs`).
#[cfg(not(target_os = "linux"))]
#[test]
fn a_raise_request_restores_a_minimized_window() {
    let (app, _host, _told) = fed_window();
    app.window().set_minimized(true);
    answer(Request::Raise);
    assert!(!app.window().is_minimized());
}

#[test]
fn a_closed_feed_answers_no_press_and_publishes_nothing() {
    let (app, host, told) = fed_window();
    choose(&app, &[TRACK], 0);
    let before = told.borrow().len();
    stop();
    host.clear();
    answer(Request::Next);
    apply_update(&app, &Update::Position(PLACE_SECONDS));
    assert_eq!(host.sent_texts(), Vec::<String>::new());
    assert_eq!(told.borrow().len(), before);
}
