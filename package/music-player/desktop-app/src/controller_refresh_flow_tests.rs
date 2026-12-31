// What:     Controller tests for D113 refreshes driven by the paths the watcher names (`Command::SourceChanged`), pulled in
//           as a child of `controller_refresh_tests.rs` so they share its rig.
// Why:      The refresh must cost what changed, not the size of the library: a replaced file is measured again with no
//           change of the list, an added or deleted file edits the list in place, nothing is walked, overlapping refreshes
//           merge, and a newly opened folder forgets what was asked for the old one.

use super::*;
use monochromatic_debounced_folder_watch::{
    Change,
    DirtyPaths,
};

/// What:
/// `named` is the command the watcher sends for one path.
/// Why:
/// every test drives the controller with it.
fn named(
    path: PathBuf,
    structural: bool,
) -> Command {
    return Command::SourceChanged(Change::Paths(DirtyPaths::single(path, structural)));
}

/// What:
/// `reconciled_names` lists the name lists of every `Reconciled` update so far.
/// Why:
/// a changed list is announced by `Reconciled`;
/// an unchanged one by nothing.
fn reconciled_names(rig: &Rig) -> Vec<Vec<String>> {
    return rig
        .updates
        .lock()
        .expect("the sink is not poisoned")
        .iter()
        .filter_map(|update| {
            return if let Update::Reconciled {
                names,
                ..
            } = update
            {
                Some(names.to_vec())
            } else {
                None
            };
        })
        .collect();
}

/// What:
/// `done_reports` counts the refresh sweeps that have ended,
/// as the controller has been told.
/// Why:
/// each refresh sweep ends with one report,
/// so the count is the number of sweeps that ran.
fn done_reports(rig: &Rig) -> usize {
    return rig
        .reports
        .lock()
        .expect("the sink is not poisoned")
        .iter()
        .filter(|report| return matches!(report, SweepReport::RefreshDone { .. }))
        .count();
}

