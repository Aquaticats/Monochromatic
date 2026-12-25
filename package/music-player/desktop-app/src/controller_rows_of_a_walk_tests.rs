//! The songs of a folder stand on the window's list as soon as the first folder with music has been read,
//! while the walk is still reading the rest.

/// The controller and its types.
use super::*;
/// What the window asks the engine for.
use crate::command::Command;
/// A drive that answers late.
use crate::folder_question::hung_drive::SlowDrive;
/// The private cache.
use crate::peakcache::CacheHandle;
/// A throwaway folder.
use crate::refresh_test_support::TempTree;
/// File paths.
use std::path::PathBuf;
/// Lets the sink be shared with the test.
use std::sync::{
    Arc,
    Mutex,
};
/// Bounds every wait.
use std::time::{
    Duration,
    Instant,
};
/// A machine without a keyring.
use truepeak_core::KeystoreAnswer;

/// Longest a test waits.
/// Shorter than the longest a held folder stays held,
/// so a list that waits for that folder is reported here.
const PROMPT: Duration = Duration::from_secs(5);

/// The files of the first folder with music.
const FIRST_FOLDER: [&str; 4] = ["a1.flac", "a2.flac", "a3.flac", "a4.flac"];

/// The folders after it,
/// one file each;
/// the second of them is the one held back.
const LATER_FOLDERS: [&str; 3] = ["set 000", "set 001", "set 002"];

/// Where the held folder stands in `LATER_FOLDERS`.
const HELD: usize = 1;

/// A controller with its updates and a folder to open.
struct Rig {
    tree: TempTree,
    controller: Controller,
    updates: Arc<Mutex<Vec<Update>>>,
}

impl Rig {
    /// A second folder beside the library,
    /// holding two songs.
    fn other_folder(&self) -> PathBuf {
        let other: PathBuf = self.tree.path("other");
        std::fs::create_dir_all(&other).expect("the folder is made");
        for name in ["o1.flac", "o2.flac"] {
            std::fs::copy("fixture/tone.flac", other.join(name)).expect("copied");
        }
        return other;
    }

    /// Open a folder and wait until its whole list is there.
    fn open_whole(
        &mut self,
        root: PathBuf,
        songs: usize,
    ) {
        self.controller.handle_command(Command::OpenRoot {
            root,
            select: None,
            play: false,
        });
        self.poll_until("the folder was not opened", |rig| {
            return rig.controller.folder_questions.is_idle()
                && rig.controller.queue.len() == songs;
        });
    }

    /// The newest rows of a walk the window was given,
    /// and where the current song stands among them.
    fn current_row_among_the_walked(&self) -> Option<Option<usize>> {
        let updates = self.updates.lock().expect("the sink is not poisoned");
        for update in updates.iter().rev() {
            if let Update::WalkedList {
                current,
                walking: true,
                ..
            } = update
            {
                return Some(*current);
            }
        }
        return None;
    }

