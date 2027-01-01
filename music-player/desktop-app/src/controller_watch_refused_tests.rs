//! A refused folder watch is told once,
//! and the folder is looked at again when the window comes back,
//! at most once per floor.

use super::{
    LOOK_AGAIN_AFTER_A_REFUSED_WATCH,
    REST_PER_WALK,
};
use crate::command::{
    Command,
    Update,
};
use crate::controller::Controller;
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
use monochromatic_debounced_folder_watch::{
    FolderWatcher,
    IgnoredFolders,
    KnownFolders,
};
use std::path::PathBuf;
use std::sync::{
    Arc,
    Mutex,
};

/// A clock value far from zero for the controller's test clock.
const START_NS: u64 = 1_000_000_000_000;

/// One controller with its opened folder and the updates it sent the window.
struct Rig {
    tree: TempTree,
    root: PathBuf,
    controller: Controller,
    updates: Arc<Mutex<Vec<Update>>>,
}

impl Rig {
    /// A library of one song.
    fn new(tag: &str) -> Rig {
        crate::session::disposable_session_path();
        let tree = TempTree::new(tag);
        let root: PathBuf = tree.path("library");
        std::fs::create_dir_all(&root).expect("the library folder is made");
        std::fs::copy("fixture/tone.flac", root.join("a.flac")).expect("the fixture is copied");
        let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&updates);
        let controller = Controller::new(
            Box::new(move |update| {
                sink.lock().expect("the sink is not poisoned").push(update);
            }),
            None,
            CacheHandle::open_degraded(),
        );
        return Rig {
            tree,
            root,
            controller,
            updates,
        };
    }

    /// Put another copy of the tone into the open folder.
    fn add(
        &self,
        name: &str,
    ) {
        std::fs::copy("fixture/tone.flac", self.root.join(name)).expect("the fixture is copied");
    }

    /// Open the folder the way a launch or the folder picker does.
    fn open(&mut self) {
        self.controller.handle_command(Command::OpenRoot {
            root: self.root.clone(),
            select: None,
            play: false,
        });
    }

    /// The names in the engine's queue.
    fn names(&self) -> Vec<String> {
        return self
            .controller
            .queue
            .tracks()
            .iter()
            .map(|path| {
                return path.file_name().map_or_else(String::new, |name| {
                    return name.to_string_lossy().into_owned();
                });
            })
            .collect();
    }

    /// What the window was told about the watcher,
    /// in order.
    fn refused_updates(&self) -> Vec<bool> {
        return self
            .updates
            .lock()
            .expect("the sink is not poisoned")
            .iter()
            .filter_map(|update| {
                return match update {
                    Update::FolderWatchRefused {
                        refused,
                        ..
                    } => Some(*refused),
                    _ => None,
                };
            })
            .collect();
    }
}

/// A real watch the system refuses:
/// a root that is not there is not watched,
/// and the handle records the refusal.
fn refused_watch(tree: &TempTree) -> (FolderWatcher, KnownFolders) {
    let missing = tree.path("never-made");
    let mut watcher =
        FolderWatcher::new(IgnoredFolders::NONE, |_change| {}).expect("the system gives a watcher");
    let ref_known = watcher.watch_as_read(&missing);
    assert!(
        !ref_known.about_to_list(&missing),
        "a folder that is not there cannot be watched"
    );
    assert!(ref_known.was_refused(), "the refusal is recorded");
    return (watcher, ref_known);
}

#[test]
fn a_focus_without_a_refused_watch_walks_nothing() {
    let mut rig = Rig::new("watch-not-refused");
    rig.open();
    assert_eq!(rig.names(), vec!["a.flac"]);
    rig.add("b.flac");
    let floor_ns: u64 = u64::try_from(LOOK_AGAIN_AFTER_A_REFUSED_WATCH.as_nanos())
        .expect("one minute fits in u64 nanoseconds");
    rig.controller.listening_test_now_ns = Some(START_NS + floor_ns);
    crate::folder_listing::reset_listing_counts();
    rig.controller.handle_command(Command::WindowCameFront);
    assert_eq!(
        crate::folder_listing::listed_folders(),
        0,
        "a folder that is watched is not walked again for a focus change"
    );
    assert_eq!(rig.names(), vec!["a.flac"]);
}

