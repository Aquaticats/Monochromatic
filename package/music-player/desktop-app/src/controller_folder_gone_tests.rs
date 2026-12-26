//! The open folder or its drive goes away while the player runs

/// Import what is tested.
/// What:
///     `super::*` is everything the file under test can see.
/// Why:
///     The tests drive the controller's own methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './controller_folder_gone';
/// ```
use super::*;
/// Import the commands a window sends.
/// What:
///     `Command` is the message to the engine.
/// Why:
///     The tests press what a person presses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Command } from './command';
/// ```
use crate::command::Command;
/// Import the junction maker.
/// What:
///     `link_to` makes a symbolic link on Unix and a junction on Windows.
/// Why:
///     Windows renames no folder a file is open in,
///     so there the opened folder is a junction that is taken away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { linkTo } from './folder_rights_and_links_for_tests';
/// ```
#[cfg(windows)]
use crate::folder_rights_and_links_for_tests::link_to;
/// Import a cache that stores nothing.
/// What:
///     `CacheHandle` is the handle on the peak cache.
/// Why:
///     No keystore is asked in a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheHandle } from './peakcache';
/// ```
use crate::peakcache::CacheHandle;
/// Import the folder of files that is removed after a test.
/// What:
///     `TempTree` makes a scratch folder and removes it when dropped.
/// Why:
///     Each test renames or unmounts a folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TempTree } from './refresh_test_support';
/// ```
use crate::refresh_test_support::TempTree;
/// Import the shared list the updates are kept in.
/// What:
///     `Arc` shares a value between owners and `Mutex` lets one at a time change it.
/// Why:
///     The controller's callback must be able to be sent to another thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const updates: Update[] = [];
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// Import the clock types.
/// What:
///     `Duration` is a length of time and `Instant` a point on a clock.
/// Why:
///     A wait for the other thread has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startedAt = performance.now();
/// ```
use std::time::{
    Duration,
    Instant,
};

/// The tracks of every test folder.
const NAMES: [&str; 3] = ["a1.flac", "a2.flac", "a3.flac"];

/// Copy the fixture tone to every name in `folder`.
fn fill(folder: &Path) {
    for name in NAMES {
        std::fs::copy("fixture/tone.flac", folder.join(name)).expect("the fixture is copied");
    }
}

/// Make the folder of three tracks a test opens,
/// and give its path.
/// Windows renames no folder a track plays from,
/// so there the files lie in `drive` and the opened folder is a junction to it,
/// which can be taken away at any time.
fn lay_out_a_library(tree: &TempTree) -> PathBuf {
    let root: PathBuf = tree.root.join("library");
    let files: PathBuf = if cfg!(windows) {
        tree.root.join("drive")
    } else {
        root.clone()
    };
    std::fs::create_dir(&files).expect("the folder of the files");
    fill(&files);
    #[cfg(windows)]
    link_to(&files, &root);
    return root;
}

/// Where the files are while the folder is away.
fn where_it_is_put(tree: &TempTree) -> PathBuf {
    return tree
        .root
        .join(if cfg!(windows) { "drive" } else { "pulled" });
}

/// One controller with a folder open and playing.
struct Rig {
    /// The scratch folder,
    /// removed with the rig.
    _tree: TempTree,
    /// The opened folder.
    root: PathBuf,
    /// Where the folder is put to make it go,
    /// and on Windows where its files lie all along.
    elsewhere: PathBuf,
    /// The controller under test.
    controller: Controller,
    /// Everything it told the window.
    updates: Arc<Mutex<Vec<Update>>>,
}

/// What the tests do with a rig.
impl Rig {
    /// Open a folder of three tracks and play it.
    fn new(tag: &str) -> Rig {
        let tree = TempTree::new(tag);
        let root: PathBuf = lay_out_a_library(&tree);
        return Rig::open(tree, root);
    }

