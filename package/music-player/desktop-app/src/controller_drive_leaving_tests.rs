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
const PATIENCE: Duration = crate::time_limits_for_tests::A_HANG;
/// How long a thing that should not happen is waited for.
const QUIET: Duration = Duration::from_millis(300);
/// The place the tests seek to.
const PLACE: f64 = 1.0;

/// The played watches,
/// in the order they were started.
type Watches = Arc<Mutex<Vec<(PathBuf, Sender<DriveNotice>)>>>;

/// A folder with tracks in it.
fn library(
    tree: &TempTree,
    name: &str,
) -> PathBuf {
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
                if let crate::command::Update::FolderGone {
                    ejected,
                    ..
                } = update
                {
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
            made.lock()
                .expect("not poisoned")
                .push((path.to_path_buf(), sender));
            return watch;
        }));
        controller.handle_command(Command::OpenRoot {
            root: root.clone(),
            select: None,
            play: true,
        });
        controller.tend_drive_watch();
        assert!(controller.audio.is_playing(), "the folder opened and plays");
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
        return self
            .controller
            .queue
            .current_path()
            .expect("a track")
            .clone();
    }

    /// Wait until the playing track is all in memory.
    fn until_whole(&self) {
        let track: PathBuf = self.track();
        until("the track is read whole", || {
            return self.controller.read_ahead.holds_whole(&track);
        });
    }

    /// Play from a drive too slow to get the track whole,
    /// at `PLACE`.
    fn unfinished(&mut self) {
        self.until_whole();
        self.controller.seek(PLACE);
        let track: PathBuf = self.track();
        self.controller.read_ahead.play_from_a_slow_drive(&track);
        until("the slow file is open", || {
            return crate::files_on_the_drive::open_now() > 0;
        });
    }

    /// Send a notice through the watch of number `which` and let the controller act.
    fn tell(
        &mut self,
        which: usize,
        notice: DriveNotice,
    ) -> bool {
        let sent: bool = self.watches.lock().expect("not poisoned")[which]
            .1
            .send(notice)
            .is_ok();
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
fn until(
    what: &str,
    done: impl Fn() -> bool,
) {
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
    assert!(
        SweepGate::shared().is_drive_leaving(),
        "the measuring is held"
    );
    assert!(!rig.controller.audio.is_playing(), "playing paused");
    assert!(rig.controller.source.is_none(), "the decoder is gone");
    assert_eq!(
        answered.recv_timeout(ANSWER_WITHIN).expect("answered"),
        0,
        "no file was open at the answer"
    );
    let session = crate::session::Session::load();
    assert_eq!(session.position_secs, PLACE, "the place is written");
    assert!(
        !rig.controller.can_be_read(&rig.track()),
        "nothing is opened from the drive"
    );
}

/// The answer waits for a file that is still open.
#[test]
fn the_answer_waits_until_the_last_file_closes() {
    let mut rig = Rig::new("eject-waits");
    rig.until_whole();
    let held = crate::files_on_the_drive::OpenOnTheDrive::new();
    let answered = rig.eject();
    assert!(
        answered.recv_timeout(QUIET).is_err(),
        "not answered while a file is open"
    );
    drop(held);
    assert_eq!(answered.recv_timeout(PATIENCE).expect("answered"), 0);
}

/// A track that is all in memory sounds on.
#[test]
fn a_whole_track_goes_on_playing() {
    let mut rig = Rig::new("eject-whole");
    rig.until_whole();
    let answered = rig.eject();
    assert!(rig.controller.audio.is_playing(), "it sounds on");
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
    assert!(
        first.recv_timeout(PATIENCE).is_ok() && second.recv_timeout(PATIENCE).is_ok(),
        "both answered"
    );
    rig.tell(0, DriveNotice::RemovalCancelled);
    assert!(
        !SweepGate::shared().is_drive_leaving(),
        "the measuring goes on"
    );
    assert!(rig.controller.audio.is_playing(), "playing again");
    assert!(
        (rig.controller.audible_secs() - PLACE).abs() < 0.1,
        "at the place"
    );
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
    assert!(!rig.controller.audio.is_playing(), "still paused");
}

/// A notice for a folder that was left changes nothing.
#[test]
fn a_notice_about_the_folder_before_changes_nothing() {
    let mut rig = Rig::new("eject-other-volume");
    let other: PathBuf = library(&rig.tree, "other");
    rig.controller.handle_command(Command::OpenRoot {
        root: other,
        select: None,
        play: true,
    });
    rig.controller.tend_drive_watch();
    let (notice, answered) = unmount_requested();
    assert!(!rig.tell(0, notice), "nobody listens to the old watch");
    assert!(answered.recv_timeout(QUIET).is_err());
    assert!(!SweepGate::shared().is_drive_leaving());
    assert!(rig.controller.audio.is_playing());
}

/// A notice that comes before the folder is listed holds the opening back from its files.
#[test]
fn a_notice_while_a_folder_is_being_opened_opens_nothing_on_it() {
    let mut rig = Rig::new("eject-opening");
    let other: PathBuf = library(&rig.tree, "other");
    let inside: PathBuf = other.clone();
    rig.controller.folder_questions.answers_are_polled_in_a_test = true;
    rig.controller.handle_command(Command::OpenRoot {
        root: other,
        select: None,
        play: true,
    });
    rig.controller.tend_drive_watch();
    let (notice, answered) = unmount_requested();
    assert!(rig.tell(1, notice));
    assert_eq!(
        answered.recv_timeout(PATIENCE).expect("answered"),
        0,
        "the listing of the folder stands still"
    );
    let loaded = rig
        .controller
        .loaded_file
        .as_ref()
        .map(|(path, _key)| return path.starts_with(&inside));
    assert_ne!(loaded, Some(true), "no track of the folder is loaded");
    // What still sounds is the track of the folder before, from memory, until the new list comes.
    assert_eq!(crate::files_on_the_drive::open_now(), 0);
    // The eject is called off, and the folder that was being opened shows.
    rig.tell(1, DriveNotice::RemovalCancelled);
    let deadline = Instant::now() + PATIENCE;
    while !rig
        .controller
        .queue
        .tracks()
        .first()
        .is_some_and(|track| return track.starts_with(&inside))
    {
        assert!(Instant::now() < deadline, "the folder is listed");
        rig.controller.poll_folder_answers();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A pulled drive is told as a gone folder at once.
#[test]
fn a_removed_drive_is_a_gone_folder_without_a_look() {
    let mut rig = Rig::new("eject-removed");
    rig.unfinished();
    rig.tell(0, DriveNotice::Removed);
    assert!(rig.controller.music_folder_start.folder_gone);
    assert!(!rig.controller.audio.is_playing());
    assert_eq!(
        *rig.gone.lock().expect("not poisoned"),
        [false],
        "a pulled drive is told as before"
    );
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
    fn stamp(
        &self,
        _path: &Path,
    ) -> Option<(u64, crate::sweep_report::FileStamp)> {
        return Some((
            1,
            crate::sweep_report::FileStamp {
                size: 1,
                time_nanos: 0,
            },
        ));
    }

    /// The first time:
    /// the eject comes,
    /// a read is refused,
    /// and the decoder makes something of the part it has.
    fn measure(
        &self,
        _path: &Path,
    ) -> Result<truepeak_core::Decision, crate::measure::shared_by_sweeps::Unmeasured> {
        let decision = crate::truepeak::resolve_full(Path::new("fixture/tone.flac"))
            .expect("the fixture measures");
        if self
            .measured
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
            == 0
        {
            SweepGate::shared().set_drive_leaving(true);
            assert!(crate::files_on_the_drive::refuse_while_the_drive_leaves().is_err());
        }
        return Ok(decision);
    }

    /// Not asked for.
    fn duration_secs(
        &self,
        _path: &Path,
    ) -> Option<f64> {
        return None;
    }
}

/// The measuring drops the track it is on,
/// stands still,
/// and measures it again when the drive stays.
#[test]
fn the_measuring_drops_its_track_and_measures_it_when_the_drive_stays() {
    use crate::sweep_report::{
        SweepJob,
        SweepReport,
    };
    SweepGate::shared().set_drive_leaving(false);
    let measured: Arc<std::sync::atomic::AtomicUsize> = Arc::default();
    let sweeps = Arc::new(crate::measure::shared_by_sweeps::SharedBySweeps::new(
        Arc::new(Ejected {
            measured: Arc::clone(&measured),
        }),
        Arc::default(),
        1,
        PATIENCE,
        Arc::new(std::time::Instant::now),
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
    until("the first measuring", || {
        return measured.load(std::sync::atomic::Ordering::SeqCst) == 1;
    });
    std::thread::sleep(QUIET);
    assert_eq!(
        *reports.lock().expect("not poisoned"),
        0,
        "nothing is told of a cut reading"
    );
    SweepGate::shared().set_drive_leaving(false);
    until("the track is told", || {
        return *reports.lock().expect("not poisoned") == 1;
    });
    assert_eq!(
        measured.load(std::sync::atomic::Ordering::SeqCst),
        2,
        "measured again"
    );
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
    assert!(
        woke.recv_timeout(PATIENCE).is_ok(),
        "the eject lets it go on"
    );
    waiting.join().expect("the thread ends");
    drop(raised);
    SweepGate::shared().set_drive_leaving(false);
}

/// The saved track can be deleted while its drive is away.
/// Its place belongs to it:
/// no other track takes the place or starts to play.
fn the_track_that_is_gone_takes_nothing_with_it(
    tag: &str,
    back: fn(&mut Rig),
) {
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
    assert!(
        !rig.controller.audio.is_playing(),
        "nothing plays on its own"
    );
    assert!(
        rig.controller.source.is_none(),
        "no other track is loaded in its place"
    );
    // The row stays until the list is compared with the drive, which takes it out and selects none.
    assert!(
        rig.controller
            .queue
            .current_path()
            .is_none_or(|path| return path == &track),
        "no other is selected"
    );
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

/// A drive whose folder listing waits until the test lets it answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldListing = { asked: { count: number }; released: Promise<void> };
/// ```
struct HeldListing {
    /// How many folders were asked.
    asked: Arc<std::sync::atomic::AtomicUsize>,
    /// One message lets one listing answer.
    released: Mutex<mpsc::Receiver<()>>,
}

/// The played drive of the reading ahead of folders.
impl crate::folders_read_ahead::AsksFolders for HeldListing {
    fn ask(
        &self,
        _folder: &Path,
        _opened: &Path,
    ) -> crate::folder_listing::FolderRead {
        // What: `fetch_add` counts up, safely from any thread.
        self.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        // What: `recv` sleeps until a message comes; a dropped sender ends the wait too.
        let _ = self.released.lock().expect("not poisoned").recv();
        return crate::folder_listing::FolderRead {
            folder: None,
            denied: Vec::new(),
            unanswered: Vec::new(),
        };
    }
}

/// A walk that reads one folder ahead,
/// on a thread of its own.
struct Walking {
    /// How many folders the drive was asked.
    asked: Arc<std::sync::atomic::AtomicUsize>,
    /// Lets the listing answer.
    release: mpsc::Sender<()>,
    /// Says that the walk got its folder.
    walked: mpsc::Receiver<()>,
}

/// Starting and looking.
impl Walking {
    /// Start reading `root` ahead.
    fn start(root: &Path) -> Walking {
        let asked: Arc<std::sync::atomic::AtomicUsize> = Arc::default();
        let (release, released) = mpsc::channel::<()>();
        let (walked_in, walked) = mpsc::channel::<()>();
        let how = crate::folders_read_ahead::HowFoldersAreAsked {
            drive: Arc::new(HeldListing {
                asked: Arc::clone(&asked),
                released: Mutex::new(released),
            }),
            ..Default::default()
        };
        let folder: PathBuf = root.to_path_buf();
        let _detached = std::thread::spawn(move || {
            let mut ahead = crate::folders_read_ahead::FoldersReadAhead::new(how, &folder);
            if matches!(
                ahead.get(&folder, None),
                crate::folders_read_ahead::Waited::Answered(_)
            ) {
                let _ = walked_in.send(());
            }
        });
        return Walking {
            asked,
            release,
            walked,
        };
    }

    /// How many folders the drive was asked.
    fn asked(&self) -> usize {
        return self.asked.load(std::sync::atomic::Ordering::SeqCst);
    }
}

/// An open folder keeps the drive busy like an open file.
#[test]
fn the_answer_waits_until_a_folder_being_read_ahead_is_closed() {
    let mut rig = Rig::new("eject-listing");
    rig.until_whole();
    let walk = Walking::start(&rig.tree.root.join("library"));
    until("the folder is being read", || return walk.asked() == 1);
    let answered = rig.eject();
    assert!(
        answered.recv_timeout(QUIET).is_err(),
        "not answered while a folder is being read"
    );
    walk.release.send(()).expect("the listing waits");
    assert_eq!(answered.recv_timeout(PATIENCE).expect("answered"), 0);
}

#[test]
fn no_folder_of_the_leaving_drive_is_read_until_the_eject_is_called_off() {
    let mut rig = Rig::new("eject-walk-held");
    rig.until_whole();
    let _answered = rig.eject();
    let walk = Walking::start(&rig.tree.root.join("library"));
    walk.release.send(()).expect("the walk runs");
    assert!(
        walk.walked.recv_timeout(QUIET).is_err(),
        "the walk stands still"
    );
    assert_eq!(walk.asked(), 0, "nothing of the drive is opened");
    // The control: a folder that is not on the leaving drive is read all the same.
    let elsewhere = Walking::start(&library(&rig.tree, "elsewhere"));
    elsewhere.release.send(()).expect("the walk runs");
    elsewhere
        .walked
        .recv_timeout(PATIENCE)
        .expect("another folder is read");
    rig.tell(0, DriveNotice::RemovalCancelled);
    walk.walked
        .recv_timeout(PATIENCE)
        .expect("the walk goes on");
    assert_eq!(walk.asked(), 1);
}

#[test]
fn a_walk_that_stood_still_ends_when_the_drive_is_removed() {
    let mut rig = Rig::new("eject-walk-removed");
    rig.until_whole();
    let _answered = rig.eject();
    let walk = Walking::start(&rig.tree.root.join("library"));
    walk.release.send(()).expect("the walk runs");
    assert!(
        walk.walked.recv_timeout(QUIET).is_err(),
        "the walk stands still"
    );
    rig.tell(0, DriveNotice::Removed);
    walk.walked
        .recv_timeout(PATIENCE)
        .expect("the walk goes on to its end");
}

/// How many FFmpeg this program has started and not yet collected,
/// whose command line holds `with`;
/// an ended one that nobody waited for counts too.
#[cfg(target_os = "linux")]
fn ffmpeg_children(with: &str) -> usize {
    let mut found: usize = 0;
    for entry in std::fs::read_dir("/proc").expect("the processes") {
        let folder: PathBuf = entry.expect("a process").path();
        // What: a process that ended meanwhile has no file left to read.
        let Ok(stat) = std::fs::read_to_string(folder.join("stat")) else {
            continue;
        };
        // What: the line is `pid (name) state parent ...`.
        let Some((_, after)) = stat.split_once(" (ffmpeg) ") else {
            continue;
        };
        if after.split(' ').nth(1) != Some(std::process::id().to_string().as_str()) {
            continue;
        }
        let command: Vec<u8> = std::fs::read(folder.join("cmdline")).unwrap_or_default();
        if String::from_utf8_lossy(&command).contains(with) {
            found += 1;
        }
    }
    return found;
}

/// The rig with an HE-AAC track playing,
/// which the installed FFmpeg decodes.
/// The watch on its folder is the second one.
/// `None` on a computer without FFmpeg,
/// where no such track opens.
#[cfg(target_os = "linux")]
fn playing_through_ffmpeg(tag: &str) -> Option<(Rig, PathBuf)> {
    if crate::decode::he_aac::installed_ffmpeg().is_none() {
        tracing::warn!("no FFmpeg is installed, so there is none to end");
        return None;
    }
    let mut rig = Rig::new(tag);
    let folder: PathBuf = rig.tree.root.join("he-aac");
    std::fs::create_dir(&folder).expect("the folder is made");
    std::fs::copy("fixture/tone.he-aac.m4a", folder.join("b.m4a")).expect("the fixture is copied");
    rig.controller.handle_command(Command::OpenRoot {
        root: folder.clone(),
        select: None,
        play: true,
    });
    rig.controller.tend_drive_watch();
    assert!(rig.controller.audio.is_playing(), "the HE-AAC track plays");
    let real: PathBuf = folder.canonicalize().expect("the folder");
    until("FFmpeg decodes the track", || {
        return ffmpeg_children("b.m4a") > 0;
    });
    return Some((rig, real));
}

#[cfg(target_os = "linux")]
#[test]
fn an_eject_ends_the_ffmpeg_that_decodes_the_track() {
    let Some((mut rig, _root)) = playing_through_ffmpeg("eject-ffmpeg") else {
        return;
    };
    let (notice, answered) = unmount_requested();
    assert!(rig.tell(1, notice), "the watch listens");
    assert_eq!(
        answered.recv_timeout(PATIENCE).expect("answered"),
        0,
        "no file was open at the answer"
    );
    assert_eq!(
        ffmpeg_children(""),
        0,
        "every FFmpeg is ended and collected"
    );
    rig.tell(1, DriveNotice::RemovalCancelled);
    assert!(rig.controller.audio.is_playing(), "it plays again");
    until("another FFmpeg decodes it", || {
        return ffmpeg_children("b.m4a") > 0;
    });
}

/// The answer goes once nothing is counted,
/// so an FFmpeg is counted before it is started.
#[cfg(target_os = "linux")]
#[test]
fn no_ffmpeg_runs_before_it_is_counted() {
    let Some((rig, root)) = playing_through_ffmpeg("eject-ffmpeg-count") else {
        return;
    };
    let mut source = crate::decode::open(&root.join("b.m4a")).expect("opens again");
    // A place no other FFmpeg is started at, so its command line tells this one apart.
    let (holding, held) = mpsc::channel::<()>();
    let holder = std::thread::spawn(move || {
        let count = crate::files_on_the_drive::hold_the_count();
        let _ = holding.send(());
        std::thread::sleep(QUIET);
        let running: usize = ffmpeg_children("0.750000000");
        drop(count);
        return running;
    });
    held.recv().expect("the count is held");
    source.seek(0.75).expect("seeks");
    assert_eq!(
        holder.join().expect("the thread ends"),
        0,
        "none is started while it cannot be counted"
    );
    assert_eq!(
        ffmpeg_children("0.750000000"),
        1,
        "the control: then it runs and is found"
    );
    drop(rig);
}

/// The second track of the folder every rig opens.
/// Why:
/// a place test must not only work on the first row of the list.
const SECOND_TRACK: &str = "a2.flac";

/// Open the second track of `rig`'s folder and leave it at `PLACE`,
/// on a drive too slow to get the track whole,
/// playing or paused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openOnTheSecondTrack(rig: Rig, playing: boolean): void {
///   rig.controller.handleCommand({ kind: 'selectIndex', index: 1 });
///   waitUntil(() => rig.controller.currentPath === second && rig.controller.source !== undefined);
///   if (playing) rig.controller.setPlaying(true);
///   rig.unfinished();
/// }
/// ```
fn open_on_the_second_track(
    rig: &mut Rig,
    playing: bool,
) {
    rig.controller.handle_command(Command::SelectIndex(1));
    rig.controller.tend_drive_watch();
    let second: PathBuf = rig.tree.root.join("library").join(SECOND_TRACK);
    until("the second track is loaded", || {
        return rig.controller.queue.current_path() == Some(&second)
            && rig.controller.source.is_some();
    });
    if playing {
        rig.controller.set_playing(true);
    }
    assert_eq!(
        rig.controller.audio.is_playing(),
        playing,
        "the second track is in the state the test needs"
    );
    rig.unfinished();
}

/// Let the rig's drive leave,
/// either ejected or pulled,
/// and drop the wait for the old path that the test replaces with the path it hands the controller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function driveLeaves(rig: Rig, ejected: boolean): void {
///   if (ejected) { rig.eject(); }
///   rig.tell(0, { kind: 'removed' });
///   rig.controller.folderWait = undefined;
/// }
/// ```
fn drive_leaves(
    rig: &mut Rig,
    ejected: bool,
) {
    if ejected {
        let answered = rig.eject();
        let _ = answered
            .recv_timeout(PATIENCE)
            .expect("the eject is answered");
    }
    assert!(rig.tell(0, DriveNotice::Removed), "the watch listens");
    assert!(
        rig.controller.music_folder_start.folder_gone,
        "the folder is gone"
    );
    // The wait for the old path would race the folder being renamed; the test tells the controller when it is back.
    rig.controller.folder_wait = None;
}

/// What:
///     `fn rename_once_it_is_let_go(..)` renames a folder,
///     and tries again while the system answers "permission denied",
///     for at most `PATIENCE`.
///     `match` picks the branch of the answer;
///     the `if` behind a pattern is a further condition of that branch.
/// Why:
///     Windows refuses to rename a folder while anything holds it open,
///     and the player's folder watcher lets it go on a thread of its own,
///     a moment after the drive was told as gone.
///     A pulled stick is not renamed by anybody:
///     the rename only stands for it here,
///     so waiting for it hides nothing of the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function renameOnceItIsLetGo(from: string, to: string, what: string): Promise<void> {
///   const until = Date.now() + PATIENCE;
///   while (true) {
///     try { renameSync(from, to); return; }
///     catch (error) {
///       if (error.code !== 'EPERM' || Date.now() >= until) throw new Error(`${what}: ${error}`);
///     }
///     await wait(5);
///   }
/// }
/// ```
fn rename_once_it_is_let_go(
    from: &Path,
    to: &Path,
    what: &str,
) {
    let until: Instant = Instant::now() + PATIENCE;
    loop {
        match std::fs::rename(from, to) {
            Ok(()) => return,
            Err(error)
                if error.kind() == std::io::ErrorKind::PermissionDenied
                    && Instant::now() < until =>
            {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(error) => panic!("{what}: {error:?}"),
        }
    }
}

/// Move the open folder to `name` inside the rig's scratch tree and answer its new path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveTheFolder(rig: Rig, name: string): string {
///   const before = join(rig.tree.root, 'library'), now = join(rig.tree.root, name);
///   renameSync(before, now);
///   return now;
/// }
/// ```
fn move_the_folder(
    rig: &Rig,
    name: &str,
) -> PathBuf {
    let before: PathBuf = rig.tree.root.join("library");
    let now: PathBuf = rig.tree.root.join(name);
    rename_once_it_is_let_go(&before, &now, "the folder is moved to its other path");
    return now;
}

/// Take the open folder away and bring it back to the same path,
/// as a stick that is pulled and put back into the same port does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function awayAndBack(rig: Rig): void {
///   const root = join(rig.tree.root, 'library'), away = join(rig.tree.root, 'away');
///   renameSync(root, away);
///   renameSync(away, root);
/// }
/// ```
fn away_and_back(rig: &Rig) {
    let root: PathBuf = rig.tree.root.join("library");
    let away: PathBuf = rig.tree.root.join("away");
    rename_once_it_is_let_go(&root, &away, "the folder is away");
    rename_once_it_is_let_go(&away, &root, "the folder is back at its path");
}

/// Turn the engine loop until the restore opens `wanted` and answer whether it plays and the place it stands at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoredPlace(rig: Rig, wanted: string): [boolean, number] {
///   waitUntil(() => rig.controller.restoreRun === undefined && rig.controller.currentPath === wanted && rig.controller.source !== undefined);
///   return [rig.controller.audio.isPlaying(), rig.controller.audibleSecs()];
/// }
/// ```
fn restored_place(
    rig: &mut Rig,
    wanted: &PathBuf,
) -> (bool, f64) {
    let deadline = Instant::now() + PATIENCE;
    loop {
        rig.controller.poll_folder_wait();
        rig.controller.poll_folder_presence();
        rig.controller.poll_music_folder_events();
        rig.controller.poll_restore_events();
        rig.controller.poll_folder_answers();
        let restored: bool = rig.controller.restore_run.is_none()
            && rig.controller.queue.current_path() == Some(wanted)
            && rig.controller.source.is_some();
        if restored {
            return (
                rig.controller.audio.is_playing(),
                rig.controller.audible_secs(),
            );
        }
        assert!(
            Instant::now() < deadline,
            "the folder did not open the track of {}",
            wanted.display()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Assert that the folder came back paused at `wanted`,
/// at the place the song was left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertThePlaceIsKept(rig: Rig, wanted: string): void {
///   const [playing, place] = restoredPlace(rig, wanted);
///   assert(!playing);
///   assert(Math.abs(place - PLACE) < 0.1);
/// }
/// ```
fn assert_the_place_is_kept(
    rig: &mut Rig,
    wanted: &PathBuf,
) {
    let (playing, place) = restored_place(rig, wanted);
    assert!(!playing, "the folder opens paused at its saved track");
    assert!(
        (place - PLACE).abs() < 0.1,
        "the place is kept: {place} s, not {PLACE} s"
    );
}

/// The first song of a pulled drive keeps its place and its track when the drive is back under another path.
#[test]
fn a_pulled_drive_back_under_another_path_keeps_the_first_songs_place() {
    let mut rig = Rig::new("follow-pulled-first-playing");
    rig.unfinished();
    drive_leaves(&mut rig, false);
    let now: PathBuf = move_the_folder(&rig, "moved");
    rig.controller.rejoin_or_follow(now.clone());
    assert_the_place_is_kept(&mut rig, &now.join("a1.flac"));
}

/// The second song of a pulled drive keeps its place and its track when the drive is back under another path.
#[test]
fn a_pulled_drive_back_under_another_path_keeps_a_playing_second_songs_place() {
    let mut rig = Rig::new("follow-pulled-second-playing");
    open_on_the_second_track(&mut rig, true);
    drive_leaves(&mut rig, false);
    let now: PathBuf = move_the_folder(&rig, "moved");
    rig.controller.rejoin_or_follow(now.clone());
    assert_the_place_is_kept(&mut rig, &now.join(SECOND_TRACK));
}

/// A paused second song of a pulled drive keeps its place when the drive is back under another path.
#[test]
fn a_pulled_drive_back_under_another_path_keeps_a_paused_second_songs_place() {
    let mut rig = Rig::new("follow-pulled-second-paused");
    open_on_the_second_track(&mut rig, false);
    drive_leaves(&mut rig, false);
    let now: PathBuf = move_the_folder(&rig, "moved");
    rig.controller.rejoin_or_follow(now.clone());
    assert_the_place_is_kept(&mut rig, &now.join(SECOND_TRACK));
}

/// The second song of an ejected drive keeps its place when the drive is back under another path.
#[test]
fn an_ejected_drive_back_under_another_path_keeps_a_playing_second_songs_place() {
    let mut rig = Rig::new("follow-ejected-second-playing");
    open_on_the_second_track(&mut rig, true);
    drive_leaves(&mut rig, true);
    let now: PathBuf = move_the_folder(&rig, "moved");
    rig.controller.rejoin_or_follow(now.clone());
    assert_the_place_is_kept(&mut rig, &now.join(SECOND_TRACK));
}

/// A planted failing test for the branch Windows and Mac workflow trial,
/// removed after the red run.
#[test]
#[cfg(windows)]
fn planted_failing_test_on_windows() {
    panic!("planted failing test for the branch workflow trial on Windows");
}

/// A planted failing test for the branch Windows and Mac workflow trial,
/// removed after the red run.
#[test]
#[cfg(target_os = "macos")]
fn planted_failing_test_on_macos() {
    panic!("planted failing test for the branch workflow trial on macOS");
}

/// A paused second song of an ejected drive keeps its place when the drive is back under another path.
#[test]
fn an_ejected_drive_back_under_another_path_keeps_a_paused_second_songs_place() {
    let mut rig = Rig::new("follow-ejected-second-paused");
    open_on_the_second_track(&mut rig, false);
    drive_leaves(&mut rig, true);
    let now: PathBuf = move_the_folder(&rig, "moved");
    rig.controller.rejoin_or_follow(now.clone());
    assert_the_place_is_kept(&mut rig, &now.join(SECOND_TRACK));
}

/// The second song of a pulled drive keeps its place when the drive is back at the same path.
#[test]
fn a_pulled_drive_back_at_the_same_path_keeps_a_playing_second_songs_place() {
    let mut rig = Rig::new("follow-same-pulled-playing");
    open_on_the_second_track(&mut rig, true);
    drive_leaves(&mut rig, false);
    away_and_back(&rig);
    let root: PathBuf = rig.tree.root.join("library");
    rig.controller.rejoin_or_follow(root.clone());
    assert_the_place_is_kept(&mut rig, &root.join(SECOND_TRACK));
}

/// A paused second song of a pulled drive keeps its place when the drive is back at the same path.
#[test]
fn a_pulled_drive_back_at_the_same_path_keeps_a_paused_second_songs_place() {
    let mut rig = Rig::new("follow-same-pulled-paused");
    open_on_the_second_track(&mut rig, false);
    drive_leaves(&mut rig, false);
    away_and_back(&rig);
    let root: PathBuf = rig.tree.root.join("library");
    rig.controller.rejoin_or_follow(root.clone());
    assert_the_place_is_kept(&mut rig, &root.join(SECOND_TRACK));
}

/// The second song of an ejected drive keeps its place when the drive is back at the same path.
#[test]
fn an_ejected_drive_back_at_the_same_path_keeps_a_playing_second_songs_place() {
    let mut rig = Rig::new("follow-same-ejected-playing");
    open_on_the_second_track(&mut rig, true);
    drive_leaves(&mut rig, true);
    away_and_back(&rig);
    let root: PathBuf = rig.tree.root.join("library");
    rig.controller.rejoin_or_follow(root.clone());
    assert_the_place_is_kept(&mut rig, &root.join(SECOND_TRACK));
}

/// A paused second song of an ejected drive keeps its place when the drive is back at the same path.
#[test]
fn an_ejected_drive_back_at_the_same_path_keeps_a_paused_second_songs_place() {
    let mut rig = Rig::new("follow-same-ejected-paused");
    open_on_the_second_track(&mut rig, false);
    drive_leaves(&mut rig, true);
    away_and_back(&rig);
    let root: PathBuf = rig.tree.root.join("library");
    rig.controller.rejoin_or_follow(root.clone());
    assert_the_place_is_kept(&mut rig, &root.join(SECOND_TRACK));
}