/// What:
/// `wait_for_done_reports` pumps reports until `count` refresh sweeps have ended,
/// and answers `false` when they do not come.
/// Why:
/// the end of a sweep is a report of its own,
/// so a test waits for it and not for an amount of time that is too short on a slow machine.
fn wait_for_done_reports(
    rig: &mut Rig,
    count: usize,
) -> bool {
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while Instant::now() < deadline {
        rig.pump();
        if done_reports(rig) >= count {
            return true;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    return false;
}

#[test]
fn a_replaced_file_is_measured_again_and_the_list_is_left_alone() {
    let mut rig = Rig::new(
        "flow-replace",
        &[("a.flac", "tone.flac"), ("b.flac", "tone.wav")],
    );
    rig.open_and_measure(&["a.flac", "b.flac"]);
    rig.settle();
    let generation = rig.controller.analysis_generation;
    let path = rig.root.join("a.flac");
    rig.put("a.flac", "tone.mp3");
    rig.controller.handle_command(named(path, false));
    assert!(
        rig.wait_for_peaks("a.flac", 2),
        "the replaced file was measured by the sweep of that one path"
    );
    assert_eq!(
        rig.measures_with_peak("b.flac"),
        1,
        "the other file was not decoded again"
    );
    assert!(
        reconciled_names(&rig).is_empty(),
        "no list was sent: nothing was added or removed"
    );
    assert_eq!(
        rig.controller.analysis_generation, generation,
        "the load's generation stands"
    );
}

#[test]
fn nothing_is_walked_a_file_nobody_named_is_not_listed() {
    let mut rig = Rig::new("flow-no-walk", &[("a.flac", "tone.flac")]);
    rig.open();
    assert!(rig.wait_for_peaks("a.flac", 1));
    rig.put("unnamed.flac", "tone.wav");
    rig.put("a.flac", "tone.mp3");
    rig.controller
        .handle_command(named(rig.root.join("a.flac"), false));
    rig.settle();
    assert_eq!(
        rig.controller.queue.len(),
        1,
        "a walk would have found the unnamed file; the refresh looked only at what was named"
    );
}

#[test]
fn an_added_file_is_listed_in_place_announced_and_measured_without_a_new_load() {
    let mut rig = Rig::new(
        "flow-add",
        &[("a.flac", "tone.flac"), ("c.flac", "tone.wav")],
    );
    rig.open_and_measure(&["a.flac", "c.flac"]);
    rig.settle();
    let generation = rig.controller.analysis_generation;
    rig.put("b.flac", "tone.mp3");
    rig.controller
        .handle_command(named(rig.root.join("b.flac"), true));
    let names = reconciled_names(&rig);
    assert_eq!(
        names.last().map(Vec::len),
        Some(3),
        "the list has the new file at once"
    );
    assert_eq!(
        rig.controller
            .queue
            .tracks()
            .iter()
            .map(|path| return path
                .file_name()
                .map(|name| return name.to_string_lossy().into_owned())
                .unwrap_or_default())
            .collect::<Vec<_>>(),
        vec!["a.flac", "b.flac", "c.flac"]
    );
    assert!(rig.wait_for_peaks("b.flac", 1), "and measured");
    assert_eq!(
        rig.measures_with_peak("a.flac"),
        1,
        "the others were not decoded again"
    );
    assert_eq!(
        rig.controller.analysis_generation, generation,
        "no new load"
    );
}

#[test]
fn a_deleted_file_leaves_the_list_and_nothing_is_decoded() {
    let mut rig = Rig::new(
        "flow-delete",
        &[
            ("a.flac", "tone.flac"),
            ("b.flac", "tone.wav"),
            ("c.flac", "tone.mp3"),
        ],
    );
    rig.open_and_measure(&["a.flac", "b.flac", "c.flac"]);
    rig.settle();
    let before: usize = ["a.flac", "b.flac", "c.flac"]
        .iter()
        .map(|name| return rig.measures_with_peak(name))
        .sum();
    std::fs::remove_file(rig.root.join("b.flac")).expect("removed");
    rig.controller
        .handle_command(named(rig.root.join("b.flac"), true));
    assert_eq!(reconciled_names(&rig).last().map(Vec::len), Some(2));
    rig.settle();
    assert_eq!(
        ["a.flac", "b.flac", "c.flac"]
            .iter()
            .map(|name| return rig.measures_with_peak(name))
            .sum::<usize>(),
        before
    );
}

#[test]
fn the_selected_track_follows_its_path_when_files_are_added_before_it_and_a_removed_one_says_so() {
    // Wine keeps a deleted file's name in the folder while a handle to it is open,
    // so the removal is invisible until the decoder closes.
    if crate::wine_for_tests::runs_under_wine() {
        eprintln!(
            "skipped: under Wine a deleted file the decoder still holds open keeps its name until the handle closes"
        );
        return;
    }
    let mut rig = Rig::new(
        "flow-selected",
        &[("m.flac", "tone.flac"), ("n.flac", "tone.wav")],
    );
    rig.controller.handle_command(Command::OpenRoot {
        root: rig.root.clone(),
        select: Some(rig.root.join("n.flac")),
        play: false,
    });
    assert_eq!(rig.controller.queue.current_index(), Some(1));
    rig.put("a.flac", "tone.mp3");
    rig.controller
        .handle_command(named(rig.root.join("a.flac"), true));
    assert_eq!(
        rig.controller.queue.current_index(),
        Some(2),
        "the highlight moved with the track"
    );
    assert_eq!(
        rig.controller.queue.current_path(),
        Some(&rig.root.join("n.flac"))
    );
    std::fs::remove_file(rig.root.join("n.flac")).expect("removed");
    rig.controller
        .handle_command(named(rig.root.join("n.flac"), true));
    assert!(rig.controller.queue.current_path().is_none());
    assert!(
        rig.updates
            .lock()
            .expect("the sink is not poisoned")
            .iter()
            .any(|update| return matches!(update, Update::FileGone { .. })),
        "the person is told why the track left"
    );
}

#[test]
fn a_folder_deleted_and_recreated_with_other_files_is_listed_as_it_is_now() {
    let mut rig = Rig::new(
        "flow-folder",
        &[
            ("album/x.flac", "tone.flac"),
            ("album/y.flac", "tone.wav"),
            ("keep.flac", "tone.mp3"),
        ],
    );
    rig.open();
    assert!(rig.wait_for_peaks("y.flac", 1));
    std::fs::remove_dir_all(rig.root.join("album")).expect("removed");
    rig.put("album/z.flac", "tone.opus");
    rig.controller
        .handle_command(named(rig.root.join("album"), true));
    let names: Vec<String> = rig
        .controller
        .queue
        .tracks()
        .iter()
        .map(|path| {
            return path
                .strip_prefix(&rig.root)
                .expect("below the root")
                .components()
                .map(|part| return part.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<String>>()
                .join("/");
        })
        .collect();
    assert_eq!(names, vec!["keep.flac", "album/z.flac"]);
    assert!(rig.wait_for_peaks("z.flac", 1));
}

#[test]
fn overlapping_events_run_one_sweep_and_one_follow_up_that_covers_them_all() {
    let mut rig = Rig::new(
        "flow-coalesce",
        &[
            ("a.flac", "tone.flac"),
            ("b.flac", "tone.wav"),
            ("c.flac", "tone.mp3"),
        ],
    );
    rig.open_and_measure(&["a.flac", "b.flac", "c.flac"]);
    rig.settle();
    let sweeps_before = done_reports(&rig);
    rig.put("a.flac", "tone.opus");
    rig.controller
        .handle_command(named(rig.root.join("a.flac"), false));
    // The first sweep's end is not handled yet (no pump), so the next events join the pending follow-up.
    rig.put("b.flac", "tone.mp3");
    rig.controller
        .handle_command(named(rig.root.join("b.flac"), false));
    rig.put("c.flac", "tone.opus");
    rig.controller
        .handle_command(named(rig.root.join("c.flac"), false));
    rig.put("b.flac", "tone.ogg");
    rig.controller
        .handle_command(named(rig.root.join("b.flac"), false));
    assert!(
        rig.wait_for_peaks("c.flac", 2),
        "the follow-up covered the files named while the first sweep ran"
    );
    assert!(rig.wait_for_peaks("b.flac", 2));
    assert!(
        wait_for_done_reports(&mut rig, sweeps_before + 2),
        "both sweeps ended"
    );
    // A third one would have to come now.
    rig.settle();
    assert_eq!(
        done_reports(&rig) - sweeps_before,
        2,
        "one sweep, and one follow-up for all the events that came meanwhile"
    );
}

#[test]
fn a_file_replaced_twice_while_a_sweep_runs_ends_with_the_last_content_measured() {
    let mut rig = Rig::new(
        "flow-twice",
        &[("a.flac", "tone.flac"), ("b.flac", "tone.wav")],
    );
    rig.open_and_measure(&["a.flac", "b.flac"]);
    rig.settle();
    let sweeps_before = done_reports(&rig);
    let path = rig.root.join("a.flac");
    rig.put("a.flac", "tone.mp3");
    rig.controller.handle_command(named(path.clone(), false));
    rig.put("a.flac", "tone.opus");
    rig.controller.handle_command(named(path.clone(), false));
    assert!(
        wait_for_done_reports(&mut rig, sweeps_before + 2),
        "the sweep of the first replacement and the one that followed it ended"
    );
    assert!(
        rig.controller.peaks.get_path(&path).is_some(),
        "the content that is on disk now has its decision"
    );
    assert!(
        rig.measures_with_peak("a.flac") <= 3,
        "the load, the first replacement and the last: no content was decoded twice"
    );
}

#[test]
fn opening_a_folder_drops_what_was_asked_for_the_old_one() {
    let mut rig = Rig::new("flow-reopen", &[("a.flac", "tone.flac")]);
    rig.open();
    assert!(rig.wait_for_peaks("a.flac", 1));
    rig.put("a.flac", "tone.mp3");
    rig.controller
        .handle_command(named(rig.root.join("a.flac"), false));
    rig.controller
        .handle_command(named(rig.root.join("a.flac"), false));
    assert!(
        rig.controller.refresh.pending().is_some(),
        "the second request waits for the first sweep"
    );
    rig.open();
    assert!(
        rig.controller.refresh.pending().is_none(),
        "a new folder forgets it"
    );
}

#[test]
fn lost_events_walk_everything_and_find_a_file_nobody_named() {
    let mut rig = Rig::new("flow-lost", &[("a.flac", "tone.flac")]);
    rig.open();
    assert!(rig.wait_for_peaks("a.flac", 1));
    rig.put("quiet.flac", "tone.wav");
    rig.controller
        .handle_command(Command::SourceChanged(Change::Everything));
    assert_eq!(
        rig.controller.queue.len(),
        2,
        "after lost events the folder is walked"
    );
    assert!(rig.wait_for_peaks("quiet.flac", 1));
}

#[test]
fn an_event_for_a_file_that_did_not_change_decodes_nothing() {
    let mut rig = Rig::new(
        "flow-unchanged",
        &[("a.flac", "tone.flac"), ("b.flac", "tone.wav")],
    );
    rig.open_and_measure(&["a.flac", "b.flac"]);
    rig.settle();
    let path = rig.root.join("a.flac");
    // A touch with no change of size or time, as an attribute event or a read-write cycle leaves it.
    rig.controller.handle_command(named(path.clone(), false));
    rig.controller.handle_command(named(path, false));
    rig.settle();
    assert_eq!(
        rig.measures_with_peak("a.flac"),
        1,
        "the known fingerprint was asked of the cache, not decoded"
    );
    assert_eq!(rig.measures_with_peak("b.flac"), 1);
}

#[test]
fn a_new_row_gets_its_length_at_once_before_its_peak() {
    let mut rig = Rig::new("flow-announce", &[("a.flac", "tone.flac")]);
    rig.open();
    assert!(rig.wait_for_peaks("a.flac", 1));
    rig.settle();
    rig.put("b.flac", "tone.wav");
    rig.controller
        .handle_command(named(rig.root.join("b.flac"), true));
    assert!(rig.wait_for_peaks("b.flac", 1));
    let first: Option<(Option<f64>, Option<f64>)> = rig
        .updates
        .lock()
        .expect("the sink is not poisoned")
        .iter()
        .find_map(|update| {
            return match update {
                Update::CachedMeasures(list) | Update::Measures(list) => list
                    .iter()
                    .find(|(path, _)| return path.ends_with("b.flac"))
                    .map(|(_, measure)| return (measure.duration_secs, measure.peak_dbtp)),
                _ => None,
            };
        });
    let (duration, peak) = first.expect("the new row was announced");
    assert!(duration.is_some(), "the row has its length at once");
    assert!(
        peak.is_none(),
        "from the header, before the decode that finds the peak"
    );
}

#[test]
fn a_replaced_selected_file_named_by_the_watcher_is_loaded_again_at_once() {
    let mut rig = Rig::new(
        "flow-selected-reload",
        &[("a.flac", "tone.flac"), ("b.flac", "tone.wav")],
    );
    let selected = rig.root.join("a.flac");
    rig.controller.handle_command(Command::OpenRoot {
        root: rig.root.clone(),
        select: Some(selected.clone()),
        play: false,
    });
    let first = rig
        .controller
        .loaded_file
        .clone()
        .expect("the selected file is loaded");
    rig.put("a.flac", "tone.mp3");
    rig.controller.handle_command(named(selected, false));
    let second = rig
        .controller
        .loaded_file
        .clone()
        .expect("the selected file is loaded again");
    assert_ne!(
        second.1, first.1,
        "the decoder follows the new file the moment the watcher names it"
    );
}

#[test]
fn a_named_file_whose_decision_is_already_stored_is_not_decoded_even_in_a_new_generation() {
    let mut rig = Rig::new(
        "flow-stored",
        &[("a.flac", "tone.flac"), ("b.flac", "tone.wav")],
    );
    rig.open_and_measure(&["a.flac", "b.flac"]);
    rig.settle();
    // A later run of the app starts with an empty set of claims but the stored decisions of the earlier run.
    rig.controller.shared_by_sweeps = Arc::default();
    let path = rig.root.join("a.flac");
    rig.controller.handle_command(named(path.clone(), false));
    rig.controller.handle_command(named(path, false));
    rig.settle();
    assert_eq!(
        rig.measures_with_peak("a.flac"),
        1,
        "the cache already holds that file's exact decision, so it is not decoded again"
    );
}

#[test]
fn an_unrelated_change_retries_a_file_that_failed_to_decode_and_is_not_named() {
    let mut rig = Rig::new(
        "flow-retry-failed",
        &[("good.flac", "tone.flac"), ("bad.flac", "garbage one")],
    );
    rig.open();
    assert!(
        rig.wait_for(|updates| return updates
            .iter()
            .any(|update| return matches!(update, Update::Unplayable(_)))),
        "the broken file is reported"
    );
    rig.settle();
    // The broken file is completed on disk, but no event names it: the watcher missed it, or it was written before the watch.
    rig.put("bad.flac", "tone.wav");
    // A change to another file elsewhere in the library is the next library change.
    rig.put("other.flac", "tone.mp3");
    rig.controller
        .handle_command(named(rig.root.join("other.flac"), true));
    assert!(
        rig.wait_for_peaks("bad.flac", 1),
        "the recorded failure was tried again by the unrelated change and now decodes"
    );
    assert_eq!(
        rig.unplayable_updates().len(),
        1,
        "and it was told only once"
    );
}

#[test]
fn a_recorded_failure_that_is_still_broken_is_retried_by_each_change_and_told_once() {
    let mut rig = Rig::new(
        "flow-retry-still-broken",
        &[("good.flac", "tone.flac"), ("bad.flac", "garbage one")],
    );
    rig.open();
    assert!(rig.wait_for(|updates| {
        return updates
            .iter()
            .any(|update| return matches!(update, Update::Unplayable(_)));
    }));
    rig.settle();
    for round in 0..3 {
        rig.put(&format!("extra{round}.flac"), "tone.wav");
        rig.controller
            .handle_command(named(rig.root.join(format!("extra{round}.flac")), true));
        rig.settle();
    }
    assert_eq!(
        rig.unplayable_updates().len(),
        1,
        "told once however often it was retried"
    );
    assert!(
        rig.controller
            .reported_unplayable
            .lock()
            .expect("not poisoned")
            .contains_key(&rig.root.join("bad.flac")),
        "and it stays recorded"
    );
}

#[test]
fn a_recorded_failure_whose_file_was_deleted_is_forgotten() {
    let mut rig = Rig::new(
        "flow-forget-failed",
        &[("good.flac", "tone.flac"), ("bad.flac", "garbage one")],
    );
    rig.open();
    assert!(rig.wait_for(|updates| {
        return updates
            .iter()
            .any(|update| return matches!(update, Update::Unplayable(_)));
    }));
    std::fs::remove_file(rig.root.join("bad.flac")).expect("removed");
    rig.controller
        .handle_command(named(rig.root.join("bad.flac"), true));
    assert!(
        rig.controller
            .reported_unplayable
            .lock()
            .expect("not poisoned")
            .is_empty(),
        "a deleted file is not kept in the set"
    );
}

/// What:
/// `poison` panics while holding `mutex`,
/// leaving the lock poisoned for the refresh path under test.
/// Why:
/// the controller's reported-failure set is the lock that the refresh consults for retries.
fn poison<T>(mutex: &std::sync::Mutex<T>) {
    let poisoned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = mutex.lock().expect("the fresh test mutex is not poisoned");
        panic!("poison the test mutex");
    }));
    assert!(poisoned.is_err(), "the test poisoned the lock");
}

