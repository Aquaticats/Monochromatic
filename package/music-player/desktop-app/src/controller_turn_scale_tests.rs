//! How long one step of the controller takes,
//! and how many tracks it walks through,
//! in a larger library
//!
//! What:
//!     one controller is driven through a first opening,
//!     a restart,
//!     a rescan,
//!     a change the watcher reports,
//!     a replacement of the list while a page is chosen and a close,
//!     and every single call into it is timed and counted on its own.
//! Why:
//!     the controller's thread also fills the ring the sound plays from,
//!     so no call may grow with the library.

/// What:
/// the parent module's names,
/// `Controller` among them.
/// Why:
/// the driver calls the controller's own methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as parent from './controller_music_folder';
/// ```
use super::*;
/// What:
/// the messages the window sends to the controller.
/// Why:
/// the driver sends the same ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from './command';
/// ```
use crate::command::Command;
/// What:
/// the handle of the private level cache.
/// Why:
/// each controller gets one over a folder of the test's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheHandle } from './peakcache';
/// ```
use crate::peakcache::CacheHandle;
/// What:
/// `Change` and `DirtyPaths` describe what the watcher saw change.
/// Why:
/// the driver reports a new file as the watcher would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Change, DirtyPaths } from 'monochromatic-debounced-folder-watch';
/// ```
use monochromatic_debounced_folder_watch::{
    Change,
    DirtyPaths,
};
/// What:
/// `Arc` is a shared pointer and `Mutex` a lock around a value.
/// Why:
/// the sweep threads hand their reports to the test through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: const reports: SweepReport[] = [];
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// What:
/// `Duration` is a span of time and `Instant` a reading of a clock that only goes forward.
/// Why:
/// each call is timed,
/// and a wait has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now()
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What one situation cost:
/// the longest single call and the most tracks one call walked through.
#[derive(Clone, Copy, Debug, Default)]
struct Cost {
    /// The longest single call into the controller.
    longest: Duration,
    /// The most tracks one single call walked through.
    walked: u64,
    /// Which call was the longest.
    by: &'static str,
}

/// The name of a sweep report's kind,
/// so the measurement says which one was slow.
fn kind_of(report: &crate::sweep_report::SweepReport) -> &'static str {
    use crate::sweep_report::SweepReport;
    return match report {
        SweepReport::Peeked {
            ..
        } => "sweep report: peeked",
        SweepReport::Measures {
            ..
        } => "sweep report: measures",
        SweepReport::Progress {
            ..
        } => "sweep report: progress",
        SweepReport::Unreadable {
            ..
        } => "sweep report: unreadable files",
        SweepReport::RefreshDone {
            ..
        } => "sweep report: refresh done",
        SweepReport::Unplayable {
            ..
        } => "sweep report: unplayable files",
    };
}

/// One controller,
/// the sweep reports on their way to it,
/// and the cost counted since the last reset.
struct Driven {
    /// The controller under test.
    controller: Controller,
    /// Reports of sweep threads,
    /// handed back as the engine does.
    reports: Arc<Mutex<Vec<crate::sweep_report::SweepReport>>>,
    /// The cost of the situation at hand.
    cost: Cost,
}

