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
const PROMPT: Duration = monochromatic_waiting_in_tests::A_HANG;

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
        self.controller
            .begin_restore_now(root, None, 0.0, crate::command::PlaybackMode::InOrder);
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

/// What a walk found gets listed,
/// and the rows follow a folder change or a press.
#[cfg(test)]
#[path = "controller_rows_of_a_walk_list_changes_tests.rs"]
mod list_changes_tests;