/// What:
/// `measure_updates_for` counts the measure updates that name the given file.
/// Why:
/// a broken file emits a length-only measure each time a refresh retries it.
fn measure_updates_for(
    updates: &[Update],
    name: &str,
) -> usize {
    return updates
        .iter()
        .map(|update| {
            return match update {
                Update::Measures(list) => list
                    .iter()
                    .filter(|(path, _measure)| return path.ends_with(name))
                    .count(),
                _ => 0,
            };
        })
        .sum();
}

#[test]
fn a_reported_broken_file_is_retried_after_the_reported_lock_was_poisoned() {
    let mut rig = Rig::new(
        "flow-poison-retry",
        &[("good.flac", "tone.flac"), ("bad.flac", "garbage")],
    );
    rig.open();
    assert!(
        rig.wait_for(|updates| return updates
            .iter()
            .any(|update| return matches!(update, Update::Unplayable(_)))),
        "the broken file is reported"
    );
    assert!(
        rig.wait_for_peaks("good.flac", 1),
        "the good file is measured before it is replaced"
    );
    rig.settle();
    let before = {
        let updates = rig.updates.lock().expect("the sink is not poisoned");
        measure_updates_for(&updates, "bad.flac")
    };
    poison(&rig.controller.reported_unplayable);
    rig.put("good.flac", "tone.mp3");
    rig.controller
        .handle_command(named(rig.root.join("good.flac"), false));
    assert!(
        rig.wait_for_peaks("good.flac", 2),
        "the changed file is measured"
    );
    rig.settle();
    let after = {
        let updates = rig.updates.lock().expect("the sink is not poisoned");
        measure_updates_for(&updates, "bad.flac")
    };
    assert!(
        after > before,
        "the broken file was retried too; before {before}, after {after}"
    );
}

