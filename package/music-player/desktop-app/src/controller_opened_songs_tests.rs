//! Tests of songs from different drives opened as one list of "Opened songs" (D171).

use crate::command::{
    Command,
    PlaybackMode,
    Update,
};
use crate::controller::Controller;
use crate::named_paths::{
    Ask,
    HowToLook,
    Kind,
};
use crate::peakcache::CacheHandle;
use crate::refresh_test_support::TempTree;
use crate::session::Session;
use crate::sweep_report::SweepReport;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::{
    Arc,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

/// How long any test may wait for the controller to reach a state.
const PROMPT: Duration = Duration::from_secs(20);
/// The bar the opening of 10,000 songs is held to.
/// In a release build,
/// which is what a person runs,
/// it is the same as a visit's press bar in `controller_visit_tests`.
/// The normal suite runs unoptimized code:
/// there GitHub's Windows machine took 600 to 641 ms alone and 646 to 667 ms beside other tests
/// (six turns each,
/// run 51919914798,
/// 2026-12-26),
/// where the release build had taken 339 ms.
/// So its bar is the one the other scale tests have for such a build,
/// which still catches a stage that looks through the whole list once for each song.
const OPENING_BAR: Duration = if cfg!(debug_assertions) {
    Duration::from_millis(2000)
} else {
    Duration::from_millis(500)
};

struct Rig {
    tree: TempTree,
    controller: Controller,
    updates: Arc<Mutex<Vec<Update>>>,
    reports: Arc<Mutex<Vec<SweepReport>>>,
}

fn controller_with(
    tree: &TempTree,
    cache: CacheHandle,
) -> (
    Controller,
    Arc<Mutex<Vec<Update>>>,
    Arc<Mutex<Vec<SweepReport>>>,
) {
    let updates: Arc<Mutex<Vec<Update>>> = Arc::default();
    let sink = Arc::clone(&updates);
    let mut controller = Controller::new(
        Box::new(move |update| return sink.lock().expect("sink").push(update)),
        None,
        cache,
    );
    let reports: Arc<Mutex<Vec<SweepReport>>> = Arc::default();
    let report_sink = Arc::clone(&reports);
    controller.sweep_sink =
        Arc::new(move |report| return report_sink.lock().expect("reports").push(report));
    controller.music_folder_test_paths = Some((tree.path("app"), tree.path("home")));
    controller.folder_questions.answers_are_polled_in_a_test = true;
    return (controller, updates, reports);
}

fn drain_reports(
    controller: &mut Controller,
    reports: &Arc<Mutex<Vec<SweepReport>>>,
) {
    let arrived: Vec<SweepReport> = std::mem::take(&mut *reports.lock().expect("reports"));
    for report in arrived {
        controller.handle_command(Command::SweepReport(report));
    }
}

/// Collects the songs a controller measures from now on.
/// Why:
/// a level read from the cache and one measured anew are the same number,
/// so only the measuring itself tells the two apart.
fn note_what_is_measured(controller: &mut Controller) -> Arc<Mutex<Vec<PathBuf>>> {
    let measured: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
    let sink = Arc::clone(&measured);
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "Arc::new stores the callback past the call and the dyn Fn needs a static closure"
        )
    )]
    let notify: crate::sweep_report::MeasureNotify = Arc::new(
        move |path: &Path,
              _stamp: crate::sweep_report::FileStamp,
              _decision: &truepeak_core::Decision| {
            sink.lock().expect("measured").push(path.to_path_buf());
        },
    );
    controller.music_folder_start.measure_notify = Some(notify);
    return measured;
}

fn put_song(
    folder: &Path,
    name: &str,
) {
    std::fs::create_dir_all(folder).expect("folder");
    std::fs::copy("fixture/tone.flac", folder.join(name)).expect("copied");
}

impl Rig {
    fn new(tag: &str) -> Rig {
        crate::session::disposable_session_path();
        let tree = TempTree::new(tag);
        put_song(&tree.path("one"), "a.flac");
        put_song(&tree.path("two"), "b.flac");
        put_song(&tree.path("two"), "c.flac");
        std::fs::create_dir_all(tree.path("home")).expect("home");
        let (controller, updates, reports) = controller_with(&tree, CacheHandle::open_degraded());
        return Rig {
            tree,
            controller,
            updates,
            reports,
        };
    }

    fn two_drives(&self) -> HowToLook {
        return HowToLook {
            mount_points: vec![self.tree.path("one"), self.tree.path("two")],
            ask: Arc::new(crate::named_paths::kind_of) as Ask,
            wait: Duration::from_secs(5),
        };
    }

    fn name(
        &mut self,
        paths: &[&str],
        start_playing: bool,
        auto_play: bool,
    ) {
        self.controller.named_paths_how = Some(self.two_drives());
        let whole: Vec<PathBuf> = paths
            .iter()
            .map(|path| return self.tree.path(path))
            .collect();
        self.controller.handle_command(Command::OpenNamed {
            paths: whole,
            start_playing,
            auto_play,
            playback_mode: PlaybackMode::InOrder,
        });
    }

    fn turn(&mut self) {
        drain_reports(&mut self.controller, &self.reports);
        self.controller.poll_folder_presence();
        self.controller.poll_folder_wait();
        self.controller.poll_music_folder_events();
        self.controller.poll_restore_events();
        self.controller.poll_pending_peak();
    }

