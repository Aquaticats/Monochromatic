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
    let switch = Switch { quitting: Arc::default(), gate: Arc::default() };
    let quitting = Arc::clone(&switch.quitting);
    let gate = Arc::clone(&switch.gate);
    let answer: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
        if !quitting.load(Ordering::Acquire) {
            return;
        }
        match pace {
            Drive::Fast => {}
            Drive::Slow => std::thread::sleep(Duration::from_secs(1)),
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
fn measure(controller: &mut Controller, path: PathBuf) {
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
    controller.music_folder_start.measured.lock().expect("measured").push((path, stamp, level));
}

/// What a quit does with the controller,
/// as the engine's thread does it.
fn quit(mut controller: Controller) {
    controller.save_session();
    controller.close();
    assert!(crate::session::Session::finish_saves(PROMPT), "the saving thread is done");
}

/// Start again over the same folders,
/// on a drive that answers,
/// and wait until `found` holds.
fn start_again(tree: &TempTree, what: &str, found: impl Fn(&Controller) -> bool) -> Controller {
    let (mut again, _updates) = controller_of(tree);
    again.handle_command(Command::OpenRoot { root: tree.path("music"), select: None, play: false });
    let deadline = Instant::now() + PROMPT;
    while !found(&again) {
        assert!(Instant::now() < deadline, "{what}");
        turn(&mut again);
    }
    return again;
}

/// A rig whose folder has its cache,
/// its facts and every level,
/// over a drive of the pace.
fn measured_rig(tag: &str, pace: Drive) -> (Rig, Switch) {
    let mut rig = Rig::new(&format!("{tag}-{pace:?}"));
    let (drive, switch) = drive_of(pace);
    rig.controller.music_folder_test_hooks = Some(drive);
    rig.open(rig.root());
    rig.rows_show();
    let root: PathBuf = rig.root();
    rig.poll_until("the songs were not measured", |seen| {
        return SONGS.iter().all(|song| return seen.controller.known_gain(&root.join(song)).is_some());
    });
    rig.worker_done();
    return (rig, switch);
}

#[test]
fn a_level_measured_before_a_quit_is_found_by_the_next_start() {
    for pace in DRIVES {
        let (mut rig, switch) = measured_rig("quit-level", pace);
        let song: PathBuf = rig.root().join(SONGS[2]);
        switch.quitting.store(true, Ordering::Release);
        measure(&mut rig.controller, song.clone());
        let Rig { tree, controller, .. } = rig;
        quit(controller);
        let again = start_again(&tree, &format!("{pace:?}: the level did not come back"), |seen| {
            return seen.known_gain(&song) == Some(LEVEL);
        });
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
        rig.controller.handle_command(Command::SetVolume(LEVEL));
        let Rig { tree, controller, .. } = rig;
        quit(controller);
        assert!((crate::session::Session::load().volume - LEVEL).abs() < f32::EPSILON, "{pace:?}: the session");
        let again = start_again(&tree, &format!("{pace:?}: the place did not come back"), |seen| {
            return seen.queue.current_path() == Some(&song);
        });
        quit(again);
        // That start and its end put the place into the folder too, so it needs this computer's record no more.
        let _removed = std::fs::remove_file(crate::session::disposable_session_path());
        let from_the_folder = start_again(&tree, &format!("{pace:?}: the folder did not get the place"), |seen| {
            return seen.queue.current_path() == Some(&song);
        });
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
        let Rig { tree, controller, .. } = rig;
        quit(controller);
        let again = start_again(&tree, &format!("{pace:?}: the place did not come back"), |seen| {
            return seen.queue.current_path() == Some(&song)
                && hidden.join(crate::drive_of_the_folder::MARK_FILE_NAME).is_file()
                && cache_files(&hidden, "facts") > 0;
        });
        quit(again);
        gate.release();
        switch.gate.release();
    }
}

#[test]
fn a_level_handed_to_the_worker_outlives_a_player_that_ends_without_a_quit() {
    let (mut rig, switch) = measured_rig("killed", Drive::Never);
    let song: PathBuf = rig.root().join(SONGS[2]);
    switch.quitting.store(true, Ordering::Release);
    measure(&mut rig.controller, song.clone());
    // One turn hands the level to the worker, as the engine's loop does.
    turn(&mut rig.controller);
    assert!(crate::session::Session::finish_saves(PROMPT), "the saving thread is done");
    let Rig { tree, controller, .. } = rig;
    // Nothing of a quit runs, as when the process is killed.
    std::mem::forget(controller);
    let again = start_again(&tree, "the level did not come back", |seen| return seen.known_gain(&song) == Some(LEVEL));
    quit(again);
    switch.gate.release();
}

#[test]
fn a_kept_level_is_not_given_to_a_file_that_changed_since_and_holds_no_name() {
    let (mut rig, switch) = measured_rig("quit-changed", Drive::Never);
    let song: PathBuf = rig.root().join(SONGS[2]);
    switch.quitting.store(true, Ordering::Release);
    measure(&mut rig.controller, song.clone());
    let Rig { tree, controller, .. } = rig;
    quit(controller);
    let kept: Vec<u8> = every_byte_below(&tree.path("app").join("levels-not-yet-in-the-folder"));
    assert!(!kept.is_empty(), "the level is kept on this computer");
    let name: &[u8] = SONGS[2].as_bytes();
    assert!(!kept.windows(name.len()).any(|part| return part == name), "a file name is readable");
    let mut bytes: Vec<u8> = std::fs::read(&song).expect("the song");
    bytes.push(0);
    std::fs::write(&song, bytes).expect("the song changes");
    let again = start_again(&tree, "the look did not end", |seen| {
        return seen.music_folder_start.integrated_looks > 0 && seen.known_gain(&tree.path("music").join(SONGS[0])).is_some();
    });
    assert_ne!(again.known_gain(&song), Some(LEVEL), "the level of the file as it was");
    quit(again);
    switch.gate.release();
}

/// The bytes of every file below a folder,
/// one after another.
fn every_byte_below(folder: &Path) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    for one in std::fs::read_dir(folder).expect("the kept folder").flatten() {
        for file in std::fs::read_dir(one.path()).expect("one music folder's").flatten() {
            bytes.extend(std::fs::read(file.path()).expect("a kept file"));
        }
    }
    return bytes;
}

