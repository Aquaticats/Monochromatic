//! A drive that gives no answer,
//! seen from the controller:
//! what is listed stays and what plays goes on.

use super::tests::Locked;
use crate::command::{
    Command,
    Update,
};
use crate::controller::Controller;
use crate::folder_rights_and_links_for_tests::link_to;
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
/// Imports the controller and what it is asked and told.
use monochromatic_debounced_folder_watch::{
    Change,
    DirtyPaths,
};
use std::path::PathBuf;
use std::sync::{
    Arc,
    Mutex,
};

/// A controller that plays `sub/a.flac` of three tracks,
/// two in `sub` and one beside it.
struct Rig {
    /// The library on disk;
    /// the opened folder is `library` in it.
    tree: TempTree,
    /// The controller under test.
    controller: Controller,
    /// Everything it told the window.
    updates: Arc<Mutex<Vec<Update>>>,
}

/// Steps of the tests.
impl Rig {
    /// Writes the library,
    /// opens it and plays.
    fn new(tag: &str) -> Rig {
        return Rig::in_folder(tag, "library");
    }

    /// The same library on a drive that can be pulled while a track plays.
    /// On Windows nothing renames a folder a file is open in,
    /// so there the files lie in `drive` and `library` is a junction to it,
    /// which can be removed at any time.
    fn pullable(tag: &str) -> Rig {
        return Rig::in_folder(tag, if cfg!(windows) { "drive" } else { "library" });
    }

    /// The drive goes:
    /// nothing is at `library` any more.
    fn pull(&self) {
        #[cfg(unix)]
        std::fs::rename(self.tree.path("library"), self.tree.path("pulled")).expect("pulled");
        // Removing a junction takes the junction only, not what it leads to.
        #[cfg(windows)]
        std::fs::remove_dir(self.tree.path("library")).expect("pulled");
    }

    /// The drive comes back under its old name.
    fn put_back(&self) {
        #[cfg(unix)]
        std::fs::rename(self.tree.path("pulled"), self.tree.path("library")).expect("back");
        #[cfg(windows)]
        link_to(&self.tree.path("drive"), &self.tree.path("library"));
    }

    /// Writes the files into `folder`,
    /// opens `library` and plays.
    fn in_folder(
        tag: &str,
        folder: &str,
    ) -> Rig {
        let tree = TempTree::new(tag);
        for name in ["sub/a.flac", "sub/b.flac", "z.flac"] {
            let path = tree.path(folder).join(name);
            std::fs::create_dir_all(path.parent().expect("a file has a folder")).expect("folder");
            std::fs::copy("fixture/tone.flac", &path).expect("the fixture is copied");
        }
        if folder != "library" {
            link_to(&tree.path(folder), &tree.path("library"));
        }
        let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&updates);
        let mut controller = Controller::new(
            Box::new(move |update| sink.lock().expect("sink").push(update)),
            None,
            CacheHandle::open_degraded(),
        );
        let playing: PathBuf = tree.path("library/sub/a.flac");
        controller.handle_command(Command::OpenRoot {
            root: tree.path("library"),
            select: Some(playing),
            play: true,
        });
        controller.await_folder_answers_in_a_test();
        assert!(
            controller.audio.is_playing() && controller.queue.tracks().len() == 3,
            "opened and playing"
        );
        return Rig {
            tree,
            controller,
            updates,
        };
    }

    /// A watcher's report of these paths below the opened folder;
    /// `""` is the folder itself.
    fn named(
        &mut self,
        names: &[&str],
    ) {
        let mut dirty = DirtyPaths::default();
        for name in names {
            dirty.insert(self.tree.path("library").join(name), true);
        }
        self.controller.handle_source_changed(Change::Paths(dirty));
        self.controller.await_folder_answers_in_a_test();
    }

    /// A rescan.
    fn rescan(&mut self) {
        self.controller.rescan_everything();
        self.controller.await_folder_answers_in_a_test();
    }

    /// How often the window was told that a track's file left.
    fn file_gone(&self) -> usize {
        let updates = self.updates.lock().expect("sink");
        return updates
            .iter()
            .filter(|update| return matches!(update, Update::FileGone { .. }))
            .count();
    }

    /// All three are still listed,
    /// the playing one is still selected and playing,
    /// and nothing was told to have left.
    fn assert_untouched(
        &self,
        what: &str,
    ) {
        assert_eq!(self.controller.queue.tracks().len(), 3, "{what}");
        assert_eq!(
            self.controller.queue.current_path().cloned(),
            Some(self.tree.path("library/sub/a.flac")),
            "{what}"
        );
        assert!(self.controller.audio.is_playing(), "{what}");
        assert_eq!(self.file_gone(), 0, "{what}");
    }

    /// Rescans and reports events on the folder,
    /// on a folder below and on a file.
    fn ask_every_way(
        &mut self,
        drive: &str,
    ) {
        for named in [vec![""], vec!["sub"], vec!["sub/a.flac", "z.flac"]] {
            self.named(&named);
            self.assert_untouched(&format!("{drive}: event {named:?}"));
        }
        self.rescan();
        self.assert_untouched(&format!("{drive}: rescan"));
    }
}

