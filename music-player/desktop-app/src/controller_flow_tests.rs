// What:     Controller tests for `controller_flow.rs`: Play with nothing selected, the stop at the end of a folder, and
//           the report of files that could not be played. Each test builds a silent controller (no audio device, a
//           degraded cache that touches no disk) over a disposable library under the system temp directory.
// Why:      EM2, PB4 and PB1 of the second polish review; each decision must hold in the controller, not only in the queue.

use super::*;
use crate::command::{
    Command,
    PlaybackMode,
    Update,
};
use crate::peakcache::CacheHandle;
use std::sync::{
    Arc,
    Mutex,
};

/// What:
/// `Library` is a disposable folder of fixture tracks and the updates a controller over it has emitted.
/// Why:
/// every test needs both,
/// and the folder is removed when the value drops.
struct Library {
    root: PathBuf,
    seen: Arc<Mutex<Vec<String>>>,
}

/// Methods of `Library`.
impl Library {
    /// What:
    /// `new` makes a folder holding the given relative files,
    /// copying `fixture/tone.flac` for each name that ends
    /// in `.flac` and writing bytes that cannot be decoded for each name that ends in `.wav`.
    /// Why:
    /// tests choose which files play and which cannot be opened.
    fn new(
        tag: &str,
        files: &[&str],
    ) -> Library {
        let nanos: u128 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| return elapsed.as_nanos());
        let root = crate::test_scratch::scratch_root().join(format!(
            "music-player-flow-{}-{nanos}-{tag}",
            std::process::id()
        ));
        for file in files {
            let path = root.join(file);
            std::fs::create_dir_all(path.parent().expect("a file has a folder"))
                .expect("the folder is created");
            if file.ends_with(".flac") {
                std::fs::copy("fixture/tone.flac", &path).expect("the fixture is copied");
            } else {
                std::fs::write(&path, b"not audio").expect("the broken file is written");
            }
        }
        return Library {
            root,
            seen: Arc::new(Mutex::new(Vec::new())),
        };
    }

    /// What:
    /// `controller` builds a silent controller that records a short text for every update it emits.
    /// Why:
    /// the tests read the updates the window would receive.
    fn controller(&self) -> Controller {
        let sink = Arc::clone(&self.seen);
        return Controller::new(
            Box::new(move |update| {
                let text = match &update {
                    Update::Playing(on) => format!("playing {on}"),
                    Update::Unplayable(paths) => format!("unplayable {}", paths.len()),
                    Update::TapUnplayable(_) => "tapped unplayable".to_string(),
                    Update::PlayUnheard => "play unheard".to_string(),
                    Update::Measures(measures) => {
                        format!(
                            "peaks {}",
                            measures
                                .iter()
                                .filter(|(_, measure)| return measure.peak_dbtp.is_some())
                                .count()
                        )
                    }
                    Update::FileGone {
                        path,
                        was_playing,
                    } => format!("gone {} {was_playing}", path.display()),
                    Update::Reading {
                        name,
                    } => format!("reading {name}"),
                    Update::SourceRoot(name) => format!("root {name:?}"),
                    Update::NowPlaying {
                        index,
                        ..
                    } => format!("now {index:?}"),
                    Update::Queue(names) => format!("queue {}", names.join("|")),
                    _ => return,
                };
                sink.lock().expect("the sink is not poisoned").push(text);
            }),
            None,
            CacheHandle::open_degraded(),
        );
    }

    /// What:
    /// `updates` lists the recorded updates.
    /// Why:
    /// tests compare it with what the window must receive.
    fn updates(&self) -> Vec<String> {
        return self.seen.lock().expect("the sink is not poisoned").clone();
    }
}

/// Removes the library folder when the test ends.
impl Drop for Library {
    /// What:
    /// `drop` removes the folder.
    /// Why:
    /// tests leave no files behind.
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.root).ok();
    }
}

/// What:
/// `unplayable_reports` counts the reports of unplayable files the window has received.
/// Why:
/// D122 and D128 want a file reported once,
/// however many times it is tried.
fn unplayable_reports(library: &Library) -> usize {
    return library
        .updates()
        .iter()
        .filter(|text| return text.starts_with("unplayable "))
        .count();
}

/// How many chosen files were answered as unplayable.
fn tapped_unplayable(library: &Library) -> usize {
    return library
        .updates()
        .iter()
        .filter(|text| return text.as_str() == "tapped unplayable")
        .count();
}

