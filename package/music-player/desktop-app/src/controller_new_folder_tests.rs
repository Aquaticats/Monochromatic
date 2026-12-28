//! A folder with no cache yet is walked before its cache is made,
//! and a kept list asks its drive in few steps
use crate::command::{
    Command,
    Update,
};
use crate::controller::Controller;
use crate::music_folder_cache::CACHE_FOLDER_NAME;
use crate::music_folder_library_service::DesktopTestHooks;
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
use monochromatic_waiting_in_tests::A_HANG;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    Weak,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a test waits for what a held drive must not keep back.
const PROMPT: Duration = monochromatic_waiting_in_tests::A_HANG;
/// How long the drive of the timed tests takes for each question.
const EACH_QUESTION: Duration = Duration::from_millis(500);
/// A level no measurement of the fixture gives.
const LEVEL: f32 = 0.25;
/// The songs of the music folder.
const SONGS: [&str; 3] = ["a.flac", "b.flac", "c.flac"];

/// One question a drive was asked:
/// its name,
/// when it was asked and when it was answered.
type Question = (String, Instant, Instant);

/// Holds chosen questions of a drive until a test lets them go.
#[derive(Default)]
struct Gate {
    open: Mutex<bool>,
    changed: Condvar,
}

impl Gate {
    fn wait(&self) {
        let mut open = self.open.lock().expect("gate");
        while !*open {
            open = self.changed.wait(open).expect("gate");
        }
    }

    fn release(&self) {
        *self.open.lock().expect("gate") = true;
        self.changed.notify_all();
    }
}

fn hooks(answer: impl Fn(&str) + Send + Sync + 'static) -> Arc<DesktopTestHooks> {
    return Arc::new(DesktopTestHooks {
        on_open_read: None,
        before_append: None,
        before_new_file: None,
        on_cache_operation: Some(Box::new(answer)),
    });
}

/// A drive that answers the lookup of the cache folder and holds every question after it.
fn held_after_the_lookup() -> (Arc<DesktopTestHooks>, Arc<Gate>) {
    let gate: Arc<Gate> = Arc::default();
    let held = Arc::clone(&gate);
    let drive = hooks(move |question| {
        if question != "find_cache_folder" {
            held.wait();
        }
    });
    return (drive, gate);
}

/// A drive that takes its time for each question and records it.
fn timed() -> (Arc<DesktopTestHooks>, Arc<Mutex<Vec<Question>>>) {
    let asked: Arc<Mutex<Vec<Question>>> = Arc::default();
    let record = Arc::clone(&asked);
    let drive = hooks(move |question| {
        // The end of the mark's read is told for another test and asks the drive nothing.
        if question == "mark_was_read" {
            return;
        }
        let began = Instant::now();
        std::thread::sleep(EACH_QUESTION);
        record
            .lock()
            .expect("record")
            .push((question.to_owned(), began, Instant::now()));
    });
    return (drive, asked);
}

/// The most questions answered by then that were asked one after another,
/// each after the answer before it.
fn longest_chain(
    asked: &Arc<Mutex<Vec<Question>>>,
    by: Instant,
) -> (usize, Vec<String>) {
    let mut answered: Vec<Question> = asked
        .lock()
        .expect("record")
        .iter()
        .filter(|one| return one.2 <= by)
        .cloned()
        .collect();
    answered.sort_by_key(|one| return one.1);
    let mut lengths: Vec<usize> = Vec::new();
    for (index, one) in answered.iter().enumerate() {
        let before: usize = (0..index)
            .filter(|&other| return answered[other].2 <= one.1)
            .map(|other| return lengths[other])
            .max()
            .unwrap_or(0);
        lengths.push(before + 1);
    }
    let names: Vec<String> = answered.into_iter().map(|one| return one.0).collect();
    return (lengths.into_iter().max().unwrap_or(0), names);
}

struct Rig {
    tree: TempTree,
    controller: Controller,
    updates: Arc<Mutex<Vec<Update>>>,
}

fn controller_of(tree: &TempTree) -> (Controller, Arc<Mutex<Vec<Update>>>) {
    let updates: Arc<Mutex<Vec<Update>>> = Arc::default();
    let sink = Arc::clone(&updates);
    let mut controller = Controller::new(
        Box::new(move |update| sink.lock().expect("sink").push(update)),
        None,
        CacheHandle::open_degraded(),
    );
    controller.music_folder_test_paths = Some((tree.path("app"), tree.path("home")));
    controller.folder_questions.answers_are_polled_in_a_test = true;
    return (controller, updates);
}

