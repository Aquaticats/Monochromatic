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
use crate::command::{
    Command,
    Update,
};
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
/// Import the lock around the recorded updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TypeScript runs one thread.
/// ```
use std::sync::Mutex;
/// Import the shared flags and counters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: plain variables are shared between closures.
/// ```
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
/// Import the time types of a bounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Date.now()` and numbers of milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};
use truepeak_core::KeystoreAnswer;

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
    /// What the keystore of the next launch answers.
    keystore: Mutex<KeystoreAnswer>,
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

/// End one run as a process that ended:
/// the controller goes,
/// and the next launch starts only once the private cache's thread has saved and ended,
/// which dropping the controller alone does not wait for.
fn end(run: Run) {
    let cache: CacheHandle = run.controller.peaks.clone();
    drop(run);
    cache.close();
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
            keystore: Mutex::new(KeystoreAnswer::Opened([0xA5_u8; 32])),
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
    fn put(
        &self,
        relative: &str,
    ) {
        let path: PathBuf = self.library().join(relative);
        std::fs::create_dir_all(path.parent().expect("a file has a folder")).expect("folder");
        std::fs::copy(PathBuf::from("fixture").join("tone.flac"), path).expect("fixture copied");
    }

    /// A controller as a fresh launch makes one:
    /// its cache counts what asks it.
    fn launch(&self) -> Run {
        let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&updates);
        let events = Arc::clone(&updates);
        let mut controller: Controller = Controller::new(
            Box::new(move |update| {
                sink.lock().expect("update sink").push(update);
            }),
            None,
            CacheHandle::open_counting_answering(
                self.private(),
                Arc::clone(&self.asks),
                *self.keystore.lock().expect("keystore answer"),
                crate::peakcache_events::keystore_notice_sink_from(move |event| {
                    events
                        .lock()
                        .expect("update sink")
                        .push(Update::KeystoreEvent(event));
                }),
            ),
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
        let reports: Arc<Mutex<Vec<crate::sweep_report::SweepReport>>> =
            Arc::new(Mutex::new(Vec::new()));
        let report_sink = Arc::clone(&reports);
        controller.sweep_sink =
            Arc::new(move |report| report_sink.lock().expect("reports").push(report));
        return Run {
            controller,
            updates,
            reports,
        };
    }

    /// The private cache was neither written nor asked about.
    fn assert_untouched(
        &self,
        run: &Run,
        when: &str,
    ) {
        assert!(
            run.controller.peaks.is_asleep(),
            "{when}: the private cache sleeps"
        );
        run.controller.peaks.wait_for_reads();
        assert!(
            !self.private().exists(),
            "{when}: no private store was opened"
        );
        assert_eq!(
            self.asks.load(Ordering::SeqCst),
            0,
            "{when}: the keystore was not asked"
        );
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
    fn until(
        &mut self,
        what: &str,
        mut condition: impl FnMut(&Controller) -> bool,
    ) {
        let deadline: Instant = Instant::now() + crate::refresh_test_support::HANG_LIMIT;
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
            // A failure here has happened only on rented machines, so it says where the controller stood.
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {what}: tracks {}, selected {}, looks {}, library {}, look out {}, opening {}, restore {}, first restore {}, question out {}, retries {}",
                self.controller.queue.len(),
                self.controller.queue.current_path().is_some(),
                self.controller.music_folder_start.integrated_looks,
                self.controller.music_folder_start.library.is_some(),
                self.controller.music_folder_start.look.is_some(),
                self.controller.music_folder_start.pending_open.is_some(),
                self.controller.restore_run.is_some(),
                self.controller.music_folder_start.first_restore.is_some(),
                !self.controller.folder_questions.is_idle(),
                self.controller.music_folder_start.look_retries,
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Open the library and wait for its list,
    /// its look and every level.
    fn open(
        &mut self,
        root: PathBuf,
        tracks: usize,
    ) {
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
            selected: None,
            position: session.position_secs,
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
    // The folder's answer about that write makes the controller store the session.
    first.until("the stored place", |_| {
        return crate::session::Session::load().source_root.is_some();
    });
    let written: crate::session::Session = crate::session::Session::load();
    assert_eq!(
        written.selected_sealed, None,
        "no name was sealed after a write"
    );
    rig.assert_untouched(&first, "first opening");

    rig.put("B/c.flac");
    first.controller.handle_command(Command::Rescan);
    first.until("the rescan", |state| return state.queue.tracks().len() == 3);
    first.measured();
    rig.assert_untouched(&first, "rescan");

    std::fs::remove_file(rig.library().join("B/c.flac")).expect("removed");
    let mut dirty = monochromatic_debounced_folder_watch::DirtyPaths::default();
    dirty.insert(rig.library().join("B/c.flac"), false);
    first.controller.handle_command(Command::SourceChanged(
        monochromatic_debounced_folder_watch::Change::Paths(dirty),
    ));
    first.until("the watcher's event", |state| {
        return state.queue.tracks().len() == 2;
    });
    rig.assert_untouched(&first, "watcher");

    first.controller.save_session();
    let stored = crate::session::Session::load();
    assert_eq!(stored.selected_sealed, None, "no name was sealed");
    rig.assert_untouched(&first, "quit");
    // The cache saves on its own thread: a launch right after must find what this one stored.
    first.controller.peaks.flush();
    end(first);

    let mut second: Run = rig.launch();
    second.restore();
    second.until("the restored list and its look", |state| {
        return state.queue.current_path().is_some()
            && state.music_folder_start.integrated_looks > 0;
    });
    assert_eq!(
        second.controller.queue.current_index(),
        Some(1),
        "the folder's place is restored"
    );
    rig.assert_untouched(&second, "restart");
    let notices: usize = second
        .updates
        .lock()
        .expect("updates")
        .iter()
        .filter(|update| {
            return matches!(
                update,
                Update::KeystoreEvent(KeystoreNoticeEvent::LastTrackStayedSealed)
            );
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
    // The cache saves on its own thread: a launch right after must find what this one stored.
    first.controller.peaks.flush();
    end(first);

    let mut second: Run = rig.launch();
    second.restore();
    let asked_again: PathBuf = added.clone();
    second.until("the private level after a restart", move |state| {
        return !state.peaks.is_asleep() && state.peaks.get_path(&asked_again).is_some();
    });
    second.until("the sealed track", |state| {
        return state.queue.current_index() == Some(1);
    });
    assert!(
        rig.asks.load(Ordering::SeqCst) > 0,
        "the keystore was asked once the cache woke"
    );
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
    // The cache saves on its own thread: a launch right after must find what this one stored.
    first.controller.peaks.flush();
    end(first);

    let mut second: Run = rig.launch();
    second.restore();
    second.until("the sealed track", |state| {
        return state.queue.current_index() == Some(1);
    });
    second.until("the private level", move |state| {
        return state.peaks.get_path(&added).is_some();
    });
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
        playback_mode: PlaybackMode::default(),
    });
    run.until("the restored track", |state| {
        return state.queue.current_index() == Some(1);
    });
    let updates = run.updates.lock().expect("updates");
    let batch: Option<usize> = updates
        .iter()
        .position(|update| return matches!(update, Update::ScanBatch { .. }));
    let list: Option<usize> = updates
        .iter()
        .position(|update| return matches!(update, Update::Library(_)));
    assert!(
        batch.is_some() && batch < list,
        "batches {batch:?} come before the list {list:?}"
    );
    drop(updates);
    rig.assert_untouched(&run, "first restore");
}

#[test]
fn a_sweep_waits_until_a_waking_cache_has_its_listing() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-sweep-waits");
    let mut run: Run = rig.launch();
    let (done_in, done) = mpsc::channel::<()>();
    run.controller.music_folder_start.wake_feed = Some(done);
    let before = run.controller.analysis_generation;
    run.controller.start_queue_measurement();
    assert_eq!(
        run.controller.analysis_generation, before,
        "no sweep starts while the listing is on its way"
    );
    done_in.send(()).expect("sent");
    assert!(run.controller.poll_private_listing());
    assert_eq!(
        run.controller.analysis_generation,
        before + 1,
        "the sweep starts once it is in"
    );
}

#[test]
fn a_quit_that_cannot_seal_keeps_the_stored_place_whole() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-one-place");
    rig.refused.store(true, Ordering::SeqCst);
    let mut run: Run = rig.launch();
    run.open(rig.library(), 2);
    run.pick_second();
    run.until("the listing", |state| {
        return !state.peaks.is_asleep() && state.music_folder_start.wake_feed.is_none();
    });
    // A cache with no store seals nothing.
    run.controller.peaks = CacheHandle::open_degraded();
    run.controller.sealed_selection = Default::default();
    let before: crate::session::Session = crate::session::Session {
        source_root: Some(rig.library()),
        selected_sealed: Some("0011".to_string()),
        position_secs: 42.0,
        position_written_at_nanos: Some(7),
        ..crate::session::Session::default()
    };
    let after = run.controller.session_over(before);
    assert_eq!(
        after.selected_sealed.as_deref(),
        Some("0011"),
        "the name from before"
    );
    assert_eq!(after.position_secs, 42.0, "with its own position");
    assert_eq!(after.position_written_at_nanos, Some(7), "and its own time");
}

#[test]
fn a_look_compared_with_a_list_that_changed_since_is_made_again() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-stale-look");
    let mut run: Run = rig.launch();
    run.open(rig.library(), 2);
    let (_events_in, events) = mpsc::channel::<LookEvent>();
    let id: u64 = run.controller.music_folder_start.look_id;
    run.controller.music_folder_start.look = Some(LookRun {
        id,
        generation: run.controller.music_folder_start.rescan_generation,
        events,
    });
    // The plan of a walk that compared with a list of its own and found nothing left of it.
    let listed: Arc<Vec<PathBuf>> = Arc::new(run.controller.queue.tracks().to_vec());
    run.controller.handle_look_event(LookEvent::Done {
        id,
        root: rig.library(),
        tracks: Vec::new(),
        plan: super::look::plan_of_a_look(&listed, &[], &[]),
        listed,
        list: None,
        observed: Vec::new(),
        unanswered: Vec::new(),
        gaps: crate::drive_answer::Gaps::of(&rig.library(), &[], &[]),
    });
    assert_eq!(
        run.controller.queue.tracks().len(),
        2,
        "the stale plan was not applied"
    );
    assert!(
        run.controller.music_folder_start.look_retry.is_some(),
        "the folder is looked at again"
    );
}

