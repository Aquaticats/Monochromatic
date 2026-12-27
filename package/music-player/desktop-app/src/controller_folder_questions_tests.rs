//! What the player does while the drive does not answer:
//! it plays,
//! skips,
//! pauses,
//! opens another folder and quits,
//! holds one asking thread,
//! and applies the late answer to the queue as it then stands.

use super::*;
use crate::command::Command;
use crate::engine::Engine;
use crate::folder_question::hung_drive::HungDrive;
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
use monochromatic_debounced_folder_watch::DirtyPaths;
use monochromatic_waiting_in_tests::A_HANG;
use std::path::Path;
use std::sync::Mutex;
use std::time::{
    Duration,
    Instant,
};

/// The names the rig's folder starts with.
const NAMES: [&str; 3] = ["a1.flac", "a2.flac", "a3.flac"];

/// Copy the real audio fixture to `path`.
fn put(path: &Path) {
    std::fs::copy("fixture/tone.flac", path).expect("the fixture is copied");
}

/// A folder of three tracks and a controller that has it open and plays the first.
struct Rig {
    tree: TempTree,
    controller: Controller,
    updates: Arc<Mutex<Vec<Update>>>,
}

impl Rig {
    fn new(tag: &str) -> Rig {
        let tree = TempTree::new(tag);
        for name in NAMES {
            put(&tree.path(name));
        }
        let root: PathBuf = tree.root.clone();
        return Rig::open(tree, root);
    }

    /// The same library for a test that takes the opened folder away while a track of it plays.
    /// Windows renames no folder a file in it is open in,
    /// so there the files lie in `drive` and the opened folder is a junction to them,
    /// which can be renamed.
    fn whose_folder_can_go_away(tag: &str) -> Rig {
        if !cfg!(windows) {
            return Rig::new(tag);
        }
        let tree = TempTree::new(tag);
        std::fs::create_dir(tree.root.join("drive")).expect("the folder of the files");
        for name in NAMES {
            put(&tree.path(&format!("drive/{name}")));
        }
        let root: PathBuf = tree.root.join("library");
        crate::folder_rights_and_links_for_tests::link_to(&tree.root.join("drive"), &root);
        return Rig::open(tree, root);
    }