#[test]
fn a_seek_raises_the_sign_that_what_is_heard_goes_first() {
    let mut rig = Rig::new("flow-heard-first", &[("a.flac", "tone.flac")]);
    rig.open();
    let heard = rig.controller.shared_by_sweeps.turns.heard.clone();
    let before: u64 = heard.times_raised();
    rig.controller
        .handle_command(crate::command::Command::Seek(0.0));
    assert_eq!(heard.times_raised(), before + 1);
    // Paused, no sound is coming, so the readers are let go.
    rig.controller.set_playing(false);
    assert!(!heard.is_raised());
}

#[test]
fn an_opened_folder_is_read_once_also_with_the_watcher() {
    let mut rig = Rig::new("flow-read-once", &[("a.flac", "tone.flac")]);
    // The root and three folders below it.
    for folder in ["one", "two", "two/deeper"] {
        std::fs::create_dir(rig.root.join(folder)).expect("the folder is made");
    }
    rig.put("two/deeper/b.flac", "tone.wav");
    let (told_in, told) = std::sync::mpsc::channel::<Change>();
    rig.controller.watcher = monochromatic_debounced_folder_watch::FolderWatcher::new(
        monochromatic_debounced_folder_watch::IgnoredFolders::NONE,
        move |change| {
            let _heard = told_in.send(change);
        },
    );
    // What: the paths this test made before the watcher began.
    // Why: FSEvents also tells what was made shortly before its stream began; the fixture's own folders and files
    // are real changes and no catch-up, as `a_folder_that_is_read_needs_no_catch_up_and_its_changes_are_told`
    // in package/debounced-folder-watch/core-rust/src/watch_tests.rs records.
    let root = std::fs::canonicalize(&rig.root).expect("the fixture root is canonical");
    let made_before_open = [
        root.clone(),
        root.join("a.flac"),
        root.join("one"),
        root.join("two"),
        root.join("two/deeper"),
        root.join("two/deeper/b.flac"),
    ];
    crate::folder_listing::reset_listing_counts();
    rig.open();
    rig.settle();
    // What the watcher tells goes to the controller, as in the engine, until it is quiet.
    while let Ok(change) = told.recv_timeout(std::time::Duration::from_secs(3)) {
        // What: on a Mac, where the system watches a whole tree at once, a report that names only the test's
        // own fixture made before the open is not handed on.
        // Why: handing it on makes the controller rightly read those folders again; everything else, a
        // `Change::Everything` too, still reaches the controller so a real catch-up walk makes this test red.
        if cfg!(target_os = "macos")
            && matches!(
                &change,
                Change::Paths(paths)
                    if paths.sorted().iter().all(|(path, _)| return made_before_open.contains(path))
            )
        {
            continue;
        }
        rig.controller.handle_command(match change {
            Change::Everything => Command::Rescan,
            paths @ Change::Paths(_) => Command::SourceChanged(paths),
        });
        rig.settle();
    }
    assert_eq!(
        crate::folder_listing::listed_folders(),
        4,
        "each folder was read once"
    );
    rig.put("two/deeper/c.flac", "tone.wav");
    assert!(
        told.recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .is_ok(),
        "a song added in a folder below is told"
    );
}