/// The last look,
/// whose list changed under it after all retries,
/// is planned off the controller.
#[test]
fn the_last_look_after_bounded_retries_is_planned_away_from_the_controller() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-last-look-plan");
    let mut run: Run = rig.launch();
    run.open(rig.library(), 2);
    let listed: Arc<Vec<PathBuf>> = run.controller.queue.shared_tracks();
    let added: PathBuf = rig.library().join("d.flac");
    let plan: crate::change_plan::Plan = crate::change_plan::Plan {
        removed: Vec::new(),
        added: vec![added],
        touched: Vec::new(),
    };
    let list: Option<crate::prepared_track_list::PreparedList> =
        crate::prepared_track_list::PreparedList::edited(listed.as_slice(), &rig.library(), &plan);
    run.controller.apply_look_plan(&rig.library(), &plan, list);
    let walked: Arc<Vec<PathBuf>> = run.controller.queue.shared_tracks();
    let plan_of_the_look: crate::change_plan::Plan =
        super::look::plan_of_a_look(listed.as_slice(), walked.as_slice(), &[]);
    let (_events_in, events) = mpsc::channel::<LookEvent>();
    let id: u64 = run.controller.music_folder_start.look_id;
    // The look is older than the watcher's report, so the bounded retries are what decides its path.
    run.controller.music_folder_start.look = Some(LookRun {
        id,
        generation: run
            .controller
            .music_folder_start
            .rescan_generation
            .wrapping_sub(1),
        events,
    });
    run.controller.music_folder_start.look_retries = super::MAX_LOOK_RETRIES;
    let _ = crate::walked::taken();
    run.controller.handle_look_event(LookEvent::Done {
        id,
        root: rig.library(),
        tracks: walked.as_ref().clone(),
        plan: plan_of_the_look,
        listed,
        list: None,
        observed: Vec::new(),
        unanswered: Vec::new(),
        gaps: crate::drive_answer::Gaps::of(&rig.library(), &[], &[]),
    });
    assert_eq!(
        crate::walked::taken(),
        0,
        "the controller planned the last look"
    );
    let deadline: Instant = Instant::now() + crate::refresh_test_support::HANG_LIMIT;
    while run.controller.music_folder_start.look.is_some() {
        assert!(Instant::now() < deadline, "the last look was not applied");
        run.controller.poll_music_folder_events();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(
        run.controller.queue.len(),
        3,
        "the last look's result was applied"
    );
}