    /// Turn until every drive of the list's last asking thread has finished.
    /// Why:
    /// a rescan asks only drives that have no ask in flight.
    fn settle_opened_asks(&mut self) {
        let deadline = Instant::now() + PROMPT;
        while !self.controller.opened_songs_pending_drives.is_empty() {
            assert!(Instant::now() < deadline, "the opened asks did not finish");
            self.turn();
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn another_folder_opened_count(&self) -> usize {
        let seen = self.updates.lock().expect("sink");
        return seen
            .iter()
            .filter(|update| return matches!(update, Update::AnotherFolderOpened))
            .count();
    }

    fn turn_until(
        &mut self,
        what: &str,
        done: impl Fn(&Controller) -> bool,
    ) {
        let deadline = Instant::now() + PROMPT;
        while !done(&self.controller) {
            assert!(Instant::now() < deadline, "{what}");
            self.turn();
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

fn entries_under(root: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(folder) = stack.pop() {
        let Ok(listing) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in listing.flatten() {
            let path: PathBuf = entry.path();
            if path.is_dir() {
                stack.push(path.clone());
            }
            found.push(path);
        }
    }
    found.sort();
    return found;
}

#[test]
fn songs_from_two_drives_make_one_page_named_by_file_name_and_next_walks_all() {
    let mut rig = Rig::new("opened-one-page");
    rig.name(&["two/b.flac", "one/a.flac", "two/c.flac"], false, true);
    let first: PathBuf = rig.tree.path("two/b.flac");
    rig.turn_until("the list did not arrive", |controller| {
        return controller.folder_wait.is_none()
            && controller.queue.len() == 3
            && controller.queue.current_path() == Some(&first);
    });
    assert_eq!(
        rig.controller.source_root, None,
        "the source is a list, not a folder"
    );
    assert!(rig.controller.source_is_opened_songs);
    assert!(
        rig.controller.audio.is_playing(),
        "the first named song sounds at once"
    );
    let names = rig.controller.queue.names();
    assert_eq!(
        names.to_vec(),
        vec![
            "b.flac".to_string(),
            "a.flac".to_string(),
            "c.flac".to_string()
        ],
        "each song is shown by its file name"
    );
    assert_eq!(names.pages().page_count(), 1, "all songs make one page");
    assert_eq!(names.pages().page(0).expect("a page").label, "Opened songs");
    let mut visited: Vec<PathBuf> = vec![first.clone()];
    for _ in 0..2 {
        rig.controller.handle_command(Command::Next);
        visited.push(
            rig.controller
                .queue
                .current_path()
                .cloned()
                .expect("a current song"),
        );
    }
    assert_eq!(
        visited,
        vec![
            rig.tree.path("two/b.flac"),
            rig.tree.path("one/a.flac"),
            rig.tree.path("two/c.flac"),
        ],
        "\"In order\" and Next walk all three songs"
    );
    rig.controller.handle_command(Command::Next);
    assert_eq!(
        rig.controller.queue.current_path(),
        Some(&first),
        "Next wraps within the one page"
    );
    rig.controller
        .handle_command(Command::SetPlaybackMode(PlaybackMode::ShufflePage));
    let mut shuffled: Vec<PathBuf> = vec![
        rig.controller
            .queue
            .current_path()
            .cloned()
            .expect("current"),
    ];
    for _ in 0..2 {
        rig.controller.handle_command(Command::Next);
        shuffled.push(
            rig.controller
                .queue
                .current_path()
                .cloned()
                .expect("a current song"),
        );
    }
    shuffled.sort();
    assert_eq!(
        shuffled,
        vec![
            rig.tree.path("one/a.flac"),
            rig.tree.path("two/b.flac"),
            rig.tree.path("two/c.flac"),
        ],
        "\"Shuffle the folder\" reaches every song of the one page"
    );
}

#[test]
fn nothing_is_written_under_the_songs_folders() {
    let mut rig = Rig::new("opened-nothing-written");
    let before_one: Vec<PathBuf> = entries_under(&rig.tree.path("one"));
    let before_two: Vec<PathBuf> = entries_under(&rig.tree.path("two"));
    rig.name(&["one/a.flac", "two/b.flac"], false, true);
    rig.turn_until("the list did not arrive", |controller| {
        return controller.queue.len() == 2 && controller.queue.current_path().is_some();
    });
    rig.controller.save_session();
    assert_eq!(
        entries_under(&rig.tree.path("one")),
        before_one,
        "nothing in drive one's folder"
    );
    assert_eq!(
        entries_under(&rig.tree.path("two")),
        before_two,
        "nothing in drive two's folder"
    );
}

#[test]
fn the_first_song_sounds_while_a_later_drive_has_not_answered() {
    let mut rig = Rig::new("opened-late-drive");
    let dead: PathBuf = rig.tree.path("dead");
    std::fs::create_dir_all(&dead).expect("dead mount point");
    let silent: Ask = Arc::new(move |path: &Path| {
        if path.starts_with(&dead) {
            loop {
                std::thread::park();
            }
        }
        return crate::named_paths::kind_of(path);
    });
    rig.controller.named_paths_how = Some(HowToLook {
        mount_points: vec![rig.tree.path("one"), rig.tree.path("two")],
        ask: silent,
        wait: Duration::from_millis(50),
    });
    let first: PathBuf = rig.tree.path("one/a.flac");
    rig.controller.handle_command(Command::OpenNamed {
        paths: vec![first.clone(), rig.tree.path("dead/z.flac")],
        start_playing: false,
        auto_play: true,
        playback_mode: PlaybackMode::InOrder,
    });
    rig.turn_until("the answering song did not sound", |controller| {
        return controller.folder_wait.is_none()
            && controller.queue.current_path() == Some(&first)
            && controller.audio.is_playing();
    });
    assert_eq!(
        rig.controller.queue.len(),
        2,
        "the silent drive's named song is in the list too"
    );
    assert_eq!(
        rig.controller.queue.names().to_vec(),
        vec!["a.flac".to_string(), "z.flac".to_string()],
        "the silent song keeps its named place"
    );
    assert!(
        rig.controller.source.is_some(),
        "the first song is loaded and sounding"
    );
}

#[test]
fn another_folder_opened_is_sent_from_a_folder_to_a_list_and_back() {
    let mut rig = Rig::new("opened-another-folder");
    let one: PathBuf = rig.tree.path("one");
    rig.controller.handle_command(Command::OpenRoot {
        root: one.clone(),
        select: None,
        play: false,
    });
    rig.turn_until("the folder was not opened", |controller| {
        return controller.queue.len() == 1 && controller.source_root == Some(one.clone());
    });
    assert_eq!(
        rig.another_folder_opened_count(),
        0,
        "the launch's first source sends none"
    );
    rig.name(&["two/b.flac", "one/a.flac"], false, true);
    rig.turn_until("the list did not arrive", |controller| {
        return controller.queue.len() == 2 && controller.queue.current_path().is_some();
    });
    assert_eq!(
        rig.another_folder_opened_count(),
        1,
        "a list is another source than the folder"
    );
    let c: PathBuf = rig.tree.path("two/c.flac");
    rig.name(&["two/c.flac", "one/a.flac"], false, true);
    rig.turn_until("the second list did not arrive", |controller| {
        return controller.queue.len() == 2 && controller.queue.current_path() == Some(&c);
    });
    assert_eq!(
        rig.another_folder_opened_count(),
        2,
        "a second list is another source than the list before"
    );
    rig.controller.handle_command(Command::OpenRoot {
        root: one.clone(),
        select: None,
        play: false,
    });
    rig.turn_until("the folder was not opened again", |controller| {
        return controller.queue.len() == 1 && controller.source_root == Some(one.clone());
    });
    assert_eq!(
        rig.another_folder_opened_count(),
        3,
        "a folder is another source than the list"
    );
}

#[test]
fn rescan_drops_a_gone_song_keeps_an_answering_one_and_the_playing_song_goes_on() {
    let mut rig = Rig::new("opened-rescan-gone");
    rig.name(&["one/a.flac", "two/b.flac"], false, true);
    let first: PathBuf = rig.tree.path("one/a.flac");
    let second: PathBuf = rig.tree.path("two/b.flac");
    rig.turn_until("the list did not arrive", |controller| {
        return controller.queue.len() == 2 && controller.queue.current_path() == Some(&first);
    });
    let loaded_generation: u64 = rig.controller.peak_generation;
    std::fs::remove_file(&second).expect("the other song is gone");
    rig.controller.handle_command(Command::Rescan);
    rig.turn_until("the gone song did not leave the list", |controller| {
        return controller.queue.names().to_vec() == vec!["a.flac".to_string()];
    });
    assert!(
        rig.controller.audio.is_playing(),
        "the playing song goes on"
    );
    assert_eq!(rig.controller.queue.current_path(), Some(&first));
    assert_eq!(
        rig.controller.peak_generation, loaded_generation,
        "the playing song was not loaded again"
    );
    assert!(rig.controller.source_is_opened_songs);
    assert!(rig.controller.source_root.is_none());
    // Undo brings the song back at its remembered place in the list.
    std::fs::copy("fixture/tone.flac", &second).expect("the song is back");
    rig.controller.handle_command(Command::Rescan);
    rig.turn_until(
        "the restored song did not return at its place",
        |controller| {
            return controller.queue.names().to_vec()
                == vec!["a.flac".to_string(), "b.flac".to_string()];
        },
    );
    assert!(
        rig.controller.audio.is_playing(),
        "the playing song still goes on"
    );
    assert_eq!(rig.controller.queue.current_path(), Some(&first));
}

#[test]
fn a_rescan_and_a_change_told_by_the_drive_ask_each_opened_song_once() {
    let mut rig = Rig::new("opened-ask-once");
    rig.name(&["one/a.flac", "two/b.flac", "two/c.flac"], false, false);
    let first: PathBuf = rig.tree.path("one/a.flac");
    rig.turn_until("the list did not arrive", |controller| {
        return controller.queue.len() == 3 && controller.queue.current_path() == Some(&first);
    });
    let asked: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
    let log = Arc::clone(&asked);
    let ask: Ask = Arc::new(move |path: &Path| {
        log.lock().expect("asked log").push(path.to_path_buf());
        return crate::named_paths::kind_of(path);
    });
    rig.controller.named_paths_how = Some(HowToLook {
        mount_points: vec![rig.tree.path("one"), rig.tree.path("two")],
        ask,
        wait: Duration::from_secs(5),
    });
    let mut expected: Vec<PathBuf> = vec![
        rig.tree.path("one/a.flac"),
        rig.tree.path("two/b.flac"),
        rig.tree.path("two/c.flac"),
    ];
    expected.sort();
    rig.controller.handle_command(Command::Rescan);
    let deadline = Instant::now() + PROMPT;
    while asked.lock().expect("asked log").len() < 3 {
        assert!(Instant::now() < deadline, "a rescan did not ask each song");
        rig.turn();
        std::thread::sleep(Duration::from_millis(1));
    }
    let mut first_round = asked.lock().expect("asked log").clone();
    first_round.sort();
    assert_eq!(first_round, expected, "each song is asked once by a rescan");
    asked.lock().expect("asked log").clear();
    let dirty =
        monochromatic_debounced_folder_watch::DirtyPaths::single(rig.tree.path("two/b.flac"), true);
    rig.controller.handle_command(Command::SourceChanged(
        monochromatic_debounced_folder_watch::Change::Paths(dirty),
    ));
    let deadline_again = Instant::now() + PROMPT;
    while asked.lock().expect("asked log").len() < 3 {
        assert!(
            Instant::now() < deadline_again,
            "a change told by the drive did not ask each song"
        );
        rig.turn();
        std::thread::sleep(Duration::from_millis(1));
    }
    let mut second_round = asked.lock().expect("asked log").clone();
    second_round.sort();
    assert_eq!(
        second_round, expected,
        "each song is asked once by a change told by the drive"
    );
}

#[test]
fn a_silent_drive_is_not_asked_again_until_it_answers() {
    let mut rig = Rig::new("opened-silent-no-pileup");
    rig.name(&["two/c.flac", "one/a.flac", "two/b.flac"], false, false);
    let first: PathBuf = rig.tree.path("two/c.flac");
    rig.turn_until("the list did not arrive", |controller| {
        return controller.queue.len() == 3 && controller.queue.current_path() == Some(&first);
    });
    let asked: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
    let log = Arc::clone(&asked);
    let silent: Ask = Arc::new(move |path: &Path| {
        log.lock().expect("asked log").push(path.to_path_buf());
        if path.ends_with("two/b.flac") {
            loop {
                std::thread::park();
            }
        }
        if path.ends_with("one/a.flac") {
            return Kind::Missing;
        }
        return crate::named_paths::kind_of(path);
    });
    rig.controller.named_paths_how = Some(HowToLook {
        mount_points: vec![rig.tree.path("one"), rig.tree.path("two")],
        ask: silent,
        wait: Duration::from_secs(5),
    });
    rig.controller.handle_command(Command::Rescan);
    rig.turn_until(
        "the silent drive held up another drive's gone song",
        |controller| {
            return controller.queue.names().to_vec()
                == vec!["c.flac".to_string(), "b.flac".to_string()];
        },
    );
    rig.controller.handle_command(Command::Rescan);
    for _turn in 0..20 {
        rig.turn();
        std::thread::sleep(Duration::from_millis(1));
    }
    let seen = asked.lock().expect("asked log").clone();
    let silent_asks: usize = seen
        .iter()
        .filter(|asked_path| return asked_path.ends_with("two/b.flac"))
        .count();
    let later_song_asks: usize = seen
        .iter()
        .filter(|asked_path| return asked_path.ends_with("two/c.flac"))
        .count();
    assert_eq!(
        silent_asks, 1,
        "the silent drive was not asked again: {seen:?}"
    );
    assert_eq!(
        later_song_asks, 1,
        "no new thread piled into the silent drive: {seen:?}"
    );
}

#[test]
fn a_silent_drive_holds_up_no_other_and_its_song_stays() {
    let mut rig = Rig::new("opened-silent-refresh");
    rig.name(&["two/c.flac", "one/a.flac", "two/b.flac"], false, true);
    let playing: PathBuf = rig.tree.path("two/c.flac");
    rig.turn_until("the list did not arrive", |controller| {
        return controller.queue.len() == 3 && controller.queue.current_path() == Some(&playing);
    });
    let silent: Ask = Arc::new(move |path: &Path| {
        if path.ends_with("two/b.flac") {
            loop {
                std::thread::park();
            }
        }
        if path.ends_with("one/a.flac") {
            return Kind::Missing;
        }
        return crate::named_paths::kind_of(path);
    });
    rig.controller.named_paths_how = Some(HowToLook {
        mount_points: vec![rig.tree.path("one"), rig.tree.path("two")],
        ask: silent,
        wait: Duration::from_secs(5),
    });
    rig.controller.handle_command(Command::Rescan);
    rig.turn_until(
        "the silent drive held up another drive's gone song",
        |controller| {
            return controller.queue.names().to_vec()
                == vec!["c.flac".to_string(), "b.flac".to_string()];
        },
    );
    assert!(
        rig.controller.audio.is_playing(),
        "the playing song goes on"
    );
    assert_eq!(rig.controller.queue.current_path(), Some(&playing));
}

#[test]
fn a_trash_move_leaves_the_list_and_undo_puts_the_song_back_at_its_place() {
    let mut rig = Rig::new("opened-trash");
    rig.name(&["two/b.flac", "one/a.flac", "two/c.flac"], false, true);
    let playing: PathBuf = rig.tree.path("two/b.flac");
    let moved: PathBuf = rig.tree.path("one/a.flac");
    rig.turn_until("the list did not arrive", |controller| {
        return controller.queue.len() == 3 && controller.queue.current_path() == Some(&playing);
    });
    let trash: PathBuf = rig.tree.path(".Trash/a.flac");
    std::fs::create_dir_all(trash.parent().expect("a trash folder")).expect("trash folder");
    std::fs::rename(&moved, &trash).expect("moved aside as a trash move does");
    let dirty = monochromatic_debounced_folder_watch::DirtyPaths::single(moved.clone(), true);
    rig.controller.handle_command(Command::SourceChanged(
        monochromatic_debounced_folder_watch::Change::Paths(dirty),
    ));
    rig.turn_until("the moved song did not leave the list", |controller| {
        return controller.queue.names().to_vec()
            == vec!["b.flac".to_string(), "c.flac".to_string()];
    });
    assert!(
        trash.exists(),
        "the moved song still lies where Undo can put it back"
    );
    assert!(
        rig.controller.audio.is_playing(),
        "the playing song goes on"
    );
    std::fs::rename(&trash, &moved).expect("Undo puts the song back");
    let dirty_back = monochromatic_debounced_folder_watch::DirtyPaths::single(moved.clone(), true);
    rig.controller.handle_command(Command::SourceChanged(
        monochromatic_debounced_folder_watch::Change::Paths(dirty_back),
    ));
    rig.turn_until(
        "Undo did not put the song back at its place",
        |controller| {
            return controller.queue.names().to_vec()
                == vec![
                    "b.flac".to_string(),
                    "a.flac".to_string(),
                    "c.flac".to_string(),
                ];
        },
    );
    assert!(rig.controller.source_is_opened_songs);
    assert!(rig.controller.source_root.is_none());
    assert!(
        rig.controller.audio.is_playing(),
        "the playing song still goes on"
    );
    assert_eq!(rig.controller.queue.current_path(), Some(&playing));
}

#[test]
fn an_unplugged_drive_keeps_its_songs_and_a_folder_still_there_drops_them() {
    let mut rig = Rig::new("opened-unplugged");
    rig.name(&["one/a.flac", "two/b.flac"], false, true);
    let first: PathBuf = rig.tree.path("one/a.flac");
    rig.turn_until("the list did not arrive", |controller| {
        return controller.queue.len() == 2 && controller.queue.current_path() == Some(&first);
    });
    rig.settle_opened_asks();
    rig.controller.named_paths_how = None;
    let two: PathBuf = rig.tree.path("two");
    std::fs::remove_dir_all(&two).expect("the drive left with its folder");
    rig.controller.handle_command(Command::Rescan);
    for _turn in 0..80 {
        rig.turn();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(
        rig.controller.queue.names().to_vec(),
        vec!["a.flac".to_string(), "b.flac".to_string()],
        "an unplugged drive's songs stay"
    );
    assert!(
        rig.controller.audio.is_playing(),
        "the playing song goes on"
    );
    assert_eq!(rig.controller.queue.current_path(), Some(&first));
    std::fs::create_dir_all(&two).expect("the drive is back, empty");
    rig.controller.handle_command(Command::Rescan);
    rig.turn_until(
        "a song gone from a folder that is there did not leave",
        |controller| {
            return controller.queue.names().to_vec() == vec!["a.flac".to_string()];
        },
    );
}

#[test]
fn a_refresh_asked_while_a_drive_answers_runs_once_when_it_ends() {
    let mut rig = Rig::new("opened-refresh-wanted");
    rig.name(&["one/a.flac", "two/b.flac"], false, false);
    let first: PathBuf = rig.tree.path("one/a.flac");
    rig.turn_until("the list did not arrive", |controller| {
        return controller.queue.len() == 2 && controller.queue.current_path() == Some(&first);
    });
    rig.settle_opened_asks();
    let asked: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
    let log = Arc::clone(&asked);
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    let release = Arc::new(Mutex::new(release_rx));
    let gate = Arc::clone(&release);
    let ask: Ask = Arc::new(move |path: &Path| {
        log.lock().expect("asked log").push(path.to_path_buf());
        let Ok(receiver) = gate.lock() else {
            return crate::named_paths::kind_of(path);
        };
        let _ = receiver.recv();
        return crate::named_paths::kind_of(path);
    });
    rig.controller.named_paths_how = Some(HowToLook {
        mount_points: vec![rig.tree.path("one"), rig.tree.path("two")],
        ask,
        wait: Duration::from_secs(5),
    });
    rig.controller.handle_command(Command::Rescan);
    let deadline = Instant::now() + PROMPT;
    while asked.lock().expect("asked log").len() < 2 {
        assert!(
            Instant::now() < deadline,
            "the first rescan did not ask both songs"
        );
        rig.turn();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(
        rig.controller.opened_songs_pending_drives.len(),
        2,
        "both drives still answer"
    );
    std::fs::remove_file(&first).expect("the song is gone while the drives answer");
    rig.controller.handle_command(Command::Rescan);
    rig.controller.handle_command(Command::Rescan);
    for _turn in 0..30 {
        rig.turn();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(
        asked.lock().expect("asked log").len(),
        2,
        "no thread was added while the drives answered"
    );
    release_tx.send(()).expect("both answers open");
    release_tx.send(()).expect("both answers open");
    drop(release_tx);
    rig.turn_until(
        "the wanted refresh did not drop the gone song",
        |controller| {
            return controller.queue.names().to_vec() == vec!["b.flac".to_string()];
        },
    );
    // The song leaves with the answer of its own drive.
    // The other drive is asked on a thread of its own,
    // which may not have begun by then.
    rig.settle_opened_asks();
    let seen = asked.lock().expect("asked log").clone();
    let a_asks: usize = seen
        .iter()
        .filter(|asked_path| return asked_path.ends_with("one/a.flac"))
        .count();
    let b_asks: usize = seen
        .iter()
        .filter(|asked_path| return asked_path.ends_with("two/b.flac"))
        .count();
    assert_eq!(
        a_asks, 2,
        "the drive was asked again once for the wanted refresh: {seen:?}"
    );
    assert_eq!(
        b_asks, 2,
        "the other drive was asked again once too: {seen:?}"
    );
}

#[test]
fn no_answer_keeps_a_gone_song_out_and_there_brings_it_back() {
    let mut rig = Rig::new("opened-no-answer-keeps-gone");
    rig.name(&["one/a.flac", "two/b.flac"], false, false);
    let first: PathBuf = rig.tree.path("one/a.flac");
    let second: PathBuf = rig.tree.path("two/b.flac");
    rig.turn_until("the list did not arrive", |controller| {
        return controller.queue.len() == 2 && controller.queue.current_path() == Some(&first);
    });
    rig.settle_opened_asks();
    let state: Arc<Mutex<Kind>> = Arc::new(Mutex::new(Kind::Missing));
    let state_for_ask = Arc::clone(&state);
    let asked: Arc<Mutex<usize>> = Arc::default();
    let asked_for_ask = Arc::clone(&asked);
    let ask: Ask = Arc::new(move |path: &Path| {
        if path == second.as_path() {
            *asked_for_ask.lock().expect("asked") += 1;
            return *state_for_ask.lock().expect("state");
        }
        return crate::named_paths::kind_of(path);
    });
    rig.controller.named_paths_how = Some(HowToLook {
        mount_points: vec![rig.tree.path("one"), rig.tree.path("two")],
        ask,
        wait: Duration::from_secs(5),
    });
    rig.controller.handle_command(Command::Rescan);
    rig.turn_until("a gone song did not leave", |controller| {
        return controller.queue.names().to_vec() == vec!["a.flac".to_string()];
    });
    *state.lock().expect("state") = Kind::Denied;
    let before: usize = *asked.lock().expect("asked");
    rig.settle_opened_asks();
    rig.controller.handle_command(Command::Rescan);
    let deadline = Instant::now() + PROMPT;
    while *asked.lock().expect("asked") == before {
        assert!(
            Instant::now() < deadline,
            "the no-answer ask did not arrive"
        );
        rig.turn();
        std::thread::sleep(Duration::from_millis(1));
    }
    for _turn in 0..20 {
        rig.turn();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(
        rig.controller.queue.names().to_vec(),
        vec!["a.flac".to_string()],
        "an answer that proves nothing does not bring a gone song back"
    );
    *state.lock().expect("state") = Kind::Song;
    rig.settle_opened_asks();
    rig.controller.handle_command(Command::Rescan);
    rig.turn_until("a song answering there did not return", |controller| {
        return controller.queue.names().to_vec()
            == vec!["a.flac".to_string(), "b.flac".to_string()];
    });
}

#[test]
fn opening_ten_thousand_songs_is_within_the_stated_bar() {
    let mut rig = Rig::new("opened-ten-thousand");
    let one = rig.tree.path("one");
    let two = rig.tree.path("two");
    std::fs::create_dir_all(&one).expect("one");
    std::fs::create_dir_all(&two).expect("two");
    let first: PathBuf = one.join("song00000.flac");
    std::fs::copy("fixture/tone.flac", &first).expect("the first song is real");
    let mut paths: Vec<PathBuf> = Vec::with_capacity(10_000);
    paths.push(first.clone());
    for index in 1..10_000 {
        let drive = if index % 2 == 0 { &one } else { &two };
        paths.push(drive.join(format!("song{index:05}.flac")));
    }
    let fake: Ask = Arc::new(|_: &Path| return Kind::Song);
    rig.controller.named_paths_how = Some(HowToLook {
        mount_points: vec![one.clone(), two.clone()],
        ask: fake,
        wait: Duration::from_secs(5),
    });
    let started: Instant = Instant::now();
    rig.controller.handle_command(Command::OpenNamed {
        paths,
        start_playing: false,
        auto_play: false,
        playback_mode: PlaybackMode::InOrder,
    });
    rig.turn_until("the ten thousand songs did not open", |controller| {
        return controller.folder_wait.is_none()
            && controller.queue.len() == 10_000
            && controller.queue.current_path() == Some(&first);
    });
    let took: Duration = started.elapsed();
    println!("OPENED 10000 SONGS in {took:?}");
    assert!(
        took < OPENING_BAR,
        "opening 10,000 songs took {took:?}, longer than the bar {OPENING_BAR:?}"
    );
}

#[test]
fn a_folder_sweep_after_the_private_cache_opens_promptly_does_not_measure_a_saved_song_again() {
    let tree = TempTree::new("opened-folder-sweep");
    let private: PathBuf = tree.path("private");
    put_song(&tree.path("one"), "a.flac");
    put_song(&tree.path("two"), "b.flac");
    std::fs::create_dir_all(tree.path("home")).expect("home");
    let first_cache = CacheHandle::open_counting_answering(
        private.clone(),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        truepeak_core::KeystoreAnswer::Opened([0xA5_u8; 32]),
        crate::peakcache_events::noop_keystore_notice_sink(),
    );
    let (mut first, _first_updates, first_reports) = controller_with(&tree, first_cache);
    let song_a: PathBuf = tree.path("one/a.flac");
    let song_b: PathBuf = tree.path("two/b.flac");
    first.named_paths_how = Some(HowToLook {
        mount_points: vec![tree.path("one"), tree.path("two")],
        ask: Arc::new(crate::named_paths::kind_of) as Ask,
        wait: Duration::from_secs(5),
    });
    first.handle_command(Command::OpenNamed {
        paths: vec![song_a.clone(), song_b.clone()],
        start_playing: false,
        auto_play: true,
        playback_mode: PlaybackMode::InOrder,
    });
    let deadline = Instant::now() + PROMPT;
    while !(first.queue.len() == 2
        && first.peaks.get_path(&song_a).is_some()
        && first.peaks.get_path(&song_b).is_some())
    {
        assert!(
            Instant::now() < deadline,
            "the first list did not take the levels"
        );
        drain_reports(&mut first, &first_reports);
        first.poll_folder_wait();
        first.heard_until_sound = None;
        first.poll_music_folder_events();
        first.poll_restore_events();
        first.poll_pending_peak();
        std::thread::sleep(Duration::from_millis(5));
    }
    first.peaks.flush();
    let first_handle = first.peaks.clone();
    first.close();
    first_handle.close();

    let cache_second = CacheHandle::open_counting_answering(
        private,
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        truepeak_core::KeystoreAnswer::Opened([0xA5_u8; 32]),
        crate::peakcache_events::noop_keystore_notice_sink(),
    );
    let (mut second, second_updates, second_reports) = controller_with(&tree, cache_second);
    let measured = note_what_is_measured(&mut second);
    // An ordinary opening of a folder without its own library: the private cache holds the levels.
    second.open_root_plain(tree.path("one"), None, false);
    let folder_deadline = Instant::now() + PROMPT;
    loop {
        drain_reports(&mut second, &second_reports);
        let finished: bool = second_updates.lock().expect("sink").iter().any(|update| {
            return matches!(update, Update::Analysis { done, total } if *total > 0 && done >= total);
        });
        if second.queue.len() == 1 && finished {
            break;
        }
        assert!(
            Instant::now() < folder_deadline,
            "the folder's list and sweep did not finish"
        );
        second.poll_folder_wait();
        second.heard_until_sound = None;
        second.poll_music_folder_events();
        second.poll_restore_events();
        second.poll_pending_peak();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        !measured.lock().expect("measured").contains(&song_a),
        "the folder's sweep measured a song whose level the private cache held"
    );
    let second_handle = second.peaks.clone();
    second.close();
    second_handle.close();
}

#[test]
fn levels_go_to_the_private_cache_and_are_found_again_under_another_list() {
    let tree = TempTree::new("opened-private-levels");
    let private: PathBuf = tree.path("private");
    put_song(&tree.path("one"), "a.flac");
    put_song(&tree.path("two"), "b.flac");
    std::fs::create_dir_all(tree.path("home")).expect("home");
    let asks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let events: Arc<Mutex<Vec<Update>>> = Arc::default();
    let event_sink = Arc::clone(&events);
    let cache = CacheHandle::open_counting_answering(
        private.clone(),
        Arc::clone(&asks),
        truepeak_core::KeystoreAnswer::Opened([0xA5_u8; 32]),
        crate::peakcache_events::keystore_notice_sink_from(move |event| {
            event_sink
                .lock()
                .expect("events")
                .push(Update::KeystoreEvent(event));
        }),
    );
    let (mut first, _first_updates, first_reports) = controller_with(&tree, cache);
    let song_a: PathBuf = tree.path("one/a.flac");
    let song_b: PathBuf = tree.path("two/b.flac");
    first.named_paths_how = Some(HowToLook {
        mount_points: vec![tree.path("one"), tree.path("two")],
        ask: Arc::new(crate::named_paths::kind_of) as Ask,
        wait: Duration::from_secs(5),
    });
    first.handle_command(Command::OpenNamed {
        paths: vec![song_a.clone(), song_b.clone()],
        start_playing: false,
        auto_play: true,
        playback_mode: PlaybackMode::InOrder,
    });
    let deadline = Instant::now() + PROMPT;
    while !(first.queue.len() == 2
        && first.queue.current_path() == Some(&song_a)
        && first.peaks.get_path(&song_a).is_some()
        && first.peaks.get_path(&song_b).is_some())
    {
        assert!(
            Instant::now() < deadline,
            "the private cache did not take the levels"
        );
        drain_reports(&mut first, &first_reports);
        first.poll_folder_wait();
        // The test runs no sound loop, so the heard-first guard the opening raised would keep the sweep asleep.
        first.heard_until_sound = None;
        first.poll_music_folder_events();
        first.poll_restore_events();
        first.poll_pending_peak();
        std::thread::sleep(Duration::from_millis(5));
    }
    let saved_a = first
        .peaks
        .get_path(&song_a)
        .expect("a level for the first song")
        .gain;
    first.peaks.flush();
    let cache_handle = first.peaks.clone();
    first.close();
    cache_handle.close();
    assert!(
        private.exists(),
        "the levels were written into the private cache"
    );
    assert!(
        !tree
            .path("one")
            .join(crate::music_folder_cache::CACHE_FOLDER_NAME)
            .exists()
            && !tree
                .path("two")
                .join(crate::music_folder_cache::CACHE_FOLDER_NAME)
                .exists(),
        "no library file was written beside the songs"
    );

    let asks_second = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let cache_second = CacheHandle::open_counting_answering(
        private,
        Arc::clone(&asks_second),
        truepeak_core::KeystoreAnswer::Opened([0xA5_u8; 32]),
        crate::peakcache_events::keystore_notice_sink_from(|_event| {}),
    );
    let (mut second, _second_updates, second_reports) = controller_with(&tree, cache_second);
    let measured_anew: Arc<Mutex<Vec<PathBuf>>> = note_what_is_measured(&mut second);
    // On the other drive than song a: two songs of one folder would open that folder, which keeps levels in its own file.
    put_song(&tree.path("two"), "d.flac");
    let song_d: PathBuf = tree.path("two/d.flac");
    // Windows copies keep the fixture's size and modification time, so the cache would answer
    // this new file from the same stat record; give it a time of its own so it must be measured.
    let new_song = std::fs::OpenOptions::new()
        .write(true)
        .open(&song_d)
        .expect("the new song opens");
    let later = new_song
        .metadata()
        .expect("the new song's time")
        .modified()
        .expect("a modified time")
        + Duration::from_secs(1);
    new_song
        .set_modified(later)
        .expect("the new song's time is set");
    second.named_paths_how = Some(HowToLook {
        mount_points: vec![tree.path("one"), tree.path("two")],
        ask: Arc::new(crate::named_paths::kind_of) as Ask,
        wait: Duration::from_secs(5),
    });
    // Another list: a different song first and a different second song, one of them the same file.
    second.handle_command(Command::OpenNamed {
        paths: vec![song_d.clone(), song_a.clone()],
        start_playing: false,
        auto_play: false,
        playback_mode: PlaybackMode::InOrder,
    });
    let second_deadline = Instant::now() + PROMPT;
    // The song no list held before is measured, which shows that this test sees a measuring.
    while !(second.queue.len() == 2
        && second.peaks.get_path(&song_a).is_some()
        && measured_anew.lock().expect("measured").contains(&song_d))
    {
        assert!(
            Instant::now() < second_deadline,
            "the saved level was not found under another list: opened as a list {}, songs {}, level there {}, measured {:?}, current {:?}, song_d level {}, sweep started {}, measurement wanted {}, known facts {}",
            second.source_is_opened_songs,
            second.queue.len(),
            second.peaks.get_path(&song_a).is_some(),
            measured_anew.lock().expect("measured"),
            second.queue.current_path(),
            second.peaks.get_path(&song_d).is_some(),
            second.music_folder_start.sweep_started,
            second.music_folder_start.measurement_wanted,
            second
                .music_folder_start
                .known_facts
                .lock()
                .expect("known facts")
                .len()
        );
        drain_reports(&mut second, &second_reports);
        second.poll_folder_wait();
        // No sound loop runs here either, so nothing else lets the sweep go on.
        second.heard_until_sound = None;
        second.poll_music_folder_events();
        second.poll_restore_events();
        second.poll_pending_peak();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        second
            .peaks
            .get_path(&song_a)
            .expect("the saved level")
            .gain,
        saved_a,
        "the same file's level came back from the private cache under another list"
    );
    let measured_names = measured_anew.lock().expect("measured").clone();
    assert!(
        !measured_names.contains(&song_a),
        "the saved level is read from the private cache and not measured anew; measured {measured_names:?}, saved level {saved_a}"
    );
    let cache_second_handle = second.peaks.clone();
    second.close();
    cache_second_handle.close();
}

#[test]
fn levels_measured_before_the_private_cache_opens_are_written_once_it_opens() {
    let tree = TempTree::new("opened-levels-before-cache");
    let private: PathBuf = tree.path("private");
    put_song(&tree.path("one"), "a.flac");
    put_song(&tree.path("two"), "b.flac");
    std::fs::create_dir_all(tree.path("home")).expect("home");
    let asks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    let cache = CacheHandle::open_counting_answering_when_released(
        private,
        Arc::clone(&asks),
        truepeak_core::KeystoreAnswer::Opened([0xA5_u8; 32]),
        crate::peakcache_events::keystore_notice_sink_from(|_event| {}),
        release_rx,
    );
    let (mut first, _first_updates, first_reports) = controller_with(&tree, cache);
    let measured: Arc<Mutex<Vec<PathBuf>>> = note_what_is_measured(&mut first);
    let song_a: PathBuf = tree.path("one/a.flac");
    let song_b: PathBuf = tree.path("two/b.flac");
    first.named_paths_how = Some(HowToLook {
        mount_points: vec![tree.path("one"), tree.path("two")],
        ask: Arc::new(crate::named_paths::kind_of) as Ask,
        wait: Duration::from_secs(5),
    });
    first.handle_command(Command::OpenNamed {
        paths: vec![song_a.clone(), song_b.clone()],
        start_playing: false,
        auto_play: true,
        playback_mode: PlaybackMode::InOrder,
    });
    let deadline = Instant::now() + PROMPT;
    loop {
        drain_reports(&mut first, &first_reports);
        first.poll_folder_wait();
        // The test runs no sound loop, so the heard-first guard the opening raised would keep the sweep asleep.
        first.heard_until_sound = None;
        first.poll_music_folder_events();
        first.poll_restore_events();
        first.poll_pending_peak();
        let seen = measured.lock().expect("measured");
        if seen.iter().any(|path| return path == &song_a)
            && seen.iter().any(|path| return path == &song_b)
        {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the songs were not measured while the cache waited for the keystore"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        first.peaks.get_path(&song_a).is_none(),
        "no level is in the cache before the keystore answered"
    );
    assert!(
        first.peaks.get_path(&song_b).is_none(),
        "no level is in the cache before the keystore answered"
    );
    release_tx.send(()).expect("the keystore waits");
    let after = Instant::now() + PROMPT;
    while !(first.peaks.get_path(&song_a).is_some() && first.peaks.get_path(&song_b).is_some()) {
        assert!(
            Instant::now() < after,
            "levels measured before the cache opened were dropped"
        );
        drain_reports(&mut first, &first_reports);
        first.poll_folder_wait();
        first.poll_music_folder_events();
        first.poll_restore_events();
        first.poll_pending_peak();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        asks.load(std::sync::atomic::Ordering::SeqCst) >= 1,
        "the keystore was asked"
    );
    let cache_handle = first.peaks.clone();
    first.close();
    cache_handle.close();
}

#[test]
fn the_next_ordinary_start_shows_the_chosen_folder_at_its_place_after_opened_songs() {
    let rig = Rig::new("opened-next-start");
    let music: PathBuf = rig.tree.path("one");
    let chosen_song: PathBuf = rig.tree.path("one/a.flac");
    let stored = Session {
        source_root: Some(music.clone()),
        selected_sealed: Some("00ff".to_string()),
        position_secs: 41.0,
        position_written_at_nanos: Some(5),
        ..Session::default()
    };
    stored.save().expect("the session is written");
    let (mut visitor, _visitor_updates, visitor_reports) =
        controller_with(&rig.tree, CacheHandle::open_degraded());
    visitor.named_paths_how = Some(HowToLook {
        mount_points: vec![rig.tree.path("one"), rig.tree.path("two")],
        ask: Arc::new(crate::named_paths::kind_of) as Ask,
        wait: Duration::from_secs(5),
    });
    visitor.handle_command(Command::OpenNamed {
        paths: vec![rig.tree.path("two/b.flac"), chosen_song.clone()],
        start_playing: false,
        auto_play: true,
        playback_mode: PlaybackMode::InOrder,
    });
    // Wait for the click's named path to be looked at and the list installed.
    let deadline = Instant::now() + PROMPT;
    while !(visitor.queue.len() == 2
        && visitor.queue.current_path() == Some(&rig.tree.path("two/b.flac")))
    {
        assert!(Instant::now() < deadline, "the opened songs did not arrive");
        drain_reports(&mut visitor, &visitor_reports);
        visitor.poll_folder_wait();
        visitor.poll_music_folder_events();
        visitor.poll_restore_events();
        std::thread::sleep(Duration::from_millis(5));
    }
    visitor.save_session();
    visitor.close();
    assert!(Session::finish_saves(PROMPT), "the saving thread is done");
    assert_eq!(
        Session::load().source_root,
        Some(music.clone()),
        "the chosen folder stays"
    );
    assert_eq!(Session::load().position_secs, 41.0, "its place stays");
    assert_eq!(Session::load().position_written_at_nanos, Some(5));
}