/// A chosen song that leaves and comes back by Undo is chosen again at its second,
/// paused,
/// even while another song plays.
#[test]
fn undo_chooses_the_chosen_song_again_at_its_stopped_second_paused() {
    let mut rig = Rig::new(
        "flow-undo-chosen",
        &[("a.flac", "seek.flac"), ("b.flac", "seek.flac")],
    );
    let chosen = rig.root.join("a.flac");
    rig.controller.handle_command(Command::OpenRoot {
        root: rig.root.clone(),
        select: Some(chosen.clone()),
        play: true,
    });
    rig.controller.handle_command(Command::Seek(0.5));
    let stored = crate::refresh_test_support::TempTree::new("flow-undo-chosen-store");
    let away = stored.path("a.flac");
    std::fs::rename(&chosen, &away).expect("the chosen song moves to the trash");
    rig.controller.handle_command(named(chosen.clone(), true));
    assert_eq!(rig.controller.queue.current_path(), None);
    assert!(!rig.controller.audio.is_playing());
    // Another song starts playing while the first is in the trash.
    rig.controller.handle_command(Command::SelectIndex(0));
    rig.controller.handle_command(Command::Play);
    assert!(rig.controller.audio.is_playing());
    std::fs::rename(&away, &chosen).expect("Undo puts the song back");
    rig.controller.handle_command(Command::RestoredFromTrash {
        trashed: chosen.clone(),
        restored: chosen.clone(),
    });
    rig.controller.handle_command(named(chosen.clone(), true));
    assert_eq!(rig.controller.queue.current_path(), Some(&chosen));
    assert!(
        !rig.controller.audio.is_playing(),
        "Undo stops the other song"
    );
    assert!(
        rig.controller.source.is_some(),
        "the restored song is loaded"
    );
    assert!((rig.controller.place_to_save() - 0.5).abs() < 0.05);
    rig.controller.handle_command(Command::Play);
    assert!(rig.controller.audio.is_playing());
    assert!((rig.controller.place_to_save() - 0.5).abs() < 0.05);
}

