//! Measurements of the four remaining situations that may grow with the library.
//!
//! What:
//!     a close after an opening and after a rescan,
//!     a look the watcher made stale until it plans on the controller,
//!     the notification's copy of an unreadable list,
//!     and the dropping of the waiting failures when the folder goes away.
//! Why:
//!     each is timed at 1,000 and at 1,000,000 files on a rented machine,
//!     with the small size as the control of the same run.

/// Import the parent module's names,
/// `Controller` among them.
use super::*;
/// Import the messages the window sends.
use crate::command::Command;
/// Import the messages the engine sends the window.
use crate::command::Update;
/// Import the handle of the private level cache.
use crate::peakcache::CacheHandle;
/// Import the throwaway folder of one test.
use crate::refresh_test_support::TempTree;
/// Import the change and dirty-path types the watcher sends.
use monochromatic_debounced_folder_watch::{
    Change,
    DirtyPaths,
};
/// Import the path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the switch and ordering for the sampler thread.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import the shared pointer,
/// lock and condition variable.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
/// Import the clock types.
use std::time::{
    Duration,
    Instant,
};

/// A controller driven as the engine drives it,
/// timing every call into it.
struct Measured {
    /// The controller under test.
    controller: Controller,
    /// The sweep reports on their way back to the controller.
    reports: Arc<Mutex<Vec<crate::sweep_report::SweepReport>>>,
    /// The longest call since the last take.
    longest: Duration,
    /// Which call was the longest.
    by: &'static str,
}

/// An update callback that ignores every update.
fn ignoring_updates(_update: Update) {
    return;
}

/// Launching and driving one controller.
impl Measured {
    /// A controller over folders under `state`,
    /// with `on_update` as its window callback.
    fn launch(
        state: &Path,
        on_update: Box<dyn Fn(Update) + Send>,
    ) -> Measured {
        let mut controller: Controller =
            Controller::new(on_update, None, CacheHandle::open_at(state.join("private")));
        controller.folder_questions.answers_are_polled_in_a_test = true;
        controller.music_folder_test_paths = Some((state.join("app"), state.join("home")));
        let reports: Arc<Mutex<Vec<crate::sweep_report::SweepReport>>> =
            Arc::new(Mutex::new(Vec::new()));
        let sink: Arc<Mutex<Vec<crate::sweep_report::SweepReport>>> = Arc::clone(&reports);
        controller.sweep_sink =
            Arc::new(move |report| return sink.lock().expect("reports").push(report));
        return Measured {
            controller,
            reports,
            longest: Duration::ZERO,
            by: "none",
        };
    }

    /// Time and record one call into the controller.
    fn turn(
        &mut self,
        by: &'static str,
        call: impl FnOnce(&mut Controller),
    ) {
        let started: Instant = Instant::now();
        call(&mut self.controller);
        let took: Duration = started.elapsed();
        if took > self.longest {
            self.longest = took;
            self.by = by;
        }
        return;
    }

    /// One turn of the engine loop's polls.
    fn poll(&mut self) {
        let arrived: Vec<crate::sweep_report::SweepReport> =
            std::mem::take(&mut *self.reports.lock().expect("reports"));
        for report in arrived {
            self.turn("sweep report", |controller| {
                return controller.handle_command(Command::SweepReport(report));
            });
        }
        self.turn("poll events", |controller| {
            let _ = controller.poll_restore_events();
            return;
        });
        self.turn("poll presence", |controller| {
            let _ = controller.poll_folder_presence();
            return;
        });
        self.turn("poll wait", |controller| {
            let _ = controller.poll_folder_wait();
            return;
        });
        self.turn("poll peak", |controller| {
            let _ = controller.poll_pending_peak();
            return;
        });
        return;
    }