/// Where a restore stands,
/// for the failure of a test that waits for the saved track.
/// Why:
///     That failure was seen only on rented machines,
/// and no delay planted at one place led to it,
/// so the next one has to tell which way the name did not come:
/// the keyring's answer not taken,
/// taken without a name,
/// a track that did not load,
/// or a cache that sleeps and was never asked.
fn start_of_a_restore(
    state: &Controller,
    arrivals: usize,
    asks: usize,
    library: &std::path::Path,
) -> String {
    let run: String = match state.restore_run.as_ref() {
        Some(run) => format!(
            "keyring answer taken {}, saved name opened {}, saved track loaded {}, list from the folder's file {}",
            run.keystore_answered, run.early, run.loaded, run.cached_start,
        ),
        None => "no restore walk is running".to_string(),
    };
    return format!(
        "{run}; tracks {}, one selected {}, arrivals at the held folder {arrivals}, keyring asked {asks} times, \
         cache asleep {}, folder remembered as refusing {}, cache listing still open {}, first opening pending {}",
        state.queue.len(),
        state.queue.current_path().is_some(),
        state.peaks.is_asleep(),
        crate::refusing_folders::refused(library),
        state.music_folder_start.listing_settling.is_some(),
        state.music_folder_start.first_restore.is_some(),
    );
}

