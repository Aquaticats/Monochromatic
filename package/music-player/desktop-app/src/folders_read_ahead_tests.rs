// What:     Tests of `folders_read_ahead.rs`: a walk over a drive in memory that takes its time for each question.
//
// In TS you'd write (pseudocode):
// ```ts
// // folders_read_ahead.test.ts
// ```
use super::{AsksFolders, FoldersReadAhead, HowFoldersAreAsked};
use crate::folder_listing::{FolderRead, ScannedFolder};
use crate::scan_stream::{BatchListener, scan_streaming};
use crate::what_is_heard_goes_first::HeardFirst;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long the drive in memory takes for each question.
const A_QUESTION_TAKES: Duration = Duration::from_millis(10);

/// What the drive in memory counts while it is asked.
#[derive(Default)]
struct Counted {
    /// Questions asked.
    asked: usize,
    /// Questions not yet answered.
    in_flight: usize,
    /// The most there were at once.
    most_at_once: usize,
    /// The longest chain of answered questions that each had to wait for the one before.
    longest: usize,
}

/// A tree of folders that exists only in memory.
struct DriveInMemory {
    /// The number of each folder's songs and the paths of its subfolders.
    folders: HashMap<PathBuf, (usize, Vec<PathBuf>)>,
    /// The counts.
    counted: Mutex<Counted>,
}

impl AsksFolders for DriveInMemory {
    /// Answer after a while.
    /// The chain of a question is one more than the longest chain answered before it was asked:
    /// it could have waited for that answer.
    fn ask(&self, folder: &Path, _opened: &Path) -> FolderRead {
        let chain: usize = {
            let mut counted = self.counted.lock().expect("the counts are not poisoned");
            counted.asked += 1;
            counted.in_flight += 1;
            counted.most_at_once = counted.most_at_once.max(counted.in_flight);
            counted.longest + 1
        };
        std::thread::sleep(A_QUESTION_TAKES);
        {
            let mut counted = self.counted.lock().expect("the counts are not poisoned");
            counted.longest = counted.longest.max(chain);
            counted.in_flight -= 1;
        }
        let (songs, subdirs) = self.folders.get(folder).expect("only folders of the tree are asked");
        let mut paths: Vec<PathBuf> = Vec::new();
        for number in 0..*songs {
            paths.push(folder.join(format!("{number:02}.flac")));
        }
        return FolderRead {
            folder: Some(ScannedFolder { paths, entries: Vec::new(), subdirs: subdirs.clone() }),
            unanswered: Vec::new(),
            denied: Vec::new(),
        };
    }
}

/// A tree of `wide.len()` levels where a folder of level `n` has `wide[n]` subfolders;
/// every folder holds one song.
fn drive_of(wide: &[usize]) -> Arc<DriveInMemory> {
    let mut folders: HashMap<PathBuf, (usize, Vec<PathBuf>)> = HashMap::new();
    let mut level: Vec<PathBuf> = vec![PathBuf::from("/in-memory")];
    for depth in 0..=wide.len() {
        let mut below: Vec<PathBuf> = Vec::new();
        for folder in level {
            let count: usize = wide.get(depth).copied().unwrap_or(0);
            let mut subdirs: Vec<PathBuf> = Vec::new();
            for number in 0..count {
                subdirs.push(folder.join(format!("{number:04}")));
            }
            below.extend(subdirs.iter().cloned());
            folders.insert(folder, (1, subdirs));
        }
        level = below;
    }
    return Arc::new(DriveInMemory { folders, counted: Mutex::new(Counted::default()) });
}

/// A drive in memory whose folder `held` is answered only once `release` is called.
struct DriveWithAHeldFolder {
    /// The tree.
    tree: Arc<DriveInMemory>,
    /// The folder held back.
    held: PathBuf,
    /// Set by `release`,
    /// and the bell that says so.
    released: (Mutex<bool>, std::sync::Condvar),
}

impl DriveWithAHeldFolder {
    /// Hold the folder `held` of the tree of `wide`.
    fn new(wide: &[usize], held: &str) -> Arc<DriveWithAHeldFolder> {
        return Arc::new(DriveWithAHeldFolder {
            tree: drive_of(wide),
            held: PathBuf::from(held),
            released: (Mutex::new(false), std::sync::Condvar::new()),
        });
    }

