//! What is on its way at a quit,
//! and what the next start finds of it,
//! on a drive that answers at once,
//! one that takes a second for each answer and one that never answers

/// Import the rig of the new folder's tests and what it imports.
/// What:
///     `super::*` names every item of the file that declares this one.
/// Why:
///     The rig opens a folder over a drive a test chooses.
/// In TS you'd write (pseudocode):
/// import * from './controller_new_folder_tests';
use super::*;
/// Import the hang limit a wait for another thread gives up after.
use crate::time_limits_for_tests::A_HANG;
/// Import the handle that watches a shared value without keeping it.
/// What:
///     `Weak` points at what an `Arc` holds and does not count as a holder.
/// Why:
///     A test sees by it when a worker has let its hooks go,
/// which is when the worker has ended.
///
/// In TS you'd write (pseudocode):
/// // Built in: `WeakRef`.
use std::sync::Weak;
/// Import the flag a test sets when the drive is to change its pace.
/// What:
///     `AtomicBool` is a true or false that several threads read and write.
///     `Ordering` says how the write is seen by the others.
/// Why:
///     The drive answers at once until the quit begins.
/// In TS you'd write (pseudocode):
/// // Built in: `let quitting = false`.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import the lock and the bell the worker waits at while it frees what it held.
use std::sync::{
    Condvar,
    Mutex,
};

/// What:
///     `enum Drive` lists the three paces of a drive.
/// Why:
///     Each case of a quit is tried on each.
/// In TS you'd write (pseudocode):
/// type Drive = 'fast' | 'slow' | 'never';
#[derive(Clone, Copy, Debug)]
enum Drive {
    /// Answers at once.
    Fast,
    /// Takes a second for each answer.
    Slow,
    /// Never answers until the test is over.
    Never,
}

/// Every pace,
/// in the order the tests try them.
const DRIVES: [Drive; 3] = [Drive::Fast, Drive::Slow, Drive::Never];

/// A drive whose pace changes when the quit begins.
struct Switch {
    /// Set when the quit begins.
    quitting: Arc<AtomicBool>,
    /// Set when the player's process has ended,
    /// so nothing of it reaches the drive any more.
    ended: Arc<AtomicBool>,
    /// What a drive that never answers waits on.
    gate: Arc<Gate>,
}

/// Make the hooks of a drive and the switch that changes its pace.
/// In TS you'd write (pseudocode):
/// function driveOf(pace:
/// Drive):
/// [Hooks,
/// Switch]
fn drive_of(pace: Drive) -> (Arc<DesktopTestHooks>, Switch) {
    let switch = Switch {
        quitting: Arc::default(),
        ended: Arc::default(),
        gate: Arc::default(),
    };
    let ended = Arc::clone(&switch.ended);
    let quitting = Arc::clone(&switch.quitting);
    let gate = Arc::clone(&switch.gate);
    let answer: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
        if !quitting.load(Ordering::Acquire) {
            return;
        }
        match pace {
            Drive::Fast => {}
            Drive::Slow => {
                std::thread::sleep(Duration::from_secs(1));
                if ended.load(Ordering::Acquire) {
                    gate.wait();
                }
            }
            Drive::Never => gate.wait(),
        }
    });
    let read = Arc::clone(&answer);
    let append = Arc::clone(&answer);
    let hooks = Arc::new(DesktopTestHooks {
        on_open_read: None,
        before_append: Some(Box::new(move |_path| {
            append();
            return Ok(());
        })),
        before_new_file: Some(Box::new(move |_path| {
            answer();
            return Ok(());
        })),
        on_cache_operation: Some(Box::new(move |_question| read())),
    });
    return (hooks, switch);
}

/// A level for the song at `path`,
/// as a measuring thread hands it to the controller.
fn measure(
    controller: &mut Controller,
    path: PathBuf,
) {
    let about = std::fs::metadata(&path).expect("the song");
    let stamp = crate::sweep_report::FileStamp {
        size: about.len(),
        time_nanos: crate::peakcache::system_time_ns(about.modified().expect("its time")),
    };
    let level = truepeak_core::Decision {
        gain: LEVEL,
        kind: truepeak_core::DecisionKind::FullScanExact,
        measured_peak: 0.8,
        duration_secs: 1.0,
    };
    controller
        .music_folder_start
        .measured
        .lock()
        .expect("measured")
        .push((path, stamp, level));
}

