//! A level the gain table could not hold is still the level a track starts with.
//!
//! What:
//! a music folder with more tracks than the gain table holds,
//! whose levels only the folder's file has
//! (the private cache is closed),
//! opened in the controller.
//! A track the table has no level for is then shown,
//! pressed,
//! and reached as the next track.
//! Why:
//! the table is bounded by the memory limit,
//! so it cannot be what a start depends on;
//! the controller answers from the facts of the open folder that it holds in memory
//! (`known_facts`),
//! which waits for no drive.

use super::*;

/// A cache cap in bytes so small that the gain table holds fewer tracks than the folder of this test.
const CAP_THAT_EVICTS: usize = 128;

/// Each track of the folder with the level its folder file holds,
/// all different.
/// The names start alike,
/// so the three stand on one page and the next of one is the other.
const LEVELS: [(&str, f32); 3] = [("song-1.flac", 0.2), ("song-2.flac", 0.3), ("song-3.flac", 0.4)];

/// The level the folder file holds for `path`.
fn level_in_the_folder_file(
    root: &Path,
    path: &Path,
) -> f32 {
    for (name, gain) in LEVELS {
        if root.join(name) == path {
            return gain;
        }
    }
    panic!("the folder of this test has no track {}", path.display());
}

/// The first sound of the track the controller just chose has the level of the folder's file.
fn assert_starts_at_its_level(
    controller: &Controller,
    root: &Path,
    pressed: &Path,
) {
    assert_eq!(controller.queue.current_path().map(PathBuf::as_path), Some(pressed));
    let level: f32 = level_in_the_folder_file(root, pressed);
    assert_eq!(
        controller.gain_change.current_gain().to_bits(),
        level.to_bits(),
        "the first sound of {} has its level",
        pressed.display()
    );
    assert_eq!(controller.gain_change.target_gain().to_bits(), level.to_bits());
    assert!(controller.pending_peak.is_none(), "nothing is measured again for {}", pressed.display());
}

#[test]
fn a_level_the_gain_table_cannot_hold_is_there_when_the_track_is_shown_pressed_or_next() {
    let tree = TempTree::new("mf-evicted-level");
    let root = tree.path("library");
    let app = tree.path("app");
    let home = tree.path("home");
    std::fs::create_dir_all(&root).expect("library");
    std::fs::create_dir_all(&home).expect("home");
    let mut seeded: Vec<(&str, Option<f32>)> = Vec::new();
    for (name, gain) in LEVELS {
        put_fixture(&root.join(name), "tone.flac");
        seeded.push((name, Some(gain)));
    }
    seed_cache(&root, &app, &home, &seeded);
    let (mut controller, updates) = test_controller(&app, &home);
    controller.peaks.set_memory_cap_bytes_for_test(CAP_THAT_EVICTS);
    open_cached_folder(&mut controller, &root);
    wait_look_done(&mut controller, 0);
    // Answered by the actor after everything sent before it, so the table has all it will get.
    let _ = controller.peaks.read_stats();
    assert!(
        controller.peaks.gain_capacity_for_test() < LEVELS.len(),
        "the table must be smaller than the folder"
    );
    let tracks: Vec<PathBuf> = controller.queue.tracks().to_vec();
    let evicted: Vec<usize> = (0..tracks.len())
        .filter(|index| return controller.peaks.gain_of_path(&tracks[*index]).is_none())
        .collect();
    let [.., pressed, next] = evicted[..] else {
        panic!("the table holds too much for this test: without a level are {evicted:?}");
    };
    assert_eq!(next, pressed + 1, "the track after the pressed one is one the table does not hold");

    controller.lookup_visible_tracks(&[pressed, next]);
    {
        let seen = updates.lock().expect("updates");
        for index in [pressed, next] {
            assert!(
                seen.iter().any(|update| return matches!(update, Update::CachedMeasures(list) if list.iter().any(|(path, measure)| return path == &tracks[index] && measure.peak_dbtp.is_some()))),
                "the shown row of {} has its level",
                tracks[index].display()
            );
        }
    }

    controller.handle_command(Command::SelectIndex(pressed));
    assert_starts_at_its_level(&controller, &root, &tracks[pressed]);
    controller.handle_command(Command::Next);
    assert_starts_at_its_level(&controller, &root, &tracks[next]);
    for index in [pressed, next] {
        assert_eq!(
            controller.peaks.gain_of_path(&tracks[index]),
            None,
            "the level did not come from the table"
        );
    }
}