#[test]
fn a_folder_that_refused_shows_its_saved_track_while_it_is_still_walked() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-refused-before");
    rig.put("C/c.flac");
    rig.refused.store(true, Ordering::SeqCst);
    let mut first: Run = rig.launch();
    first.open(rig.library(), 3);
    first.until("the refusal", |state| {
        return !state.peaks.is_asleep() && state.music_folder_start.wake_feed.is_none();
    });
    first.pick_second();
    first.until("the sealed name", |_| {
        return crate::session::Session::load().selected_sealed.is_some();
    });
    first.controller.save_session();
    // The cache saves on its own thread: a launch right after must find what this one stored.
    first.controller.peaks.flush();
    end(first);

    rig.asks.store(0, Ordering::SeqCst);
    crate::folder_listing::reset_listing_counts();
    let held = crate::folder_question::hung_drive::HungDrive::hang(&rig.library().join("C"));
    let mut second: Run = rig.launch();
    second.restore();
    let saved: PathBuf = rig.library().join("B/b.flac");
    let shown: PathBuf = saved.clone();
    let asked_to_show: Instant = Instant::now();
    // The keystore may answer before the walk has reached the held folder,
    // so both are waited for.
    // Reported while the drive is still held: half the time after which it lets go by itself.
    let report_at: Duration = crate::folder_question::hung_drive::LONGEST_HANG / 2;
    second.until("the saved track while the walk is held", |state| {
        if held.arrivals() > 0 && state.queue.current_path() == Some(&shown) {
            return true;
        }
        assert!(
            asked_to_show.elapsed() < report_at,
            "the saved track is not shown while the walk is held: {}",
            start_of_a_restore(
                state,
                held.arrivals(),
                rig.asks.load(Ordering::SeqCst),
                &rig.library()
            ),
        );
        return false;
    });
    // A failure here has happened only on rented machines, so it says what was seen and after how long.
    assert!(
        second.controller.queue.tracks().len() < 3,
        "the walk had not ended: {} tracks, {} arrivals at the held folder, after {:?}",
        second.controller.queue.tracks().len(),
        held.arrivals(),
        asked_to_show.elapsed(),
    );
    assert!(
        second
            .updates
            .lock()
            .expect("updates")
            .iter()
            .any(|update| return matches!(update, Update::Library(_))),
        "the window has a list to show"
    );
    assert_eq!(
        rig.asks.load(Ordering::SeqCst),
        1,
        "one question of the keystore"
    );
    held.release();
    second.until("the whole list and its look", |state| {
        return state.queue.tracks().len() == 3 && state.music_folder_start.integrated_looks > 0;
    });
    assert_eq!(
        crate::folder_listing::listed_folders(),
        4,
        "each folder was walked once"
    );
    assert_eq!(second.controller.queue.current_path(), Some(&saved));
}