    /// Play the folder `root`,
    /// which holds its tracks already.
    fn open(
        tree: TempTree,
        root: PathBuf,
    ) -> Rig {
        crate::session::disposable_session_path();
        let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&updates);
        let mut controller = Controller::new(
            Box::new(move |update| sink.lock().expect("the sink is not poisoned").push(update)),
            None,
            CacheHandle::open_degraded(),
        );
        controller.handle_command(Command::OpenRoot {
            root: root.clone(),
            select: None,
            play: true,
        });
        assert!(controller.audio.is_playing(), "the folder opened and plays");
        let elsewhere: PathBuf = where_it_is_put(&tree);
        return Rig {
            _tree: tree,
            root,
            elsewhere,
            controller,
            updates,
        };
    }

    /// The file `name` in the opened folder.
    fn path(
        &self,
        name: &str,
    ) -> PathBuf {
        return self.root.join(name);
    }

    /// The folder goes,
    /// as when a person renames it in a file manager:
    /// nothing is at its path any more.
    fn rename_away(&self) {
        #[cfg(unix)]
        std::fs::rename(&self.root, &self.elsewhere).expect("the folder is renamed");
        // Removing a junction takes the junction only, not what it leads to.
        #[cfg(windows)]
        std::fs::remove_dir(&self.root).expect("the junction is removed");
    }

    /// Make the next look for the folder due now,
    /// as the passing of the rest between looks would,
    /// by starting the wait anew:
    /// a new wait looks at once.
    fn next_look_is_due(&mut self) {
        if self.controller.folder_wait.take().is_some() {
            let root: PathBuf = self.root.clone();
            self.controller.wait_for_the_folder_again(root);
        }
    }

    /// The folder is back under its name.
    fn rename_back(&self) {
        #[cfg(unix)]
        std::fs::rename(&self.elsewhere, &self.root).expect("the folder is renamed back");
        #[cfg(windows)]
        link_to(&self.elsewhere, &self.root);
    }

    /// How many updates so far fit `wanted`.
    fn told(
        &self,
        wanted: fn(&Update) -> bool,
    ) -> usize {
        let updates = self.updates.lock().expect("the sink is not poisoned");
        return updates
            .iter()
            .filter(|update| return wanted(update))
            .count();
    }

    /// Turn the engine's loop until `done` holds.
    fn turn_until(
        &mut self,
        what: &str,
        done: fn(&Rig) -> bool,
    ) {
        let deadline = Instant::now() + crate::refresh_test_support::HANG_LIMIT;
        while !done(self) {
            assert!(Instant::now() < deadline, "it did not happen: {what}");
            self.controller.poll_folder_presence();
            self.controller.poll_folder_wait();
            self.controller.poll_folder_answers();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// As `turn_until`,
    /// serving the music folder's own cache too.
    fn turn_until_with_the_library(
        &mut self,
        what: &str,
        done: fn(&Rig) -> bool,
    ) {
        let deadline = Instant::now() + crate::refresh_test_support::HANG_LIMIT;
        while !done(self) {
            assert!(Instant::now() < deadline, "it did not happen: {what}");
            self.controller.poll_music_folder_events();
            self.controller.poll_music_folder_work();
            self.controller.poll_folder_presence();
            self.controller.poll_folder_wait();
            self.controller.poll_folder_answers();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Put the controller's clock `passed` further on.
    fn pass_time(
        &mut self,
        passed: Duration,
    ) {
        let now: u64 = self.controller.listening_now_nanos();
        let later: u64 = now + u64::try_from(passed.as_nanos()).expect("the time fits");
        self.controller.listening_test_now_ns = Some(later);
    }

    /// How often the folder has been looked at.
    fn looks(&self) -> usize {
        return self
            .controller
            .folder_presence
            .as_ref()
            .expect("a folder is open")
            .looks_made();
    }

    /// Turn the loop once a second of the controller's clock for `minutes`,
    /// as the engine does,
    /// looks answered.
    fn play_on(
        &mut self,
        minutes: u64,
    ) {
        for _second in 0..minutes * 60 {
            self.pass_time(Duration::from_secs(1));
            self.controller.poll_folder_presence();
            self.controller.await_the_look_in_a_test();
        }
    }

    /// Nothing about the list or its files changed,
    /// and no file was called broken.
    fn assert_nothing_lost(&self) {
        assert_eq!(self.controller.queue.len(), NAMES.len(), "the list stays");
        assert_eq!(self.told(unplayable), 0, "no file is told as unplayable");
        let reported = self
            .controller
            .reported_unplayable
            .lock()
            .expect("not poisoned");
        assert!(reported.is_empty(), "no file is remembered as broken");
    }
}

/// Whether the folder was told as gone.
fn gone(update: &Update) -> bool {
    return matches!(update, Update::FolderGone { .. });
}

/// Whether the folder was told as back.
fn back(update: &Update) -> bool {
    return matches!(update, Update::FolderBack);
}

/// Whether a file was told as broken.
fn unplayable(update: &Update) -> bool {
    return matches!(update, Update::Unplayable(_) | Update::TapUnplayable(_));
}

/// Whether the person was told the folder is away.
fn tapped(update: &Update) -> bool {
    return matches!(update, Update::TapFolderGone { .. });
}

/// Recorded failures that wait for a look are not freed on the controller when the folder goes away.
#[test]
fn waiting_failures_are_let_go_elsewhere_when_the_folder_goes_away() {
    let mut rig = Rig::new("gone-waiting-failures");
    rig.rename_away();
    let root: PathBuf = rig.root.clone();
    let waiting: Vec<(PathBuf, Option<u64>)> = (0..50)
        .map(|index| return (root.join(format!("w{index:02}.flac")), None))
        .collect();
    rig.controller.waiting_failures.unreadable = waiting;
    let _ = crate::walked::taken();
    rig.controller.folder_went_away();
    assert_eq!(
        crate::walked::taken(),
        0,
        "the controller went through the waiting failures"
    );
}

#[test]
fn a_rename_the_watcher_reports_keeps_the_list_and_says_the_folder_is_not_there() {
    let mut rig = Rig::new("gone-reported");
    rig.rename_away();
    rig.controller.handle_command(Command::Rescan);
    assert_eq!(rig.told(gone), 1);
    assert!(
        rig.controller.audio.is_playing(),
        "the music in memory goes on"
    );
    assert!(
        rig.controller.refresh.is_idle(),
        "no sweep reads the files that are away"
    );
    rig.assert_nothing_lost();
}

#[test]
fn a_rename_that_is_not_reported_is_seen_and_the_folder_is_taken_up_again() {
    let mut rig = Rig::new("gone-unreported");
    rig.rename_away();
    // Nothing hints at the loss, so it is the look a playing player makes once a minute that sees it.
    rig.pass_time(Duration::from_secs(61));
    rig.turn_until("gone", |seen| return seen.told(gone) == 1);
    assert!(
        rig.controller.refresh.is_idle(),
        "no sweep reads the files that are away"
    );
    rig.assert_nothing_lost();
    rig.rename_back();
    rig.next_look_is_due();
    rig.turn_until("back", |seen| return seen.told(back) == 1);
    rig.turn_until("compared", |seen| {
        return seen.controller.folder_questions.is_idle();
    });
    rig.assert_nothing_lost();
    assert!(rig.controller.audio.is_playing());
}

#[test]
fn a_track_that_is_not_in_memory_is_refused_without_a_mark_and_the_music_goes_on() {
    let mut rig = Rig::new("gone-pressed");
    rig.rename_away();
    rig.controller.handle_command(Command::Rescan);
    let before = rig.controller.queue.current_index();
    rig.controller.handle_command(Command::SelectIndex(2));
    rig.controller.handle_command(Command::Next);
    assert_eq!(rig.told(tapped), 2, "each press is answered");
    assert_eq!(
        rig.controller.queue.current_index(),
        before,
        "the playing row stays selected"
    );
    assert!(rig.controller.audio.is_playing());
    rig.assert_nothing_lost();
}

#[test]
fn the_track_in_memory_can_be_chosen_while_the_folder_is_away() {
    let mut rig = Rig::new("gone-held");
    rig.rename_away();
    rig.controller.handle_command(Command::Rescan);
    rig.controller.handle_command(Command::SelectIndex(0));
    assert_eq!(rig.told(tapped), 0);
    assert!(rig.controller.source.is_some(), "it is loaded from memory");
}

#[test]
fn the_end_of_a_track_stops_on_it_when_the_next_one_is_away() {
    let mut rig = Rig::new("gone-track-end");
    rig.rename_away();
    rig.controller.handle_command(Command::Rescan);
    let before = rig.controller.queue.current_index();
    rig.controller.on_track_end();
    assert_eq!(rig.controller.queue.current_index(), before);
    assert!(!rig.controller.audio.is_playing());
    assert_eq!(rig.told(tapped), 0, "nobody asked, so nothing is answered");
    rig.assert_nothing_lost();
}

#[test]
fn the_listening_state_is_kept_on_this_computer_until_the_folder_is_back() {
    let mut rig = Rig::new("gone-listening");
    rig.rename_away();
    rig.controller.handle_command(Command::Rescan);
    rig.controller.listening_last_sent = None;
    rig.controller.handle_command(Command::Pause);
    assert!(
        rig.controller.listening_owed.is_some(),
        "the music folder is owed the state"
    );
    let kept = crate::session::Session::load();
    assert_eq!(kept.source_root.as_deref(), Some(rig.root.as_path()));
    assert!(kept.position_written_at_nanos.is_some());
    assert!(!rig.root.exists(), "nothing was made where the folder was");
    rig.rename_back();
    rig.next_look_is_due();
    rig.turn_until("back", |seen| return seen.told(back) == 1);
    assert!(rig.controller.listening_owed.is_none(), "it was written");
}

#[test]
fn a_paused_player_asks_the_folder_nothing_in_ten_minutes() {
    let mut rig = Rig::new("looks-paused");
    rig.controller.handle_command(Command::Pause);
    let before = rig.looks();
    rig.play_on(10);
    assert_eq!(rig.looks(), before);
}

#[test]
fn a_playing_player_looks_at_most_once_a_minute() {
    let mut rig = Rig::new("looks-playing");
    let before = rig.looks();
    rig.play_on(10);
    let made = rig.looks() - before;
    assert!(
        (9..=10).contains(&made),
        "{made} looks in ten minutes of playing"
    );
}

#[test]
fn a_file_that_cannot_be_read_is_looked_into_once_before_it_is_called_unplayable() {
    let mut rig = Rig::new("looks-failed-read");
    std::fs::write(rig.path("a2.flac"), b"no audio").expect("the file is spoiled");
    let before = rig.looks();
    rig.controller.handle_command(Command::SelectIndex(1));
    assert_eq!(rig.looks(), before + 1);
    assert_eq!(rig.told(unplayable), 1);
    assert_eq!(rig.told(tapped), 0);
}

#[test]
fn next_onto_a_broken_file_looks_once_and_walks_past_it() {
    let mut rig = Rig::new("looks-walked");
    std::fs::write(rig.path("a2.flac"), b"no audio").expect("the file is spoiled");
    let before = rig.looks();
    rig.controller.handle_command(Command::Next);
    assert_eq!(rig.looks(), before + 1);
    assert_eq!(rig.told(unplayable), 1);
    assert_eq!(
        rig.controller.queue.current_path(),
        Some(&rig.path("a3.flac"))
    );
    assert!(rig.controller.audio.is_playing());
}

#[test]
fn nothing_is_marked_or_told_while_the_folder_is_being_looked_at() {
    let mut rig = Rig::new("looks-pending");
    rig.rename_away();
    // The test takes the answers itself, to see the moment between the press and the look's answer.
    rig.controller.folder_questions.answers_are_polled_in_a_test = true;
    rig.controller.handle_command(Command::SelectIndex(2));
    assert_eq!(rig.told(unplayable) + rig.told(tapped) + rig.told(gone), 0);
    assert!(
        rig.controller.audio.is_playing(),
        "what plays goes on meanwhile"
    );
    rig.turn_until("gone", |seen| return seen.told(gone) == 1);
    assert_eq!(rig.told(tapped), 1);
    rig.assert_nothing_lost();
}

#[test]
fn a_press_right_after_the_loss_is_told_that_the_folder_is_not_there() {
    for command in [Command::SelectIndex(2), Command::Next] {
        let mut rig = Rig::new("looks-first-press");
        let before = rig.controller.queue.current_index();
        rig.rename_away();
        // No watcher, no timer: the press itself is the first hint.
        rig.controller.handle_command(command);
        assert_eq!(rig.told(gone), 1);
        assert_eq!(rig.told(tapped), 1);
        assert_eq!(
            rig.controller.queue.current_index(),
            before,
            "the playing row stays selected"
        );
        assert!(
            rig.controller.audio.is_playing(),
            "the music in memory goes on"
        );
        rig.assert_nothing_lost();
    }
}

#[test]
fn a_track_that_ends_right_after_the_loss_stops_on_it_and_marks_nothing() {
    let mut rig = Rig::new("looks-first-end");
    let before = rig.controller.queue.current_index();
    rig.rename_away();
    rig.controller.on_track_end();
    rig.controller.await_the_look_in_a_test();
    assert_eq!(rig.controller.queue.current_index(), before);
    assert!(!rig.controller.audio.is_playing());
    assert_eq!(rig.told(tapped), 0);
    rig.assert_nothing_lost();
}

#[test]
fn a_folder_emptied_on_its_own_drive_is_not_gone() {
    // The list of a folder with nothing left in it is kept, as before; it is not taken for a drive that left.
    let mut rig = Rig::new("gone-emptied");
    std::thread::sleep(Duration::from_millis(100));
    for name in NAMES {
        std::fs::remove_file(rig.path(name)).expect("removed");
    }
    rig.controller.handle_command(Command::Rescan);
    assert_eq!(rig.told(gone), 0);
}

/// With the music folder's own cache,
/// as the player runs:
/// nothing is written into a folder that is away,
/// and the place kept meanwhile reaches the folder once it is back.
#[test]
fn the_place_reaches_the_music_folders_cache_once_the_folder_is_back() {
    crate::session::disposable_session_path();
    let tree = TempTree::new("gone-library");
    let own = TempTree::new("gone-library-own");
    let root: PathBuf = lay_out_a_library(&tree);
    std::fs::create_dir_all(own.root.join("home")).expect("the home folder");
    std::fs::create_dir_all(own.root.join("app")).expect("the app folder");
    let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&updates);
    let mut controller = Controller::new(
        Box::new(move |update| sink.lock().expect("not poisoned").push(update)),
        None,
        CacheHandle::open_degraded(),
    );
    controller.music_folder_test_paths = Some((own.root.join("app"), own.root.join("home")));
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: true,
    });
    let elsewhere: PathBuf = where_it_is_put(&tree);
    let mut rig = Rig {
        _tree: tree,
        root,
        elsewhere,
        controller,
        updates,
    };
    rig.turn_until_with_the_library("the library opened and lists the tracks", |seen| {
        return seen.controller.queue.len() == NAMES.len()
            && seen.controller.music_folder_start.look.is_none()
            && seen.controller.music_folder_start.pending_open.is_none();
    });
    rig.rename_away();
    rig.controller.handle_command(Command::Rescan);
    assert_eq!(rig.told(gone), 1);
    rig.controller.listening_last_sent = None;
    rig.controller.handle_command(Command::SelectIndex(0));
    rig.controller.handle_command(Command::Pause);
    rig.controller.schedule_listening_state_write(false);
    rig.controller.request_facts_flush();
    for _turn in 0..20 {
        rig.controller.poll_music_folder_events();
        rig.controller.poll_music_folder_work();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!rig.root.exists(), "nothing was made where the folder was");
    assert!(rig.controller.listening_owed.is_some());
    // What was written before the folder left is removed, so that only a write made after its return counts.
    remove_listening_records(&rig.elsewhere);
    rig.rename_back();
    rig.next_look_is_due();
    rig.turn_until_with_the_library("back", |seen| return seen.told(back) == 1);
    rig.turn_until_with_the_library("the place is in the folder's own records", |seen| {
        return seen.controller.listening_owed.is_none()
            && !listening_records(&seen.root).is_empty();
    });
}