/// Takes five seconds to free,
/// as a library of a million tracks takes its time.
struct SlowToFree;

impl Drop for SlowToFree {
    fn drop(&mut self) {
        std::thread::sleep(Duration::from_secs(5));
    }
}

#[test]
fn a_close_does_not_wait_for_the_worker_to_free_what_it_held() {
    let mut rig = Rig::new("quit-slow-to-free");
    let held = SlowToFree;
    rig.controller.music_folder_test_hooks = Some(hooks(move |_question| {
        let _held = &held;
    }));
    rig.open(rig.root());
    rig.rows_show();
    rig.worker_done();
    // The worker now holds the only use of the hooks, and frees them when it ends.
    rig.controller.music_folder_test_hooks = None;
    let library = rig.controller.music_folder_start.library.take().expect("the folder is open");
    let began = Instant::now();
    library.close_within(PROMPT);
    let took: Duration = began.elapsed();
    assert!(took < Duration::from_secs(4), "the close took {took:?}");
}

#[test]
fn a_second_start_while_the_first_still_ends_finds_the_level_and_undoes_nothing() {
    let (mut rig, switch) = measured_rig("quit-second-start", Drive::Never);
    let song: PathBuf = rig.root().join(SONGS[2]);
    switch.quitting.store(true, Ordering::Release);
    measure(&mut rig.controller, song.clone());
    let Rig { tree, controller, .. } = rig;
    quit(controller);
    let second = start_again(&tree, "the second start did not find the level", |seen| {
        return seen.known_gain(&song) == Some(LEVEL);
    });
    quit(second);
    // The first copy's worker is let go and writes what it held.
    switch.gate.release();
    let third = start_again(&tree, "the level was undone", |seen| return seen.known_gain(&song) == Some(LEVEL));
    quit(third);
}
