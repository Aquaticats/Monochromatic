//! A drive that gives no answer,
//! seen from the controller:
//! what is listed stays and what plays goes on.

/// Imports the controller and what it is asked and told.
use crate::change_set::{
    Change,
    DirtyPaths,
};
use crate::command::{
    Command,
    Update,
};
use crate::controller::Controller;
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
use super::tests::Locked;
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
        let tree = TempTree::new(tag);
        for name in ["library/sub/a.flac", "library/sub/b.flac", "library/z.flac"] {
            let path = tree.path(name);
            std::fs::create_dir_all(path.parent().expect("a file has a folder")).expect("folder");
            std::fs::copy("fixture/tone.flac", &path).expect("the fixture is copied");
        }
        let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&updates);
        let mut controller = Controller::new(
            Box::new(move |update| sink.lock().expect("sink").push(update)),
            None,
            CacheHandle::open_degraded(),
        );
        let playing: PathBuf = tree.path("library/sub/a.flac");
        controller.handle_command(Command::OpenRoot { root: tree.path("library"), select: Some(playing), play: true });
        controller.await_folder_answers_in_a_test();
        assert!(controller.playing && controller.queue.tracks().len() == 3, "opened and playing");
        return Rig { tree, controller, updates };
    }

    /// A watcher's report of these paths below the opened folder;
    /// `""` is the folder itself.
    fn named(&mut self, names: &[&str]) {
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
        return updates.iter().filter(|update| return matches!(update, Update::FileGone { .. })).count();
    }

    /// All three are still listed,
    /// the playing one is still selected and playing,
    /// and nothing was told to have left.
    fn assert_untouched(&self, what: &str) {
        assert_eq!(self.controller.queue.tracks().len(), 3, "{what}");
        assert_eq!(self.controller.queue.current_path().cloned(), Some(self.tree.path("library/sub/a.flac")), "{what}");
        assert!(self.controller.playing, "{what}");
        assert_eq!(self.file_gone(), 0, "{what}");
    }

    /// Rescans and reports events on the folder,
    /// on a folder below and on a file.
    fn ask_every_way(&mut self, drive: &str) {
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
    let mut rig = Rig::new("drive-gone");
    std::fs::rename(rig.tree.path("library"), rig.tree.path("pulled")).expect("pulled");
    rig.ask_every_way("gone");
    // It comes back with one file really deleted meanwhile.
    std::fs::rename(rig.tree.path("pulled"), rig.tree.path("library")).expect("back");
    std::fs::remove_file(rig.tree.path("library/z.flac")).expect("deleted");
    rig.rescan();
    assert_eq!(rig.controller.queue.tracks().len(), 2, "only the deleted one left");
}

#[test]
fn a_mount_point_left_empty_takes_nothing_off() {
    let mut rig = Rig::new("drive-empty-mount");
    std::fs::rename(rig.tree.path("library"), rig.tree.path("pulled")).expect("pulled");
    std::fs::create_dir(rig.tree.path("library")).expect("the empty mount point");
    rig.ask_every_way("empty mount point");
}

#[test]
fn tracks_really_deleted_and_folders_refused_leave_the_list() {
    let mut rig = Rig::new("drive-answers");
    std::fs::remove_file(rig.tree.path("library/z.flac")).expect("deleted");
    rig.named(&["z.flac"]);
    assert_eq!(rig.controller.queue.tracks().len(), 2);
    let _locked = Locked::new(&rig.tree.path("library/sub"));
    rig.rescan();
    assert_eq!(rig.controller.queue.tracks(), &Vec::<PathBuf>::new()[..], "refused is an empty folder");
    assert_eq!(rig.file_gone(), 1, "the playing track's folder refused: it left");
}

#[test]
fn a_walk_without_an_answer_from_one_folder_keeps_its_playing_track() {
    let mut rig = Rig::new("drive-silent-folder");
    // What a walk hands over when `sub` answered with an input or output error and `z.flac` was deleted.
    let sub = rig.tree.path("library/sub");
    let listed = rig.controller.queue.shared_tracks();
    let root = rig.controller.source_root.clone().expect("a folder is open");
    let relisted = crate::folder_question::relist(listed, &root, Vec::new(), &[sub]);
    rig.controller.apply_walk(relisted, Vec::new(), Vec::new(), Default::default());
    assert_eq!(rig.controller.queue.tracks().len(), 2);
    assert!(rig.controller.playing);
    assert_eq!(rig.file_gone(), 0);
}