/// What a quit does with the controller,
/// as the engine's thread does it.
fn quit(mut controller: Controller) {
    controller.save_session();
    controller.close();
    assert!(
        crate::session::Session::finish_saves(PROMPT),
        "the saving thread is done"
    );
}

/// Start again over the same folders,
/// on a drive that answers,
/// and wait until `found` holds.
fn start_again(
    tree: &TempTree,
    what: &str,
    found: impl Fn(&Controller) -> bool,
) -> Controller {
    let (mut again, _updates) = controller_of(tree);
    again.handle_command(Command::OpenRoot {
        root: tree.path("music"),
        select: None,
        play: false,
    });
    let deadline = Instant::now() + PROMPT;
    while !found(&again) {
        assert!(
            Instant::now() < deadline,
            "{what}; {}",
            place_and_levels(&again)
        );
        turn(&mut again);
    }
    return again;
}

/// What the controller holds of the place and the levels,
/// for the sentence of a test that waited for them in vain.
fn place_and_levels(controller: &Controller) -> String {
    let songs = controller.queue.tracks();
    let mut levels: usize = 0;
    for song in songs {
        levels += usize::from(controller.known_gain(song).is_some());
    }
    return format!(
        "place {:?}, levels of {levels} of {} songs, the session holds a place: {}",
        controller.queue.current_path(),
        songs.len(),
        crate::session::Session::load().last_place.is_some()
    );
}

/// Start again with hooks only the folder's worker holds once the folder is shown,
/// and answer the start with what tells whether that worker still runs.
///
/// What:
///     `Weak` is a handle to a shared value that does not keep it alive;
///     `strong_count` says how many do.
/// Why:
///     A quit leaves a worker that is still writing and does not wait for it.
///     A test that reads the folder next has to see that worker ended,
///     or it reads before the write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startAgainWatched(tree, hooks, what, found): [Controller, WeakRef<DesktopTestHooks>]
/// ```
fn start_again_watched(
    tree: &TempTree,
    held: Arc<DesktopTestHooks>,
    what: &str,
    found: impl Fn(&Controller) -> bool,
) -> (Controller, Weak<DesktopTestHooks>) {
    let (mut again, _updates) = controller_of(tree);
    let worker: Weak<DesktopTestHooks> = Arc::downgrade(&held);
    again.music_folder_test_hooks = Some(held);
    again.handle_command(Command::OpenRoot {
        root: tree.path("music"),
        select: None,
        play: false,
    });
    let deadline = Instant::now() + PROMPT;
    while !found(&again) {
        assert!(Instant::now() < deadline, "{what}");
        turn(&mut again);
    }
    again.music_folder_test_hooks = None;
    return (again, worker);
}