    /// Answer the held folder.
    fn release(&self) {
        *self.released.0.lock().expect("the sign is not poisoned") = true;
        self.released.1.notify_all();
    }

    /// Questions asked so far.
    fn asked(&self) -> usize {
        return self.tree.counted.lock().expect("the counts are not poisoned").asked;
    }
}

impl AsksFolders for DriveWithAHeldFolder {
    fn ask(&self, folder: &Path, opened: &Path) -> FolderRead {
        let read: FolderRead = self.tree.ask(folder, opened);
        if folder == self.held {
            let released = self.released.0.lock().expect("the sign is not poisoned");
            drop(self.released.1.wait_while(released, |done| return !*done).expect("the sign is not poisoned"));
        }
        return read;
    }
}

/// A walk that asks the held drive,
/// on a thread of its own.
struct OnTheHeldDrive {
    drive: Arc<DriveWithAHeldFolder>,
    abandoned: Arc<AtomicBool>,
    heard: Arc<HeardFirst>,
}

impl BatchListener for OnTheHeldDrive {
    fn how_folders_are_asked(&self) -> HowFoldersAreAsked {
        return HowFoldersAreAsked {
            drive: self.drive.clone(),
            abandoned: self.abandoned.clone(),
            heard: self.heard.clone(),
            silent_after: Duration::from_millis(50),
        };
    }

    fn on_batch(&mut self, _batch: &[PathBuf]) {}
}

/// Walk on a thread;
/// the answer arrives on the returned channel.
fn walk_on_a_thread(mut listener: OnTheHeldDrive) -> std::sync::mpsc::Receiver<Vec<PathBuf>> {
    let (found_in, found) = std::sync::mpsc::channel();
    std::thread::spawn(move || return found_in.send(scan_streaming(Path::new("/in-memory"), usize::MAX, &mut listener)));
    return found;
}