#[test]
fn an_opened_folder_nobody_may_read_takes_nothing_off() {
    let mut rig = Rig::new("drive-locked");
    let locked = Locked::new(&rig.tree.path("library"));
    rig.ask_every_way("locked");
    drop(locked);
}

#[test]
fn an_opened_folder_that_is_gone_takes_nothing_off_and_is_taken_up_when_back() {
    let mut rig = Rig::pullable("drive-gone");
    rig.pull();
    rig.ask_every_way("gone");
    // It comes back with one file really deleted meanwhile.
    rig.put_back();
    std::fs::remove_file(rig.tree.path("library/z.flac")).expect("deleted");
    // A folder that was found gone is taken up by the wait for it, not by a rescan.
    // A new wait looks at once, so the test does not sit out the rest between two looks.
    if rig.controller.folder_wait.take().is_some() {
        rig.controller
            .wait_for_the_folder_again(rig.tree.path("library"));
    }
    let deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while rig.controller.folder_wait.is_some() {
        assert!(
            std::time::Instant::now() < deadline,
            "the folder was not taken up again"
        );
        rig.controller.poll_folder_wait();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    rig.controller.await_folder_answers_in_a_test();
    assert_eq!(
        rig.controller.queue.tracks().len(),
        2,
        "only the deleted one left"
    );
}

#[test]
fn a_mount_point_left_empty_takes_nothing_off() {
    let mut rig = Rig::pullable("drive-empty-mount");
    rig.pull();
    std::fs::create_dir(rig.tree.path("library")).expect("the empty mount point");
    rig.ask_every_way("empty mount point");
}

#[test]
fn tracks_really_deleted_leave_the_list_and_those_of_a_denied_folder_stay() {
    if crate::drive_answer::tests::rights_cannot_be_taken_away() {
        return;
    }
    let mut rig = Rig::new("drive-answers");
    std::fs::remove_file(rig.tree.path("library/z.flac")).expect("deleted");
    rig.named(&["z.flac"]);
    assert_eq!(rig.controller.queue.tracks().len(), 2);
    let listed: Vec<PathBuf> = rig.controller.queue.tracks().to_vec();
    let locked = Locked::new(&rig.tree.path("library/sub"));
    rig.rescan();
    assert_eq!(
        rig.controller.queue.tracks(),
        &listed[..],
        "denied: the known tracks stay"
    );
    rig.named(&["sub"]);
    rig.named(&["sub/a.flac"]);
    assert_eq!(
        rig.controller.queue.tracks(),
        &listed[..],
        "denied: events on it take nothing off"
    );
    assert_eq!(
        rig.file_gone(),
        0,
        "the playing track's folder denied: it did not leave"
    );
    drop(locked);
    rig.rescan();
    assert_eq!(
        rig.controller.queue.tracks(),
        &listed[..],
        "taken back: the same list"
    );
}

// A chosen file that may not be read is answered in the app; one walked past is told to nobody.
#[test]
fn a_denied_file_is_answered_when_chosen_and_never_reported() {
    if crate::drive_answer::tests::rights_cannot_be_taken_away() {
        return;
    }
    let mut rig = Rig::new("drive-denied-file");
    let denied = rig.tree.path("library/z.flac");
    let _locked = Locked::new(&denied);
    let at: usize = rig
        .controller
        .queue
        .position_of_path(&denied)
        .expect("listed");
    rig.controller.handle_command(Command::SelectIndex(at));
    // Playback that moves on to it by itself walks past it.
    rig.controller.queue.play_index(at);
    assert!(
        !rig.controller.load_current(),
        "it is the only track of its folder, so none is loaded"
    );
    let updates = rig.updates.lock().expect("sink");
    let chosen: usize = updates
        .iter()
        .filter(|update| return matches!(update, Update::TapDenied(path) if *path == denied))
        .count();
    assert_eq!(chosen, 1, "choosing it is answered");
    assert!(
        !updates.iter().any(|update| return matches!(
            update,
            Update::Unplayable(_) | Update::TapUnplayable(_)
        )),
        "and nothing else is told about it"
    );
}

// What a sweep reports is taken without asking the drive: the controller's thread also fills the sound's buffer.
// The file here is a pipe nobody writes into, so opening it never returns.
// Unix only: Windows has no file in a folder whose opening waits. Its named pipes live apart from the folders and
// refuse instead of waiting, and the `mkfifo` of a Unix toolset there makes a plain file, which proves nothing.
#[cfg(unix)]
#[test]
fn a_report_of_a_file_whose_opening_never_returns_does_not_hold_the_controller() {
    let tree = TempTree::new("drive-report-hung");
    let pipe: PathBuf = tree.path("hung.flac");
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "the pipe is made");
    let (done, finished) = std::sync::mpsc::channel::<()>();
    std::thread::spawn(move || {
        let controller =
            Controller::new(Box::new(|_update| {}), None, CacheHandle::open_degraded());
        controller.report_unplayable_versions(vec![(pipe, Some(1))]);
        done.send(()).ok();
    });
    let waited = finished.recv_timeout(monochromatic_waiting_in_tests::A_HANG);
    assert!(waited.is_ok(), "the report held the controller's thread");
}