    fn new(tag: &str) -> Rig {
        let tree = TempTree::new(tag);
        let first: PathBuf = tree.path("music").join("00 first");
        std::fs::create_dir_all(&first).expect("the folder is made");
        for name in FIRST_FOLDER {
            std::fs::copy("fixture/tone.flac", first.join(name)).expect("copied");
        }
        for folder in LATER_FOLDERS {
            let later: PathBuf = tree.path("music").join(folder);
            std::fs::create_dir_all(&later).expect("the folder is made");
            std::fs::copy("fixture/tone.flac", later.join("b.flac")).expect("copied");
        }
        let cache = CacheHandle::open_at_with_answer(
            tree.path("cache"),
            KeystoreAnswer::Unreachable,
            crate::peakcache_events::noop_keystore_notice_sink(),
        );
        let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&updates);
        let mut controller = Controller::new(
            Box::new(move |update| sink.lock().expect("the sink is not poisoned").push(update)),
            None,
            cache,
        );
        controller.folder_questions.answers_are_polled_in_a_test = true;
        return Rig {
            tree,
            controller,
            updates,
        };
    }

    fn root(&self) -> PathBuf {
        return self.tree.path("music");
    }

    /// The drive takes twice `FIRST_BATCH_AFTER` for each listing,
    /// so every folder arrives after a first batch is due
    /// and the first folder's songs are reported as they arrive.
    fn slow_drive(&self) -> SlowDrive {
        return self.drive_taking(2 * crate::scan_stream::FIRST_BATCH_AFTER);
    }

    /// A drive that takes `each` for each listing and does not answer for the held folder.
    fn drive_taking(
        &self,
        each: Duration,
    ) -> SlowDrive {
        let held: PathBuf = self.root().join(LATER_FOLDERS[HELD]);
        return SlowDrive::new(&self.root(), each, &held);
    }

    fn open(&mut self) {
        crate::folder_listing::reset_listing_counts();
        let root: PathBuf = self.root();
        self.controller.handle_command(Command::OpenRoot {
            root,
            select: None,
            play: false,
        });
    }

    fn restart(&mut self) {
        crate::folder_listing::reset_listing_counts();
        let root: PathBuf = self.root();
        self.controller.begin_restore_now(
            root,
            None,
            0.0,
            1.0,
            crate::command::PlaybackMode::InOrder,
        );
    }

    fn poll(&mut self) {
        self.controller.poll_restore_events();
        self.controller.poll_folder_answers();
        self.controller.poll_private_listing();
    }

    fn poll_until(
        &mut self,
        what: &str,
        done: impl Fn(&Rig) -> bool,
    ) {
        let deadline = Instant::now() + PROMPT;
        while !done(self) {
            assert!(Instant::now() < deadline, "{what}");
            self.poll();
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// How many songs the window's list holds,
    /// from the newest update that gave it a list.
    fn songs_on_the_list(&self) -> usize {
        let updates = self.updates.lock().expect("the sink is not poisoned");
        for update in updates.iter().rev() {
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

    /// The first folder's songs come while a later folder is still being read,
    /// after no more listings than the root,
    /// the first folder with music,
    /// those before the held one and the held one itself.
    fn first_songs_come_while_the_walk_reads_on(&mut self) {
        self.poll_until("no song came while a later folder was being read", |rig| {
            // A restart may list the first song of the folder a moment before the rest of it.
            return rig.songs_on_the_list() >= FIRST_FOLDER.len();
        });
        let asked: usize = crate::folder_listing::listed_folders();
        // Folders are read ahead of the walk,
        // so every folder may have been asked for by now,
        // each once: the root, the first folder and the later ones.
        assert!(
            asked <= 2 + LATER_FOLDERS.len(),
            "{asked} folders were asked for before the first song"
        );
    }

    fn whole_list_arrives(&mut self) {
        let all: usize = FIRST_FOLDER.len() + LATER_FOLDERS.len();
        self.poll_until("the walk did not end", |rig| {
            return rig.controller.queue.len() == all && rig.songs_on_the_list() == all;
        });
    }
}

#[test]
fn an_opened_folder_shows_its_first_songs_while_the_walk_reads_on() {
    let mut rig = Rig::new("first-songs-open");
    let drive = rig.slow_drive();
    rig.open();
    rig.first_songs_come_while_the_walk_reads_on();
    drop(drive);
    rig.whole_list_arrives();
}

#[test]
fn a_restart_without_a_kept_list_shows_its_first_songs_while_the_walk_reads_on() {
    let mut rig = Rig::new("first-songs-restart");
    let drive = rig.slow_drive();
    rig.restart();
    rig.first_songs_come_while_the_walk_reads_on();
    drop(drive);
    rig.whole_list_arrives();
}

/// Every song found before the folder that does not answer gets on the list:
/// those of the first folder and the one of the folder after it.
///
/// With `each` zero the folders answer before a first batch is due.
/// With more the first folder's songs are reported on arrival,
/// and the one song after them is too few to be reported for arriving.
fn what_was_found_gets_listed(
    tag: &str,
    restart: bool,
    each: Duration,
) {
    let mut rig = Rig::new(tag);
    let drive = rig.drive_taking(each);
    if restart {
        rig.restart();
    } else {
        rig.open();
    }
    rig.poll_until(
        "a song found before the held folder is not listed",
        |seen| {
            return seen.songs_on_the_list() == FIRST_FOLDER.len() + HELD;
        },
    );
    drop(drive);
    rig.whole_list_arrives();
}

#[test]
fn an_opened_folder_lists_what_a_fast_drive_found_before_a_silent_folder() {
    what_was_found_gets_listed("found-open-at-once", false, Duration::ZERO);
}

#[test]
fn a_restart_lists_what_a_fast_drive_found_before_a_silent_folder() {
    what_was_found_gets_listed("found-restart-at-once", true, Duration::ZERO);
}

#[test]
fn an_opened_folder_lists_what_was_found_after_its_first_batch() {
    what_was_found_gets_listed(
        "found-open-later",
        false,
        2 * crate::scan_stream::FIRST_BATCH_AFTER,
    );
}

#[test]
fn a_restart_lists_what_was_found_after_its_first_batch() {
    what_was_found_gets_listed(
        "found-restart-later",
        true,
        2 * crate::scan_stream::FIRST_BATCH_AFTER,
    );
}

/// Windows opens a folder under any upper and lower case,
/// so the saved song's folder can be asked for under a name no listing gives.
#[cfg(windows)]
#[test]
fn a_restart_with_a_folder_saved_in_other_letter_case_lists_each_song_once() {
    let mut rig = Rig::new("first-songs-other-case");
    let saved: PathBuf = rig
        .root()
        .join(LATER_FOLDERS[HELD].to_uppercase())
        .join("b.flac");
    let root: PathBuf = rig.root();
    rig.controller.begin_restore_now(
        root,
        Some(saved.clone()),
        0.0,
        1.0,
        crate::command::PlaybackMode::InOrder,
    );
    rig.whole_list_arrives();
    rig.poll_until("the restore did not end", |seen| {
        return seen.controller.folder_questions.is_idle();
    });
    let current: Option<PathBuf> = rig.controller.queue.current_path().cloned();
    assert_eq!(
        current,
        Some(saved),
        "the saved song is still the current one, under the name it was saved with"
    );
}

/// The list goes on growing with what the walk reads after the first folder.
fn the_list_grows(
    tag: &str,
    restart: bool,
) {
    let mut rig = Rig::new(tag);
    let second: PathBuf = rig.root().join(LATER_FOLDERS[0]);
    for name in ["c.flac", "d.flac", "e.flac"] {
        std::fs::copy("fixture/tone.flac", second.join(name)).expect("copied");
    }
    let drive = rig.slow_drive();
    if restart {
        rig.restart();
    } else {
        rig.open();
    }
    rig.poll_until("the list did not grow past the first folder", |seen| {
        return seen.songs_on_the_list() >= FIRST_FOLDER.len() * 2;
    });
    drop(drive);
}

#[test]
fn an_opened_folders_list_grows_while_the_walk_reads_on() {
    the_list_grows("grows-open", false);
}

#[test]
fn a_restarted_folders_list_grows_while_the_walk_reads_on() {
    the_list_grows("grows-restart", true);
}

#[test]
fn another_folder_chosen_during_the_walk_takes_the_rows_off_the_list() {
    let mut rig = Rig::new("first-songs-left");
    let drive = rig.slow_drive();
    rig.open();
    rig.first_songs_come_while_the_walk_reads_on();
    let other: PathBuf = rig.other_folder();
    let silent = SlowDrive::new(&other, Duration::ZERO, &other);
    rig.controller.handle_command(Command::OpenRoot {
        root: other,
        select: None,
        play: false,
    });
    assert_eq!(rig.controller.queue.len(), 0);
    assert_eq!(
        rig.songs_on_the_list(),
        0,
        "no row is left that a press would not reach"
    );
    drop(silent);
    drop(drive);
}

#[test]
fn what_still_plays_from_the_folder_before_has_no_row_among_the_walked() {
    let mut rig = Rig::new("first-songs-while-playing");
    let other: PathBuf = rig.other_folder();
    rig.open_whole(other, 2);
    rig.controller.handle_command(Command::SelectIndex(1));
    rig.controller.handle_command(Command::Play);
    let drive = rig.slow_drive();
    rig.open();
    rig.first_songs_come_while_the_walk_reads_on();
    assert_eq!(rig.current_row_among_the_walked(), Some(None));
    assert_eq!(
        rig.controller.shown_row(),
        None,
        "the next song of the folder before has no row either"
    );
    assert!(rig.controller.playing, "what played goes on");
    drop(drive);
}

#[test]
fn the_open_folder_chosen_again_keeps_its_whole_list_while_it_is_walked() {
    let mut rig = Rig::new("first-songs-again");
    let all: usize = FIRST_FOLDER.len() + LATER_FOLDERS.len();
    let root: PathBuf = rig.root();
    rig.open_whole(root, all);
    let drive = rig.slow_drive();
    rig.open();
    rig.poll_until("the walk reported nothing", |seen| {
        return seen.controller.folder_questions.rows.len() >= FIRST_FOLDER.len();
    });
    // Time for a list of those rows to be named and given to the window, were one asked for.
    for _turn in 0..100 {
        rig.poll();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(rig.songs_on_the_list(), all);
    drop(drive);
}

#[test]
fn a_song_pressed_among_the_first_is_heard_and_goes_on_playing() {
    let mut rig = Rig::new("first-songs-press");
    let drive = rig.slow_drive();
    rig.open();
    rig.first_songs_come_while_the_walk_reads_on();
    let pressed: PathBuf = rig.root().join("00 first").join(FIRST_FOLDER[1]);
    rig.controller.handle_command(Command::SelectIndex(1));
    rig.controller.handle_command(Command::Play);
    assert!(rig.controller.playing, "the pressed song plays");
    assert_eq!(rig.controller.queue.current_path(), Some(&pressed));
    drop(drive);
    rig.whole_list_arrives();
    assert!(rig.controller.playing);
    assert_eq!(rig.controller.queue.current_path(), Some(&pressed));
}