/// What the window was last told about the open folder's need of the keyring.
fn told_need(run: &Run) -> Option<bool> {
    return run
        .updates
        .lock()
        .expect("updates")
        .iter()
        .rev()
        .find_map(|update| {
            return match update {
                Update::LevelsNeedKeyring(needed) => Some(*needed),
                _ => None,
            };
        });
}

/// How often the window was told that another folder opens.
fn told_another_folder(run: &Run) -> usize {
    return run
        .updates
        .lock()
        .expect("updates")
        .iter()
        .filter(|update| return matches!(update, Update::AnotherFolderOpened))
        .count();
}

#[test]
fn the_window_is_told_whether_the_open_folder_needs_the_keyring() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-tells-the-window");
    let other: PathBuf = rig.tree.path("other");
    std::fs::create_dir_all(&other).expect("folder");
    std::fs::copy(
        PathBuf::from("fixture").join("tone.flac"),
        other.join("c.flac"),
    )
    .expect("fixture copied");
    let mut first: Run = rig.launch();
    first.open(rig.library(), 2);
    first.measured();
    assert_eq!(
        told_need(&first),
        Some(false),
        "a writable folder needs none"
    );

    rig.refused.store(true, Ordering::SeqCst);
    rig.put("B/d.flac");
    first.controller.handle_command(Command::Rescan);
    first.until("the refusal", |state| return !state.peaks.is_asleep());
    assert_eq!(
        told_need(&first),
        Some(true),
        "a folder that turns read-only needs it"
    );

    rig.refused.store(false, Ordering::SeqCst);
    assert_eq!(told_another_folder(&first), 0);
    first.open(other, 1);
    first.measured();
    assert_eq!(
        told_need(&first),
        Some(false),
        "the folder chosen next holds its levels itself"
    );
    assert_eq!(told_another_folder(&first), 1);
    end(first);
}

#[test]
fn a_remembered_refusal_needs_the_keyring_until_a_write_works() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-tells-after-restart");
    rig.refused.store(true, Ordering::SeqCst);
    let mut first: Run = rig.launch();
    first.open(rig.library(), 2);
    first.until("the refusal", |state| return !state.peaks.is_asleep());
    assert_eq!(
        told_need(&first),
        Some(true),
        "a folder that takes no writes needs it"
    );
    // The cache saves on its own thread: a launch right after must find what this one stored.
    first.controller.peaks.flush();
    end(first);

    // The folder takes writes again at the next launch.
    rig.refused.store(false, Ordering::SeqCst);
    let mut second: Run = rig.launch();
    second.open(rig.library(), 2);
    second.until("a write that worked", |state| {
        return !state
            .music_folder_start
            .private_levels
            .load(Ordering::Acquire);
    });
    assert_eq!(
        told_need(&second),
        Some(false),
        "a folder that turns writable needs none"
    );
    assert_eq!(
        told_another_folder(&second),
        0,
        "a launch follows no folder"
    );
}