fn put_songs(folder: &Path) {
    std::fs::create_dir_all(folder).expect("folder");
    for name in SONGS {
        std::fs::copy("fixture/tone.flac", folder.join(name)).expect("copied");
    }
}

impl Rig {
    fn new(tag: &str) -> Rig {
        crate::session::disposable_session_path();
        let tree = TempTree::new(tag);
        put_songs(&tree.path("music"));
        std::fs::create_dir_all(tree.path("home")).expect("home");
        let (controller, updates) = controller_of(&tree);
        return Rig {
            tree,
            controller,
            updates,
        };
    }

    fn root(&self) -> PathBuf {
        return self.tree.path("music");
    }

    fn hidden(&self) -> PathBuf {
        return self.root().join(CACHE_FOLDER_NAME);
    }

    fn open(
        &mut self,
        root: PathBuf,
    ) {
        self.controller.handle_command(Command::OpenRoot {
            root,
            select: None,
            play: false,
        });
    }

    fn poll_until(
        &mut self,
        what: &str,
        done: impl Fn(&Rig) -> bool,
    ) {
        let deadline = Instant::now() + PROMPT;
        while !done(self) {
            assert!(Instant::now() < deadline, "{what}");
            turn(&mut self.controller);
        }
    }

    fn rows_show(&mut self) {
        self.poll_until("no row was shown", |rig| {
            return rows(&rig.updates) >= SONGS.len();
        });
    }
}

fn turn(controller: &mut Controller) {
    controller.poll_music_folder_events();
    controller.poll_restore_events();
    std::thread::sleep(Duration::from_millis(1));
}

/// The rows the window was last given.
fn rows(updates: &Arc<Mutex<Vec<Update>>>) -> usize {
    let given = updates.lock().expect("sink");
    for update in given.iter().rev() {
        match update {
            Update::Queue(names)
            | Update::Reconciled {
                names,
                ..
            }
            | Update::WalkedList {
                names,
                ..
            } => {
                return names.clone().shared().len();
            }
            _ => {}
        }
    }
    return 0;
}

/// The files of the hidden folder whose names hold the text.
fn cache_files(
    hidden: &Path,
    holding: &str,
) -> usize {
    let Ok(entries) = std::fs::read_dir(hidden) else {
        return 0;
    };
    return entries
        .filter_map(|entry| return entry.ok())
        .filter(|entry| return entry.file_name().to_string_lossy().contains(holding))
        .count();
}

impl Rig {
    /// Wait until the worker has done everything it was asked so far,
    /// its opening among that.
    /// The wait is for a real disk write and the events that came with it,
    /// so only a hang ends it.
    fn worker_done(&mut self) {
        let (reached_in, reached) = std::sync::mpsc::channel();
        self.controller
            .music_folder_start
            .library
            .as_ref()
            .expect("the folder is open")
            .say_when_written(reached_in)
            .expect("the worker runs");
        let deadline = Instant::now() + A_HANG;
        while reached.try_recv().is_err() {
            assert!(Instant::now() < deadline, "the worker did not get through");
            turn(&mut self.controller);
        }
    }

    /// Choose a song by its row and keep the place in it.
    fn play_and_keep(
        &mut self,
        row: usize,
    ) {
        self.controller.handle_command(Command::SelectIndex(row));
        self.controller.handle_command(Command::Play);
        self.controller.flush_listening_state_now();
    }
}