#[test]
fn a_walk_without_an_answer_from_one_folder_keeps_its_playing_track() {
    let mut rig = Rig::new("drive-silent-folder");
    // What a walk hands over when `sub` answered with an input or output error and `z.flac` was deleted.
    let sub = rig.tree.path("library/sub");
    let listed = rig.controller.queue.shared_tracks();
    let root = rig
        .controller
        .source_root
        .clone()
        .expect("a folder is open");
    let relisted = crate::folder_question::relist(listed, &root, Vec::new(), &[sub]);
    rig.controller
        .apply_walk(relisted, Vec::new(), Vec::new(), Default::default());
    assert_eq!(rig.controller.queue.tracks().len(), 2);
    assert!(rig.controller.audio.is_playing());
    assert_eq!(rig.file_gone(), 0);
}

#[test]
fn a_plain_open_of_a_folder_that_cannot_be_read_makes_no_track_of_its_name() {
    let mut rig = Rig::new("drive-plain-open");
    std::fs::create_dir(rig.tree.path("other")).expect("other");
    let _locked = Locked::new(&rig.tree.path("other"));
    // A path below a locked folder cannot even be asked what it is.
    rig.controller.handle_command(Command::OpenRoot {
        root: rig.tree.path("other/inner"),
        select: None,
        play: true,
    });
    rig.controller.await_folder_answers_in_a_test();
    assert_eq!(rig.controller.queue.tracks(), &Vec::<PathBuf>::new()[..]);
}

// A file that cannot be found on a drive that went silent has not been deleted: its failure stays recorded.
#[test]
fn a_silent_drive_forgets_no_recorded_failure() {
    let mut rig = Rig::pullable("drive-failures");
    let broken = rig.tree.path("library/z.flac");
    rig.controller
        .reported_unplayable
        .lock()
        .expect("reported")
        .insert(broken.clone(), None);
    rig.pull();
    std::fs::create_dir(rig.tree.path("library")).expect("the empty mount point");
    rig.named(&["z.flac"]);
    assert!(
        rig.controller
            .reported_unplayable
            .lock()
            .expect("reported")
            .contains_key(&broken)
    );
}

// The opened folder named alone by the watcher, with nothing in it: its listing is no answer.
#[test]
fn an_event_on_an_empty_mount_point_alone_takes_nothing_off() {
    let mut rig = Rig::pullable("drive-empty-event");
    rig.pull();
    std::fs::create_dir(rig.tree.path("library")).expect("the empty mount point");
    let mut dirty = DirtyPaths::default();
    dirty.insert(rig.tree.path("library"), false);
    rig.controller.handle_source_changed(Change::Paths(dirty));
    rig.controller.await_folder_answers_in_a_test();
    rig.assert_untouched("empty mount point, its own event");
}