/// Wait until the worker that holds the watched hooks has ended,
/// so everything it was asked to write is on the drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function workerEnded(worker: WeakRef<DesktopTestHooks>): Promise<void>
/// ```
fn worker_ended(worker: &Weak<DesktopTestHooks>) {
    // Its last write is forced to a real disk, so only a hang ends the wait.
    let deadline = Instant::now() + HANG_LIMIT;
    while worker.strong_count() > 0 {
        assert!(Instant::now() < deadline, "the folder's worker did not end");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// A rig whose folder has its cache,
/// its facts and every level,
/// over a drive of the pace.
fn measured_rig(
    tag: &str,
    pace: Drive,
) -> (Rig, Switch) {
    let mut rig = Rig::new(&format!("{tag}-{pace:?}"));
    let (drive, switch) = drive_of(pace);
    rig.controller.music_folder_test_hooks = Some(drive);
    rig.open(rig.root());
    rig.rows_show();
    let root: PathBuf = rig.root();
    rig.poll_until("the songs were not measured", |seen| {
        return SONGS
            .iter()
            .all(|song| return seen.controller.known_gain(&root.join(song)).is_some());
    });
    rig.worker_done();
    return (rig, switch);
}

#[test]
fn a_quit_on_a_drive_that_answers_at_once_leaves_every_level_in_the_folder() {
    let (mut rig, switch) = measured_rig("quit-level", Drive::Fast);
    let song: PathBuf = rig.root().join(SONGS[2]);
    // The controller and the folder's worker hold the hooks; what is left after the quit is the worker.
    let worker: Weak<DesktopTestHooks> = Arc::downgrade(
        rig.controller
            .music_folder_test_hooks
            .as_ref()
            .expect("the drive's hooks"),
    );
    switch.quitting.store(true, Ordering::Release);
    measure(&mut rig.controller, song.clone());
    let Rig {
        tree,
        controller,
        ..
    } = rig;
    quit(controller);
    // The drive answers at once, but the disk under the test may take long to force a write,
    // and the quit leaves a write running after half a second.
    worker_ended(&worker);
    let again = start_again(&tree, "the level did not come back", |seen| {
        return seen.known_gain(&song) == Some(LEVEL);
    });
    quit(again);
}

/// What:
///     A quit keeps every level already measured and the place in the session.
/// Why:
///     the quit only stops new measuring reads;
///     what was measured and where the person was stay as they were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rig = measuredRig('quit-keeps', Fast);
/// const levels = songs.map((song) => rig.controller.knownGain(song));
/// rig.controller.selectIndex(1);
/// quit(rig.controller);
/// const again = startAgain(rig.tree, (seen) => seen.currentPath() === song1);
/// expect(songs.map((song) => again.knownGain(song))).toEqual(levels);
/// ```
#[test]
fn a_quit_keeps_the_levels_measured_until_then_and_the_place() {
    let (mut rig, switch) = measured_rig("quit-keeps", Drive::Fast);
    let root: PathBuf = rig.root();
    let levels: Vec<Option<f32>> = SONGS
        .iter()
        .map(|song| return rig.controller.known_gain(&root.join(song)))
        .collect();
    let selected: PathBuf = root.join(SONGS[1]);
    switch.quitting.store(true, Ordering::Release);
    rig.controller.handle_command(Command::SelectIndex(1));
    let Rig {
        tree,
        controller,
        ..
    } = rig;
    quit(controller);
    let again = start_again(&tree, "the levels or the place did not come back", |seen| {
        return seen.queue.current_path() == Some(&selected)
            && SONGS
                .iter()
                .enumerate()
                .all(|(index, song)| return seen.known_gain(&root.join(song)) == levels[index]);
    });
    quit(again);
    switch.gate.release();
}

#[test]
fn a_level_a_slow_or_silent_drive_did_not_get_is_measured_again_by_the_next_start() {
    for pace in [Drive::Slow, Drive::Never] {
        let (mut rig, switch) = measured_rig("quit-unwritten", pace);
        let first: PathBuf = rig.root().join(SONGS[0]);
        let written: Option<f32> = rig.controller.known_gain(&first);
        // A song whose level the folder does not have yet: the same sound as the others.
        let added: PathBuf = rig.root().join("d.flac");
        std::fs::copy("fixture/tone.flac", &added).expect("copied");
        switch.quitting.store(true, Ordering::Release);
        measure(&mut rig.controller, added.clone());
        let Rig {
            tree,
            controller,
            ..
        } = rig;
        quit(controller);
        switch.ended.store(true, Ordering::Release);
        let again = start_again(
            &tree,
            &format!("{pace:?}: the song was not measured again"),
            |seen| {
                return seen.known_gain(&added).is_some();
            },
        );
        assert_eq!(
            again.known_gain(&added),
            written,
            "{pace:?}: its own level, measured anew"
        );
        assert_eq!(
            again.known_gain(&first),
            written,
            "{pace:?}: what the folder had stays"
        );
        quit(again);
        switch.gate.release();
    }
}

#[test]
fn the_place_and_the_settings_at_a_quit_are_found_by_the_next_start() {
    for pace in DRIVES {
        let (mut rig, switch) = measured_rig("quit-place", pace);
        let song: PathBuf = rig.root().join(SONGS[1]);
        switch.quitting.store(true, Ordering::Release);
        rig.controller.handle_command(Command::SelectIndex(1));
        let Rig {
            tree,
            controller,
            ..
        } = rig;
        quit(controller);
        let what: String = format!("{pace:?}: the place did not come back");
        let (again, worker) = start_again_watched(&tree, hooks(|_question| {}), &what, |seen| {
            return seen.queue.current_path() == Some(&song);
        });
        quit(again);
        // The quit gives the folder half a second and leaves a slower write running: the folder is read after it.
        worker_ended(&worker);
        // That start and its end put the place into the folder too, so it needs this computer's record no more.
        let _removed = std::fs::remove_file(crate::session::disposable_session_path());
        let from_the_folder = start_again(
            &tree,
            &format!("{pace:?}: the folder did not get the place"),
            |seen| {
                return seen.queue.current_path() == Some(&song);
            },
        );
        quit(from_the_folder);
        switch.gate.release();
    }
}

#[test]
fn a_new_folder_left_before_its_cache_keeps_the_place_and_gets_its_mark_at_the_next_start() {
    for pace in DRIVES {
        let mut rig = Rig::new(&format!("quit-new-folder-{pace:?}"));
        let (drive, switch) = drive_of(pace);
        // The quit has begun before the opening asks anything past the lookup.
        let (held, gate) = held_after_the_lookup();
        rig.controller.music_folder_test_hooks = Some(match pace {
            Drive::Never => held,
            Drive::Fast | Drive::Slow => drive,
        });
        switch.quitting.store(true, Ordering::Release);
        rig.open(rig.root());
        rig.rows_show();
        rig.controller.handle_command(Command::SelectIndex(1));
        let song: PathBuf = rig.root().join(SONGS[1]);
        let hidden: PathBuf = rig.hidden();
        let Rig {
            tree,
            controller,
            ..
        } = rig;
        quit(controller);
        let again = start_again(
            &tree,
            &format!("{pace:?}: the place did not come back"),
            |seen| {
                return seen.queue.current_path() == Some(&song)
                    && hidden
                        .join(crate::drive_of_the_folder::MARK_FILE_NAME)
                        .is_file()
                    && cache_files(&hidden, "facts") > 0;
            },
        );
        quit(again);
        gate.release();
        switch.gate.release();
    }
}

/// Frees only when the test lets it go,
/// or past the hang limit,
/// as freeing a library of a million tracks takes its time.
struct SlowToFree {
    /// Set once freeing is done.
    freed: Arc<AtomicBool>,
    /// Holds the freeing until the test lets it go.
    gate: Arc<FreeingGate>,
}

/// Holds the worker inside freeing what it held until the test lets it go.
#[derive(Default)]
struct FreeingGate {
    /// Whether the gate is open.
    open: Mutex<bool>,
    /// Rung when it opens.
    changed: Condvar,
}

impl FreeingGate {
    /// Wait until the test opens the gate,
    /// for at most `limit`.
    fn wait_at_most(
        &self,
        limit: Duration,
    ) {
        let open = self.open.lock().expect("the freeing gate");
        let _waited = self
            .changed
            .wait_timeout_while(open, limit, |still_shut| return !*still_shut)
            .expect("the freeing gate");
    }

    /// Let the waiting worker free what it held.
    fn release(&self) {
        *self.open.lock().expect("the freeing gate") = true;
        self.changed.notify_all();
    }
}

impl Drop for SlowToFree {
    fn drop(&mut self) {
        self.gate.wait_at_most(A_HANG);
        self.freed.store(true, Ordering::Release);
    }
}

#[test]
fn a_close_does_not_wait_for_the_worker_to_free_what_it_held() {
    let mut rig = Rig::new("quit-slow-to-free");
    let freed: Arc<AtomicBool> = Arc::default();
    let gate: Arc<FreeingGate> = Arc::default();
    let held = SlowToFree {
        freed: Arc::clone(&freed),
        gate: Arc::clone(&gate),
    };
    rig.controller.music_folder_test_hooks = Some(hooks(move |_question| {
        let _held = &held;
    }));
    rig.open(rig.root());
    rig.rows_show();
    rig.worker_done();
    // The worker now holds the only use of the hooks, and frees them when it ends.
    rig.controller.music_folder_test_hooks = None;
    let library = rig
        .controller
        .music_folder_start
        .library
        .take()
        .expect("the folder is open");
    // The gate lets the worker go at A_HANG, so a close that does wait for it
    // ends only after the worker has freed what it held.
    library.close_within(A_HANG * 2);
    assert!(
        !freed.load(Ordering::Acquire),
        "the close waited for the worker to free what it held"
    );
    gate.release();
}

#[test]
fn a_second_start_while_the_first_still_ends_works_and_undoes_nothing() {
    let (mut rig, switch) = measured_rig("quit-second-start", Drive::Never);
    let songs: Vec<PathBuf> = SONGS
        .iter()
        .map(|song| return rig.root().join(song))
        .collect();
    // The controller and the folder's worker hold the hooks; what is left after the quit is the worker.
    let first_worker: Weak<DesktopTestHooks> = Arc::downgrade(
        rig.controller
            .music_folder_test_hooks
            .as_ref()
            .expect("the drive's hooks"),
    );
    switch.quitting.store(true, Ordering::Release);
    rig.controller.handle_command(Command::SelectIndex(1));
    let Rig {
        tree,
        controller,
        ..
    } = rig;
    quit(controller);
    // The first copy's worker is still held: the second one opens the folder beside it and keeps another place.
    let mut second = start_again(
        &tree,
        "the second start did not find the first one's place",
        |seen| {
            return seen.queue.current_path() == Some(&songs[1]);
        },
    );
    second.handle_command(Command::SelectIndex(0));
    quit(second);
    // The first copy's worker is let go and writes what it held, which is older.
    switch.gate.release();
    worker_ended(&first_worker);
    let third = start_again(
        &tree,
        "the second one's place or a level was undone",
        |seen| {
            return seen.queue.current_path() == Some(&songs[0])
                && songs
                    .iter()
                    .all(|song| return seen.known_gain(song).is_some());
        },
    );
    quit(third);
}

// The folder shows the older place alone: the first copy's write came late, the second one's is still on its way.
#[test]
fn an_older_place_that_comes_late_does_not_win_while_the_newer_one_is_on_its_way() {
    let (mut rig, switch) = measured_rig("quit-older-late", Drive::Never);
    let songs: Vec<PathBuf> = SONGS
        .iter()
        .map(|song| return rig.root().join(song))
        .collect();
    let first_worker: Weak<DesktopTestHooks> = Arc::downgrade(
        rig.controller
            .music_folder_test_hooks
            .as_ref()
            .expect("the drive's hooks"),
    );
    switch.quitting.store(true, Ordering::Release);
    rig.controller.handle_command(Command::SelectIndex(1));
    let Rig {
        tree,
        controller,
        ..
    } = rig;
    quit(controller);
    let gate: Arc<Gate> = Arc::default();
    let (mut second, second_worker) = start_again_watched(
        &tree,
        holding_the_place(&gate),
        "the second start did not find the first one's place",
        |seen| {
            return seen.queue.current_path() == Some(&songs[1]);
        },
    );
    second.handle_command(Command::SelectIndex(0));
    quit(second);
    assert!(
        second_worker.strong_count() > 0,
        "the newer place is still on its way"
    );
    switch.gate.release();
    worker_ended(&first_worker);
    let third = start_again(&tree, "the older place won or a level was lost", |seen| {
        return seen.queue.current_path() == Some(&songs[0])
            && songs
                .iter()
                .all(|song| return seen.known_gain(song).is_some());
    });
    gate.release();
    worker_ended(&second_worker);
    quit(third);
}

/// A drive that answers everything at once but the writing of the place,
/// which waits until `gate` opens.
fn holding_the_place(gate: &Arc<Gate>) -> Arc<DesktopTestHooks> {
    let held_new = Arc::clone(gate);
    let held_append = Arc::clone(gate);
    let wait_for_a_place = |held: Arc<Gate>| {
        return move |path: &Path| {
            if path.to_string_lossy().contains("listening") {
                held.wait();
            }
            return Ok(());
        };
    };
    return Arc::new(DesktopTestHooks {
        on_open_read: None,
        before_append: Some(Box::new(wait_for_a_place(held_append))),
        before_new_file: Some(Box::new(wait_for_a_place(held_new))),
        on_cache_operation: None,
    });
}

// The order behind a once seen failure of the test of the place: a quit returned while its write of the folder was
// still on its way, and the folder was read before the write arrived. The session holds the place all along.
#[test]
fn a_place_still_on_its_way_to_the_folder_at_a_quit_is_in_the_session() {
    let (mut rig, switch) = measured_rig("quit-on-its-way", Drive::Never);
    let song: PathBuf = rig.root().join(SONGS[1]);
    switch.quitting.store(true, Ordering::Release);
    rig.controller.handle_command(Command::SelectIndex(1));
    let Rig {
        tree,
        controller,
        ..
    } = rig;
    quit(controller);
    let gate: Arc<Gate> = Arc::default();
    let (again, worker) = start_again_watched(
        &tree,
        holding_the_place(&gate),
        "the place did not come back",
        |seen| {
            return seen.queue.current_path() == Some(&song);
        },
    );
    quit(again);
    assert!(worker.strong_count() > 0, "the write is still on its way");
    assert!(
        crate::session::Session::load().last_place.is_some(),
        "the session holds the place"
    );
    gate.release();
    worker_ended(&worker);
    let _removed = std::fs::remove_file(crate::session::disposable_session_path());
    let from_the_folder = start_again(&tree, "the folder did not get the place", |seen| {
        return seen.queue.current_path() == Some(&song);
    });
    quit(from_the_folder);
    switch.gate.release();
}

/// Start as the window does from a stored session,
/// with the folder's opening held,
/// and quit at once.
/// Answers the gate that lets the opening go on,
/// and what tells whether that start's worker still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startAndQuitBeforeTheFolderIsRead(tree: TempTree): [Gate, WeakRef<DesktopTestHooks>]
/// ```
fn start_and_quit_before_the_folder_is_read(
    tree: &TempTree,
    command: Command,
) -> (Arc<Gate>, Weak<DesktopTestHooks>) {
    let (mut early, _updates) = controller_of(tree);
    let (held, gate) = held_after_the_lookup();
    let worker: Weak<DesktopTestHooks> = Arc::downgrade(&held);
    early.music_folder_test_hooks = Some(held);
    early.handle_command(command);
    // A named path is first told apart from a file on another thread; its folder is the open one after that.
    let deadline = Instant::now() + PROMPT;
    while early.source_root.is_none() {
        assert!(Instant::now() < deadline, "the folder was not opened");
        early.poll_folder_wait();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(
        early.queue.current_path().is_none(),
        "the folder is not read"
    );
    quit(early);
    return (gate, worker);
}

/// Store a session whose place is a track under a sealed name in `root`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storeASealedPlace(root: string): Session
/// ```
fn store_a_sealed_place(root: PathBuf) -> crate::session::Session {
    let stored = crate::session::Session {
        source_root: Some(root),
        selected_sealed: Some("00ff".to_string()),
        position_secs: 41.0,
        position_written_at_nanos: Some(5),
        ..crate::session::Session::default()
    };
    stored.save().expect("the session is written");
    return stored;
}

/// The command the window starts a saved folder with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreOf(session: Session): Command
/// ```
fn restore_of(session: &crate::session::Session) -> Command {
    return Command::Restore {
        root: session.source_root.clone().expect("a saved folder"),
        selected: None,
        position: session.position_secs,
        playback_mode: session.playback_mode,
    };
}

#[test]
fn a_quit_before_the_saved_folder_is_read_keeps_the_stored_place() {
    let rig = Rig::new("quit-before-read");
    let stored = store_a_sealed_place(rig.root());
    let (gate, worker) = start_and_quit_before_the_folder_is_read(&rig.tree, restore_of(&stored));
    let kept = crate::session::Session::load();
    gate.release();
    worker_ended(&worker);
    assert_eq!(kept.source_root, stored.source_root);
    assert_eq!(kept.selected_sealed, stored.selected_sealed);
    assert_eq!(kept.position_secs, stored.position_secs);
    assert_eq!(
        kept.position_written_at_nanos,
        stored.position_written_at_nanos
    );
}

#[test]
fn a_quit_before_a_named_folder_is_read_keeps_the_chosen_folder_and_its_place() {
    let (mut rig, _switch) = measured_rig("quit-before-chosen", Drive::Fast);
    rig.play_and_keep(2);
    rig.worker_done();
    let first: Weak<DesktopTestHooks> = Arc::downgrade(
        rig.controller
            .music_folder_test_hooks
            .as_ref()
            .expect("the drive"),
    );
    rig.controller.music_folder_test_hooks = None;
    let Rig {
        tree,
        controller,
        ..
    } = rig;
    quit(controller);
    // A worker still running keeps its writer number, and the next start would read another copy's files.
    worker_ended(&first);
    // The player was since left in another folder.
    let mut stored = store_a_sealed_place(tree.path("another"));
    // The folder that is left has a song of the same name, heard later than anything the named folder records.
    stored.last_place = Some(crate::session::PlaceByHash {
        track: crate::session::hash_of_a_track(SONGS[1].as_bytes()),
        position_secs: 41.0,
        written_at_nanos: u64::MAX / 2,
    });
    stored.save().expect("the session is written");
    // A folder chosen in the window is written into the session as it is chosen. A named one is a visit (D171).
    let named = Command::OpenNamed {
        paths: vec![tree.path("music")],
        start_playing: false,
        auto_play: false,
        playback_mode: crate::command::PlaybackMode::InOrder,
    };
    let (gate, worker) = start_and_quit_before_the_folder_is_read(&tree, named);
    gate.release();
    worker_ended(&worker);
    let next = crate::session::Session::load();
    assert_eq!(
        next.source_root, stored.source_root,
        "the chosen folder stays the saved one"
    );
    assert_eq!(next.selected_sealed, stored.selected_sealed);
    assert_eq!(next.position_secs, stored.position_secs);
    assert_eq!(
        next.position_written_at_nanos,
        stored.position_written_at_nanos
    );
    assert_eq!(next.last_place, stored.last_place);
}
