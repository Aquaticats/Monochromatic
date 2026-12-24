//! Played notices of an eject,
//! on a folder of copied fixtures.

/// The code under test and its imports.
use super::*;
/// Commands a person gives.
use crate::command::Command;
/// A cache that keeps nothing.
use crate::peakcache::CacheHandle;
/// A folder that is removed with the test.
use crate::refresh_test_support::TempTree;
/// The sending end of a played watch.
use std::sync::mpsc::Sender;
/// Shared state of the played watches.
use std::sync::{
    Arc,
    Mutex,
};

/// How long a thing that should happen is waited for.
const PATIENCE: Duration = Duration::from_secs(20);
/// How long a thing that should not happen is waited for.
const QUIET: Duration = Duration::from_millis(300);
/// The place the tests seek to.
const PLACE: f64 = 1.0;

/// The played watches,
/// in the order they were started.
type Watches = Arc<Mutex<Vec<(PathBuf, Sender<DriveNotice>)>>>;

/// A folder with tracks in it.
fn library(tree: &TempTree, name: &str) -> PathBuf {
    let root: PathBuf = tree.root.join(name);
    std::fs::create_dir(&root).expect("the folder is made");
    for track in ["a1.flac", "a2.flac"] {
        std::fs::copy("fixture/seek.flac", root.join(track)).expect("the fixture is copied");
    }
    return root;
}

/// A controller with a folder open and played watches.
struct Rig {
    /// Keeps the folder.
    tree: TempTree,
    /// For each gone folder told,
    /// whether it was called ejected.
    gone: Arc<Mutex<Vec<bool>>>,
    /// The opened folder.
    // Only the Linux test of the open files reads it.
    #[cfg(target_os = "linux")]
    root: PathBuf,
    /// The controller.
    controller: Controller,
    /// Watches started so far.
    watches: Watches,
}

/// The measuring's gate is one for the whole program,
/// so a test leaves it open for the next one where they share a process.
impl Drop for Rig {
    /// Open the gate.
    fn drop(&mut self) {
        SweepGate::shared().set_drive_leaving(false);
    }
}

impl Rig {
    /// Open a folder and play.
    fn new(tag: &str) -> Rig {
        crate::session::disposable_session_path();
        let tree = TempTree::new(tag);
        let root: PathBuf = library(&tree, "library");
        let gone: Arc<Mutex<Vec<bool>>> = Arc::default();
        let told = Arc::clone(&gone);
        let mut controller = Controller::new(
            Box::new(move |update| {
                if let crate::command::Update::FolderGone { ejected, .. } = update {
                    told.lock().expect("not poisoned").push(ejected);
                }
            }),
            None,
            CacheHandle::open_degraded(),
        );
        let watches: Watches = Arc::default();
        let made = Arc::clone(&watches);
        controller.drive.start = Some(Box::new(move |path| {
            let (watch, sender) = crate::drive_watch::played(path);
            made.lock().expect("not poisoned").push((path.to_path_buf(), sender));
            return watch;
        }));
        controller.handle_command(Command::OpenRoot { root: root.clone(), select: None, play: true });
        controller.tend_drive_watch();
        assert!(controller.playing, "the folder opened and plays");
        return Rig {
            tree,
            gone,
            #[cfg(target_os = "linux")]
            root,
            controller,
            watches,
        };
    }

    /// The playing track.
    fn track(&self) -> PathBuf {
        return self.controller.queue.current_path().expect("a track").clone();
    }

    /// Wait until the playing track is all in memory.
    fn until_whole(&self) {
        let track: PathBuf = self.track();
        until("the track is read whole", || return self.controller.read_ahead.holds_whole(&track));
    }

    /// Play from a drive too slow to get the track whole,
    /// at `PLACE`.
    fn unfinished(&mut self) {
        self.until_whole();
        self.controller.seek(PLACE);
        let track: PathBuf = self.track();
        self.controller.read_ahead.play_from_a_slow_drive(&track);
        until("the slow file is open", || return crate::files_on_the_drive::open_now() > 0);
    }

    /// Send a notice through the watch of number `which` and let the controller act.
    fn tell(&mut self, which: usize, notice: DriveNotice) -> bool {
        let sent: bool = self.watches.lock().expect("not poisoned")[which].1.send(notice).is_ok();
        self.controller.tend_drive_watch();
        return sent;
    }

    /// Ask for an unmount and give the channel that says how many files were open at the answer.
    fn eject(&mut self) -> mpsc::Receiver<usize> {
        let (notice, answered) = unmount_requested();
        assert!(self.tell(0, notice), "the watch listens");
        return answered;
    }
}