/// Wait until the worker that holds the watched hooks has ended,
/// so everything it was asked to write is on the drive
/// and its writer number is free for the next start.
/// What:
///     `Weak` points at what an `Arc` holds and does not count as a holder.
/// Why:
///     A worker has let its hooks go when it has ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function workerEnded(worker: WeakRef<DesktopTestHooks>): Promise<void>
/// ```
fn worker_ended(worker: &Weak<DesktopTestHooks>) {
    // Its last write is forced to a real disk, so only a hang ends the wait.
    let deadline = Instant::now() + A_HANG;
    while worker.strong_count() > 0 {
        assert!(Instant::now() < deadline, "the folder's worker did not end");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// What:
///     `#[path]` names the file of a test module inside this one.
/// Why:
///     The tests of a quit open their folders with the rig of this file.
/// In TS you'd write (pseudocode):
/// import './controller_quit_tests';
#[path = "controller_quit_tests.rs"]
mod quit_tests;

#[test]
fn a_new_folder_shows_its_rows_while_its_cache_is_still_being_made() {
    let mut rig = Rig::new("new-folder-rows");
    let (drive, gate) = held_after_the_lookup();
    rig.controller.music_folder_test_hooks = Some(drive);
    rig.open(rig.root());
    rig.rows_show();
    assert!(!rig.hidden().exists(), "nothing was made before the rows");
    gate.release();
    rig.worker_done();
    assert!(
        rig.hidden()
            .join(crate::drive_of_the_folder::MARK_FILE_NAME)
            .is_file(),
        "the mark is made after"
    );
}

#[test]
fn a_new_folders_first_row_is_one_question_of_the_cache_away() {
    let mut rig = Rig::new("new-folder-chain");
    let (drive, asked) = timed();
    rig.controller.music_folder_test_hooks = Some(drive);
    rig.open(rig.root());
    rig.rows_show();
    let (chain, names) = longest_chain(&asked, Instant::now());
    assert_eq!(
        chain, 1,
        "questions answered before the first row: {names:?}"
    );
}

#[test]
fn a_place_and_levels_that_come_before_the_cache_are_written_once_it_is_there() {
    let mut rig = Rig::new("new-folder-early-writes");
    let (drive, gate) = held_after_the_lookup();
    // The controller and the folder's worker hold the hooks; what is left after the drop is the worker.
    let worker: Weak<DesktopTestHooks> = Arc::downgrade(&drive);
    rig.controller.music_folder_test_hooks = Some(drive);
    rig.open(rig.root());
    rig.rows_show();
    rig.play_and_keep(1);
    // The sweep of the whole list waits to hear that the folder takes writes, so the level of one song is put where
    // the sweep and the player put theirs.
    let measured: PathBuf = rig.root().join(SONGS[1]);
    let about = std::fs::metadata(&measured).expect("the song");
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
    rig.controller
        .music_folder_start
        .measured
        .lock()
        .expect("measured")
        .push((measured, stamp, level));
    turn(&mut rig.controller);
    assert!(!rig.hidden().exists(), "the cache is not there yet");
    gate.release();
    let hidden: PathBuf = rig.hidden();
    // Wait for the queued writes, then ask for the level to be written and wait for that too,
    // as a quit would before it lets go of the worker.
    rig.worker_done();
    rig.controller
        .music_folder_start
        .library
        .as_ref()
        .expect("the folder is open")
        .flush_facts()
        .expect("the worker runs");
    rig.worker_done();
    assert!(
        cache_files(&hidden, "facts") > 0,
        "the levels were not written"
    );
    assert!(
        cache_files(&hidden, "listening") > 0,
        "the place was not written"
    );
    let played: PathBuf = rig.root().join(SONGS[1]);
    drop(rig.controller);
    // The drop waits only a moment for the worker. A start while the worker still holds its writer number takes
    // another number and reads none of this number's files until a take-over or a new measure.
    worker_ended(&worker);
    let (mut again, updates) = controller_of(&rig.tree);
    again.handle_command(Command::OpenRoot {
        root: rig.tree.path("music"),
        select: None,
        play: false,
    });
    let deadline = Instant::now() + A_HANG;
    while again.queue.current_path() != Some(&played) {
        assert!(
            Instant::now() < deadline,
            "the kept place did not come back"
        );
        turn(&mut again);
    }
    assert_eq!(rows(&updates), SONGS.len());
    assert_eq!(
        again.known_gain(&played),
        Some(LEVEL),
        "the level came back"
    );
}

#[test]
fn two_apps_opening_the_same_new_folder_both_show_it_and_share_one_mark() {
    let mut first = Rig::new("new-folder-two-apps");
    let (second_controller, second_updates) = controller_of(&first.tree);
    let (first_drive, first_gate) = held_after_the_lookup();
    let (second_drive, second_gate) = held_after_the_lookup();
    first.controller.music_folder_test_hooks = Some(first_drive);
    let mut second = Rig {
        tree: TempTree::new("new-folder-two-apps-second"),
        controller: second_controller,
        updates: second_updates,
    };
    second.controller.music_folder_test_hooks = Some(second_drive);
    let root: PathBuf = first.root();
    first.open(root.clone());
    second.open(root);
    first.rows_show();
    second.rows_show();
    first_gate.release();
    second_gate.release();
    first.worker_done();
    second.worker_done();
    first.play_and_keep(0);
    second.play_and_keep(1);
    let hidden: PathBuf = first.hidden();
    first.poll_until(
        "each app did not write a listening state of its own",
        |_| return cache_files(&hidden, "listening") == 2,
    );
    let mark: String =
        std::fs::read_to_string(hidden.join(crate::drive_of_the_folder::MARK_FILE_NAME))
            .expect("the mark");
    assert_eq!(mark.lines().count(), 1, "one mark: {mark:?}");
}

#[test]
fn a_drive_unplugged_before_the_cache_was_made_leaves_no_mark_on_its_empty_mount_point() {
    let mut rig = Rig::new("new-folder-unplugged");
    let (drive, gate) = held_after_the_lookup();
    rig.controller.music_folder_test_hooks = Some(drive);
    rig.open(rig.root());
    rig.rows_show();
    std::fs::rename(rig.root(), rig.tree.path("away")).expect("the drive leaves");
    std::fs::create_dir(rig.root()).expect("its mount point stays");
    gate.release();
    rig.worker_done();
    // A mark would make the empty folder pass for this library. What a later write of levels does there is as after
    // any walk: it makes the hidden folder in whatever folder is at the path.
    assert!(
        !rig.hidden()
            .join(crate::drive_of_the_folder::MARK_FILE_NAME)
            .exists(),
        "no mark where the drive was"
    );
    assert_eq!(rig.controller.queue.len(), SONGS.len(), "the rows stay");
}

#[cfg(unix)]
#[test]
fn a_drive_that_stops_answering_before_the_cache_was_made_leaves_the_place_on_this_computer() {
    if crate::folder_rights_and_links_for_tests::writing_cannot_be_taken_away() {
        return;
    }
    let mut rig = Rig::new("new-folder-refused");
    let (drive, gate) = held_after_the_lookup();
    rig.controller.music_folder_test_hooks = Some(drive);
    rig.open(rig.root());
    rig.rows_show();
    rig.play_and_keep(1);
    let locked = crate::folder_rights_and_links_for_tests::Locked::without_search(&rig.root());
    gate.release();
    rig.poll_until("the refused cache was not given up", |seen| {
        return seen.controller.music_folder_start.library.is_none();
    });
    drop(locked);
    crate::session::Session::finish_saves(PROMPT);
    let kept = crate::session::Session::load()
        .last_place
        .expect("the place is kept on this computer");
    assert_eq!(
        kept.track,
        crate::session::hash_of_a_track(SONGS[1].as_bytes())
    );
}

#[test]
fn a_folder_closed_before_its_cache_was_made_leaves_the_next_folder_alone() {
    let mut rig = Rig::new("new-folder-closed");
    let other: PathBuf = rig.tree.path("other");
    std::fs::create_dir_all(&other).expect("folder");
    std::fs::copy("fixture/tone.flac", other.join("o.flac")).expect("copied");
    let (drive, gate) = held_after_the_lookup();
    rig.controller.music_folder_test_hooks = Some(drive);
    rig.open(rig.root());
    rig.rows_show();
    rig.controller.music_folder_test_hooks = None;
    rig.open(other.clone());
    rig.poll_until("the next folder was not shown", |seen| {
        return seen.controller.queue.tracks() == [other.join("o.flac")];
    });
    rig.worker_done();
    gate.release();
    let mark: PathBuf = rig
        .hidden()
        .join(crate::drive_of_the_folder::MARK_FILE_NAME);
    rig.poll_until("the folder that was left got no mark", |_| {
        return mark.is_file();
    });
    assert_eq!(
        rig.controller.queue.tracks(),
        [other.join("o.flac")],
        "nothing of it reaches the window"
    );
}

#[test]
fn a_kept_list_is_three_questions_one_after_another_from_the_window() {
    let mut rig = Rig::new("kept-list-chain");
    rig.open(rig.root());
    rig.rows_show();
    rig.worker_done();
    rig.play_and_keep(1);
    let hidden: PathBuf = rig.hidden();
    // The worker is asked to write the place and the barrier waits until the write is done.
    rig.worker_done();
    assert!(
        cache_files(&hidden, "facts") > 0,
        "nothing was kept of the facts"
    );
    assert!(
        cache_files(&hidden, "listening") > 0,
        "nothing was kept of the place"
    );
    let played: PathBuf = rig.root().join(SONGS[1]);
    let Rig {
        tree,
        controller,
        ..
    } = rig;
    drop(controller);
    let (reopened, told) = controller_of(&tree);
    let mut again = Rig {
        tree,
        controller: reopened,
        updates: told,
    };
    let (drive, asked) = timed();
    again.controller.music_folder_test_hooks = Some(drive);
    again.open(again.root());
    again.rows_show();
    let (chain, names) = longest_chain(&asked, Instant::now());
    assert_eq!(chain, 3, "questions before the kept list showed: {names:?}");
    assert_eq!(
        again.controller.queue.current_path(),
        Some(&played),
        "the kept place is right"
    );
}