/// The files of listening states in the cache of the folder `root`.
fn listening_records(root: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let Ok(entries) = std::fs::read_dir(root.join(crate::music_folder_cache::CACHE_FOLDER_NAME))
    else {
        return found;
    };
    for entry in entries.flatten() {
        let kind = truepeak_core::appended_records::parse_file_name(&entry.file_name())
            .map(|parsed| return parsed.kind);
        if matches!(
            kind,
            Some(truepeak_core::appended_records::FileKind::ListeningState)
        ) {
            found.push(entry.path());
        }
    }
    return found;
}

/// Remove the files of listening states of the folder `root`.
fn remove_listening_records(root: &Path) {
    for path in listening_records(root) {
        std::fs::remove_file(path).expect("the record is removed");
    }
}

/// The mark of the run of the test binary that may mount.
#[cfg(target_os = "linux")]
const IN_A_NAMESPACE: &str = "MUSIC_PLAYER_TEST_IN_A_MOUNT_NAMESPACE";

/// Run `mount` or `umount` on `at`.
///
/// Only flags that every system's programs take:
/// BusyBox's `umount`,
/// which Alpine has,
/// knows `-l` (detach now,
/// clean up later) and not `--lazy`.
#[cfg(target_os = "linux")]
fn run(
    program: &str,
    arguments: &[&str],
    at: &Path,
) {
    let status = std::process::Command::new(program)
        .args(arguments)
        .arg(at)
        .status()
        .expect("the program runs");
    assert!(status.success(), "{program} failed");
}