/// A restored song with another name is chosen under that name at its stopped second,
/// paused.
#[test]
fn undo_chooses_a_restored_song_under_its_new_name() {
    let mut rig = Rig::new(
        "flow-undo-renamed",
        &[("a.flac", "seek.flac"), ("b.flac", "tone.wav")],
    );
    let chosen = rig.root.join("a.flac");
    rig.controller.handle_command(Command::OpenRoot {
        root: rig.root.clone(),
        select: Some(chosen.clone()),
        play: false,
    });
    rig.controller.handle_command(Command::Seek(0.5));
    let stored = crate::refresh_test_support::TempTree::new("flow-undo-renamed-store");
    let away = stored.path("a.flac");
    std::fs::rename(&chosen, &away).expect("the chosen song moves to the trash");
    rig.controller.handle_command(named(chosen.clone(), true));
    assert_eq!(rig.controller.queue.current_path(), None);
    let restored = rig.root.join("a-restored.flac");
    std::fs::rename(&away, &restored).expect("Undo puts the song back under another name");
    rig.controller.handle_command(Command::RestoredFromTrash {
        trashed: chosen,
        restored: restored.clone(),
    });
    rig.controller.handle_command(named(restored.clone(), true));
    assert_eq!(rig.controller.queue.current_path(), Some(&restored));
    assert!(!rig.controller.audio.is_playing());
    assert!(rig.controller.source.is_some());
    assert!((rig.controller.place_to_save() - 0.5).abs() < 0.05);
}

