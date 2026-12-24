//! What the private cache is touched by while the music folder can hold the levels,
//! and what it gets once the folder cannot.

/// Import everything the parent module imports,
/// the controller among it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * from './controller_music_folder';
/// ```
use super::*;
/// Import the command and update types the controller speaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command, Update } from './command';
/// ```
use crate::command::{Command, Update};
/// Import the seam that lets a test refuse writes to the music folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DesktopTestHooks } from './music_folder_library_service';
/// ```
use crate::music_folder_library_service::DesktopTestHooks;
/// Import the private cache's handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheHandle } from './peakcache';
/// ```
use crate::peakcache::CacheHandle;
/// Import the throwaway folder of one test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TempTree } from './refresh_test_support';
/// ```
use crate::refresh_test_support::TempTree;
/// Import the shared flags and counters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: plain variables are shared between closures.
/// ```
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
/// Import the lock around the recorded updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TypeScript runs one thread.
/// ```
use std::sync::Mutex;
/// Import the time types of a bounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Date.now()` and numbers of milliseconds.
/// ```
use std::time::{Duration, Instant};

/// One test's folders,
/// its counter of keystore questions and the switch that refuses writes.
struct Rig {
    /// The throwaway folder everything stands in.
    tree: TempTree,
    /// How often any cache of this test asked the keystore.
    asks: Arc<AtomicUsize>,
    /// While set,
    /// every write to the music folder is refused.
    refused: Arc<AtomicBool>,
}

/// One controller of a rig with the updates it sent.
struct Run {
    /// The controller under test.
    controller: Controller,
    /// Everything it told the window.
    updates: Arc<Mutex<Vec<Update>>>,
    /// What the measuring sweeps reported and the controller has not read yet.
    reports: Arc<Mutex<Vec<crate::sweep_report::SweepReport>>>,
}

/// Building a rig and its controllers.
impl Rig {
    /// A library of two tracks in two folders.
    fn new(name: &str) -> Rig {
        let tree: TempTree = TempTree::new(name);
        let rig: Rig = Rig {
            tree,
            asks: Arc::new(AtomicUsize::new(0)),
            refused: Arc::new(AtomicBool::new(false)),
        };
        std::fs::create_dir_all(rig.tree.path("home")).expect("home");
        rig.put("A/a.flac");
        rig.put("B/b.flac");
        return rig;
    }

    /// The opened folder.
    fn library(&self) -> PathBuf {
        return self.tree.path("library");
    }

    /// Where the private cache would put its files.
    fn private(&self) -> PathBuf {
        return self.tree.path("private");
    }

    /// Copy the test tone to a path below the library.
    fn put(&self, relative: &str) {
        let path: PathBuf = self.library().join(relative);
        std::fs::create_dir_all(path.parent().expect("a file has a folder")).expect("folder");
        std::fs::copy(PathBuf::from("fixture").join("tone.flac"), path).expect("fixture copied");
    }

    /// A controller as a fresh launch makes one:
    /// its cache counts what asks it.
    fn launch(&self) -> Run {
        let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&updates);
        let mut controller: Controller = Controller::new(
            Box::new(move |update| {
                sink.lock().expect("update sink").push(update);
            }),
            None,
            CacheHandle::open_counting(self.private(), Arc::clone(&self.asks)),
        );
        controller.music_folder_test_paths = Some((self.tree.path("app"), self.tree.path("home")));
        let refused_append = Arc::clone(&self.refused);
        let refused_file = Arc::clone(&self.refused);
        controller.music_folder_test_hooks = Some(Arc::new(DesktopTestHooks {
            on_open_read: None,
            before_append: Some(Box::new(move |_path| return refusal(&refused_append))),
            before_new_file: Some(Box::new(move |_path| return refusal(&refused_file))),
            on_cache_operation: None,
        }));
        // The engine hands each sweep report back to the controller; `until` does the same.
        let reports: Arc<Mutex<Vec<crate::sweep_report::SweepReport>>> = Arc::new(Mutex::new(Vec::new()));
        let report_sink = Arc::clone(&reports);
        controller.sweep_sink = Arc::new(move |report| report_sink.lock().expect("reports").push(report));
        return Run { controller, updates, reports };
    }

    /// The private cache was neither written nor asked about.
    fn assert_untouched(&self, run: &Run, when: &str) {
        assert!(run.controller.peaks.is_asleep(), "{when}: the private cache sleeps");
        run.controller.peaks.wait_for_reads();
        assert!(!self.private().exists(), "{when}: no private store was opened");
        assert_eq!(self.asks.load(Ordering::SeqCst), 0, "{when}: the keystore was not asked");
    }
}