#[test]
fn a_refused_watch_is_told_once_and_focus_walks_again_only_after_the_floor() {
    let mut rig = Rig::new("watch-refused");
    rig.open();
    assert_eq!(rig.names(), vec!["a.flac"]);

    let (watcher, ref_known) = refused_watch(&rig.tree);
    rig.controller.watcher = Some(watcher);
    rig.controller.known_folders = Some(ref_known);
    rig.add("b.flac");
    rig.controller.listening_test_now_ns = Some(START_NS);
    rig.controller.handle_command(Command::Rescan);
    assert_eq!(
        rig.refused_updates(),
        vec![true],
        "one walk with a refused watch says so once"
    );
    assert_eq!(
        rig.names(),
        vec!["a.flac", "b.flac"],
        "the walk still finds the songs"
    );

    rig.controller.handle_command(Command::Rescan);
    assert_eq!(
        rig.refused_updates(),
        vec![true],
        "a second walk says nothing new while the refusal stands"
    );

    rig.add("c.flac");
    crate::folder_listing::reset_listing_counts();
    let floor_ns: u64 = u64::try_from(LOOK_AGAIN_AFTER_A_REFUSED_WATCH.as_nanos())
        .expect("one minute fits in u64 nanoseconds");
    rig.controller.listening_test_now_ns = Some(START_NS + floor_ns - 1);
    rig.controller.handle_command(Command::WindowCameFront);
    assert_eq!(
        crate::folder_listing::listed_folders(),
        0,
        "a focus before the floor reads nothing"
    );
    assert_eq!(
        rig.names(),
        vec!["a.flac", "b.flac"],
        "a focus before the floor does not walk the folder"
    );

    rig.controller.listening_test_now_ns = Some(START_NS + floor_ns);
    rig.controller.handle_command(Command::WindowCameFront);
    assert_eq!(
        rig.names(),
        vec!["a.flac", "b.flac", "c.flac"],
        "a focus after the floor looks at the folder again"
    );
    assert_eq!(
        rig.refused_updates(),
        vec![true, false],
        "the new watch on the folder this test gave stands, so the notice is taken back"
    );
}

#[test]
fn a_folder_that_takes_long_to_walk_is_left_alone_for_longer() {
    let mut rig = Rig::new("watch-refused-long-walk");
    rig.open();
    let (watcher, ref_known) = refused_watch(&rig.tree);
    rig.controller.watcher = Some(watcher);
    rig.controller.known_folders = Some(ref_known);
    rig.controller.listening_test_now_ns = Some(START_NS);
    rig.controller.handle_command(Command::Rescan);

    let walk = LOOK_AGAIN_AFTER_A_REFUSED_WATCH / 2;
    rig.controller.watch_refusal.last_walk_took = walk;
    let rest_ns: u64 =
        u64::try_from((walk * REST_PER_WALK).as_nanos()).expect("the rest fits in u64 nanoseconds");
    rig.add("b.flac");
    crate::folder_listing::reset_listing_counts();
    rig.controller.listening_test_now_ns = Some(START_NS + rest_ns - 1);
    rig.controller.handle_command(Command::WindowCameFront);
    assert_eq!(
        crate::folder_listing::listed_folders(),
        0,
        "a folder that took long to walk is not walked again right after the shortest rest"
    );

    rig.controller.listening_test_now_ns = Some(START_NS + rest_ns);
    rig.controller.handle_command(Command::WindowCameFront);
    assert_eq!(
        rig.names(),
        vec!["a.flac", "b.flac"],
        "the folder is looked at again once the longer rest is over"
    );
}