    /// Poll until `ready` holds.
    fn until(
        &mut self,
        what: &str,
        ready: impl Fn(&Controller) -> bool,
    ) {
        // A whole large library is opened under this wait, which is long work and not one answer.
        let deadline: Instant = Instant::now() + monochromatic_waiting_in_tests::A_HANG * 3;
        while !ready(&self.controller) {
            self.poll();
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {what}: {} tracks, looks {}, retries {}",
                self.controller.queue.len(),
                self.controller.music_folder_start.integrated_looks,
                self.controller.music_folder_start.look_retries
            );
            std::thread::sleep(Duration::from_millis(2));
        }
        return;
    }

    /// The longest call since the last take.
    fn take(&mut self) -> (Duration, &'static str) {
        let taken: (Duration, &'static str) = (self.longest, self.by);
        self.longest = Duration::ZERO;
        self.by = "none";
        return taken;
    }
}

/// Build a library of `folders` top folders,
/// each with `per_folder` empty audio files in one folder of its own.
fn build_library(
    tree: &TempTree,
    folders: usize,
    per_folder: usize,
) -> PathBuf {
    let root: PathBuf = tree.path("library");
    for folder in 0..folders {
        let dir: PathBuf = root.join(format!("p{folder:06}")).join("s000");
        std::fs::create_dir_all(&dir).expect("folder");
        for file in 0..per_folder {
            std::fs::write(dir.join(format!("t{file:03}.flac")), b"").expect("file");
        }
    }
    return root;
}

/// Measure closing,
/// after an opening and after a rescan when `after_rescan` is true.
fn measure_close(
    label: &str,
    root: &Path,
    tracks: usize,
    tree: &TempTree,
    after_rescan: bool,
) {
    let state: PathBuf = tree.path(&format!("state-close-{label}-{after_rescan}"));
    std::fs::create_dir_all(state.join("home")).expect("home");
    let mut run: Measured = Measured::launch(&state, Box::new(ignoring_updates));
    run.turn("open", |controller| {
        return controller.handle_command(Command::OpenRoot {
            root: root.to_path_buf(),
            select: None,
            play: false,
        });
    });
    run.until("the opening", |controller| {
        return controller.queue.len() == tracks
            && controller.music_folder_start.integrated_looks >= 1;
    });
    let added: PathBuf = root.join("p000000/s000/added.flac");
    if after_rescan {
        std::fs::write(&added, b"").expect("add");
        run.turn("rescan command", |controller| {
            return controller.handle_command(Command::Rescan);
        });
        run.until("the rescan list", |controller| {
            return controller.queue.len() == tracks + 1;
        });
    }
    let _ = run.take();
    let slot: Option<Arc<Mutex<&'static str>>> = run
        .controller
        .music_folder_start
        .library
        .as_ref()
        .map(|library| return library.work_slot_in_a_test());
    let samples: Arc<Mutex<Vec<&'static str>>> = Arc::new(Mutex::new(Vec::new()));
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let sampler_samples: Arc<Mutex<Vec<&'static str>>> = Arc::clone(&samples);
    let sampler_stop: Arc<AtomicBool> = Arc::clone(&stop);
    let sampler: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        let mut previous: &'static str = "";
        while !sampler_stop.load(Ordering::Acquire) {
            if let Some(cell) = slot.as_ref() {
                let work: &'static str = match cell.lock() {
                    Ok(guard) => *guard,
                    Err(_) => "unknown",
                };
                if work != previous {
                    sampler_samples.lock().expect("samples").push(work);
                    previous = work;
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        return;
    });
    let controller: Controller = run.controller;
    let started: Instant = Instant::now();
    controller.close();
    let took: Duration = started.elapsed();
    stop.store(true, Ordering::Release);
    let _ = sampler.join();
    let seen: Vec<&'static str> = samples.lock().expect("samples").clone();
    println!(
        "MEASURE close {label} after_rescan={after_rescan}: close {} ms; worker work seen: {:?}",
        took.as_millis(),
        seen
    );
    if after_rescan {
        let _ = std::fs::remove_file(&added);
    }
    return;
}