impl Driven {
    /// A controller as the engine makes one at a launch,
    /// over folders under `state`.
    fn launch(state: &Path) -> Driven {
        let mut controller: Controller = Controller::new(
            Box::new(|_update| {}),
            None,
            CacheHandle::open_at(state.join("private")),
        );
        // Every answer is polled and timed like the engine's own turns.
        controller.folder_questions.answers_are_polled_in_a_test = true;
        controller.music_folder_test_paths = Some((state.join("app"), state.join("home")));
        let reports: Arc<Mutex<Vec<crate::sweep_report::SweepReport>>> =
            Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&reports);
        controller.sweep_sink = Arc::new(move |report| sink.lock().expect("reports").push(report));
        return Driven {
            controller,
            reports,
            cost: Cost::default(),
        };
    }

    /// Time and count one call into the controller.
    fn turn(
        &mut self,
        by: &'static str,
        call: impl FnOnce(&mut Controller),
    ) {
        let _ = crate::walked::taken();
        let started: Instant = Instant::now();
        call(&mut self.controller);
        let took: Duration = started.elapsed();
        if took > self.cost.longest {
            self.cost.longest = took;
            self.cost.by = by;
        }
        self.cost.walked = self.cost.walked.max(crate::walked::taken());
    }

    /// Poll as the engine does until the list holds `tracks` tracks and `looks` looks were taken in.
    fn until(
        &mut self,
        what: &str,
        tracks: usize,
        looks: u64,
    ) {
        // A whole large library is opened under this wait, which is long work and not one answer.
        let deadline: Instant = Instant::now() + monochromatic_waiting_in_tests::A_HANG * 3;
        loop {
            let arrived = std::mem::take(&mut *self.reports.lock().expect("reports"));
            for report in arrived {
                self.turn(kind_of(&report), |controller| {
                    controller.handle_command(Command::SweepReport(report))
                });
            }
            self.turn("poll events", |controller| {
                controller.poll_restore_events();
            });
            self.turn("poll peak", |controller| {
                controller.poll_pending_peak();
            });
            if self.controller.queue.len() == tracks
                && self.controller.music_folder_start.integrated_looks >= looks
            {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {what}: {} tracks",
                self.controller.queue.len()
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// The cost since the last call of this,
    /// and start again.
    fn taken(&mut self) -> Cost {
        return std::mem::take(&mut self.cost);
    }
}

/// Drive the six situations over the library at `root`,
/// which holds `tracks` audio files
/// and a folder `p0000` whose first file is `p0000/s000/t000.flac`.
/// The files it adds are removed again.
fn six_situations(
    root: &Path,
    state: &Path,
    tracks: usize,
    page: usize,
) -> Vec<(&'static str, Cost)> {
    let _ = crate::session::disposable_session_path();
    std::fs::create_dir_all(state.join("home")).expect("home");
    let mut costs: Vec<(&'static str, Cost)> = Vec::new();
    let selected: PathBuf = root.join("p0000/s000/t000.flac");

    let mut first: Driven = Driven::launch(state);
    first.turn("open", |controller| {
        controller.handle_command(Command::OpenRoot {
            root: root.to_path_buf(),
            select: None,
            play: false,
        })
    });
    first.until("the first opening", tracks, 1);
    costs.push(("first opening", first.taken()));
    let at: usize = first
        .controller
        .queue
        .position_of_path(&selected)
        .expect("listed");
    first.controller.handle_command(Command::SelectIndex(at));
    first.controller.handle_command(Command::WindowLostFront);
    first.controller.close();

    let mut second: Driven = Driven::launch(state);
    second.turn("restore command", |controller| {
        controller.handle_command(Command::Restore {
            root: root.to_path_buf(),
            selected: Some(selected.clone()),
            position: 0.0,
            playback_mode: PlaybackMode::InOrder,
        });
    });
    second.until("the restart", tracks, 1);
    costs.push(("restart", second.taken()));
    let chosen: usize = second
        .controller
        .queue
        .position_of_path(&selected)
        .expect("listed");
    second
        .controller
        .handle_command(Command::SelectIndex(chosen));
    second
        .controller
        .handle_command(Command::SetPageScope((chosen..chosen + page).collect()));

    let added: PathBuf = root.join("p0000/s000/t900.flac");
    std::fs::write(&added, b"").expect("add");
    second.turn("rescan command", |controller| {
        controller.handle_command(Command::Rescan)
    });
    second.until("the rescan", tracks + 1, 1);
    costs.push(("rescan", second.taken()));

    let reported: PathBuf = root.join("p0000/s000/t901.flac");
    std::fs::write(&reported, b"").expect("add");
    let change: Change = Change::Paths(DirtyPaths::single(reported.clone(), true));
    second.turn("changed command", |controller| {
        controller.handle_command(Command::SourceChanged(change))
    });
    second.until("the watcher's change", tracks + 2, 1);
    costs.push(("watcher change", second.taken()));

    std::fs::remove_file(&added).expect("remove");
    second.turn("rescan command", |controller| {
        controller.handle_command(Command::Rescan)
    });
    second.until("the replacement", tracks + 1, 1);
    costs.push(("replacing the list with a page chosen", second.taken()));

    let _ = crate::walked::taken();
    let started: Instant = Instant::now();
    second.controller.close();
    costs.push((
        "closing",
        Cost {
            longest: started.elapsed(),
            walked: crate::walked::taken(),
            by: "close",
        },
    ));
    std::fs::remove_file(&reported).expect("remove");
    return costs;
}

/// A library of `folders` top folders,
/// each with twenty empty audio files in one folder of its own,
/// driven through the six situations.
fn situations_over(folders: usize) -> Vec<(&'static str, Cost)> {
    let tree = crate::refresh_test_support::TempTree::new("turn-count");
    let root: PathBuf = tree.path("library");
    for folder in 0..folders {
        let dir: PathBuf = root.join(format!("p{folder:04}/s000"));
        std::fs::create_dir_all(&dir).expect("folder");
        for file in 0..20 {
            std::fs::write(dir.join(format!("t{file:03}.flac")), b"").expect("file");
        }
    }
    // The track that is selected has to decode.
    std::fs::copy("fixture/tone.flac", root.join("p0000/s000/t000.flac")).expect("fixture");
    return six_situations(&root, &tree.path("state"), folders * 20, 20);
}

/// No call into the controller walks more tracks in a library eight times as large.
#[test]
fn no_turn_of_the_controller_walks_more_in_a_larger_library() {
    let small = situations_over(5);
    let large = situations_over(40);
    let walked = |costs: &[(&'static str, Cost)]| {
        return costs
            .iter()
            .map(|(what, cost)| return (*what, cost.walked))
            .collect::<Vec<_>>();
    };
    assert_eq!(
        walked(&large),
        walked(&small),
        "a turn grew with the library; large first, small second"
    );
}

/// Measure a tree made by hand:
/// `TURN_TREE` names the library,
/// `TURN_TRACKS` its count of files,
/// `TURN_STATE` a folder for the app's own files.
/// Run with `--run-ignored only --no-capture` in a release build.
#[test]
#[ignore = "measures a tree of files made by hand"]
fn measure_the_turns_of_a_tree() {
    let root: PathBuf = PathBuf::from(std::env::var_os("TURN_TREE").expect("TURN_TREE"));
    let state: PathBuf = PathBuf::from(std::env::var_os("TURN_STATE").expect("TURN_STATE"));
    let tracks: usize = std::env::var("TURN_TRACKS")
        .expect("TURN_TRACKS")
        .parse()
        .expect("a count");
    for (what, cost) in six_situations(&root, &state, tracks, 1000) {
        println!(
            "TURN {what}: longest {} ms, walked {} ({})",
            cost.longest.as_millis(),
            cost.walked,
            cost.by
        );
    }
}