/// A notice whose answer is seen on a channel.
fn unmount_requested() -> (DriveNotice, mpsc::Receiver<usize>) {
    let (said, answered) = mpsc::channel::<usize>();
    let notice = DriveNotice::UnmountRequested {
        asked: Instant::now(),
        answer: Box::new(move || {
            let _ = said.send(crate::files_on_the_drive::open_now());
        }),
    };
    return (notice, answered);
}

/// Wait until `done`.
fn until(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + PATIENCE;
    while !done() {
        assert!(Instant::now() < deadline, "it did not happen: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What is not whole pauses at its place,
/// is closed,
/// and the answer comes with nothing open.
#[test]
fn an_eject_pauses_an_unfinished_track_keeps_its_place_and_answers_with_nothing_open() {
    let mut rig = Rig::new("eject-unfinished");
    rig.unfinished();
    let answered = rig.eject();
    assert!(SweepGate::shared().is_drive_leaving(), "the measuring is held");
    assert!(!rig.controller.playing, "playing paused");
    assert!(rig.controller.source.is_none(), "the decoder is gone");
    assert_eq!(answered.recv_timeout(ANSWER_WITHIN).expect("answered"), 0, "no file was open at the answer");
    let session = crate::session::Session::load();
    assert_eq!(session.position_secs, PLACE, "the place is written");
    assert!(!rig.controller.can_be_read(&rig.track()), "nothing is opened from the drive");
}

/// The answer waits for a file that is still open.
#[test]
fn the_answer_waits_until_the_last_file_closes() {
    let mut rig = Rig::new("eject-waits");
    rig.until_whole();
    let held = crate::files_on_the_drive::OpenOnTheDrive::new();
    let answered = rig.eject();
    assert!(answered.recv_timeout(QUIET).is_err(), "not answered while a file is open");
    drop(held);
    assert_eq!(answered.recv_timeout(PATIENCE).expect("answered"), 0);
}

/// A track that is all in memory sounds on.
#[test]
fn a_whole_track_goes_on_playing() {
    let mut rig = Rig::new("eject-whole");
    rig.until_whole();
    let answered = rig.eject();
    assert!(rig.controller.playing, "it sounds on");
    assert!(rig.controller.source.is_some());
    assert_eq!(answered.recv_timeout(PATIENCE).expect("answered"), 0);
}

/// A cancelled eject plays on from the place,
/// only what it paused,
/// and a notice that comes twice is answered twice.
#[test]
fn a_called_off_eject_goes_on_as_before_and_a_second_notice_is_answered_too() {
    let mut rig = Rig::new("eject-cancelled");
    rig.unfinished();
    let first = rig.eject();
    let second = rig.eject();
    assert!(first.recv_timeout(PATIENCE).is_ok() && second.recv_timeout(PATIENCE).is_ok(), "both answered");
    rig.tell(0, DriveNotice::RemovalCancelled);
    assert!(!SweepGate::shared().is_drive_leaving(), "the measuring goes on");
    assert!(rig.controller.playing, "playing again");
    assert!((rig.controller.audible_secs() - PLACE).abs() < 0.1, "at the place");
}

/// What a person had paused stays paused.
#[test]
fn a_called_off_eject_leaves_a_paused_track_paused() {
    let mut rig = Rig::new("eject-paused");
    rig.controller.set_playing(false);
    rig.unfinished();
    let _answered = rig.eject();
    assert!(rig.controller.source.is_none(), "taken out although paused");
    rig.tell(0, DriveNotice::RemovalCancelled);
    assert!(rig.controller.source.is_some(), "loaded again");
    assert!(!rig.controller.playing, "still paused");
}

/// A notice for a folder that was left changes nothing.
#[test]
fn a_notice_about_the_folder_before_changes_nothing() {
    let mut rig = Rig::new("eject-other-volume");
    let other: PathBuf = library(&rig.tree, "other");
    rig.controller.handle_command(Command::OpenRoot { root: other, select: None, play: true });
    rig.controller.tend_drive_watch();
    let (notice, answered) = unmount_requested();
    assert!(!rig.tell(0, notice), "nobody listens to the old watch");
    assert!(answered.recv_timeout(QUIET).is_err());
    assert!(!SweepGate::shared().is_drive_leaving());
    assert!(rig.controller.playing);
}

/// A notice that comes before the folder is listed holds the opening back from its files.
#[test]
fn a_notice_while_a_folder_is_being_opened_opens_nothing_on_it() {
    let mut rig = Rig::new("eject-opening");
    let other: PathBuf = library(&rig.tree, "other");
    let inside: PathBuf = other.clone();
    rig.controller.folder_questions.answers_are_polled_in_a_test = true;
    rig.controller.handle_command(Command::OpenRoot { root: other, select: None, play: true });
    rig.controller.tend_drive_watch();
    let (notice, answered) = unmount_requested();
    assert!(rig.tell(1, notice));
    let deadline = Instant::now() + PATIENCE;
    while !rig.controller.queue.tracks().first().is_some_and(|track| return track.starts_with(&inside)) {
        assert!(Instant::now() < deadline, "the folder is listed");
        rig.controller.poll_folder_answers();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(answered.recv_timeout(PATIENCE).expect("answered"), 0);
    let loaded = rig.controller.loaded_file.as_ref().map(|(path, _key)| return path.starts_with(&inside));
    assert_ne!(loaded, Some(true), "no track of the folder is loaded");
    assert!(!rig.controller.playing);
    assert_eq!(crate::files_on_the_drive::open_now(), 0);
}

/// A pulled drive is told as a gone folder at once.
#[test]
fn a_removed_drive_is_a_gone_folder_without_a_look() {
    let mut rig = Rig::new("eject-removed");
    rig.unfinished();
    rig.tell(0, DriveNotice::Removed);
    assert!(rig.controller.music_folder_start.folder_gone);
    assert!(!rig.controller.playing);
    assert_eq!(*rig.gone.lock().expect("not poisoned"), [false], "a pulled drive is told as before");
}

/// A drive the person ejected is a gone folder that nobody is told about.
#[test]
fn an_ejected_drive_is_a_gone_folder_without_a_message() {
    let mut rig = Rig::new("eject-then-removed");
    rig.until_whole();
    let _answered = rig.eject();
    rig.tell(0, DriveNotice::Removed);
    assert_eq!(*rig.gone.lock().expect("not poisoned"), [true]);
}

/// The system's own list of open files agrees:
/// the player's file is found before the eject and not after the answer,
/// and a file held on purpose is found again.
#[cfg(target_os = "linux")]
#[test]
fn after_the_answer_no_process_holds_a_file_of_the_folder() {
    use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::UseTarget;
    use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::which_programs_use_a_file_or_folder::processes_using_until;
    let mut rig = Rig::new("eject-holds-nothing");
    rig.until_whole();
    let root: PathBuf = rig.root.canonicalize().expect("the folder");
    let users = || {
        return processes_using_until(Path::new("/proc"), &UseTarget::Inside(&root), 0, None)
            .users
            .iter()
            .any(|user| return user.pid == i64::from(std::process::id()));
    };
    let large: PathBuf = root.join("large.bin");
    std::fs::write(&large, vec![0_u8; 8 * 1024 * 1024]).expect("a large file");
    let track: PathBuf = rig.track();
    rig.controller.read_ahead.play_without_room(&track, &large);
    until("the player holds a file of the folder", users);
    let answered = rig.eject();
    answered.recv_timeout(PATIENCE).expect("answered");
    assert!(!users(), "nothing under the folder is held");
    let held = std::fs::File::open(root.join("a1.flac")).expect("the control");
    assert!(users(), "the control's file is found");
    drop(held);
}

/// A drive whose first measuring is cut short by an eject.
struct Ejected {
    /// How often the track was measured.
    measured: Arc<std::sync::atomic::AtomicUsize>,
}

impl crate::measure::shared_by_sweeps::Drive for Ejected {
    /// Every file has one stamp.
    fn stamp(&self, _path: &Path) -> Option<(u64, crate::sweep_report::FileStamp)> {
        return Some((1, crate::sweep_report::FileStamp { size: 1, time_nanos: 0 }));
    }

    /// The first time:
    /// the eject comes,
    /// a read is refused,
    /// and the decoder makes something of the part it has.
    fn measure(
        &self,
        _path: &Path,
    ) -> Result<truepeak_core::Decision, crate::measure::shared_by_sweeps::Unmeasured> {
        let decision = crate::truepeak::resolve_full(Path::new("fixture/tone.flac")).expect("the fixture measures");
        if self.measured.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
            SweepGate::shared().set_drive_leaving(true);
            assert!(crate::files_on_the_drive::refuse_while_the_drive_leaves().is_err());
        }
        return Ok(decision);
    }

    /// Not asked for.
    fn duration_secs(&self, _path: &Path) -> Option<f64> {
        return None;
    }
}

/// The measuring drops the track it is on,
/// stands still,
/// and measures it again when the drive stays.
#[test]
fn the_measuring_drops_its_track_and_measures_it_when_the_drive_stays() {
    use crate::sweep_report::{SweepJob, SweepReport};
    SweepGate::shared().set_drive_leaving(false);
    let measured: Arc<std::sync::atomic::AtomicUsize> = Arc::default();
    let sweeps = Arc::new(crate::measure::shared_by_sweeps::SharedBySweeps::new(
        Arc::new(Ejected { measured: Arc::clone(&measured) }),
        Arc::default(),
        1,
        PATIENCE,
    ));
    let reports: Arc<Mutex<usize>> = Arc::default();
    let heard = Arc::clone(&reports);
    crate::measure::spawn_queue_measurement(SweepJob {
        tracks: vec![PathBuf::from("/memory/1.flac")],
        current: None,
        cache: CacheHandle::open_degraded(),
        sink: crate::sweep_report::sink_from(move |report| {
            if matches!(report, SweepReport::Measures { .. }) {
                *heard.lock().expect("not poisoned") += 1;
            }
        }),
        generation: 1,
        gate: SweepGate::shared(),
        sweeps,
        quiet: false,
        listed: false,
        announce: Vec::new(),
        pages: Vec::new(),
        refresh_id: None,
        on_measured: None,
        private_levels: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        known_facts: Arc::default(),
    });
    until("the first measuring", || return measured.load(std::sync::atomic::Ordering::SeqCst) == 1);
    std::thread::sleep(QUIET);
    assert_eq!(*reports.lock().expect("not poisoned"), 0, "nothing is told of a cut reading");
    SweepGate::shared().set_drive_leaving(false);
    until("the track is told", || return *reports.lock().expect("not poisoned") == 1);
    assert_eq!(measured.load(std::sync::atomic::Ordering::SeqCst), 2, "measured again");
}

/// A background reading that stands back for what is heard may hold a file open:
/// an eject lets it go on,
/// to be refused and to close.
#[test]
fn an_eject_wakes_a_reading_that_waits_for_what_is_heard() {
    SweepGate::shared().set_drive_leaving(false);
    let heard = crate::what_is_heard_goes_first::HeardFirst::shared();
    let raised = heard.raise();
    let (went_on, woke) = mpsc::channel::<()>();
    let waiting = std::thread::spawn(move || {
        let sweeps = crate::measure::shared_by_sweeps::SharedBySweeps::default();
        let turn = sweeps.turns.take(1);
        turn.wait_to_read();
        let _ = went_on.send(());
    });
    assert!(woke.recv_timeout(QUIET).is_err(), "it stands back");
    SweepGate::shared().set_drive_leaving(true);
    assert!(woke.recv_timeout(PATIENCE).is_ok(), "the eject lets it go on");
    waiting.join().expect("the thread ends");
    drop(raised);
    SweepGate::shared().set_drive_leaving(false);
}

/// The saved track can be deleted while its drive is away.
/// Its place belongs to it:
/// no other track takes the place or starts to play.
fn the_track_that_is_gone_takes_nothing_with_it(tag: &str, back: fn(&mut Rig)) {
    let mut rig = Rig::new(tag);
    rig.unfinished();
    let track: PathBuf = rig.track();
    let answered = rig.eject();
    answered.recv_timeout(PATIENCE).expect("answered");
    std::fs::remove_file(&track).expect("the track is deleted");
    back(&mut rig);
    // The turns that follow: the look at the folder answers and the list is compared with the drive.
    for _turn in 0..40 {
        rig.controller.poll_folder_presence();
        rig.controller.poll_folder_answers();
        rig.controller.poll_folder_wait();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!rig.controller.playing, "nothing plays on its own");
    assert!(rig.controller.source.is_none(), "no other track is loaded in its place");
    // The row stays until the list is compared with the drive, which takes it out and selects none.
    assert!(rig.controller.queue.current_path().is_none_or(|path| return path == &track), "no other is selected");
}

#[test]
fn a_called_off_eject_whose_track_is_gone_plays_no_other_track() {
    the_track_that_is_gone_takes_nothing_with_it("eject-cancelled-track-gone", |rig| {
        rig.tell(0, DriveNotice::RemovalCancelled);
    });
}

#[test]
fn a_drive_that_returns_without_the_saved_track_loads_no_other_track() {
    the_track_that_is_gone_takes_nothing_with_it("returned-track-gone", |rig| {
        rig.controller.folder_came_back();
    });
}