/// Measure the look that the watcher makes stale until its last result is planned on the controller.
fn measure_look_plan(
    label: &str,
    root: &Path,
    tracks: usize,
    tree: &TempTree,
) {
    let state: PathBuf = tree.path(&format!("state-look-{label}"));
    std::fs::create_dir_all(state.join("home")).expect("home");
    let mut run: Measured = Measured::launch(&state, Box::new(ignoring_updates));
    run.turn("open", |controller| {
        return controller.handle_command(Command::OpenRoot {
            root: root.to_path_buf(),
            select: None,
            play: false,
        });
    });
    run.until("the opening", |controller| {
        return controller.queue.len() == tracks
            && controller.music_folder_start.integrated_looks >= 1;
    });
    let _ = run.take();
    let gate: Arc<(Mutex<Vec<()>>, Condvar)> = Arc::new((Mutex::new(Vec::new()), Condvar::new()));
    let gate_for_look: Arc<(Mutex<Vec<()>>, Condvar)> = Arc::clone(&gate);
    run.controller.music_folder_start.look_gate = Some(Arc::new(move || {
        let (lock, wake) = &*gate_for_look;
        let mut permits = lock.lock().expect("gate");
        while permits.is_empty() {
            permits = wake.wait(permits).expect("gate wait");
        }
        permits.pop();
        return;
    }));
    let look_root: PathBuf = root.to_path_buf();
    run.turn("begin look", |controller| {
        controller.begin_look(&look_root);
        return;
    });
    for step in 1..=4_usize {
        let added: PathBuf = root.join(format!("p000000/s000/added{step}.flac"));
        std::fs::write(&added, b"").expect("add");
        run.turn("changed command", |controller| {
            return controller.handle_command(Command::SourceChanged(Change::Paths(
                DirtyPaths::single(added.clone(), true),
            )));
        });
        run.until("the plan of the change", |controller| {
            return controller.queue.len() == tracks + step;
        });
        let (lock, wake) = &*gate;
        lock.lock().expect("gate").push(());
        wake.notify_one();
        if step < 4_usize {
            run.until("the retry look", |controller| {
                return controller.music_folder_start.look_retries >= step as u32
                    && controller.music_folder_start.look.is_some();
            });
        } else {
            let _ = run.take();
            run.until("the last look applied", |controller| {
                return controller.music_folder_start.look.is_none()
                    && controller.music_folder_start.look_retry.is_none();
            });
            let cost: (Duration, &'static str) = run.take();
            println!(
                "MEASURE look-plan {label}: longest {} ms ({}) at the look whose watcher reported something",
                cost.0.as_millis(),
                cost.1
            );
        }
    }
    for step in 1..=4_usize {
        let added: PathBuf = root.join(format!("p000000/s000/added{step}.flac"));
        let _ = std::fs::remove_file(&added);
    }
    return;
}

/// Measure the notification's copy of an unreadable list when the engine hands the update over.
fn measure_notification_copy(
    root: &Path,
    tree: &TempTree,
    count: usize,
) {
    let identity: crate::analysis_notification::Identity = crate::analysis_notification::Identity {
        bundle_identifier: "dev.monochromatic.musicplayer".to_string(),
        windows_app_user_model_id: "Monochromatic.MusicPlayer".to_string(),
        icon_file: None,
        desktop_entry: "monochromatic.music-player".to_string(),
        app_name: "Music Player".to_string(),
        app_icon: "multimedia-player".to_string(),
    };
    let config: crate::unplayable_notification::UnplayableConfig =
        crate::unplayable_notification::UnplayableConfig {
            identity,
            #[cfg(target_os = "linux")]
            connect: Box::new(|| {
                return Err(zbus::Error::Failure("measurement has no bus".to_string()));
            }),
        };
    let notifier: crate::unplayable_notification::UnplayableNotifier =
        crate::unplayable_notification::UnplayableNotifier::spawn(config);
    let hearing: crate::unplayable_notification::UnplayableNotifier = notifier.clone();
    let state: PathBuf = tree.path(&format!("state-notify-{count}"));
    std::fs::create_dir_all(state.join("home")).expect("home");
    let mut run: Measured = Measured::launch(
        &state,
        Box::new(move |update: Update| {
            hearing.hear(&update);
            return;
        }),
    );
    let root_path: PathBuf = root.to_path_buf();
    run.controller.source_root = Some(root_path.clone());
    let mut files: Vec<PathBuf> = Vec::with_capacity(count);
    for index in 0..count {
        files.push(root_path.join(format!("p{index:07}.flac")));
    }
    let _ = run.take();
    let report_root: PathBuf = root_path.clone();
    run.turn("unplayable update", move |controller| {
        return controller.handle_command(Command::SweepReport(
            crate::sweep_report::SweepReport::Unplayable {
                root: Some(report_root),
                files,
            },
        ));
    });
    let cost: (Duration, &'static str) = run.take();
    println!(
        "MEASURE notification-copy {count}: longest {} ms ({})",
        cost.0.as_millis(),
        cost.1
    );
    notifier.shutdown();
    return;
}

/// Measure dropping the waiting failures when the folder goes away.
fn measure_folder_gone(
    root: &Path,
    tree: &TempTree,
    count: usize,
) {
    let state: PathBuf = tree.path(&format!("state-gone-{count}"));
    std::fs::create_dir_all(state.join("home")).expect("home");
    let mut run: Measured = Measured::launch(&state, Box::new(ignoring_updates));
    run.controller.source_root = Some(root.to_path_buf());
    let mut waiting: Vec<(PathBuf, Option<u64>)> = Vec::with_capacity(count);
    for index in 0..count {
        waiting.push((root.join(format!("w{index:07}.flac")), None));
    }
    run.controller.waiting_failures.unreadable = waiting;
    let _ = run.take();
    run.turn("folder went away", |controller| {
        controller.folder_went_away();
        return;
    });
    let cost: (Duration, &'static str) = run.take();
    println!(
        "MEASURE folder-gone-drop {count}: longest {} ms ({})",
        cost.0.as_millis(),
        cost.1
    );
    return;
}

/// Measure the four remaining situations at two sizes made by hand.
/// Run with `--run-ignored only --no-capture` in a release build.
/// `MEASURE_CASES` picks them:
/// `close`,
/// `look`,
/// `notification`,
/// `folder-gone`.
/// `MEASURE_SMALL_FOLDERS` and `MEASURE_LARGE_FOLDERS` set the two sizes,
/// ten files each.
#[test]
#[ignore = "measures the last long turns on a rented machine"]
fn measure_the_last_long_turns_of_a_library() {
    crate::sweep_gate::SweepGate::shared().set_paused(true);
    let cases: String = std::env::var("MEASURE_CASES").unwrap_or_else(|_| {
        return "close,look,notification,folder-gone".to_string();
    });
    let small_folders: usize = std::env::var("MEASURE_SMALL_FOLDERS")
        .ok()
        .and_then(|text| return text.parse().ok())
        .unwrap_or(100);
    let large_folders: usize = std::env::var("MEASURE_LARGE_FOLDERS")
        .ok()
        .and_then(|text| return text.parse().ok())
        .unwrap_or(100_000);
    let per_folder: usize = 10;
    for (label, folders) in [("small", small_folders), ("large", large_folders)] {
        if cases.contains("close") || cases.contains("look") {
            let tree: TempTree = TempTree::new(&format!("last-turns-{label}"));
            std::fs::create_dir_all(tree.path("home")).expect("home");
            let root: PathBuf = build_library(&tree, folders, per_folder);
            let tracks: usize = folders * per_folder;
            if cases.contains("close") {
                measure_close(label, &root, tracks, &tree, false);
                measure_close(label, &root, tracks, &tree, true);
            }
            if cases.contains("look") {
                measure_look_plan(label, &root, tracks, &tree);
            }
        }
    }
    let tree_lists: TempTree = TempTree::new("last-turns-lists");
    std::fs::create_dir_all(tree_lists.path("home")).expect("home");
    let root_lists: PathBuf = tree_lists.path("library");
    std::fs::create_dir_all(&root_lists).expect("root");
    if cases.contains("notification") {
        for count in [1_000_usize, 100_000, 1_000_000] {
            measure_notification_copy(&root_lists, &tree_lists, count);
        }
    }
    if cases.contains("folder-gone") {
        for count in [1_000_usize, 100_000, 1_000_000] {
            measure_folder_gone(&root_lists, &tree_lists, count);
        }
    }
    crate::sweep_gate::SweepGate::shared().set_paused(false);
    return;
}