#[test]
fn a_plain_open_of_a_folder_that_cannot_be_read_makes_no_track_of_its_name() {
    let mut rig = Rig::new("drive-plain-open");
    std::fs::create_dir(rig.tree.path("other")).expect("other");
    let _locked = Locked::new(&rig.tree.path("other"));
    // A path below a locked folder cannot even be asked what it is.
    rig.controller.handle_command(Command::OpenRoot { root: rig.tree.path("other/inner"), select: None, play: true });
    rig.controller.await_folder_answers_in_a_test();
    assert_eq!(rig.controller.queue.tracks(), &Vec::<PathBuf>::new()[..]);
}

// A file that cannot be found on a drive that went silent has not been deleted: its failure stays recorded.
#[test]
fn a_silent_drive_forgets_no_recorded_failure() {
    let mut rig = Rig::new("drive-failures");
    let broken = rig.tree.path("library/z.flac");
    rig.controller.reported_unplayable.lock().expect("reported").insert(broken.clone(), None);
    std::fs::rename(rig.tree.path("library"), rig.tree.path("pulled")).expect("pulled");
    std::fs::create_dir(rig.tree.path("library")).expect("the empty mount point");
    rig.named(&["z.flac"]);
    assert!(rig.controller.reported_unplayable.lock().expect("reported").contains_key(&broken));
}

// The opened folder named alone by the watcher, with nothing in it: its listing is no answer.
#[test]
fn an_event_on_an_empty_mount_point_alone_takes_nothing_off() {
    let mut rig = Rig::new("drive-empty-event");
    std::fs::rename(rig.tree.path("library"), rig.tree.path("pulled")).expect("pulled");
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
    let mut rig = Rig::new("drive-silent-link");
    let track = rig.tree.path("library/sub/a.flac");
    std::fs::remove_file(&track).expect("removed");
    std::os::unix::fs::symlink(&track, &track).expect("loop");
    rig.named(&["sub/a.flac"]);
    rig.assert_untouched("silent link");
}

// A plain open that could not ask about every entry is not a whole look.
#[test]
fn a_plain_open_with_a_silent_entry_is_not_a_whole_look() {
    let tree = TempTree::new("drive-plain-facts");
    tree.write("a.flac", "not audio, only a name");
    std::os::unix::fs::symlink(tree.path("b.flac"), tree.path("b.flac")).expect("loop");
    let (answers, received) = std::sync::mpsc::channel();
    let reply = crate::folder_question::Reply {
        answers,
        wake: std::thread::current(),
        abandoned: Arc::new(std::sync::atomic::AtomicBool::new(false)),
    };
    let asked = crate::folder_question::Asked {
        root: tree.root.clone(),
        question: crate::folder_question::Question::PlainOpen,
        tracks: Arc::new(Vec::new()),
        loaded: None,
        reported: Default::default(),
    };
    crate::folder_question::ask(asked, &CacheHandle::open_degraded(), &reply);
    let whole = received.try_iter().find_map(|answer| {
        return match answer {
            crate::folder_question::Answer::Opened { ended_without_error, .. } => Some(ended_without_error),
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
#[test]
fn a_restore_lists_the_silent_saved_track_without_the_controller_preparing_the_list() {
    let mut rig = Rig::new("drive-silent-restore");
    let saved = rig.tree.path("library/sub/a.flac");
    std::fs::remove_file(&saved).expect("removed");
    std::os::unix::fs::symlink(&saved, &saved).expect("loop");
    // Enough tracks that a pass over the list stands out from the passes over a page or two.
    for index in 0..60 {
        rig.tree.write(&format!("library/n{index:02}.flac"), "only a name");
    }
    let root: PathBuf = rig.tree.path("library");
    let _ = crate::walked::taken();
    rig.controller.begin_restore_now(root, Some(saved.clone()), 0.0, 1.0, crate::command::PlaybackMode::InOrder);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while rig.controller.restore_run.is_some() {
        assert!(std::time::Instant::now() < deadline, "the restore did not end");
        rig.controller.poll_restore_events();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert_eq!(rig.controller.queue.tracks().len(), 63);
    assert!(rig.controller.queue.tracks().contains(&saved), "the saved track is listed");
    let walked: u64 = crate::walked::taken();
    assert!(walked < 60, "the controller went through the list: {walked}");
}