/// Wait until `condition` holds,
/// for ten seconds at most.
fn wait_until(what: &str, condition: impl Fn() -> bool) {
    let deadline: std::time::Instant = std::time::Instant::now() + Duration::from_secs(10);
    while !condition() {
        assert!(std::time::Instant::now() < deadline, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_silent_folder_holds_up_no_other_folder() {
    // The first subfolder is the silent one, so the walk itself waits for it.
    let drive = DriveWithAHeldFolder::new(&[4, 3], "/in-memory/0000");
    let listener = OnTheHeldDrive {
        drive: drive.clone(),
        abandoned: Arc::new(AtomicBool::new(false)),
        heard: Arc::new(HeardFirst::default()),
    };
    let answer = walk_on_a_thread(listener);
    // All but the three folders below the silent one.
    let all: usize = drive.tree.folders.len() - 3;
    wait_until("every other folder is asked", || return drive.asked() == all);
    assert!(answer.try_recv().is_err(), "the rows after the silent folder wait for it");
    drive.release();
    let found: Vec<PathBuf> = answer.recv_timeout(Duration::from_secs(10)).expect("the walk ends");
    assert_eq!(found, rows_in_walk_order(&drive.tree));
}

#[test]
fn a_closed_folder_is_asked_nothing_more_and_leaves_no_asker() {
    let drive = DriveWithAHeldFolder::new(&[4, 3], "/in-memory");
    let abandoned = Arc::new(AtomicBool::new(false));
    let listener = OnTheHeldDrive {
        drive: drive.clone(),
        abandoned: abandoned.clone(),
        heard: Arc::new(HeardFirst::default()),
    };
    let answer = walk_on_a_thread(listener);
    wait_until("the silent folder is asked", || return drive.asked() == 1);
    abandoned.store(true, Ordering::Release);
    let found: Vec<PathBuf> = answer.recv_timeout(Duration::from_secs(10)).expect("the walk ends while the drive is silent");
    assert!(found.is_empty());
    drive.release();
    wait_until("no asker is left", || return Arc::strong_count(&drive) == 1);
    assert_eq!(drive.asked(), 1, "the closed folder is asked nothing more");
}

#[test]
fn nothing_is_read_ahead_while_what_is_heard_goes_first() {
    let drive = DriveWithAHeldFolder::new(&[600], "/not-in-the-tree");
    let heard = Arc::new(HeardFirst::default());
    let listener = OnTheHeldDrive {
        drive: drive.clone(),
        abandoned: Arc::new(AtomicBool::new(false)),
        heard: heard.clone(),
    };
    let answer = walk_on_a_thread(listener);
    let most = || return drive.tree.counted.lock().expect("the counts are not poisoned").most_at_once;
    wait_until("several folders are asked at once", || return most() >= 4);
    let _click = heard.raise();
    // The questions already out are answered.
    std::thread::sleep(5 * A_QUESTION_TAKES);
    drive.tree.counted.lock().expect("the counts are not poisoned").most_at_once = 0;
    let found: Vec<PathBuf> = answer.recv_timeout(Duration::from_secs(60)).expect("the walk ends");
    assert_eq!(found, rows_in_walk_order(&drive.tree));
    assert_eq!(most(), 1, "one folder at a time while a click waits");
}

/// A restart asks for the saved song's folder under the name it was saved with.
/// After a change of upper and lower case no listing names it so,
/// and yet the drive opens it.
/// What lies below it must not take the place of other folders.
#[test]
fn a_folder_no_listing_named_leaves_every_other_folder_its_place() {
    let drive: Arc<DriveInMemory> = drive_of(&[3, 2, 2]);
    // Raised so that nothing is read ahead and the parent of the folder asked for next stays unread.
    let heard = Arc::new(HeardFirst::default());
    let _click = heard.raise();
    let how = HowFoldersAreAsked { drive: drive.clone(), heard: heard.clone(), ..Default::default() };
    let (done_in, done) = std::sync::mpsc::channel::<usize>();
    let _walk = std::thread::spawn(move || {
        let root = PathBuf::from("/in-memory");
        let mut folders = FoldersReadAhead::new(how, &root);
        for folder in ["", "0001/0000", "0000", "0001", "0002", "0000/0001", "0001/0000/0001"] {
            let read = folders.get(&root.join(folder)).expect("the folder stays open");
            let _sent = done_in.send(read.folder.expect("a listing").paths.len());
        }
    });
    for answered in 0..7 {
        let songs = done.recv_timeout(Duration::from_secs(20));
        assert_eq!(songs, Ok(1), "answers before this one: {answered}");
    }
}

/// A walk's listener that asks the drive in memory.
struct OnTheDriveInMemory(Arc<DriveInMemory>);

impl BatchListener for OnTheDriveInMemory {
    fn how_folders_are_asked(&self) -> HowFoldersAreAsked {
        return HowFoldersAreAsked { drive: self.0.clone(), ..Default::default() };
    }

    fn on_batch(&mut self, _batch: &[PathBuf]) {}
}

/// The rows the walk must list:
/// each folder's song,
/// then its subfolders in order.
fn rows_in_walk_order(drive: &DriveInMemory) -> Vec<PathBuf> {
    let mut rows: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<PathBuf> = vec![PathBuf::from("/in-memory")];
    while let Some(folder) = stack.pop() {
        let (_, subdirs) = &drive.folders[&folder];
        rows.push(folder.join("00.flac"));
        stack.extend(subdirs.iter().rev().cloned());
    }
    return rows;
}

/// Walk the tree of `wide` and hold the counts against it:
/// every folder asked once,
/// the rows in walk order,
/// and no chain longer than a quarter of the folders.
fn walk_a_tree(wide: &[usize]) {
    let drive: Arc<DriveInMemory> = drive_of(wide);
    let mut listener = OnTheDriveInMemory(Arc::clone(&drive));
    let found: Vec<PathBuf> = scan_streaming(Path::new("/in-memory"), usize::MAX, &mut listener);
    assert_eq!(found, rows_in_walk_order(&drive), "the list keeps its order");
    let counted = drive.counted.lock().expect("the counts are not poisoned");
    let folders: usize = drive.folders.len();
    assert_eq!(counted.asked, folders, "each folder is asked once");
    assert!(
        counted.longest <= folders / 4,
        "{} of {folders} questions had to be asked one after another",
        counted.longest
    );
}

#[test]
fn a_deep_tree_is_read_several_folders_at_once() {
    walk_a_tree(&[3, 3, 3, 3, 3, 3]);
}

#[test]
fn a_flat_tree_is_read_several_folders_at_once() {
    walk_a_tree(&[2000]);
}

#[test]
fn a_tree_of_five_thousand_folders_is_read_several_folders_at_once() {
    walk_a_tree(&[50, 99]);
}
