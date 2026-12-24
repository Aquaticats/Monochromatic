//! What the player does while the drive does not answer:
//! it plays,
//! skips,
//! pauses,
//! opens another folder and quits,
//! holds one asking thread,
//! and applies the late answer to the queue as it then stands.

use super::*;
use crate::change_set::DirtyPaths;
use crate::command::Command;
use crate::engine::Engine;
use crate::folder_question::hung_drive::HungDrive;
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Longest a command may take while the drive is silent;
/// well below the stand-in's longest hang,
/// so a command that waits for the drive fails here.
const PROMPT: Duration = Duration::from_secs(5);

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
        let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&updates);
        let mut controller = Controller::new(
            Box::new(move |update| sink.lock().expect("the sink is not poisoned").push(update)),
            None,
            CacheHandle::open_degraded(),
        );
        controller.handle_command(Command::OpenRoot { root: tree.root.clone(), select: None, play: true });
        assert!(controller.playing, "the folder opened and plays");
        return Rig { tree, controller, updates };
    }

    fn names(&self) -> Vec<String> {
        return crate::scan_stream::batch_names(
            self.controller.source_root.as_deref().expect("a folder is open"),
            self.controller.queue.tracks(),
        );
    }

    fn selected(&self) -> Option<PathBuf> {
        return self.controller.queue.current_path().cloned();
    }

    /// Send a command and require that it did not wait for the drive.
    fn send(&mut self, command: Command) {
        let started = Instant::now();
        self.controller.handle_command(command);
        assert!(started.elapsed() < PROMPT, "a command waited for the drive");
    }

    /// Poll until `drive` has been asked `count` times.
    fn wait_for_arrivals(&mut self, drive: &HungDrive, count: usize) {
        let deadline = Instant::now() + PROMPT;
        while drive.arrivals() < count {
            assert!(Instant::now() < deadline, "the drive was not asked {count} times");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Apply answers until nothing is out or waiting.
    fn finish(&mut self) {
        let deadline = Instant::now() + PROMPT;
        while self.controller.folder_questions.in_flight.is_some() {
            assert!(Instant::now() < deadline, "the answer did not come");
            self.controller.poll_folder_answers();
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn file_gone(&self) -> usize {
        let updates = self.updates.lock().expect("the sink is not poisoned");
        return updates.iter().filter(|update| return matches!(update, Update::FileGone { .. })).count();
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
fn transport_goes_on_while(tag: &str, ask: impl Fn(&Path) -> Command) {
    let mut rig = Rig::new(tag);
    let drive = HungDrive::hang(&rig.tree.root);
    put(&rig.tree.path("a4.flac"));
    rig.send(ask(&rig.tree.path("a4.flac")));
    rig.wait_for_arrivals(&drive, 1);
    rig.send(Command::Next);
    assert_eq!(rig.selected(), Some(rig.tree.path("a2.flac")), "skipped while waiting");
    rig.send(Command::Pause);
    assert!(!rig.controller.playing);
    rig.send(Command::Play);
    assert!(rig.controller.playing);
    rig.send(Command::SelectIndex(2));
    assert_eq!(rig.names(), NAMES, "nothing changes before the drive answers");
    drive.release();
    rig.finish();
    assert_eq!(rig.names(), ["a1.flac", "a2.flac", "a3.flac", "a4.flac"]);
    assert_eq!(rig.selected(), Some(rig.tree.path("a3.flac")), "the track chosen meanwhile stays chosen");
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
fn another_folder_opens_while(tag: &str, ask: impl Fn(&Path) -> Command) {
    let mut rig = Rig::new(tag);
    let other = TempTree::new(&format!("{tag}-other"));
    put(&other.path("z.flac"));
    let drive = HungDrive::hang(&rig.tree.root);
    put(&rig.tree.path("a4.flac"));
    rig.send(ask(&rig.tree.path("a4.flac")));
    rig.wait_for_arrivals(&drive, 1);
    rig.send(Command::OpenRoot { root: other.root.clone(), select: None, play: true });
    assert_eq!(rig.names(), ["z.flac"]);
    drive.release();
    std::thread::sleep(Duration::from_millis(200));
    assert!(!rig.controller.poll_folder_answers(), "no answer of the closed folder arrives");
    assert_eq!(rig.names(), ["z.flac"]);
}

#[test]
fn another_folder_opens_while_a_rescan_waits_and_the_late_answer_changes_nothing() {
    another_folder_opens_while("hung-rescan-switch", |_added| return Command::Rescan);
}

#[test]
fn another_folder_opens_while_a_refresh_waits_and_the_late_answer_changes_nothing() {
    another_folder_opens_while("hung-refresh-switch", |added| return named(added.to_path_buf()));
}

#[test]
fn a_hung_drive_holds_one_thread_however_often_the_watcher_reports() {
    let mut rig = Rig::new("hung-pile");
    let drive = HungDrive::hang(&rig.tree.root);
    rig.send(named(rig.tree.path("a1.flac")));
    rig.wait_for_arrivals(&drive, 1);
    for index in 0..50 {
        let added = rig.tree.path(&format!("a9-{index:02}.flac"));
        put(&added);
        rig.send(named(added));
        rig.send(Command::Rescan);
    }
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(drive.arrivals(), 1, "one question is out");
    drive.release();
    rig.finish();
    assert_eq!(drive.arrivals(), 2, "what came meanwhile was asked once, merged");
    assert_eq!(rig.controller.queue.len(), NAMES.len() + 50);
}

#[test]
fn a_list_that_changed_while_paths_were_planned_is_planned_again() {
    let mut rig = Rig::new("hung-replan");
    let drive = HungDrive::hang(&rig.tree.root);
    put(&rig.tree.path("a4.flac"));
    rig.send(named(rig.tree.path("a4.flac")));
    rig.wait_for_arrivals(&drive, 1);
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
    let mut rig = Rig::new("hung-removed");
    let drive = HungDrive::hang(&rig.tree.root);
    std::fs::remove_file(rig.tree.path("a1.flac")).expect("removed");
    rig.send(named(rig.tree.path("a1.flac")));
    assert!(rig.controller.playing, "the loaded audio goes on until the drive answered");
    drive.release();
    rig.finish();
    assert_eq!(rig.file_gone(), 1);
    assert!(!rig.controller.playing);
    assert_eq!(rig.selected(), None);
}

#[test]
fn a_plain_open_waits_for_the_drive_while_the_old_folder_plays() {
    let mut rig = Rig::new("hung-open");
    let other = TempTree::new("hung-open-other");
    put(&other.path("z.flac"));
    let drive = HungDrive::hang(&other.root);
    rig.send(Command::OpenRoot { root: other.root.clone(), select: None, play: false });
    rig.send(Command::Next);
    assert_eq!(rig.selected(), Some(rig.tree.path("a2.flac")));
    rig.send(Command::Pause);
    rig.send(named(other.path("z.flac")));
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
    rig.send(Command::OpenRoot { root: other.root.clone(), select: None, play: false });
    rig.controller.apply_folder_answer(Answer::Batch { first_index: 0, names: vec!["y.flac".to_string()] });
    rig.send(Command::SelectIndex(1));
    assert_eq!(rig.selected(), Some(rig.tree.path("a1.flac")), "the old list is not chosen in");
    drive.release();
    rig.finish();
    assert_eq!(rig.selected(), Some(other.path("z.flac")));
}

#[test]
fn a_question_about_a_closed_folder_asks_the_drive_nothing_more() {
    let tree = TempTree::new("abandoned");
    let (answers, received) = std::sync::mpsc::channel::<Answer>();
    let reply = Reply {
        answers,
        wake: std::thread::current(),
        abandoned: Arc::new(AtomicBool::new(true)),
    };
    let asked = Asked {
        root: tree.root.clone(),
        question: Question::PlainOpen,
        tracks: Arc::default(),
        loaded: None,
        reported: Vec::new(),
        device: None,
    };
    ask(asked, &CacheHandle::open_degraded(), &reply);
    assert!(received.try_recv().is_err(), "nothing was walked or answered");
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
        |_worker| return Err(crate::error::PlayerError::Audio("no device in this test".to_string())),
    );
    let _drive = HungDrive::hang(&tree.root);
    engine.send(Command::OpenRoot { root: tree.root.clone(), select: None, play: false });
    engine.send(Command::Rescan);
    engine.send(named(tree.path("a1.flac")));
    engine.send(Command::SetVolume(0.25));
    let deadline = Instant::now() + PROMPT;
    loop {
        match updates.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Update::Volume(_)) => break,
            Ok(_) => continue,
            Err(error) => panic!("the engine did not answer while the drive hung: {error}"),
        }
    }
    let started = Instant::now();
    drop(engine);
    assert!(started.elapsed() < PROMPT, "quitting waited for the drive");
}

#[test]
fn a_refresh_sweep_reads_the_listings_off_the_controllers_thread() {
    let mut rig = Rig::new("hung-listings");
    let drive = HungDrive::hang(&rig.tree.root);
    let started = Instant::now();
    rig.controller.request_refresh(crate::refresh_coalescer::Work::Everything);
    assert!(started.elapsed() < PROMPT, "starting a sweep waited for the drive");
    let deadline = Instant::now() + PROMPT;
    while drive.listing_reads() == 0 {
        assert!(Instant::now() < deadline, "the sweep did not reach the drive");
        std::thread::sleep(Duration::from_millis(1));
    }
    rig.send(Command::Pause);
    assert!(!rig.controller.playing);
}

#[test]
fn a_sweeps_failed_files_are_reported_without_asking_the_drive() {
    let mut rig = Rig::new("failed-versions");
    let generation = rig.controller.analysis_generation;
    crate::peakcache::reset_fingerprint_calls();
    rig.send(Command::SweepReport(crate::sweep_report::SweepReport::Unreadable {
        generation,
        versions: vec![Some(7)],
        files: vec![rig.tree.path("a2.flac")],
    }));
    assert_eq!(crate::peakcache::fingerprint_calls(), 0);
    let updates = rig.updates.lock().expect("the sink is not poisoned");
    assert!(updates.iter().any(|update| return matches!(update, Update::Unplayable(_))));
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
    let deadline = Instant::now() + PROMPT;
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
    rig.send(Command::Rescan);
    rig.wait_for_arrivals(&drive, 1);
    rig.send(Command::Restore {
        root: other.root.clone(),
        selected: None,
        position: 0.0,
        volume: 1.0,
        playback_mode: crate::command::PlaybackMode::InOrder,
    });
    drive.release();
    std::thread::sleep(Duration::from_millis(200));
    assert!(!rig.controller.poll_folder_answers(), "no answer of the closed folder arrives");
}