    fn open(
        tree: TempTree,
        root: PathBuf,
    ) -> Rig {
        let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&updates);
        let mut controller = Controller::new(
            Box::new(move |update| sink.lock().expect("the sink is not poisoned").push(update)),
            None,
            CacheHandle::open_degraded(),
        );
        controller.handle_command(Command::OpenRoot {
            root,
            select: None,
            play: true,
        });
        assert!(controller.audio.is_playing(), "the folder opened and plays");
        return Rig {
            tree,
            controller,
            updates,
        };
    }

    fn names(&self) -> Vec<String> {
        return crate::scan_stream::batch_names(
            self.controller
                .source_root
                .as_deref()
                .expect("a folder is open"),
            self.controller.queue.tracks(),
        );
    }

    fn selected(&self) -> Option<PathBuf> {
        return self.controller.queue.current_path().cloned();
    }

    /// Send a command.
    fn send(
        &mut self,
        command: Command,
    ) {
        self.controller.handle_command(command);
    }

    /// Send a command and require that the drive still holds its question when the command returns.
    /// A command that waited for the drive would come back after the stand-in had let the question go.
    fn send_while_the_drive_waits(
        &mut self,
        command: Command,
        drive: &HungDrive,
    ) {
        self.controller.handle_command(command);
        self.wait_for_arrivals(drive, 1);
    }

    /// Poll until `drive` has been asked `count` times and still holds the question closed.
    fn wait_for_arrivals(
        &mut self,
        drive: &HungDrive,
        count: usize,
    ) {
        let deadline = Instant::now() + A_HANG;
        while drive.arrivals() < count {
            assert!(
                Instant::now() < deadline,
                "the drive was not asked {count} times"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(
            drive.waiting() >= 1,
            "the drive had already let the question go"
        );
    }

    /// Apply answers until nothing is out or waiting.
    fn finish(&mut self) {
        let deadline = Instant::now() + A_HANG;
        while self.controller.folder_questions.in_flight.is_some() {
            assert!(Instant::now() < deadline, "the answer did not come");
            self.controller.poll_folder_answers();
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn file_gone(&self) -> usize {
        let updates = self.updates.lock().expect("the sink is not poisoned");
        return updates
            .iter()
            .filter(|update| return matches!(update, Update::FileGone { .. }))
            .count();
    }

    /// Wait until the measurements the opening started on other threads are done.
    /// The count of fingerprint calls is shared by the whole process,
    /// so a reading taken before
    /// this wait also counts the current track's worker and the sweep of the queue.
    fn finish_opening_measurements(&mut self) {
        // The test runs no sound loop, so the heard-first guard the opening raised would keep the sweep asleep.
        self.controller.heard_until_sound = None;
        let deadline = Instant::now() + A_HANG;
        loop {
            self.controller.poll_pending_peak();
            let measured: usize = self
                .controller
                .music_folder_start
                .measured
                .lock()
                .expect("measured")
                .len();
            let current_done: bool = self.controller.pending_peak.is_none();
            if measured >= NAMES.len() && current_done {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "the opening's measurements did not finish"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

/// A change that names one path.
fn named(path: PathBuf) -> Command {
    return Command::SourceChanged(Change::Paths(DirtyPaths::single(path, true)));
}

/// Play,
/// skip,
/// pause and choose while `ask` waits for the drive,
/// then let the drive answer.
fn transport_goes_on_while(
    tag: &str,
    ask: impl Fn(&Path) -> Command,
) {
    let mut rig = Rig::new(tag);
    let drive = HungDrive::hang(&rig.tree.root);
    put(&rig.tree.path("a4.flac"));
    rig.send_while_the_drive_waits(ask(&rig.tree.path("a4.flac")), &drive);
    rig.send_while_the_drive_waits(Command::Next, &drive);
    assert_eq!(
        rig.selected(),
        Some(rig.tree.path("a2.flac")),
        "skipped while waiting"
    );
    rig.send_while_the_drive_waits(Command::Pause, &drive);
    assert!(!rig.controller.audio.is_playing());
    rig.send_while_the_drive_waits(Command::Play, &drive);
    assert!(rig.controller.audio.is_playing());
    rig.send_while_the_drive_waits(Command::SelectIndex(2), &drive);
    assert_eq!(
        rig.names(),
        NAMES,
        "nothing changes before the drive answers"
    );
    drive.release();
    rig.finish();
    assert_eq!(rig.names(), ["a1.flac", "a2.flac", "a3.flac", "a4.flac"]);
    assert_eq!(
        rig.selected(),
        Some(rig.tree.path("a3.flac")),
        "the track chosen meanwhile stays chosen"
    );
}

/// The window makes no names:
/// the list of an opened folder,
/// of an added file and of a removed one each arrive with theirs.
#[test]
fn the_lists_of_an_opened_and_changed_folder_arrive_with_their_names() {
    let mut rig = Rig::new("named-lists");
    put(&rig.tree.path("a4.flac"));
    rig.send(named(rig.tree.path("a4.flac")));
    rig.finish();
    std::fs::remove_file(rig.tree.path("a2.flac")).expect("the track is removed");
    rig.send(Command::Rescan);
    rig.finish();
    let updates = rig.updates.lock().expect("the sink is not poisoned");
    let made: Vec<bool> = updates
        .iter()
        .filter_map(|update| {
            return match update {
                Update::Queue(names)
                | Update::Reconciled {
                    names,
                    ..
                } => Some(names.is_made()),
                _ => None,
            };
        })
        .collect();
    assert!(made.len() >= 3, "three lists were told: {made:?}");
    assert!(
        made.iter().all(|with_names| return *with_names),
        "a list came without names: {made:?}"
    );
}

#[test]
fn transport_goes_on_while_a_rescan_waits_for_the_drive() {
    transport_goes_on_while("hung-rescan", |_added| return Command::Rescan);
}

#[test]
fn transport_goes_on_while_a_refresh_waits_for_the_drive() {
    transport_goes_on_while("hung-refresh", |added| return named(added.to_path_buf()));
}

/// Open another folder while `ask` waits,
/// then let the first drive answer late.
fn another_folder_opens_while(
    tag: &str,
    ask: impl Fn(&Path) -> Command,
) {
    let mut rig = Rig::new(tag);
    let other = TempTree::new(&format!("{tag}-other"));
    put(&other.path("z.flac"));
    let drive = HungDrive::hang(&rig.tree.root);
    put(&rig.tree.path("a4.flac"));
    rig.send_while_the_drive_waits(ask(&rig.tree.path("a4.flac")), &drive);
    rig.send_while_the_drive_waits(
        Command::OpenRoot {
            root: other.root.clone(),
            select: None,
            play: true,
        },
        &drive,
    );
    assert_eq!(rig.names(), ["z.flac"]);
    drive.release();
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        !rig.controller.poll_folder_answers(),
        "no answer of the closed folder arrives"
    );
    assert_eq!(rig.names(), ["z.flac"]);
}

#[test]
fn another_folder_opens_while_a_rescan_waits_and_the_late_answer_changes_nothing() {
    another_folder_opens_while("hung-rescan-switch", |_added| return Command::Rescan);
}

#[test]
fn another_folder_opens_while_a_refresh_waits_and_the_late_answer_changes_nothing() {
    another_folder_opens_while("hung-refresh-switch", |added| {
        return named(added.to_path_buf());
    });
}

#[test]
fn a_hung_drive_holds_one_thread_however_often_the_watcher_reports() {
    let mut rig = Rig::new("hung-pile");
    let drive = HungDrive::hang(&rig.tree.root);
    rig.send_while_the_drive_waits(named(rig.tree.path("a1.flac")), &drive);
    for index in 0..50 {
        let added = rig.tree.path(&format!("a9-{index:02}.flac"));
        put(&added);
        rig.send_while_the_drive_waits(named(added), &drive);
        rig.send_while_the_drive_waits(Command::Rescan, &drive);
    }
    // A short check that nothing is asked again while the one question is out.
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(drive.arrivals(), 1, "one question is out");
    drive.release();
    rig.finish();
    assert_eq!(
        drive.arrivals(),
        2,
        "what came meanwhile was asked once, merged"
    );
    assert_eq!(rig.controller.queue.len(), NAMES.len() + 50);
}

#[test]
fn a_list_that_changed_while_paths_were_planned_is_planned_again() {
    let mut rig = Rig::new("hung-replan");
    let drive = HungDrive::hang(&rig.tree.root);
    put(&rig.tree.path("a4.flac"));
    rig.send_while_the_drive_waits(named(rig.tree.path("a4.flac")), &drive);
    // Another source of the list, as a start's look is, takes a track out of it meanwhile.
    let shorter = vec![rig.tree.path("a1.flac"), rig.tree.path("a3.flac")];
    rig.controller.queue.set_tracks(shorter);
    drive.release();
    rig.finish();
    assert_eq!(drive.arrivals(), 2, "asked again against the new list");
    assert_eq!(rig.names(), ["a1.flac", "a3.flac", "a4.flac"]);
}

#[test]
fn a_playing_track_removed_is_told_when_the_late_answer_comes() {
    // Wine keeps the deleted playing track's name while the decoder holds it open,
    // so the late answer still finds the file on disk.
    if crate::wine_for_tests::runs_under_wine() {
        eprintln!(
            "skipped: under Wine a deleted file the decoder still holds open keeps its name until the handle closes"
        );
        return;
    }
    let mut rig = Rig::new("hung-removed");
    let drive = HungDrive::hang(&rig.tree.root);
    std::fs::remove_file(rig.tree.path("a1.flac")).expect("removed");
    rig.send_while_the_drive_waits(named(rig.tree.path("a1.flac")), &drive);
    assert!(
        rig.controller.audio.is_playing(),
        "the loaded audio goes on until the drive answered"
    );
    drive.release();
    rig.finish();
    assert_eq!(rig.file_gone(), 1);
    assert!(!rig.controller.audio.is_playing());
    assert_eq!(rig.selected(), None);
}

#[test]
fn a_plain_open_waits_for_the_drive_while_the_old_folder_plays() {
    let mut rig = Rig::new("hung-open");
    let other = TempTree::new("hung-open-other");
    put(&other.path("z.flac"));
    let drive = HungDrive::hang(&other.root);
    rig.send_while_the_drive_waits(
        Command::OpenRoot {
            root: other.root.clone(),
            select: None,
            play: false,
        },
        &drive,
    );
    rig.send_while_the_drive_waits(Command::Next, &drive);
    assert_eq!(rig.selected(), Some(rig.tree.path("a2.flac")));
    rig.send_while_the_drive_waits(Command::Pause, &drive);
    rig.send_while_the_drive_waits(named(other.path("z.flac")), &drive);
    drive.release();
    rig.finish();
    assert_eq!(rig.names(), ["z.flac"]);
}

#[test]
fn a_row_chosen_among_a_plain_opens_batches_is_chosen_in_the_new_list() {
    let mut rig = Rig::new("held-row");
    let other = TempTree::new("held-row-other");
    put(&other.path("y.flac"));
    put(&other.path("z.flac"));
    let drive = HungDrive::hang(&other.root);
    rig.send_while_the_drive_waits(
        Command::OpenRoot {
            root: other.root.clone(),
            select: None,
            play: false,
        },
        &drive,
    );
    rig.controller.apply_folder_answer(Answer::Batch {
        first_index: 0,
        names: vec!["y.flac".to_string(), "z.flac".to_string()],
        paths: vec![other.path("y.flac"), other.path("z.flac")],
        walk_waits: false,
    });
    rig.send_while_the_drive_waits(Command::SelectIndex(1), &drive);
    assert_eq!(
        rig.selected(),
        Some(other.path("z.flac")),
        "the shown row is chosen at once, not one of the old list"
    );
    drive.release();
    rig.finish();
    assert_eq!(rig.selected(), Some(other.path("z.flac")));
}

#[test]
fn a_question_about_a_closed_folder_asks_the_drive_nothing_more() {
    let tree = TempTree::new("abandoned");
    let (answers, received) = std::sync::mpsc::channel::<Answer>();
    let reply = Reply {
        known: None,
        answers,
        wake: std::thread::current(),
        abandoned: Arc::new(AtomicBool::new(true)),
    };
    let asked = Asked {
        root: tree.root.clone(),
        question: Question::PlainOpen {
            settled: std::sync::mpsc::channel().0,
        },
        tracks: Arc::default(),
        loaded: None,
        reported: Default::default(),
        device: None,
    };
    ask(asked, &CacheHandle::open_degraded(), &reply);
    assert!(
        received.try_recv().is_err(),
        "nothing was walked or answered"
    );
}

#[test]
fn the_engine_answers_and_quits_while_a_rescan_and_a_refresh_wait() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("hung-quit");
    put(&tree.path("a1.flac"));
    let (updates_in, updates) = std::sync::mpsc::channel::<Update>();
    let engine = Engine::spawn_with_cache_and_audio(
        move |update| {
            let _ = updates_in.send(update);
        },
        CacheHandle::open_degraded(),
        |_worker| {
            return Err(crate::error::PlayerError::Audio(
                "no device in this test".to_string(),
            ));
        },
    );
    let drive = HungDrive::hang(&tree.root);
    engine.send(Command::OpenRoot {
        root: tree.root.clone(),
        select: None,
        play: false,
    });
    engine.send(Command::Rescan);
    engine.send(named(tree.path("a1.flac")));
    engine.send(Command::SetPlaybackMode(
        crate::command::PlaybackMode::Repeat,
    ));
    let deadline = Instant::now() + A_HANG;
    loop {
        match updates.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Update::PlaybackMode(_)) => break,
            Ok(_) => continue,
            Err(error) => panic!("the engine did not answer while the drive hung: {error}"),
        }
    }
    let asked_end = Instant::now() + A_HANG;
    while drive.arrivals() == 0 {
        assert!(Instant::now() < asked_end, "the drive was not asked");
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(
        drive.waiting() >= 1,
        "the drive had already let the question go"
    );
    drop(engine);
    assert!(
        drive.waiting() >= 1,
        "quitting waited for the drive to answer"
    );
}

#[test]
fn a_refresh_sweep_reads_the_listings_off_the_controllers_thread() {
    let mut rig = Rig::new("hung-listings");
    let drive = HungDrive::hang(&rig.tree.root);
    rig.controller
        .request_refresh(crate::refresh_coalescer::Work::Everything);
    let deadline = Instant::now() + A_HANG;
    while drive.listing_reads() == 0 {
        assert!(
            Instant::now() < deadline,
            "the sweep did not reach the drive"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(
        drive.waiting() >= 1,
        "starting a sweep waited for the drive to answer"
    );
    rig.send(Command::Pause);
    assert!(!rig.controller.audio.is_playing());
}

#[test]
fn a_sweeps_failed_files_are_reported_without_asking_the_drive() {
    let mut rig = Rig::new("failed-versions");
    rig.finish_opening_measurements();
    let generation = rig.controller.analysis_generation;
    crate::peakcache::reset_fingerprint_calls();
    rig.send(Command::SweepReport(
        crate::sweep_report::SweepReport::Unreadable {
            generation,
            versions: vec![Some(7)],
            files: vec![rig.tree.path("a2.flac")],
        },
    ));
    assert_eq!(crate::peakcache::fingerprint_calls(), 0);
    let updates = rig.updates.lock().expect("the sink is not poisoned");
    assert!(
        updates
            .iter()
            .any(|update| return matches!(update, Update::Unplayable(_)))
    );
}

#[test]
fn a_file_replaced_while_it_was_measured_carries_no_version() {
    let tree = TempTree::new("replaced-while-measured");
    let track = tree.path("a1.flac");
    put(&track);
    let replaced = track.clone();
    // Runs on the measuring thread between the measurement and its result.
    let replace: crate::sweep_report::MeasureNotify = Arc::new(move |_path, _stamp, _decision| {
        std::fs::write(&replaced, b"other content").expect("the file is replaced");
    });
    let pending = crate::peak_swap::prepare_track_gain(
        &track,
        &CacheHandle::open_degraded(),
        1,
        std::thread::current(),
        Arc::new(AtomicBool::new(false)),
        Some(replace),
    );
    let deadline = Instant::now() + A_HANG;
    loop {
        match pending.try_result() {
            crate::peak_swap::PendingPeakStatus::Ready(result) => {
                assert_eq!(result.fingerprint, None);
                return;
            }
            crate::peak_swap::PendingPeakStatus::Closed => panic!("the measurement gave no result"),
            crate::peak_swap::PendingPeakStatus::Pending => {
                assert!(Instant::now() < deadline, "the measurement did not end");
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
}

/// A restore asks no question of its own,
/// so only the closing of the old folder keeps the late answer out.
#[test]
fn a_restored_folder_drops_the_question_about_the_one_before() {
    let mut rig = Rig::new("hung-restore-switch");
    let other = TempTree::new("hung-restore-switch-other");
    put(&other.path("z.flac"));
    let drive = HungDrive::hang(&rig.tree.root);
    rig.send_while_the_drive_waits(Command::Rescan, &drive);
    rig.send_while_the_drive_waits(
        Command::Restore {
            root: other.root.clone(),
            selected: None,
            position: 0.0,
            playback_mode: crate::command::PlaybackMode::InOrder,
        },
        &drive,
    );
    drive.release();
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        !rig.controller.poll_folder_answers(),
        "no answer of the closed folder arrives"
    );
}

/// Put `added` into the list and take `removed` out of it,
/// as a finished look of the folder does.
fn the_list_changes(
    rig: &mut Rig,
    added: &str,
    removed: &str,
) {
    let root: PathBuf = rig.tree.root.clone();
    let at: usize = rig
        .controller
        .queue
        .position_of_path(&rig.tree.path(removed))
        .expect("listed");
    let plan = crate::change_plan::Plan {
        removed: std::iter::once(at..at + 1).collect(),
        added: vec![rig.tree.path(added)],
        touched: Vec::new(),
    };
    let list = crate::prepared_track_list::PreparedList::edited(
        rig.controller.queue.tracks(),
        &root,
        &plan,
    );
    rig.controller.apply_look_plan(&root, &plan, list);
}

/// The list changes while every walk is out,
/// and a file arrives that only the walk knows of:
/// each walk is used,
/// none is made again,
/// every file is listed at the end and none that is gone.
#[test]
fn a_walk_is_used_although_the_list_changed_meanwhile() {
    let mut rig = Rig::new("walk-newer-list");
    let mut expected: Vec<String> = NAMES
        .iter()
        .map(|name| return (*name).to_string())
        .collect();
    for (round, gone) in NAMES.into_iter().enumerate() {
        let drive = HungDrive::hang(&rig.tree.root);
        rig.send_while_the_drive_waits(Command::Rescan, &drive);
        let seen_by_both = format!("b{round}.flac");
        let seen_by_the_walk = format!("c{round}.flac");
        put(&rig.tree.path(&seen_by_both));
        put(&rig.tree.path(&seen_by_the_walk));
        std::fs::remove_file(rig.tree.path(gone)).expect("removed");
        the_list_changes(&mut rig, &seen_by_both, gone);
        drive.release();
        rig.finish();
        assert_eq!(
            drive.arrivals(),
            1,
            "round {round}: the folder was walked once"
        );
        expected.retain(|name| return name != gone);
        expected.push(seen_by_both);
        expected.push(seen_by_the_walk);
        expected.sort();
        assert_eq!(rig.names(), expected, "round {round}");
    }
}

/// A report of many unreadable files is not looked through by the controller,
/// and the person is told the same:
/// one message naming every file,
/// once.
#[test]
fn many_unreadable_files_are_sorted_out_away_from_the_controller_and_told_once() {
    let mut rig = Rig::new("many-unreadable");
    let reports: Arc<Mutex<Vec<crate::sweep_report::SweepReport>>> = Arc::default();
    let sink = Arc::clone(&reports);
    rig.controller.sweep_sink = Arc::new(move |report| sink.lock().expect("reports").push(report));
    let files: Vec<PathBuf> = (0..3000)
        .map(|index| return rig.tree.path(&format!("x{index:04}.flac")))
        .collect();
    let told = |asked: &Rig| {
        let updates = asked.updates.lock().expect("the sink is not poisoned");
        return updates
            .iter()
            .filter_map(|update| {
                return match update {
                    Update::Unplayable(paths) => Some(paths.len()),
                    _ => None,
                };
            })
            .collect::<Vec<usize>>();
    };
    let _ = crate::walked::taken();
    rig.send(Command::SweepReport(
        crate::sweep_report::SweepReport::Unreadable {
            generation: rig.controller.analysis_generation,
            versions: vec![None; files.len()],
            files: files.clone(),
        },
    ));
    assert_eq!(
        crate::walked::taken(),
        0,
        "the controller went through the files"
    );
    // The report of the many files is sorted out on another thread and comes back through the sink.
    let sort_end = Instant::now() + A_HANG;
    let back = loop {
        let taken = std::mem::take(&mut *reports.lock().expect("reports"));
        if !taken.is_empty() {
            break taken;
        }
        assert!(
            Instant::now() < sort_end,
            "the sorted-out report did not come back"
        );
        std::thread::sleep(Duration::from_millis(1));
    };
    assert_eq!(back.len(), 1, "one report names every file");
    for report in back {
        rig.send(Command::SweepReport(report));
    }
    // The same files reported again are not told a second time.
    rig.send(Command::SweepReport(
        crate::sweep_report::SweepReport::Unreadable {
            generation: rig.controller.analysis_generation,
            versions: vec![None; files.len()],
            files: files.clone(),
        },
    ));
    assert_eq!(
        crate::walked::taken(),
        0,
        "the controller went through the files again"
    );
    // A short wait for what must not come:
    // whatever the second report brings back is applied, and it tells nobody anything.
    std::thread::sleep(Duration::from_millis(500));
    let back_again = std::mem::take(&mut *reports.lock().expect("reports"));
    for report in back_again {
        rig.send(Command::SweepReport(report));
    }
    assert_eq!(told(&rig), [files.len()]);
}

/// The notification takes the engine's list of unreadable files without copying it on the controller.
#[test]
fn unreadable_files_reach_the_notification_without_a_copy_on_the_controller() {
    let identity: crate::analysis_notification::Identity = crate::analysis_notification::Identity {
        bundle_identifier: "dev.monochromatic.musicplayer".to_string(),
        windows_app_user_model_id: "Monochromatic.MusicPlayer".to_string(),
        icon_file: None,
        desktop_entry: "monochromatic.music-player".to_string(),
        app_name: "Music Player".to_string(),
        app_icon: "multimedia-player".to_string(),
    };
    let notifier: crate::unplayable_notification::UnplayableNotifier =
        crate::unplayable_notification::UnplayableNotifier::spawn(
            crate::unplayable_notification::UnplayableConfig {
                identity,
                #[cfg(target_os = "linux")]
                connect: Box::new(|| {
                    return Err(zbus::Error::Failure("the test has no bus".to_string()));
                }),
            },
        );
    let hearing: crate::unplayable_notification::UnplayableNotifier = notifier.clone();
    let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
    let sink: Arc<Mutex<Vec<Update>>> = Arc::clone(&updates);
    let mut controller: Controller = Controller::new(
        Box::new(move |update: Update| {
            hearing.hear(&update);
            sink.lock().expect("the sink is not poisoned").push(update);
            return;
        }),
        None,
        CacheHandle::open_degraded(),
    );
    let tree = TempTree::new("many-unreadable-notice");
    let root: PathBuf = tree.root.clone();
    controller.source_root = Some(root.clone());
    let files: Vec<PathBuf> = (0..50)
        .map(|index| return root.join(format!("x{index:02}.flac")))
        .collect();
    let _ = crate::walked::taken();
    controller.handle_command(Command::SweepReport(
        crate::sweep_report::SweepReport::Unplayable {
            root: Some(root),
            files,
        },
    ));
    assert_eq!(
        crate::walked::taken(),
        0,
        "the controller copied the files for the notification"
    );
    let told: Vec<usize> = updates
        .lock()
        .expect("the sink is not poisoned")
        .iter()
        .filter_map(|update| {
            return match update {
                Update::Unplayable(paths) => Some(paths.len()),
                _ => None,
            };
        })
        .collect();
    assert_eq!(told, [50], "the window still got the list");
    notifier.shutdown();
}

/// Asking the drive what changed does not copy the failed files on the controller.
#[test]
fn a_question_does_not_copy_the_failed_files_on_the_controller() {
    let mut rig = Rig::new("many-failed");
    for index in 0..50 {
        let broken = rig.tree.path(&format!("x{index:02}.flac"));
        rig.controller
            .reported_unplayable
            .lock()
            .expect("reported")
            .insert(broken, None);
    }
    put(&rig.tree.path("x00.flac"));
    let _ = crate::walked::taken();
    rig.send(named(rig.tree.path("a1.flac")));
    rig.finish();
    assert_eq!(
        crate::walked::taken(),
        0,
        "the controller went through the failed files"
    );
    let left: Vec<PathBuf> = rig
        .controller
        .reported_unplayable
        .lock()
        .expect("reported")
        .keys()
        .cloned()
        .collect();
    assert_eq!(
        left,
        [rig.tree.path("x00.flac")],
        "the files that are gone are forgotten"
    );
}

/// A walk compared with a newer list is left unapplied when the folder went away while it was compared.
#[test]
fn a_walk_compared_with_a_newer_list_is_not_applied_to_a_folder_that_is_gone() {
    let mut rig = Rig::whose_folder_can_go_away("walk-newer-gone");
    let root: PathBuf = rig
        .controller
        .source_root
        .clone()
        .expect("a folder is open");
    let older = crate::folder_question::relist(Arc::default(), &root, Vec::new(), &[]);
    let away: PathBuf = root.with_extension("away");
    std::fs::rename(&root, &away).expect("the folder goes away");
    rig.controller
        .apply_walk(older, Vec::new(), Vec::new(), Default::default());
    rig.finish();
    std::fs::rename(&away, &root).expect("the folder is put back for the tree's removal");
    assert!(
        rig.controller.music_folder_start.folder_gone,
        "the walk was taken for a folder that is there"
    );
    assert_eq!(rig.names(), NAMES, "the list stays");
}

/// A sorted-out report that arrives when the folder is away tells nobody and keeps no record.
#[test]
fn unreadable_files_sorted_out_after_the_folder_went_away_are_forgotten_and_not_told() {
    let mut rig = Rig::new("unreadable-gone");
    let file: PathBuf = rig.tree.path("a2.flac");
    rig.controller
        .reported_unplayable
        .lock()
        .expect("reported")
        .insert(file.clone(), Some(1));
    rig.controller.music_folder_start.folder_gone = true;
    let root: Option<PathBuf> = rig.controller.source_root.clone();
    rig.send(Command::SweepReport(
        crate::sweep_report::SweepReport::Unplayable {
            root,
            files: vec![file],
        },
    ));
    let deadline = Instant::now() + A_HANG;
    while !rig
        .controller
        .reported_unplayable
        .lock()
        .expect("reported")
        .is_empty()
    {
        assert!(Instant::now() < deadline, "the record stayed");
        std::thread::sleep(Duration::from_millis(1));
    }
    let updates = rig.updates.lock().expect("the sink is not poisoned");
    assert!(
        !updates
            .iter()
            .any(|update| return matches!(update, Update::Unplayable(_)))
    );
}
