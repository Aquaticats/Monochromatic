//! What belongs to the folder that is left goes to that folder,
//! and nothing of it lands under the next one,
//! whatever the way there.

use super::*;

/// Two folders,
/// and a controller that has a track of the first loaded some way in.
fn playing_in_the_first(tag: &str) -> (TempTree, PathBuf, PathBuf, Controller) {
    crate::session::disposable_session_path();
    let tree = TempTree::new(tag);
    let (first, second) = (tree.path("first"), tree.path("second"));
    let (app, home) = (tree.path("app"), tree.path("home"));
    put_fixture(&first.join("a.flac"), "tone.flac");
    write_long_wav(&first.join("b.wav"), 30);
    put_fixture(&second.join("c.flac"), "tone.flac");
    std::fs::create_dir_all(&home).expect("the home folder");
    seed_library(&first, &app, &home, &["a.flac", "b.wav"], None);
    let mut controller = test_controller(&app, &home, CacheHandle::open_degraded(), None);
    controller.handle_command(Command::OpenRoot {
        root: first.clone(),
        select: Some(first.join("b.wav")),
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.source.is_some(),
        "the chosen track",
    );
    controller.handle_command(Command::Seek(12.0));
    return (tree, first, second, controller);
}

/// The first folder is away,
/// so its place can only go to the session:
/// the folder chosen then is still the one the next start opens.
#[test]
fn a_folder_chosen_while_the_one_before_is_away_stays_chosen() {
    let (_tree, _first, second, mut controller) = playing_in_the_first("leave-away");
    controller.music_folder_start.folder_gone = true;
    controller.handle_command(Command::OpenRoot {
        root: second.clone(),
        select: None,
        play: false,
    });
    let session = crate::session::Session::load();
    assert_eq!(session.source_root, Some(second));
    assert_eq!(
        session.last_place, None,
        "nothing of the folder that was left is under the new one"
    );
}

/// A drive back under another path:
/// the session keeps the new path.
#[test]
fn a_folder_found_under_another_path_keeps_that_path_in_the_session() {
    let (tree, first, _second, mut controller) = playing_in_the_first("leave-moved");
    let now = tree.path("moved");
    std::fs::rename(&first, &now).expect("the drive under another path");
    controller.music_folder_start.folder_gone = true;
    controller.rejoin_or_follow(now.clone());
    assert_eq!(crate::session::Session::load().source_root, Some(now));
}

/// A place that waited for its sealed name is the left folder's,
/// never the next one's.
#[test]
fn a_place_waiting_for_its_sealed_name_is_not_stored_under_the_next_folder() {
    let (_tree, _first, second, mut controller) = playing_in_the_first("leave-unsealed");
    controller.listening_unsealed = controller.listening_state_at(12.0);
    assert!(
        controller
            .sealed_selection
            .is_about(std::path::Path::new("b.wav")),
        "the name was asked for"
    );
    controller.handle_command(Command::OpenRoot {
        root: second.clone(),
        select: None,
        play: false,
    });
    controller.poll_music_folder_events();
    let session = crate::session::Session::load();
    assert_eq!(session.source_root, Some(second));
    assert_eq!(
        session.last_place, None,
        "the place of the folder that was left"
    );
}

/// Whether a facts file in `cache_folder` records this gain for this track.
fn holds_the_level(
    cache_folder: &Path,
    track: &[u8],
    gain: f32,
) -> bool {
    let mut found: bool = false;
    for entry in std::fs::read_dir(cache_folder)
        .expect("the hidden folder")
        .filter_map(Result::ok)
    {
        if !entry.file_name().to_string_lossy().starts_with("facts-") {
            continue;
        }
        let file = std::fs::File::open(entry.path()).expect("a facts file");
        // A file still being written may end in the middle of a record; the next look reads it whole.
        let _outcome = truepeak_core::appended_records::read_records(&file, |record| {
            if let truepeak_core::appended_records::Record::Fact(fact) = record {
                found = found || (fact.path == track && fact.gain == Some(gain));
            }
        });
    }
    return found;
}

/// A restore that replaces the open folder writes the levels measured last into the folder it leaves.
#[test]
fn a_restore_writes_the_levels_measured_last_into_the_folder_it_leaves() {
    let (_tree, first, second, mut controller) = playing_in_the_first("leave-levels");
    let observed = observe(&first, "a.flac");
    let decision = truepeak_core::Decision {
        gain: 0.125,
        kind: truepeak_core::DecisionKind::FullScanExact,
        measured_peak: 0.8,
        duration_secs: 1.0,
    };
    controller
        .music_folder_start
        .measured
        .lock()
        .expect("the measured levels")
        .push((
            first.join("a.flac"),
            crate::sweep_report::FileStamp {
                size: observed.size,
                time_nanos: observed.time_nanos,
            },
            decision,
        ));
    controller.handle_command(Command::Restore {
        root: second,
        selected: None,
        position: 0.0,
        volume: 1.0,
        playback_mode: PlaybackMode::InOrder,
    });
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.pending_open.is_none(),
        "the next folder",
    );
    // The worker of the folder that was left ends on a thread of its own, so its file is waited for.
    let deadline = Instant::now() + crate::refresh_test_support::HANG_LIMIT;
    while !holds_the_level(
        &first.join(crate::music_folder_cache::CACHE_FOLDER_NAME),
        b"a.flac",
        0.125,
    ) {
        assert!(
            Instant::now() < deadline,
            "the level measured last is in no facts file of the folder that was left"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}