/// Undo of a song that was not chosen leaves the playing song,
/// its place and its audio alone.
#[test]
fn undo_of_a_song_that_was_not_chosen_leaves_the_music_alone() {
    let mut rig = Rig::new(
        "flow-undo-other",
        &[("a.flac", "seek.flac"), ("b.flac", "tone.wav")],
    );
    let playing = rig.root.join("a.flac");
    let other = rig.root.join("b.flac");
    rig.controller.handle_command(Command::OpenRoot {
        root: rig.root.clone(),
        select: Some(playing.clone()),
        play: true,
    });
    rig.controller.handle_command(Command::Seek(0.5));
    let stored = crate::refresh_test_support::TempTree::new("flow-undo-other-store");
    let away = stored.path("b.flac");
    std::fs::rename(&other, &away).expect("the other song moves to the trash");
    rig.controller.handle_command(named(other.clone(), true));
    assert_eq!(rig.controller.queue.current_path(), Some(&playing));
    assert!(rig.controller.audio.is_playing());
    std::fs::rename(&away, &other).expect("Undo puts the other song back");
    rig.controller.handle_command(Command::RestoredFromTrash {
        trashed: other.clone(),
        restored: other.clone(),
    });
    rig.controller.handle_command(named(other, true));
    assert_eq!(rig.controller.queue.current_path(), Some(&playing));
    assert!(rig.controller.audio.is_playing());
    assert!((rig.controller.place_to_save() - 0.5).abs() < 0.05);
}