/// A real drive that is unmounted:
/// a file system in memory,
/// mounted over the folder.
/// Mounting needs no rights in a user and mount namespace of one's own,
/// so the test runs itself again in one.
#[cfg(target_os = "linux")]
#[test]
fn an_unmounted_drive_keeps_the_list_and_comes_back_when_it_is_mounted_again() {
    if std::env::var_os(IN_A_NAMESPACE).is_none() {
        let status = std::process::Command::new("unshare")
            .args(["--user", "--map-root-user", "--mount"])
            .arg(std::env::current_exe().expect("the test binary"))
            .args(["an_unmounted_drive_keeps_the_list", "--nocapture"])
            .env(IN_A_NAMESPACE, "1")
            .status();
        match status {
            Ok(finished) if finished.success() => return,
            // A system that forbids the namespace cannot show this; CI containers often do.
            answer => {
                let allowed = std::process::Command::new("unshare")
                    .args(["--user", "--map-root-user", "--mount", "true"])
                    .status()
                    .is_ok_and(|probe| return probe.success());
                assert!(!allowed, "the test failed inside the namespace: {answer:?}");
                eprintln!("skipped: no mount namespace can be made here");
                return;
            }
        }
    }
    let tree = TempTree::new("gone-unmounted");
    // The mount point lies on the drive the scratch folder is on; the tracks lie on the one mounted over it.
    run("mount", &["-t", "tmpfs", "none"], &tree.root);
    fill(&tree.root);
    let mount_point: PathBuf = tree.root.clone();
    let mut rig = Rig::open(tree, mount_point);
    rig.turn_until("the watch knows the drive", |seen| {
        return seen
            .controller
            .folder_presence
            .as_ref()
            .is_some_and(|watch| return watch.device().is_some());
    });
    let root: PathBuf = rig.root.clone();
    run("umount", &["-l"], &root);
    rig.controller.handle_command(Command::Rescan);
    assert_eq!(rig.told(gone), 1);
    assert!(rig.controller.audio.is_playing());
    assert!(
        rig.controller.refresh.is_idle(),
        "no sweep reads the files that are away"
    );
    rig.assert_nothing_lost();
    assert_eq!(
        std::fs::read_dir(&root).expect("the mount point").count(),
        0,
        "nothing was written there"
    );
    run("mount", &["-t", "tmpfs", "none"], &root);
    fill(&root);
    rig.next_look_is_due();
    rig.turn_until("back", |seen| return seen.told(back) == 1);
    rig.turn_until("compared", |seen| {
        return seen.controller.folder_questions.is_idle();
    });
    rig.assert_nothing_lost();
    run("umount", &["-l"], &root);
}