/// The error a refused write answers with,
/// while the switch is on.
fn refusal(refused: &AtomicBool) -> std::io::Result<()> {
    if refused.load(Ordering::SeqCst) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "stand-in for a folder that cannot be written",
        ));
    }
    return Ok(());
}

/// Driving one controller.
impl Run {
    /// Poll as the engine does until `condition` holds.
    fn until(&mut self, what: &str, mut condition: impl FnMut(&Controller) -> bool) {
        let deadline: Instant = Instant::now() + Duration::from_secs(20);
        loop {
            let arrived: Vec<crate::sweep_report::SweepReport> =
                std::mem::take(&mut *self.reports.lock().expect("reports"));
            for report in arrived {
                self.controller.handle_command(Command::SweepReport(report));
            }
            self.controller.poll_restore_events();
            self.controller.poll_pending_peak();
            if condition(&self.controller) {
                return;
            }
            assert!(Instant::now() < deadline, "timed out waiting for {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Open the library and wait for its list,
    /// its look and every level.
    fn open(&mut self, root: PathBuf, tracks: usize) {
        self.controller.handle_command(Command::OpenRoot {
            root: root.clone(),
            select: None,
            play: false,
        });
        self.until("the list and the look", move |state| {
            return state.queue.tracks().len() == tracks
                && state.music_folder_start.integrated_looks > 0;
        });
    }

    /// Wait until every listed track has a level.
    fn measured(&mut self) {
        self.until("every level", |state| {
            return state
                .queue
                .tracks()
                .iter()
                .all(|path| return state.known_gain(path).is_some());
        });
    }

    /// Play the second track and let the place be written.
    fn pick_second(&mut self) {
        self.controller.handle_command(Command::SelectIndex(1));
        self.controller.handle_command(Command::WindowLostFront);
    }

    /// The restore a launch sends for the stored session.
    fn restore(&mut self) {
        let session = crate::session::Session::load();
        let root: PathBuf = session.source_root.expect("a stored folder");
        self.controller.handle_command(Command::Restore {
            root,
            selected: session.selected,
            position: session.position_secs,
            volume: session.volume,
            playback_mode: session.playback_mode,
        });
    }
}

#[test]
fn a_writable_folder_never_touches_the_private_cache_or_the_keystore() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-writable");
    let mut first: Run = rig.launch();
    first.open(rig.library(), 2);
    first.measured();
    first.pick_second();
    rig.assert_untouched(&first, "first opening");

    rig.put("B/c.flac");
    first.controller.handle_command(Command::Rescan);
    first.until("the rescan", |state| return state.queue.tracks().len() == 3);
    first.measured();
    rig.assert_untouched(&first, "rescan");

    std::fs::remove_file(rig.library().join("B/c.flac")).expect("removed");
    let mut dirty = crate::change_set::DirtyPaths::default();
    dirty.insert(rig.library().join("B/c.flac"), false);
    first.controller.handle_command(Command::SourceChanged(crate::change_set::Change::Paths(dirty)));
    first.until("the watcher's event", |state| return state.queue.tracks().len() == 2);
    rig.assert_untouched(&first, "watcher");

    first.controller.save_session();
    let stored = crate::session::Session::load();
    assert_eq!(stored.selected, None, "no name stays readable in the session file");
    assert_eq!(stored.selected_sealed, None, "no name was sealed");
    rig.assert_untouched(&first, "quit");
    drop(first);

    let mut second: Run = rig.launch();
    second.restore();
    second.until("the restored list and its look", |state| {
        return state.queue.current_path().is_some() && state.music_folder_start.integrated_looks > 0;
    });
    assert_eq!(second.controller.queue.current_index(), Some(1), "the folder's place is restored");
    rig.assert_untouched(&second, "restart");
    let notices: usize = second
        .updates
        .lock()
        .expect("updates")
        .iter()
        .filter(|update| {
            return matches!(update, Update::KeystoreEvent(KeystoreNoticeEvent::FirstAlbumListed));
        })
        .count();
    assert_eq!(notices, 0, "nothing times a keystore notice");
}

#[test]
fn a_folder_that_turns_read_only_gets_its_levels_into_the_private_cache_and_back_after_a_restart() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-turns-read-only");
    let mut first: Run = rig.launch();
    first.open(rig.library(), 2);
    first.measured();
    rig.assert_untouched(&first, "while writable");

    rig.refused.store(true, Ordering::SeqCst);
    rig.put("B/c.flac");
    let added: PathBuf = rig.library().join("B/c.flac");
    first.controller.handle_command(Command::Rescan);
    let asked: PathBuf = added.clone();
    first.until("the level in the private cache", move |state| {
        return !state.peaks.is_asleep() && state.peaks.get_path(&asked).is_some();
    });
    first.pick_second();
    first.until("the sealed name", |_| {
        return crate::session::Session::load().selected_sealed.is_some();
    });
    first.controller.save_session();
    drop(first);

    let mut second: Run = rig.launch();
    second.restore();
    let asked_again: PathBuf = added.clone();
    second.until("the private level after a restart", move |state| {
        return !state.peaks.is_asleep() && state.peaks.get_path(&asked_again).is_some();
    });
    second.until("the sealed track", |state| return state.queue.current_index() == Some(1));
    assert!(rig.asks.load(Ordering::SeqCst) > 0, "the keystore was asked once the cache woke");
}

#[test]
fn a_read_only_folder_is_cached_privately_and_restores_its_sealed_track() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-read-only");
    rig.refused.store(true, Ordering::SeqCst);
    let mut first: Run = rig.launch();
    first.open(rig.library(), 2);
    let added: PathBuf = rig.library().join("A/a.flac");
    let asked: PathBuf = added.clone();
    first.until("the level in the private cache", move |state| {
        return state.peaks.get_path(&asked).is_some();
    });
    first.pick_second();
    first.until("the sealed name", |_| {
        return crate::session::Session::load().selected_sealed.is_some();
    });
    first.controller.save_session();
    drop(first);

    let mut second: Run = rig.launch();
    second.restore();
    second.until("the sealed track", |state| return state.queue.current_index() == Some(1));
    second.until("the private level", move |state| return state.peaks.get_path(&added).is_some());
}

#[test]
fn a_first_opening_shows_batches_before_its_list_and_a_restore_waits_for_that_list() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-first-restore");
    let mut run: Run = rig.launch();
    run.controller.handle_command(Command::Restore {
        root: rig.library(),
        selected: Some(rig.library().join("B/b.flac")),
        position: 0.0,
        volume: 0.5,
        playback_mode: PlaybackMode::default(),
    });
    run.until("the restored track", |state| return state.queue.current_index() == Some(1));
    let updates = run.updates.lock().expect("updates");
    let batch: Option<usize> = updates
        .iter()
        .position(|update| return matches!(update, Update::ScanBatch { .. }));
    let list: Option<usize> = updates
        .iter()
        .position(|update| return matches!(update, Update::Library(_)));
    assert!(batch.is_some() && batch < list, "batches {batch:?} come before the list {list:?}");
    drop(updates);
    rig.assert_untouched(&run, "first restore");
}