#[test]
fn a_folder_that_takes_a_write_again_sleeps_at_the_next_opening() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-writes-again");
    rig.refused.store(true, Ordering::SeqCst);
    let mut first: Run = rig.launch();
    first.open(rig.library(), 2);
    first.until("the refusal", |state| return !state.peaks.is_asleep());
    // The cache saves on its own thread: a launch right after must find what this one stored.
    first.controller.peaks.flush();
    end(first);

    rig.refused.store(false, Ordering::SeqCst);
    let mut second: Run = rig.launch();
    second.open(rig.library(), 2);
    assert!(
        !second.controller.peaks.is_asleep(),
        "a folder that refused before starts awake"
    );
    let library: PathBuf = rig.library();
    second.until("a write that worked", move |_| {
        return !crate::refusing_folders::refused(&library);
    });
    end(second);

    let mut third: Run = rig.launch();
    third.open(rig.library(), 2);
    assert!(third.controller.peaks.is_asleep(), "it sleeps again");
}

#[test]
fn an_old_sealed_name_in_a_writable_folder_asks_no_keychain() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-old-seal-writable");
    let mut first: Run = rig.launch();
    first.open(rig.library(), 2);
    first.measured();
    first.pick_second();
    first.until("the stored place", |_| {
        return crate::session::Session::load().source_root.is_some();
    });
    first.controller.save_session();
    first.controller.peaks.flush();
    end(first);
    let mut stale: crate::session::Session = crate::session::Session::load();
    assert_eq!(stale.source_root.as_deref(), Some(rig.library().as_path()));
    stale.selected_sealed = Some("00ff".to_string());
    stale.position_written_at_nanos = Some(u64::MAX);
    stale.position_secs = 0.0;
    stale.save().expect("the old session is saved");
    rig.asks.store(0, Ordering::SeqCst);
    let mut second: Run = rig.launch();
    second.restore();
    second.until("the restored list and its look", |state| {
        return state.queue.current_index() == Some(1)
            && state.music_folder_start.integrated_looks > 0;
    });
    assert_eq!(
        second.controller.queue.current_path(),
        Some(&rig.library().join("B/b.flac")),
        "the folder's place is restored"
    );
    assert_eq!(
        rig.asks.load(Ordering::SeqCst),
        0,
        "a start whose folder holds its levels asks no keychain"
    );
    assert!(second.controller.peaks.is_asleep());
}