/// The folder can go between being found and the first look at it,
/// which is asked whenever the folder is watched anew.
#[test]
fn a_folder_that_went_before_the_first_look_at_it_is_told_as_gone() {
    let mut rig = Rig::new("gone-before-the-first-look");
    rig.rename_away();
    rig.controller.rewatch_source_root();
    rig.turn_until("gone", |seen| return seen.told(gone) == 1);
    assert!(rig.controller.music_folder_start.folder_gone);
    assert_eq!(rig.told(back), 0);
}

/// The first look can answer while the library of the folder is still being opened;
/// the plain opening that follows must not call the folder back.
#[test]
fn a_folder_gone_before_its_library_is_opened_stays_gone() {
    crate::session::disposable_session_path();
    let own = TempTree::new("gone-before-the-library-own");
    std::fs::create_dir_all(own.root.join("home")).expect("the home folder");
    std::fs::create_dir_all(own.root.join("app")).expect("the app folder");
    let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&updates);
    let mut controller = Controller::new(
        Box::new(move |update| sink.lock().expect("not poisoned").push(update)),
        None,
        CacheHandle::open_degraded(),
    );
    controller.music_folder_test_paths = Some((own.root.join("app"), own.root.join("home")));
    controller.start_restore(
        own.root.join("gone"),
        None,
        0.0,
        crate::command::PlaybackMode::InOrder,
    );
    // The look answers long before the library worker's answer is heard, as when a drive is slow.
    for _turn in 0..40 {
        controller.poll_folder_presence();
        std::thread::sleep(Duration::from_millis(5));
    }
    // Then the turns of the engine, in its order.
    let deadline = Instant::now() + crate::refresh_test_support::HANG_LIMIT;
    while !controller.music_folder_start.folder_gone
        || controller.music_folder_start.pending_open.is_some()
        || !controller.folder_questions.is_idle()
    {
        assert!(
            Instant::now() < deadline,
            "the opening did not end with the folder gone"
        );
        controller.poll_music_folder_events();
        controller.poll_folder_presence();
        std::thread::sleep(Duration::from_millis(5));
    }
    for _turn in 0..40 {
        controller.poll_music_folder_events();
        controller.poll_folder_presence();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        controller.music_folder_start.folder_gone,
        "the folder is still gone"
    );
    let seen = updates.lock().expect("not poisoned");
    assert_eq!(
        seen.iter().filter(|update| return back(update)).count(),
        0,
        "it was never called back"
    );
}
