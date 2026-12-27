//! Visits:
//! what is opened from outside (D171),
//! through the controller,
//! over real folders.

use crate::command::{
    Command,
    PlaybackMode,
    Update,
};
use crate::controller::Controller;
use crate::folder_question::hung_drive::HungDrive;
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
use crate::session::Session;
/// Holds a time to its limit in a release build and only prints it in the ordinary suite.
use crate::time_limits_for_tests::hold_to_the_limit;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::{
    Arc,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

const PROMPT: Duration = monochromatic_waiting_in_tests::A_HANG;
/// The place stored for the chosen folder.
const PLACE: f64 = 41.0;
/// A place inside the tone fixture,
/// chosen from the places `decode_seek_tests` proves decodable.
const POSITION: f64 = 0.05;
/// The bar a press's turn is held to at a million rows walked,
/// from `a_press_costs_the_same_however_many_rows_the_walk_has_shown` in `controller_press_during_the_walk_tests`.
const PRESS_BAR: Duration = Duration::from_millis(500);

struct Rig {
    tree: TempTree,
    controller: Controller,
    updates: Arc<Mutex<Vec<Update>>>,
}

fn controller_of(tree: &TempTree) -> (Controller, Arc<Mutex<Vec<Update>>>) {
    let updates: Arc<Mutex<Vec<Update>>> = Arc::default();
    let sink = Arc::clone(&updates);
    let mut controller = Controller::new(
        Box::new(move |update| return sink.lock().expect("sink").push(update)),
        None,
        CacheHandle::open_degraded(),
    );
    controller.music_folder_test_paths = Some((tree.path("app"), tree.path("home")));
    controller.folder_questions.answers_are_polled_in_a_test = true;
    return (controller, updates);
}

fn put_songs(
    folder: &Path,
    names: &[&str],
) {
    std::fs::create_dir_all(folder).expect("folder");
    for name in names {
        std::fs::copy("fixture/tone.flac", folder.join(name)).expect("copied");
    }
}

/// The stored session of a person who chose `music` and stopped in it.
fn chose(folder: PathBuf) -> Session {
    let stored = Session {
        source_root: Some(folder),
        selected_sealed: Some("00ff".to_string()),
        position_secs: PLACE,
        position_written_at_nanos: Some(5),
        ..Session::default()
    };
    stored.save().expect("the session is written");
    return stored;
}

impl Rig {
    fn new(tag: &str) -> Rig {
        crate::session::disposable_session_path();
        let tree = TempTree::new(tag);
        put_songs(&tree.path("music"), &["a.flac", "b.flac"]);
        put_songs(&tree.path("music/sub"), &["s.flac"]);
        put_songs(&tree.path("other"), &["o.flac", "p.flac"]);
        std::fs::create_dir_all(tree.path("home")).expect("home");
        let (controller, updates) = controller_of(&tree);
        return Rig {
            tree,
            controller,
            updates,
        };
    }

    fn turn_until(
        &mut self,
        what: &str,
        done: impl Fn(&Controller) -> bool,
    ) {
        turn_until(&mut self.controller, what, done);
    }

    fn name(
        &mut self,
        paths: &[&str],
        start_playing: bool,
        auto_play: bool,
    ) {
        let whole: Vec<PathBuf> = paths
            .iter()
            .map(|path| return self.tree.path(path))
            .collect();
        self.controller.handle_command(Command::OpenNamed {
            paths: whole,
            start_playing,
            auto_play,
            playback_mode: PlaybackMode::InOrder,
        });
    }

    /// Name paths and wait until `song` is current.
    fn visit(
        &mut self,
        song: &str,
        start_playing: bool,
        auto_play: bool,
    ) {
        self.name(&[song], start_playing, auto_play);
        let wanted = self.tree.path(song);
        // The paths are asked about on another thread, so also a song that is current already is waited for.
        self.turn_until("the named song was not selected", |controller| {
            return controller.folder_wait.is_none()
                && controller.queue.current_path() == Some(&wanted);
        });
    }

    fn choose(
        &mut self,
        folder: &str,
    ) {
        let root = self.tree.path(folder);
        let inside = root.clone();
        self.controller.handle_command(Command::OpenRoot {
            root,
            select: None,
            play: false,
        });
        // A list may be there already, of the folder shown until now.
        self.turn_until("the folder was not listed", |controller| {
            return controller
                .queue
                .shared_tracks()
                .first()
                .is_some_and(|track| return track.starts_with(&inside));
        });
    }

    fn lists_read(&self) -> usize {
        let seen = self.updates.lock().expect("sink");
        return seen
            .iter()
            .filter(|update| return matches!(update, Update::Queue(_)))
            .count();
    }

    /// Turn the engine loop once,
    /// including the look at the open folder's presence.
    fn turn(&mut self) {
        self.controller.poll_folder_presence();
        self.controller.poll_folder_wait();
        self.controller.poll_music_folder_events();
        self.controller.poll_restore_events();
    }

    /// Turn until `done` holds,
    /// the folder's presence among the answers polled.
    fn turn_until_with_the_folder_here(
        &mut self,
        what: &str,
        done: impl Fn(&Rig) -> bool,
    ) {
        let deadline = Instant::now() + PROMPT;
        while !done(self) {
            assert!(Instant::now() < deadline, "{what}");
            self.turn();
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Wait until the name answered and the song is current and loaded.
    fn wait_for_the_named_song(
        &mut self,
        song: &str,
    ) {
        let wanted = self.tree.path(song);
        self.turn_until("the named song was not loaded", |controller| {
            return controller.folder_wait.is_none()
                && controller.queue.current_path() == Some(&wanted)
                && controller.source.is_some();
        });
    }

    /// Wait until the whole list of the folder has arrived with `song` current.
    fn wait_for_the_list_with(
        &mut self,
        song: &str,
        tracks: usize,
    ) {
        let wanted = self.tree.path(song);
        let deadline = Instant::now() + PROMPT;
        while !(self.controller.folder_questions.is_idle()
            && self.controller.queue.len() == tracks
            && self.controller.queue.current_path() == Some(&wanted))
        {
            assert!(
                Instant::now() < deadline,
                "the open folder's list did not arrive: len {} current {:?} idle {} shown {:?} playing {} source {}",
                self.controller.queue.len(),
                self.controller.queue.current_path(),
                self.controller.folder_questions.is_idle(),
                self.controller.shown_row(),
                self.controller.audio.is_playing(),
                self.controller.source.is_some(),
            );
            self.turn();
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Whether `wanted` arrived as a chosen unplayable song.
    fn told_tap_unplayable(
        &self,
        wanted: &Path,
    ) -> bool {
        let seen = self.updates.lock().expect("sink");
        return seen
            .iter()
            .any(|update| return matches!(update, Update::TapUnplayable(path) if path.as_path() == wanted));
    }
}

fn turn_until(
    controller: &mut Controller,
    what: &str,
    done: impl Fn(&Controller) -> bool,
) {
    let deadline = Instant::now() + PROMPT;
    while !done(controller) {
        assert!(Instant::now() < deadline, "{what}");
        controller.poll_folder_wait();
        controller.poll_music_folder_events();
        controller.poll_restore_events();
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn quit(mut controller: Controller) {
    controller.save_session();
    controller.close();
    assert!(Session::finish_saves(PROMPT), "the saving thread is done");
}

fn assert_the_place_is_kept(stored: &Session) {
    let kept = Session::load();
    assert_eq!(kept.source_root, stored.source_root);
    assert_eq!(kept.selected_sealed, stored.selected_sealed);
    assert_eq!(kept.position_secs, stored.position_secs);
    assert_eq!(
        kept.position_written_at_nanos,
        stored.position_written_at_nanos
    );
    assert_eq!(kept.last_place, stored.last_place);
}

#[test]
fn a_visit_leaves_the_chosen_folder_and_its_place_and_saves_the_settings() {
    let mut rig = Rig::new("visit-keeps");
    let stored = chose(rig.tree.path("music"));
    rig.visit("other/p.flac", false, true);
    assert!(
        rig.controller.audio.is_playing(),
        "Auto-play on select plays it"
    );
    rig.controller
        .handle_command(Command::SetPlaybackMode(PlaybackMode::Repeat));
    // A place kept while playing, as at each change of track and each loss of the window's front.
    rig.controller.handle_command(Command::WindowLostFront);
    // The place as the player writes it when the music folder cannot take it or has taken it.
    let state = rig
        .controller
        .listening_state_at(3.0)
        .expect("a track is current");
    rig.controller.store_listening_state_in_session(&state);
    assert_the_place_is_kept(&stored);
    quit(rig.controller);
    assert_the_place_is_kept(&stored);
    assert_eq!(Session::load().playback_mode, PlaybackMode::Repeat);
    assert!(
        !Session::load().visited_since_the_place,
        "the folders share no record"
    );
}

#[test]
fn auto_play_off_selects_the_song_and_start_playing_plays_it_anyway() {
    let mut rig = Rig::new("visit-select-only");
    chose(rig.tree.path("music"));
    rig.visit("other/p.flac", false, false);
    assert!(!rig.controller.audio.is_playing());
    let (controller, updates) = controller_of(&rig.tree);
    (rig.controller, rig.updates) = (controller, updates);
    rig.visit("other/o.flac", true, false);
    assert!(rig.controller.audio.is_playing());
}

#[test]
fn a_song_handed_over_by_a_later_start_takes_the_saved_settings_the_engine_reads() {
    let mut rig = Rig::new("handed-over-settings");
    let quiet = Session {
        auto_play_on_select: false,
        playback_mode: PlaybackMode::Repeat,
        ..Session::default()
    };
    quiet.save().expect("the session is written");
    let first = rig.tree.path("other/p.flac");
    rig.controller
        .handle_command(Command::OpenNamedWithSavedSettings {
            paths: vec![first.clone()],
            start_playing: false,
        });
    rig.turn_until("the handed-over song was not selected", |controller| {
        return controller.folder_wait.is_none() && controller.queue.current_path() == Some(&first);
    });
    assert!(
        !rig.controller.audio.is_playing(),
        "Auto-play off is read from the session by the engine"
    );
    assert_eq!(rig.controller.queue.playback_mode(), PlaybackMode::Repeat);
    let loud = Session {
        auto_play_on_select: true,
        playback_mode: PlaybackMode::ShuffleAll,
        ..Session::default()
    };
    loud.save().expect("the session is written");
    let second = rig.tree.path("other/o.flac");
    rig.controller
        .handle_command(Command::OpenNamedWithSavedSettings {
            paths: vec![second.clone()],
            start_playing: false,
        });
    rig.turn_until(
        "the second handed-over song was not selected",
        |controller| {
            return controller.folder_wait.is_none()
                && controller.queue.current_path() == Some(&second);
        },
    );
    assert!(rig.controller.audio.is_playing(), "Auto-play on plays it");
    assert_eq!(
        rig.controller.queue.playback_mode(),
        PlaybackMode::ShuffleAll
    );
}

#[test]
fn a_later_start_with_start_playing_plays_even_when_auto_play_is_off() {
    let mut rig = Rig::new("handed-over-start-playing");
    let quiet = Session {
        auto_play_on_select: false,
        ..Session::default()
    };
    quiet.save().expect("the session is written");
    let song = rig.tree.path("other/p.flac");
    rig.controller
        .handle_command(Command::OpenNamedWithSavedSettings {
            paths: vec![song.clone()],
            start_playing: true,
        });
    rig.turn_until("the handed-over song was not selected", |controller| {
        return controller.folder_wait.is_none() && controller.queue.current_path() == Some(&song);
    });
    assert!(
        rig.controller.audio.is_playing(),
        "--start-playing plays even with Auto-play off"
    );
}

#[test]
fn a_play_command_starts_a_paused_deck_and_leaves_a_playing_one_alone() {
    let mut rig = Rig::new("activation-play");
    rig.visit("other/p.flac", false, false);
    rig.wait_for_the_named_song("other/p.flac");
    assert!(!rig.controller.audio.is_playing(), "the deck starts paused");
    rig.controller.handle_command(Command::Play);
    assert!(
        rig.controller.audio.is_playing(),
        "Play starts the paused deck"
    );
    let before: usize = rig.updates.lock().expect("sink").len();
    rig.controller.handle_command(Command::Play);
    assert!(rig.controller.audio.is_playing(), "the deck keeps playing");
    assert_eq!(
        rig.updates.lock().expect("sink").len(),
        before,
        "Play while playing does nothing"
    );
}

#[test]
fn a_folder_named_alone_selects_nothing_and_does_not_play_by_auto_play() {
    let mut rig = Rig::new("visit-folder");
    chose(rig.tree.path("music"));
    rig.name(&["other"], false, true);
    rig.turn_until("the folder was not listed", |controller| {
        return !controller.queue.is_empty();
    });
    assert_eq!(rig.controller.queue.current_path(), None);
    assert!(!rig.controller.audio.is_playing());
}

#[test]
fn a_folder_chosen_during_a_visit_is_the_chosen_one_from_then_on() {
    let mut rig = Rig::new("visit-then-choose");
    chose(rig.tree.path("music"));
    rig.visit("other/p.flac", false, true);
    let root = rig.tree.path("music/sub");
    let song = root.join("s.flac");
    rig.controller.handle_command(Command::OpenRoot {
        root,
        select: Some(song.clone()),
        play: true,
    });
    rig.turn_until("the chosen folder's song was not selected", |controller| {
        return controller.queue.current_path() == Some(&song);
    });
    // Its place is saved again from here on.
    quit(rig.controller);
    let saved = Session::load();
    assert_eq!(saved.source_root, Some(rig.tree.path("music/sub")));
    let place = saved
        .last_place
        .expect("the chosen folder's place is saved");
    assert_eq!(place.track, crate::session::hash_of_a_track(b"s.flac"));
}

#[test]
fn a_song_of_the_open_folder_is_selected_without_reading_it_again() {
    let mut rig = Rig::new("visit-open-folder");
    chose(rig.tree.path("music"));
    rig.choose("music");
    rig.visit("music/a.flac", false, true);
    assert!(rig.controller.audio.is_playing());
    let read = rig.lists_read();
    let generation = rig.controller.restore_generation;
    // Current already: it goes on, and Auto-play on select neither pauses nor restarts it.
    rig.visit("music/a.flac", false, false);
    assert!(rig.controller.audio.is_playing());
    // Another song: selected, and with Auto-play on select off not started.
    rig.visit("music/b.flac", false, false);
    assert!(!rig.controller.audio.is_playing());
    // Current and paused: only `--start-playing` starts it.
    rig.visit("music/b.flac", false, true);
    assert!(!rig.controller.audio.is_playing());
    rig.visit("music/b.flac", true, false);
    assert!(rig.controller.audio.is_playing());
    rig.visit("music/a.flac", false, true);
    assert!(rig.controller.audio.is_playing());
    assert_eq!(rig.lists_read(), read, "no list came again");
    assert_eq!(
        rig.controller.restore_generation, generation,
        "no folder was opened again"
    );
    // The chosen folder is no visit: its place is saved as ever.
    assert!(
        !rig.controller
            .music_folder_start
            .away_from_the_chosen_folder
    );
}

#[test]
fn a_folder_alone_and_a_song_not_in_the_list_change_nothing_in_the_open_folder() {
    let mut rig = Rig::new("visit-open-nothing");
    chose(rig.tree.path("music"));
    rig.choose("music");
    rig.visit("music/a.flac", false, false);
    rig.controller
        .visit_the_folder(rig.tree.path("music"), None, false, true);
    assert!(!rig.controller.audio.is_playing());
    rig.controller.visit_the_folder(
        rig.tree.path("music"),
        Some(rig.tree.path("music/none.flac")),
        false,
        true,
    );
    assert_eq!(
        rig.controller.queue.current_path(),
        Some(&rig.tree.path("music/a.flac"))
    );
    rig.controller
        .visit_the_folder(rig.tree.path("music"), None, true, false);
    assert!(
        rig.controller.audio.is_playing(),
        "--start-playing starts what is selected"
    );
}

#[test]
fn a_song_named_while_the_list_is_on_its_way_is_selected_when_it_comes() {
    let mut rig = Rig::new("visit-pending");
    chose(rig.tree.path("music"));
    let root = rig.tree.path("other");
    rig.controller
        .visit_the_folder(root.clone(), Some(root.join("o.flac")), false, false);
    rig.controller
        .visit_the_folder(root.clone(), Some(root.join("p.flac")), false, true);
    let wanted = root.join("p.flac");
    rig.turn_until("the later song was not selected", |controller| {
        return controller.queue.current_path() == Some(&wanted);
    });
    assert!(rig.controller.audio.is_playing());
}

#[test]
fn a_saved_folder_and_a_song_from_finder_are_one_folder_without_a_visit() {
    let mut rig = Rig::new("saved-folder-spelling");
    let parent = rig.tree.path("chosen");
    let created_folder = parent.join("M\u{fc}sik");
    put_songs(&created_folder, &["Lied f\u{fc}r Tokyo.flac"]);
    let mut folders: Vec<PathBuf> = std::fs::read_dir(&parent)
        .expect("the chosen parent lists")
        .map(|entry| return entry.expect("the entry reads").path())
        .collect();
    assert_eq!(folders.len(), 1, "one folder is there: {folders:?}");
    let stored_folder: PathBuf = folders.remove(0);
    let mut songs: Vec<PathBuf> = std::fs::read_dir(&stored_folder)
        .expect("the folder lists")
        .map(|entry| return entry.expect("the entry reads").path())
        .collect();
    assert_eq!(songs.len(), 1, "one song is there: {songs:?}");
    let stored_song: PathBuf = songs.remove(0);
    let asked_folder: PathBuf = parent.join("Mu\u{308}sik");
    let asked_song: PathBuf = asked_folder.join("Lied fu\u{308}r Tokyo.flac");
    if std::fs::symlink_metadata(&asked_song).is_err() {
        eprintln!("the volume does not find another normalization; skipped");
        return;
    }
    Session {
        auto_play_on_select: false,
        ..Session::default()
    }
    .save()
    .expect("the session is written");
    rig.controller.handle_command(Command::RestoreWhenThere {
        root: asked_folder.clone(),
        position: 0.0,
        playback_mode: PlaybackMode::InOrder,
    });
    rig.turn_until(
        "the saved folder did not open as the disk stores it",
        |controller| {
            return controller.source_root.as_deref() == Some(stored_folder.as_path())
                && controller.queue.len() == 1;
        },
    );
    let lists_before: usize = rig.lists_read();
    rig.controller.handle_command(Command::OpenNamed {
        paths: vec![asked_song],
        start_playing: false,
        auto_play: true,
        playback_mode: PlaybackMode::InOrder,
    });
    let wanted: PathBuf = stored_song;
    rig.turn_until(
        "the song from Finder was not selected in the saved folder",
        |controller| {
            return controller.folder_wait.is_none()
                && controller.queue.current_path() == Some(&wanted)
                && controller.audio.is_playing();
        },
    );
    assert_eq!(
        rig.lists_read(),
        lists_before,
        "the folder was not listed again"
    );
    assert_eq!(
        rig.controller.source_root.as_deref(),
        Some(stored_folder.as_path())
    );
    assert!(
        !rig.controller
            .music_folder_start
            .away_from_the_chosen_folder,
        "the song is not a visit to another folder"
    );
}

#[test]
fn several_songs_open_their_common_folder_with_the_first_selected() {
    let mut rig = Rig::new("visit-several");
    chose(rig.tree.path("other"));
    rig.name(&["music/sub/s.flac", "music/b.flac"], false, true);
    let first = rig.tree.path("music/sub/s.flac");
    rig.turn_until("the first song was not selected", |controller| {
        return controller.queue.current_path() == Some(&first);
    });
    rig.turn_until("the folder's list did not arrive", |controller| {
        return controller.queue.len() == 3;
    });
    assert_eq!(rig.controller.source_root, Some(rig.tree.path("music")));
    assert_eq!(rig.controller.queue.len(), 3);
}

#[test]
fn the_next_start_shows_the_chosen_place_although_a_visit_wrote_the_shared_record() {
    let mut rig = Rig::new("visit-shared-record");
    let music = rig.tree.path("music");
    chose(music.clone());
    rig.choose("music");
    // The hidden folder stands at the music root, so the folder below it writes into the same record.
    rig.turn_until("the record folder was not made", |controller| {
        return controller.source_root.as_ref().is_some_and(|root| {
            return root
                .join(crate::music_folder_cache::CACHE_FOLDER_NAME)
                .is_dir();
        });
    });
    rig.visit("music/b.flac", false, true);
    let chosen_song = rig.tree.path("music/b.flac");
    quit(rig.controller);
    let stored = Session::load();
    std::thread::sleep(Duration::from_millis(5));
    let (mut visitor, _visitor_updates) = controller_of(&rig.tree);
    visitor.handle_command(Command::OpenNamed {
        paths: vec![rig.tree.path("music/sub/s.flac")],
        start_playing: false,
        auto_play: true,
        playback_mode: PlaybackMode::InOrder,
    });
    let visited = rig.tree.path("music/sub/s.flac");
    turn_until(&mut visitor, "the visit was not opened", |controller| {
        return controller.queue.current_path() == Some(&visited);
    });
    quit(visitor);
    assert!(Session::load().visited_since_the_place);
    assert_eq!(Session::load().last_place, stored.last_place);
    assert!(
        crate::drive_of_the_folder::remembered_for(&rig.tree.path("app"), &music).is_some(),
        "the drive remembered is still the chosen folder's"
    );
    // Songs from two drives opened at once are a visit too, and keep the chosen folder and place.
    let (mut songs, _songs_updates) = controller_of(&rig.tree);
    songs.named_paths_how = Some(crate::named_paths::HowToLook {
        mount_points: vec![rig.tree.path("music"), rig.tree.path("other")],
        ask: Arc::new(crate::named_paths::kind_of) as crate::named_paths::Ask,
        wait: monochromatic_waiting_in_tests::A_HANG,
    });
    songs.handle_command(Command::OpenNamed {
        paths: vec![rig.tree.path("other/p.flac"), rig.tree.path("music/b.flac")],
        start_playing: false,
        auto_play: true,
        playback_mode: PlaybackMode::InOrder,
    });
    let first_of_list = rig.tree.path("other/p.flac");
    turn_until(
        &mut songs,
        "the opened songs were not listed",
        |controller| {
            return controller.queue.len() == 2
                && controller.queue.current_path() == Some(&first_of_list);
        },
    );
    quit(songs);
    assert_eq!(Session::load().source_root, Some(music.clone()));
    assert!(Session::load().visited_since_the_place);
    assert_eq!(Session::load().last_place, stored.last_place);
    let (mut again, _updates) = controller_of(&rig.tree);
    let next = Session::load();
    again.handle_command(Command::Restore {
        root: music.clone(),
        selected: None,
        position: next.position_secs,
        playback_mode: next.playback_mode,
    });
    turn_until(&mut again, "no track came back", |controller| {
        return controller.queue.current_path().is_some();
    });
    assert_eq!(again.queue.current_path(), Some(&chosen_song));
    quit(again);
    assert!(
        !Session::load().visited_since_the_place,
        "a place saved since ends it"
    );
}

#[test]
fn a_named_song_plays_while_the_walk_is_held() {
    let mut rig = Rig::new("visit-at-once");
    let gate = HungDrive::hang(&rig.tree.path("music"));
    rig.name(&["music/b.flac"], false, true);
    rig.wait_for_the_named_song("music/b.flac");
    assert!(
        rig.controller.audio.is_playing(),
        "Auto-play on select plays it before the walk ends"
    );
    assert_eq!(rig.controller.source_root, Some(rig.tree.path("music")));
    assert_eq!(
        rig.controller.queue.len(),
        1,
        "the walk has not listed the folder"
    );
    drop(gate);
    rig.wait_for_the_list_with("music/b.flac", 3);
    assert_eq!(rig.controller.shown_row(), Some(1), "the row is marked");
    quit(rig.controller);
}

#[test]
fn the_sound_and_the_position_go_on_when_the_list_arrives() {
    let mut rig = Rig::new("visit-list-arrives");
    let gate = HungDrive::hang(&rig.tree.path("music"));
    rig.name(&["music/b.flac"], false, true);
    rig.wait_for_the_named_song("music/b.flac");
    let loaded: u64 = rig.controller.peak_generation;
    rig.controller.seek(POSITION);
    let place: f64 = rig.controller.audible_secs();
    assert!(
        (place - POSITION).abs() < 1e-6,
        "the position was sought: {place}"
    );
    drop(gate);
    rig.wait_for_the_list_with("music/b.flac", 3);
    assert!(rig.controller.audio.is_playing(), "the sound did not stop");
    assert!(rig.controller.source.is_some(), "the song is still loaded");
    assert_eq!(
        rig.controller.peak_generation, loaded,
        "nothing was loaded a second time"
    );
    assert!(
        (rig.controller.audible_secs() - place).abs() < 1e-6,
        "the position did not jump"
    );
    assert_eq!(
        rig.controller.shown_row(),
        Some(1),
        "the song is still the marked row"
    );
    quit(rig.controller);
}

#[test]
fn auto_play_off_selects_the_named_song_and_keeps_it_silent_while_the_walk_is_held() {
    let mut rig = Rig::new("visit-silent-at-once");
    let gate = HungDrive::hang(&rig.tree.path("music"));
    rig.name(&["music/b.flac"], false, false);
    rig.wait_for_the_named_song("music/b.flac");
    assert!(
        !rig.controller.audio.is_playing(),
        "Auto-play on select is off"
    );
    drop(gate);
    rig.wait_for_the_list_with("music/b.flac", 3);
    assert!(
        !rig.controller.audio.is_playing(),
        "the list does not start it"
    );
    assert!(
        rig.controller.source.is_some(),
        "it stays selected and loaded"
    );
    assert_eq!(rig.controller.shown_row(), Some(1));
    quit(rig.controller);
}

#[test]
fn next_waits_for_the_list_and_goes_to_the_next_song() {
    let mut rig = Rig::new("visit-next-early");
    // Two songs on one page, as the walk lists them: Next stays on the song's page.
    put_songs(&rig.tree.path("music/album"), &["a1.flac", "a2.flac"]);
    let gate = HungDrive::hang(&rig.tree.path("music/album"));
    rig.name(&["music/album/a1.flac"], false, true);
    rig.wait_for_the_named_song("music/album/a1.flac");
    let wanted: PathBuf = rig.tree.path("music/album/a1.flac");
    assert_eq!(
        rig.controller.held_moves_of_a_press(),
        0,
        "nothing waits yet"
    );
    rig.controller.handle_command(Command::Next);
    assert!(
        rig.controller.a_press_waits_for_its_list(),
        "the song still waits for the list"
    );
    assert_eq!(
        rig.controller.held_moves_of_a_press(),
        1,
        "Next waits for the list"
    );
    assert_eq!(
        rig.controller.queue.current_path(),
        Some(&wanted),
        "Next waits for the list"
    );
    assert!(
        rig.controller.audio.is_playing(),
        "the song goes on while it waits"
    );
    drop(gate);
    rig.wait_for_the_list_with("music/album/a2.flac", 2);
    assert!(
        rig.controller.audio.is_playing(),
        "Next answered once the list was there"
    );
    assert_eq!(rig.controller.shown_row(), Some(1));
    quit(rig.controller);
}

#[test]
fn a_named_song_that_cannot_be_decoded_is_answered_as_a_pressed_row_is() {
    let mut rig = Rig::new("visit-broken-song");
    std::fs::write(rig.tree.path("music/b.flac"), b"no sound in here").expect("the song is spoilt");
    let gate = HungDrive::hang(&rig.tree.path("music"));
    let wanted: PathBuf = rig.tree.path("music/b.flac");
    rig.name(&["music/b.flac"], false, true);
    rig.turn_until("the broken song did not keep its row", |controller| {
        return controller.folder_wait.is_none()
            && controller.queue.current_path() == Some(&wanted);
    });
    assert!(rig.controller.source.is_none());
    assert!(!rig.controller.audio.is_playing());
    rig.turn_until_with_the_folder_here("the broken song was not answered", |seen| {
        return seen.told_tap_unplayable(&wanted);
    });
    drop(gate);
    rig.wait_for_the_list_with("music/b.flac", 3);
    assert!(
        rig.controller.source.is_none(),
        "nothing else is loaded in its place"
    );
    assert!(!rig.controller.audio.is_playing());
    quit(rig.controller);
}

#[test]
fn a_named_song_is_loaded_within_the_press_bar_while_the_walk_is_held() {
    let mut rig = Rig::new("visit-load-time");
    let gate = HungDrive::hang(&rig.tree.path("music"));
    let wanted: PathBuf = rig.tree.path("music/a.flac");
    let started = Instant::now();
    rig.name(&["music/a.flac"], false, true);
    let deadline = Instant::now() + PROMPT;
    while !(rig.controller.folder_wait.is_none()
        && rig.controller.queue.current_path() == Some(&wanted)
        && rig.controller.source.is_some())
    {
        assert!(Instant::now() < deadline, "the named song was not loaded");
        rig.turn();
        std::thread::sleep(Duration::from_millis(1));
    }
    let took: Duration = started.elapsed();
    println!("NAMED SONG loaded in {:?}", took);
    hold_to_the_limit(took, PRESS_BAR, "loading a named song beside a held walk");
    drop(gate);
    rig.wait_for_the_list_with("music/a.flac", 3);
    quit(rig.controller);
}

#[test]
fn a_visited_drive_back_under_another_path_keeps_its_own_track() {
    let mut rig = Rig::new("visit-follow");
    let stored = chose(rig.tree.path("music"));
    rig.visit("other/p.flac", false, false);
    let moved = rig.tree.path("moved");
    std::fs::rename(rig.tree.path("other"), &moved).expect("renamed");
    rig.controller.rejoin_or_follow(moved.clone());
    let wanted = moved.join("p.flac");
    rig.turn_until("the visit's track did not come back", |controller| {
        return controller.queue.current_path() == Some(&wanted);
    });
    quit(rig.controller);
    assert_the_place_is_kept(&stored);
}