/// What:
/// `measured_peaks` counts the files the window has received a measured peak for.
/// Why:
/// a measured peak is what removes the unplayable mark of a row (D113).
fn measured_peaks(library: &Library) -> usize {
    return library
        .updates()
        .iter()
        .filter_map(|text| return text.strip_prefix("peaks "))
        .filter_map(|count| return count.parse::<usize>().ok())
        .sum();
}

/// What:
/// `open` opens the library without selecting anything and without playing.
/// Why:
/// this is how a launch or the folder dialog opens a folder.
fn open(
    controller: &mut Controller,
    library: &Library,
) {
    controller.handle_command(Command::OpenRoot {
        root: library.root.clone(),
        select: None,
        play: false,
    });
}

#[test]
fn play_with_nothing_selected_starts_the_first_track() {
    let library = Library::new("play-first", &["A/1.flac", "A/2.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    assert_eq!(
        controller.queue.current_path(),
        None,
        "a plain open selects nothing"
    );
    controller.handle_command(Command::Play);
    assert!(controller.audio.is_playing(), "Play starts something");
    assert_eq!(controller.queue.current_index(), Some(0));
    assert!(controller.source.is_some(), "the first track is loaded");
    assert!(
        library
            .updates()
            .iter()
            .any(|update| return update == "now Some(0)")
    );
}

#[test]
fn play_with_nothing_selected_starts_the_first_track_of_the_displayed_page() {
    let library = Library::new("play-page", &["A/1.flac", "B/1.flac", "B/2.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SetPageScope(vec![1, 2]));
    controller.handle_command(Command::TogglePlay);
    assert!(controller.audio.is_playing());
    assert_eq!(
        controller.queue.current_index(),
        Some(1),
        "the first track of the page on screen, not of the queue"
    );
}

#[test]
fn play_with_an_empty_queue_stays_paused_and_says_so() {
    let library = Library::new("play-empty", &[]);
    let mut controller = library.controller();
    controller.handle_command(Command::Play);
    assert!(!controller.audio.is_playing());
    assert_eq!(
        library.updates(),
        vec!["playing false".to_string()],
        "the window is told the truth, so its button flips back"
    );
    controller.handle_command(Command::TogglePlay);
    assert!(!controller.audio.is_playing());
}

#[test]
fn toggle_pauses_a_playing_track_and_resumes_it_without_reloading() {
    let library = Library::new("toggle", &["A/1.flac", "A/2.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SelectIndex(1));
    controller.handle_command(Command::Play);
    assert_eq!(controller.queue.current_index(), Some(1));
    controller.handle_command(Command::TogglePlay);
    assert!(!controller.audio.is_playing());
    controller.handle_command(Command::TogglePlay);
    assert!(controller.audio.is_playing());
    assert_eq!(
        controller.queue.current_index(),
        Some(1),
        "resuming keeps the track"
    );
}

#[test]
fn in_order_stops_at_the_end_of_the_folder_and_play_starts_the_folder_again() {
    let library = Library::new("in-order-stop", &["A/1.flac", "A/2.flac", "B/1.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SetPlaybackMode(PlaybackMode::InOrder));
    controller.handle_command(Command::SelectIndex(1));
    controller.handle_command(Command::Play);
    assert!(controller.audio.is_playing());
    controller.on_track_end();
    assert!(
        !controller.audio.is_playing(),
        "the last track of the folder ended, so playback stops"
    );
    assert_eq!(
        controller.queue.current_index(),
        Some(0),
        "the cursor is back on the first track of the folder"
    );
    assert!(
        controller.source.is_some(),
        "the first track is loaded and waiting"
    );
    assert!(
        library
            .updates()
            .iter()
            .any(|update| return update == "playing false")
    );
    controller.handle_command(Command::Play);
    assert!(
        controller.audio.is_playing(),
        "Play starts the folder again"
    );
    assert_eq!(controller.queue.current_index(), Some(0));
}

#[test]
fn in_order_keeps_going_inside_the_folder() {
    let library = Library::new("in-order-go", &["A/1.flac", "A/2.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SetPlaybackMode(PlaybackMode::InOrder));
    controller.handle_command(Command::SelectIndex(0));
    controller.handle_command(Command::Play);
    controller.on_track_end();
    assert!(controller.audio.is_playing());
    assert_eq!(controller.queue.current_index(), Some(1));
}

#[test]
fn a_manual_next_at_the_end_still_wraps_and_keeps_playing() {
    let library = Library::new("next-wrap", &["A/1.flac", "A/2.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SetPlaybackMode(PlaybackMode::InOrder));
    controller.handle_command(Command::SelectIndex(1));
    controller.handle_command(Command::Play);
    controller.handle_command(Command::Next);
    assert!(controller.audio.is_playing());
    assert_eq!(controller.queue.current_index(), Some(0));
}

#[test]
fn repeat_never_stops_at_the_end() {
    let library = Library::new("repeat-go", &["A/1.flac", "A/2.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SetPlaybackMode(PlaybackMode::Repeat));
    controller.handle_command(Command::SelectIndex(1));
    controller.handle_command(Command::Play);
    controller.on_track_end();
    assert!(controller.audio.is_playing());
    assert_eq!(controller.queue.current_index(), Some(1));
}

#[test]
fn next_skips_a_file_that_cannot_be_opened_reports_it_and_keeps_playing() {
    let library = Library::new(
        "next-skips",
        &["A/1 Fine.flac", "A/2 Corrupt.wav", "A/3 Fine.flac"],
    );
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SetPlaybackMode(PlaybackMode::InOrder));
    controller.handle_command(Command::SelectIndex(0));
    controller.handle_command(Command::Play);
    controller.handle_command(Command::Next);
    assert_eq!(
        controller.queue.current_index(),
        Some(2),
        "Next walks past the broken file"
    );
    assert!(
        controller.audio.is_playing(),
        "and playback goes on with the next playable file"
    );
    assert!(controller.source.is_some(), "the playable file is loaded");
    assert_eq!(
        unplayable_reports(&library),
        1,
        "and the window is told about the file once"
    );
}

#[test]
fn previous_does_not_stop_on_a_file_that_cannot_be_opened() {
    let library = Library::new(
        "prev-skips",
        &["A/1 Corrupt.wav", "A/2 Fine.flac", "A/3 Fine.flac"],
    );
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SetPlaybackMode(PlaybackMode::InOrder));
    controller.handle_command(Command::SelectIndex(1));
    controller.handle_command(Command::Play);
    controller.handle_command(Command::Prev);
    assert_ne!(
        controller.queue.current_index(),
        Some(0),
        "Previous never rests on the broken file"
    );
    assert!(controller.audio.is_playing(), "playback goes on");
    assert!(controller.source.is_some(), "a playable file is loaded");
    assert_eq!(
        unplayable_reports(&library),
        1,
        "and the broken file is reported"
    );
}

#[test]
fn the_natural_end_of_a_track_skips_a_file_that_cannot_be_opened() {
    let library = Library::new(
        "end-skips",
        &["A/1 Fine.flac", "A/2 Corrupt.wav", "A/3 Fine.flac"],
    );
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SetPlaybackMode(PlaybackMode::InOrder));
    controller.handle_command(Command::SelectIndex(0));
    controller.handle_command(Command::Play);
    controller.on_track_end();
    // The engine takes the look's answer at its next turn.
    controller.await_the_look_in_a_test();
    assert_eq!(
        controller.queue.current_index(),
        Some(2),
        "the end of a track walks past the broken file"
    );
    assert!(
        controller.audio.is_playing(),
        "and the next playable file plays"
    );
    assert!(controller.source.is_some(), "it is loaded");
    assert_eq!(
        unplayable_reports(&library),
        1,
        "and the broken file is reported"
    );
}

#[test]
fn a_library_where_nothing_can_be_opened_reports_every_file_and_stays_paused() {
    let library = Library::new("all-broken", &["A/1.wav", "A/2.wav"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::Play);
    assert!(
        !controller.audio.is_playing(),
        "nothing loaded, so nothing plays"
    );
    assert!(
        library
            .updates()
            .iter()
            .any(|update| return update == "unplayable 2")
    );
}

#[test]
fn a_playable_library_reports_nothing_unplayable() {
    let library = Library::new("all-fine", &["A/1.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SelectIndex(0));
    assert!(
        !library
            .updates()
            .iter()
            .any(|text| return text.starts_with("unplayable"))
    );
}

#[test]
fn removing_the_selected_file_reports_it_and_stops_playback() {
    // Wine keeps a deleted file's name in the folder while the decoder holds it open,
    // so the rescan still finds the song.
    if crate::wine_for_tests::runs_under_wine() {
        eprintln!(
            "skipped: under Wine a deleted file the decoder still holds open keeps its name until the handle closes"
        );
        return;
    }
    let library = Library::new("file-gone", &["A/1.flac", "A/2.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SelectIndex(1));
    controller.handle_command(Command::Play);
    // Built part by part so that the separators are the ones the walk puts in the queue paths.
    let gone = library.root.join("A").join("2.flac");
    std::fs::remove_file(&gone).expect("the selected file is removed");
    controller.handle_command(Command::Rescan);
    assert!(!controller.audio.is_playing());
    assert!(
        library
            .updates()
            .contains(&format!("gone {} true", gone.display()))
    );
}

#[test]
fn opening_a_folder_says_it_is_being_read_before_the_queue_arrives() {
    let library = Library::new("reading", &["A/1.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    let updates = library.updates();
    let reading = updates
        .iter()
        .position(|text| return text.starts_with("reading "))
        .expect("a reading update is sent");
    let queue = updates
        .iter()
        .position(|text| return text.starts_with("queue "))
        .expect("the queue update is sent");
    assert!(reading < queue, "reading comes first: {updates:?}");
}

#[test]
fn a_player_with_no_folder_and_no_music_folder_says_no_folder_is_open() {
    let library = Library::new("no-library", &[]);
    let mut controller = library.controller();
    controller.handle_command(Command::RestoreDefault {
        find: || return None,
        playback_mode: crate::command::PlaybackMode::InOrder,
    });
    let deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while !controller.poll_folder_wait() {
        assert!(std::time::Instant::now() < deadline, "the look answers");
        std::thread::park_timeout(std::time::Duration::from_millis(10));
    }
    assert_eq!(library.updates().last(), Some(&"root None".to_string()));
}

#[test]
fn a_library_with_one_top_level_folder_keeps_the_folder_in_every_name_it_sends() {
    let library = Library::new(
        "single-folder",
        &["Only Artist/Take 2.flac", "Only Artist/Take 10.flac"],
    );
    let mut controller = library.controller();
    open(&mut controller, &library);
    assert!(
        library
            .updates()
            .iter()
            .any(|update| return update == "queue Only Artist/Take 2.flac|Only Artist/Take 10.flac"),
        "the names are relative to the opened folder, in natural order: {:?}",
        library.updates(),
    );
}

#[test]
fn a_restored_selected_track_starts_on_the_toggle_the_row_click_sends() {
    let library = Library::new("restored-toggle", &["A/1.flac", "A/2.flac"]);
    let mut controller = library.controller();
    controller.handle_command(Command::OpenRoot {
        root: library.root.clone(),
        select: Some(library.root.join("A/2.flac")),
        play: false,
    });
    assert_eq!(
        controller.queue.current_index(),
        Some(1),
        "the saved track is the current one"
    );
    assert!(
        !controller.audio.is_playing(),
        "a restored track waits paused"
    );
    controller.handle_command(Command::TogglePlay);
    assert!(
        controller.audio.is_playing(),
        "the toggle a click on the current row sends starts it"
    );
    assert_eq!(
        controller.queue.current_index(),
        Some(1),
        "and keeps the track"
    );
}

#[test]
fn selecting_a_row_loads_it_paused_and_stops_the_playing_track() {
    let library = Library::new("select-pauses", &["A/1.flac", "A/2.flac", "A/3.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SelectIndex(0));
    controller.handle_command(Command::Play);
    assert!(controller.audio.is_playing());
    controller.handle_command(Command::SelectIndex(2));
    assert_eq!(
        controller.queue.current_index(),
        Some(2),
        "the clicked row is current"
    );
    assert!(
        !controller.audio.is_playing(),
        "selecting never starts playback and stops the playing track"
    );
    assert!(
        controller.source.is_some(),
        "the selected track is loaded, so the next toggle resumes it"
    );
}

#[test]
fn play_without_a_sound_output_is_answered_each_time_it_starts() {
    let library = Library::new("play-unheard", &["A/1.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    let unheard = |seen: &Library| {
        return seen
            .updates()
            .iter()
            .filter(|text| return text.as_str() == "play unheard")
            .count();
    };
    controller.handle_command(Command::Play);
    assert_eq!(unheard(&library), 0, "with an output nothing is said");
    controller.handle_command(Command::Pause);
    controller.report_no_sound_output("no server".to_string());
    controller.handle_command(Command::TogglePlay);
    assert_eq!(unheard(&library), 1);
    controller.handle_command(Command::TogglePlay);
    assert_eq!(unheard(&library), 1, "pausing is not answered");
    controller.handle_command(Command::Play);
    assert_eq!(unheard(&library), 2);
}

#[test]
fn selecting_a_row_that_cannot_be_opened_keeps_that_row_selected_and_paused() {
    let library = Library::new("select-unreadable", &["A/1.flac", "A/2.wav", "A/3.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SelectIndex(1));
    assert_eq!(
        controller.queue.current_index(),
        Some(1),
        "the clicked row stays the current row (D128)"
    );
    assert!(
        !controller.audio.is_playing(),
        "nothing plays after the select"
    );
    assert!(
        controller.source.is_none(),
        "nothing is loaded for a file that cannot be opened"
    );
    assert_eq!(
        tapped_unplayable(&library),
        1,
        "the chosen file is answered in the window: {:?}",
        library.updates()
    );
    assert_eq!(
        unplayable_reports(&library),
        0,
        "and not told by a notification (D148)"
    );
    assert!(
        library
            .updates()
            .iter()
            .any(|update| return update == "now Some(1)"),
        "and the window is told the row is current"
    );
}

#[test]
fn selecting_an_unreadable_row_stops_the_playing_track_and_drops_its_decoder() {
    let library = Library::new("select-unreadable-stops", &["A/1.flac", "A/2.wav"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SelectIndex(0));
    controller.handle_command(Command::Play);
    assert!(controller.audio.is_playing());
    controller.handle_command(Command::SelectIndex(1));
    assert_eq!(controller.queue.current_index(), Some(1));
    assert!(!controller.audio.is_playing(), "the playing track stops");
    assert!(
        controller.source.is_none(),
        "the previous track's decoder is gone, so a toggle cannot resume it"
    );
}

#[test]
fn a_second_click_on_the_unreadable_current_row_tries_again_and_reports_nothing_more() {
    let library = Library::new("retry-fails", &["A/1.flac", "A/2.wav"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SelectIndex(1));
    // What the second click sends: the window knows the row is current, so `play_row` sends the toggle.
    controller.handle_command(Command::TogglePlay);
    assert_eq!(
        controller.queue.current_index(),
        Some(1),
        "the retry stays on the row"
    );
    assert!(
        !controller.audio.is_playing(),
        "and nothing plays when the file still cannot be opened"
    );
    assert!(controller.source.is_none());
    assert_eq!(tapped_unplayable(&library), 2, "each press is answered");
    // Joined part by part, as a walk joins: a version is made of the path's text, and `A/2.wav` is another text
    // than `A\2.wav` on Windows.
    controller.report_unplayable_once(vec![library.root.join("A").join("2.wav")]);
    assert_eq!(
        unplayable_reports(&library),
        0,
        "a sweep that meets the file later posts nothing about it"
    );
}

#[test]
fn a_retry_that_finds_the_file_readable_loads_it_plays_it_and_the_mark_clears() {
    let library = Library::new("retry-works", &["A/1.flac", "A/2.wav", "A/3.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SelectIndex(1));
    assert!(controller.source.is_none());
    std::fs::copy("fixture/tone.flac", library.root.join("A/2.wav"))
        .expect("the file is replaced by one that decodes");
    controller.handle_command(Command::TogglePlay);
    assert_eq!(
        controller.queue.current_index(),
        Some(1),
        "the retry loads the row that was selected"
    );
    assert!(
        controller.source.is_some(),
        "the file decodes now, so it is loaded"
    );
    assert!(
        controller.audio.is_playing(),
        "and the toggle plays it, as on a restored row"
    );
    // The window drops the row's mark when a measured peak arrives for the path (D113); wait for it, bounded.
    let deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while measured_peaks(&library) == 0 && std::time::Instant::now() < deadline {
        controller.poll_pending_peak();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(
        measured_peaks(&library),
        1,
        "a peak is measured for the file, which removes its mark: {:?}",
        library.updates()
    );
}

#[test]
fn the_play_button_on_an_unreadable_selected_row_tries_that_row_and_not_the_next_file() {
    let library = Library::new("play-unreadable-selected", &["A/1.wav", "A/2.flac"]);
    let mut controller = library.controller();
    open(&mut controller, &library);
    controller.handle_command(Command::SelectIndex(0));
    controller.handle_command(Command::Play);
    assert_eq!(
        controller.queue.current_index(),
        Some(0),
        "Play does not move the selection to a playable file"
    );
    assert!(!controller.audio.is_playing());
    assert_eq!(
        tapped_unplayable(&library),
        2,
        "the choice and the Play are each answered"
    );
    assert_eq!(unplayable_reports(&library), 0);
}

/// A failed saved selection may walk to another track,
/// whose clock must start at zero.
#[test]
fn a_restore_that_skips_an_unreadable_file_leaves_the_next_song_at_the_start() {
    let library = Library::new("restore-unreadable", &["A/1.mp4", "A/2.flac"]);
    let mut controller = library.controller();
    controller.handle_command(Command::Restore {
        root: library.root.clone(),
        selected: Some(library.root.join("A/1.mp4")),
        position: 97.5,
        playback_mode: PlaybackMode::InOrder,
    });
    let deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while controller.restore_run.is_some() && std::time::Instant::now() < deadline {
        controller.poll_restore_events();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        controller.restore_run.is_none(),
        "the background restore finished"
    );
    assert_eq!(controller.queue.current_index(), Some(1));
    assert!(controller.source.is_some());
    assert!(!controller.audio.is_playing());
    assert_eq!(controller.audible_secs(), 0.0);
}

/// Skipping through uncached songs leaves at most the playing song and two skipped songs measuring.
/// What:
/// a folder of sixteen uncached files,
/// every measurement held at its start so the skipped songs stay running,
/// and the Next command pressed once per song.
/// Why:
/// a listener pressing Next through a new folder meets this:
/// without a limit one decoder runs for every song passed over.
#[test]
fn skipping_through_many_new_songs_leaves_at_most_two_skipped_measurements_running() {
    const TRACKS: usize = 16;
    let names: Vec<String> = (0..TRACKS)
        .map(|number| return format!("A/{number:02}.flac"))
        .collect();
    let files: Vec<&str> = names.iter().map(String::as_str).collect();
    let library = Library::new("skip-many-measurements", &files);
    let mut controller = library.controller();
    let tracks: Vec<PathBuf> = names
        .iter()
        .map(|name| return library.root.join(name))
        .collect();
    controller.source_root = Some(library.root.clone());
    controller.queue.set_tracks(tracks);
    controller.peak_measurements.hold_for_test();
    controller.handle_command(Command::SetPlaybackMode(PlaybackMode::InOrder));
    controller.handle_command(Command::SelectIndex(0));
    controller.handle_command(Command::Play);
    for _ in 1..TRACKS {
        controller.handle_command(Command::Next);
    }
    let deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    loop {
        let entered = controller.peak_measurements.entered_for_test();
        let settled = controller.peak_measurements.settled_for_test();
        if entered == TRACKS && settled == TRACKS {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "every skipped song's worker reached the gate: entered {entered}, settled {settled}"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let running = controller.peak_measurements.peak_active_for_test();
    controller.peak_measurements.release_for_test();
    assert!(
        running <= crate::peak_swap::MEASUREMENTS_AT_ONCE,
        "skipping through {TRACKS} new songs left {running} measurements running; only the playing song and at most two skipped songs may measure at once"
    );
    let ready_deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while controller.pending_peak.is_some() && std::time::Instant::now() < ready_deadline {
        controller.poll_pending_peak();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        controller.pending_peak.is_none(),
        "the song that plays is measured"
    );
    assert_eq!(
        controller.queue.current_index(),
        Some(TRACKS - 1),
        "the listener landed on the last song"
    );
}

/// The song a skip lands on is measured beside the one it left.
/// What:
/// two uncached files,
/// the first one's measurement held so it never ends,
/// and one press of Next.
/// Why:
/// a long mix can take a minute to measure,
/// and the next song must not play at the unknown-level gain until that is over.
#[test]
fn the_next_song_is_measured_while_the_skipped_one_still_is() {
    let library = Library::new("skip-one-measurement", &["A/01.flac", "A/02.flac"]);
    let mut controller = library.controller();
    controller.source_root = Some(library.root.clone());
    controller.queue.set_tracks(vec![
        library.root.join("A/01.flac"),
        library.root.join("A/02.flac"),
    ]);
    controller.peak_measurements.hold_for_test();
    controller.handle_command(Command::SetPlaybackMode(PlaybackMode::InOrder));
    controller.handle_command(Command::SelectIndex(0));
    controller.handle_command(Command::Play);
    let deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    for running in 1..=2 {
        while controller.peak_measurements.peak_active_for_test() < running {
            assert!(
                std::time::Instant::now() < deadline,
                "song {running} never got its place to be measured"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        if running == 1 {
            controller.handle_command(Command::Next);
        }
    }
    controller.peak_measurements.release_for_test();
}