/// What:
///     `measure_a_large_library` opens a library of many empty files,
///     quits and restarts,
///     and prints how long the rows took,
///     how many folders were listed and the longest the controller's thread was held.
///     `#[ignore]` keeps it out of the ordinary run.
/// Why:
///     The claim that the private cache costs a writable folder nothing is one to measure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('measure a large library', () => {});
/// ```
#[test]
#[ignore = "a measurement, run by hand"]
fn measure_a_large_library() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-measure");
    let folders: usize = match std::env::var("MEASURE_FOLDERS") {
        Ok(text) => text.parse().expect("a count of folders"),
        Err(_) => 10_000,
    };
    for folder in 0..folders {
        let path: PathBuf = rig.library().join(format!("f{folder:05}"));
        std::fs::create_dir_all(&path).expect("folder");
        for file in 0..10 {
            std::fs::File::create(path.join(format!("{file}.flac"))).expect("file");
        }
    }
    let tracks: usize = folders * 10 + 2;
    let control: Instant = Instant::now();
    let mut nothing = |_: &[PathBuf]| {};
    crate::scan_stream::scan_streaming(&rig.library(), usize::MAX, &mut nothing);
    eprintln!("control: bare walk {:?}", control.elapsed());
    for round in ["first opening", "restart"] {
        let mut run: Run = rig.launch();
        crate::folder_listing::reset_listing_counts();
        let started: Instant = Instant::now();
        if round == "first opening" {
            run.controller.handle_command(Command::OpenRoot {
                root: rig.library(),
                select: None,
                play: false,
            });
        } else {
            run.restore();
        }
        let mut first_rows: Option<Duration> = None;
        let mut list: Option<Duration> = None;
        let mut longest: Duration = Duration::ZERO;
        let deadline: Instant = Instant::now() + crate::refresh_test_support::HANG_LIMIT;
        while list.is_none() || run.controller.music_folder_start.integrated_looks == 0 {
            let turn: Instant = Instant::now();
            run.controller.poll_restore_events();
            longest = longest.max(turn.elapsed());
            let arrived: Vec<crate::sweep_report::SweepReport> =
                std::mem::take(&mut *run.reports.lock().expect("reports"));
            for report in arrived {
                let reported: Instant = Instant::now();
                run.controller.handle_command(Command::SweepReport(report));
                longest = longest.max(reported.elapsed());
            }
            for update in run.updates.lock().expect("updates").iter() {
                if first_rows.is_none()
                    && matches!(update, Update::ScanBatch { .. } | Update::Library(_))
                {
                    first_rows = Some(started.elapsed());
                }
            }
            if list.is_none() && run.controller.queue.tracks().len() == tracks {
                list = Some(started.elapsed());
            }
            run.updates.lock().expect("updates").clear();
            assert!(Instant::now() < deadline, "the library did not arrive");
            std::thread::sleep(Duration::from_millis(1));
        }
        eprintln!(
            "{round}: first rows {first_rows:?}, list {list:?}, look integrated {:?}, longest controller turn {longest:?}, folders listed {}",
            started.elapsed(),
            crate::folder_listing::listed_folders(),
        );
        rig.assert_untouched(&run, round);
        let quit: Instant = Instant::now();
        run.controller.save_session();
        eprintln!("{round}: quit's session save {:?}", quit.elapsed());
        let drop_started: Instant = Instant::now();
        drop(run);
        eprintln!("{round}: controller drop {:?}", drop_started.elapsed());
    }
}

/// A library that cannot be written keeps its levels in the private cache,
/// whose units are named by what their files hold,
/// never by where they lie.
/// So the same library under another path is measured by nothing.
#[test]
fn a_library_that_cannot_be_written_is_not_measured_again_under_another_path() {
    crate::session::disposable_session_path();
    let rig: Rig = Rig::new("sleep-moved-read-only");
    rig.refused.store(true, Ordering::SeqCst);
    crate::decode::reset_audio_opens();
    let mut first: Run = rig.launch();
    first.open(rig.library(), 2);
    first.measured();
    // The control: the counter sees a measurement.
    assert!(
        crate::decode::audio_opens() > 0,
        "the first launch measured"
    );
    first.controller.peaks.flush();
    end(first);

    let moved: PathBuf = rig.tree.path("moved");
    std::fs::rename(rig.library(), &moved).expect("the library moves");
    crate::decode::reset_audio_opens();
    crate::duration_probe::reset_duration_probes();
    let mut second: Run = rig.launch();
    second.open(moved, 2);
    second.measured();
    // A measurement that was still to come would have opened its file by now.
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(crate::decode::audio_opens(), 0, "nothing measured again");
    assert_eq!(
        crate::duration_probe::duration_probes(),
        0,
        "no file opened for its length"
    );
    second.controller.peaks.flush();
    end(second);

    // The other control: without the private cache the moved library is measured, so the levels came from it.
    std::fs::remove_dir_all(rig.private()).expect("the private cache goes");
    crate::decode::reset_audio_opens();
    let mut third: Run = rig.launch();
    third.open(rig.tree.path("moved"), 2);
    third.measured();
    assert!(
        crate::decode::audio_opens() > 0,
        "without the private cache the files are measured"
    );
}

/// Tests of when "The last track couldn't be reopened" is told,
/// in `controller_last_track_notice_tests.rs`.
#[path = "controller_last_track_notice_tests.rs"]
mod last_track_notice_tests;