// A link that leads in a circle gives no answer: an event on the playing track replaced by one takes nothing off.
#[test]
fn a_track_that_turned_into_a_silent_link_stays() {
    // Wine keeps the deleted track's name while the decoder holds it open,
    // so mklink cannot create the junction at that name.
    if crate::wine_for_tests::runs_under_wine() {
        eprintln!(
            "skipped: under Wine a deleted file the decoder still holds open keeps its name, so the self-pointing junction cannot be created"
        );
        return;
    }
    let mut rig = Rig::new("drive-silent-link");
    let track = rig.tree.path("library/sub/a.flac");
    std::fs::remove_file(&track).expect("removed");
    link_to(&track, &track);
    rig.named(&["sub/a.flac"]);
    rig.assert_untouched("silent link");
}

// A plain open that could not ask about every entry is not a whole look.
#[test]
fn a_plain_open_with_a_silent_entry_is_not_a_whole_look() {
    let tree = TempTree::new("drive-plain-facts");
    tree.write("a.flac", "not audio, only a name");
    link_to(&tree.path("b.flac"), &tree.path("b.flac"));
    let (answers, received) = std::sync::mpsc::channel();
    let reply = crate::folder_question::Reply {
        known: None,
        answers,
        wake: std::thread::current(),
        abandoned: Arc::new(std::sync::atomic::AtomicBool::new(false)),
    };
    let asked = crate::folder_question::Asked {
        root: tree.root.clone(),
        question: crate::folder_question::Question::PlainOpen {
            settled: std::sync::mpsc::channel().0,
        },
        tracks: Arc::new(Vec::new()),
        loaded: None,
        reported: Default::default(),
        device: None,
    };
    crate::folder_question::ask(asked, &CacheHandle::open_degraded(), &reply);
    let whole = received.try_iter().find_map(|answer| {
        return match answer {
            crate::folder_question::Answer::Opened {
                gaps,
                ..
            } => Some(gaps.ended_without_error),
            _ => None,
        };
    });
    assert_eq!(whole, Some(false));
}

// The same for an opened folder nobody may read: it can still be asked what it is, but not listed.
#[test]
fn an_event_on_a_locked_opened_folder_alone_takes_nothing_off() {
    let mut rig = Rig::new("drive-locked-event");
    let _locked = Locked::new(&rig.tree.path("library"));
    let mut dirty = DirtyPaths::default();
    dirty.insert(rig.tree.path("library"), false);
    rig.controller.handle_source_changed(Change::Paths(dirty));
    rig.controller.await_folder_answers_in_a_test();
    rig.assert_untouched("locked, its own event");
}

/// A restore whose saved track lies in a folder that gives no answer lists it,
/// and the thread that walked does so:
/// the controller does not go through the list again.
// The saved track is made silent with a link to itself, which this test does by Unix means.
#[cfg(unix)]
#[test]
fn a_restore_lists_the_silent_saved_track_without_the_controller_preparing_the_list() {
    let mut rig = Rig::new("drive-silent-restore");
    let saved = rig.tree.path("library/sub/a.flac");
    std::fs::remove_file(&saved).expect("removed");
    link_to(&saved, &saved);
    // Enough tracks that a pass over the list stands out from the passes over a page or two.
    for index in 0..60 {
        rig.tree
            .write(&format!("library/n{index:02}.flac"), "only a name");
    }
    let root: PathBuf = rig.tree.path("library");
    let _ = crate::walked::taken();
    rig.controller.begin_restore_now(
        root,
        Some(saved.clone()),
        0.0,
        crate::command::PlaybackMode::InOrder,
    );
    let deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while rig.controller.restore_run.is_some() {
        assert!(
            std::time::Instant::now() < deadline,
            "the restore did not end"
        );
        rig.controller.poll_restore_events();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert_eq!(rig.controller.queue.tracks().len(), 63);
    assert!(
        rig.controller.queue.tracks().contains(&saved),
        "the saved track is listed"
    );
    let walked: u64 = crate::walked::taken();
    assert!(
        walked < 60,
        "the controller went through the list: {walked}"
    );
}
