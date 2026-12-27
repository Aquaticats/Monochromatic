// What:     Tests of `folders_read_ahead.rs`: a walk over a drive in memory that takes its time for each question.
//
// In TS you'd write (pseudocode):
// ```ts
// // folders_read_ahead.test.ts
// ```
use super::{
    AsksFolders,
    Folder,
    FoldersReadAhead,
    HowFoldersAreAsked,
    ReaderCount,
    Waited,
};
use crate::folder_listing::{
    FolderRead,
    ScannedFolder,
};
use crate::scan_stream::{
    BatchListener,
    LATER_BATCH_AFTER,
    scan_streaming,
};
use crate::what_is_heard_goes_first::HeardFirst;
use std::collections::HashMap;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::sync::{
    Arc,
    Mutex,
};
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
    fn ask(
        &self,
        folder: &Path,
        _opened: &Path,
    ) -> FolderRead {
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
        let (songs, subdirs) = self
            .folders
            .get(folder)
            .expect("only folders of the tree are asked");
        let mut paths: Vec<PathBuf> = Vec::new();
        for number in 0..*songs {
            paths.push(folder.join(format!("{number:02}.flac")));
        }
        return FolderRead {
            folder: Some(ScannedFolder {
                paths,
                entries: Vec::new(),
                subdirs: subdirs.clone(),
            }),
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
    return Arc::new(DriveInMemory {
        folders,
        counted: Mutex::new(Counted::default()),
    });
}

/// A drive in memory whose held folders are answered only once `release` is called for them,
/// one call for each folder,
/// in the order they were named.
struct DriveWithAHeldFolder {
    /// The tree.
    tree: Arc<DriveInMemory>,
    /// The folders held back.
    held: Vec<PathBuf>,
    /// How many of them `release` has let go,
    /// and the bell that says so.
    released: (Mutex<usize>, std::sync::Condvar),
}

impl DriveWithAHeldFolder {
    /// Hold the folder `held` of the tree of `wide`.
    fn new(
        wide: &[usize],
        held: &str,
    ) -> Arc<DriveWithAHeldFolder> {
        return DriveWithAHeldFolder::holding(wide, &[held]);
    }

    /// Hold every folder of `held`.
    fn holding(
        wide: &[usize],
        held: &[&str],
    ) -> Arc<DriveWithAHeldFolder> {
        return Arc::new(DriveWithAHeldFolder {
            tree: drive_of(wide),
            held: held.iter().map(PathBuf::from).collect(),
            released: (Mutex::new(0), std::sync::Condvar::new()),
        });
    }

    /// Answer the next held folder.
    fn release(&self) {
        *self.released.0.lock().expect("the sign is not poisoned") += 1;
        self.released.1.notify_all();
    }

    /// Whether a folder of the tree is held back.
    fn holds_a_folder(&self) -> bool {
        for held in &self.held {
            if self.tree.folders.contains_key(held) {
                return true;
            }
        }
        return false;
    }

    /// Questions asked so far.
    fn asked(&self) -> usize {
        return self
            .tree
            .counted
            .lock()
            .expect("the counts are not poisoned")
            .asked;
    }
}

impl AsksFolders for DriveWithAHeldFolder {
    fn ask(
        &self,
        folder: &Path,
        opened: &Path,
    ) -> FolderRead {
        let read: FolderRead = self.tree.ask(folder, opened);
        if let Some(place) = self.held.iter().position(|held| return held == folder) {
            let released = self.released.0.lock().expect("the sign is not poisoned");
            drop(
                self.released
                    .1
                    .wait_while(released, |let_go| return *let_go <= place)
                    .expect("the sign is not poisoned"),
            );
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
    /// Each batch the walk has reported.
    batches: Arc<Mutex<Vec<Vec<PathBuf>>>>,
}

impl BatchListener for OnTheHeldDrive {
    fn how_folders_are_asked(&self) -> HowFoldersAreAsked {
        return HowFoldersAreAsked {
            drive: self.drive.clone(),
            abandoned: self.abandoned.clone(),
            heard: self.heard.clone(),
            // What:     a drive that holds no folder back is not silent within the time of a test.
            // Why:      a busy machine wakes a question of 10 ms after 50 ms and more
            //           (GitHub's Mac, release run 51922051945, 2026-12-26).
            //           Taken for silent, it lets the walk ask one more folder beside it,
            //           and the test counts folders the walk was right to ask.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // silentAfter: drive.holdsAFolder() ? 50 : 60_000,
            // ```
            silent_after: if self.drive.holds_a_folder() {
                Duration::from_millis(50)
            } else {
                crate::time_limits_for_tests::A_HANG
            },
        };
    }

    fn on_batch(
        &mut self,
        batch: &[PathBuf],
    ) {
        self.batches
            .lock()
            .expect("the batches are not poisoned")
            .push(batch.to_vec());
    }

    /// Kept also when it is empty.
    fn on_walk_waits(
        &mut self,
        batch: &[PathBuf],
    ) {
        self.batches
            .lock()
            .expect("the batches are not poisoned")
            .push(batch.to_vec());
    }
}

/// The rows of every batch reported so far,
/// in the order they were reported.
fn rows_reported(batches: &Mutex<Vec<Vec<PathBuf>>>) -> Vec<PathBuf> {
    return batches
        .lock()
        .expect("the batches are not poisoned")
        .concat();
}

/// Walk on a thread;
/// the answer arrives on the returned channel.
fn walk_on_a_thread(mut listener: OnTheHeldDrive) -> std::sync::mpsc::Receiver<Vec<PathBuf>> {
    let (found_in, found) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        return found_in.send(scan_streaming(
            Path::new("/in-memory"),
            usize::MAX,
            &mut listener,
        ));
    });
    return found;
}

/// Wait until `condition` holds,
/// until the wait counts as a hang.
fn wait_until(
    what: &str,
    condition: impl Fn() -> bool,
) {
    let deadline: std::time::Instant =
        std::time::Instant::now() + crate::time_limits_for_tests::A_HANG;
    while !condition() {
        assert!(
            std::time::Instant::now() < deadline,
            "never happened: {what}"
        );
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
        batches: Arc::default(),
    };
    let answer = walk_on_a_thread(listener);
    // All but the three folders below the silent one.
    let all: usize = drive.tree.folders.len() - 3;
    wait_until("every other folder is asked", || {
        return drive.asked() == all;
    });
    assert!(
        answer.try_recv().is_err(),
        "the rows after the silent folder wait for it"
    );
    drive.release();
    let found: Vec<PathBuf> = answer
        .recv_timeout(crate::time_limits_for_tests::A_HANG)
        .expect("the walk ends");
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
        batches: Arc::default(),
    };
    let answer = walk_on_a_thread(listener);
    wait_until("the silent folder is asked", || return drive.asked() == 1);
    abandoned.store(true, Ordering::Release);
    let found: Vec<PathBuf> = answer
        .recv_timeout(crate::time_limits_for_tests::A_HANG)
        .expect("the walk ends while the drive is silent");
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
        batches: Arc::default(),
    };
    let answer = walk_on_a_thread(listener);
    let most = || {
        return drive
            .tree
            .counted
            .lock()
            .expect("the counts are not poisoned")
            .most_at_once;
    };
    wait_until("several folders are asked at once", || return most() >= 4);
    let click = heard.raise();
    let asked_by_then: usize = drive.asked();
    // The questions already out are answered when the third question after the click is out:
    // from the click on, each is asked only when the one before it is answered.
    // No length of time says that: a busy machine stretches how long a question takes.
    wait_until("questions go on after the click", || {
        return drive.asked() >= asked_by_then + 3;
    });
    drive
        .tree
        .counted
        .lock()
        .expect("the counts are not poisoned")
        .most_at_once = 0;
    let counted_from: usize = drive.asked();
    wait_until("questions go on one by one", || {
        return drive.asked() >= counted_from + 5;
    });
    assert_eq!(most(), 1, "one folder at a time while a click waits");
    // The rest of the walk need not be read one folder at a time.
    drop(click);
    let found: Vec<PathBuf> = answer
        .recv_timeout(crate::time_limits_for_tests::A_HANG)
        .expect("the walk ends");
    assert_eq!(found, rows_in_walk_order(&drive.tree));
}

/// More than two folders are not asked while a song file is open on the drive.
#[test]
fn a_trial_of_four_waits_while_a_song_file_is_open() {
    let drive = DriveWithAHeldFolder::new(&[600], "/not-in-the-tree");
    let listener = OnTheHeldDrive {
        drive: drive.clone(),
        abandoned: Arc::new(AtomicBool::new(false)),
        heard: Arc::new(HeardFirst::default()),
        batches: Arc::default(),
    };
    let song = crate::files_on_the_drive::OpenOnTheDrive::new();
    let answer = walk_on_a_thread(listener);
    let most = || {
        return drive
            .tree
            .counted
            .lock()
            .expect("the counts are not poisoned")
            .most_at_once;
    };
    wait_until("many folders are asked", || return drive.asked() >= 100);
    assert!(
        most() <= 2,
        "{} folders at once while a song file is open",
        most()
    );
    drop(song);
    wait_until(
        "four folders are asked at once after the song file closes",
        || return most() >= 4,
    );
    let found: Vec<PathBuf> = answer
        .recv_timeout(crate::time_limits_for_tests::A_HANG)
        .expect("the walk ends");
    assert_eq!(found, rows_in_walk_order(&drive.tree));
}

/// Walk a tree of `wide` whose held folders do not answer,
/// wait until `rows` rows are listed,
/// then answer the next held folder.
/// Returns the walk's answer and the batches,
/// so the caller goes on holding the rest.
fn walk_until_listed(
    drive: &Arc<DriveWithAHeldFolder>
) -> (
    std::sync::mpsc::Receiver<Vec<PathBuf>>,
    Arc<Mutex<Vec<Vec<PathBuf>>>>,
) {
    let batches: Arc<Mutex<Vec<Vec<PathBuf>>>> = Arc::default();
    let listener = OnTheHeldDrive {
        drive: drive.clone(),
        abandoned: Arc::new(AtomicBool::new(false)),
        heard: Arc::new(HeardFirst::default()),
        batches: batches.clone(),
    };
    return (walk_on_a_thread(listener), batches);
}

#[test]
fn songs_found_before_a_folder_that_does_not_answer_are_listed() {
    // The folders before the held one answer at once, well before a first batch is due.
    let drive = DriveWithAHeldFolder::new(&[4], "/in-memory/0002");
    let (answer, batches) = walk_until_listed(&drive);
    let all: Vec<PathBuf> = rows_in_walk_order(&drive.tree);
    // The root and the two folders before the held one.
    wait_until("the songs before the held folder are listed", || {
        return rows_reported(&batches).len() == 3;
    });
    assert_eq!(rows_reported(&batches), all[..3]);
    drive.release();
    let found: Vec<PathBuf> = answer
        .recv_timeout(crate::time_limits_for_tests::A_HANG)
        .expect("the walk ends");
    assert_eq!(found, all);
    assert_eq!(
        rows_reported(&batches),
        all,
        "every row is reported once, in walk order"
    );
}

#[test]
fn songs_found_after_a_batch_are_listed_while_a_later_folder_does_not_answer() {
    let drive = DriveWithAHeldFolder::holding(&[8], &["/in-memory/0004", "/in-memory/0006"]);
    let (answer, batches) = walk_until_listed(&drive);
    let all: Vec<PathBuf> = rows_in_walk_order(&drive.tree);
    // The root and the four folders before the first held one.
    wait_until("the songs before the first held folder are listed", || {
        return rows_reported(&batches).len() == 5;
    });
    drive.release();
    // Two more songs, fewer than are listed, so their arrival alone reports no batch.
    wait_until("the songs before the second held folder are listed", || {
        return rows_reported(&batches).len() == 7;
    });
    assert_eq!(rows_reported(&batches), all[..7]);
    drive.release();
    let found: Vec<PathBuf> = answer
        .recv_timeout(crate::time_limits_for_tests::A_HANG)
        .expect("the walk ends");
    assert_eq!(found, all);
    assert_eq!(rows_reported(&batches), all);
}

#[test]
fn a_walk_says_it_waits_when_songs_went_in_batches_too_small_to_be_listed() {
    let drive = DriveWithAHeldFolder::new(&[4], "/in-memory/0002");
    let batches: Arc<Mutex<Vec<Vec<PathBuf>>>> = Arc::default();
    let mut listener = OnTheHeldDrive {
        drive: drive.clone(),
        abandoned: Arc::new(AtomicBool::new(false)),
        heard: Arc::new(HeardFirst::default()),
        batches: batches.clone(),
    };
    // Every song goes on arrival, so the third one goes in a batch smaller than all before it.
    let each_on_arrival: usize = 1;
    let walk = std::thread::spawn(move || {
        return scan_streaming(Path::new("/in-memory"), each_on_arrival, &mut listener);
    });
    wait_until("the walk says it waits", || {
        return batches
            .lock()
            .expect("the batches are not poisoned")
            .iter()
            .any(Vec::is_empty);
    });
    assert_eq!(
        rows_reported(&batches),
        rows_in_walk_order(&drive.tree)[..3]
    );
    drive.release();
    let found: Vec<PathBuf> = walk.join().expect("the walk ends");
    assert_eq!(rows_reported(&batches), found);
}

#[test]
fn a_walk_that_waits_for_every_folder_reports_few_batches() {
    let folders: usize = 200;
    let drive = DriveWithAHeldFolder::new(&[folders], "/not-in-the-tree");
    // Raised so that nothing is read ahead: the walk waits for each folder in turn.
    let heard = Arc::new(HeardFirst::default());
    let _click = heard.raise();
    let batches: Arc<Mutex<Vec<Vec<PathBuf>>>> = Arc::default();
    let listener = OnTheHeldDrive {
        drive: drive.clone(),
        abandoned: Arc::new(AtomicBool::new(false)),
        heard,
        batches: batches.clone(),
    };
    let started: std::time::Instant = std::time::Instant::now();
    let found: Vec<PathBuf> = walk_on_a_thread(listener)
        .recv_timeout(crate::time_limits_for_tests::A_HANG)
        .expect("the walk ends");
    let took: Duration = started.elapsed();
    assert_eq!(rows_reported(&batches), found);
    assert!(
        took >= LATER_BATCH_AFTER,
        "the walk is long enough to report while it waits, took {took:?}"
    );
    // A first batch, one each time the list doubled, one for each interval of waiting, and the rest at the end.
    let doublings: usize = usize::try_from(found.len().ilog2()).expect("small") + 1;
    let intervals: usize =
        usize::try_from(took.as_millis() / LATER_BATCH_AFTER.as_millis()).expect("small");
    let most: usize = 1 + doublings + intervals + 1;
    let reported: usize = batches.lock().expect("the batches are not poisoned").len();
    assert!(
        reported <= most,
        "{reported} batches for {folders} folders, at most {most} expected"
    );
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
    let how = HowFoldersAreAsked {
        drive: drive.clone(),
        heard: heard.clone(),
        ..Default::default()
    };
    let (done_in, done) = std::sync::mpsc::channel::<usize>();
    let _walk = std::thread::spawn(move || {
        let root = PathBuf::from("/in-memory");
        let mut folders = FoldersReadAhead::new(how, &root);
        for folder in [
            "",
            "0001/0000",
            "0000",
            "0001",
            "0002",
            "0000/0001",
            "0001/0000/0001",
        ] {
            let Waited::Answered(read) = folders.get(&root.join(folder), None) else {
                panic!("the folder stays open");
            };
            let _sent = done_in.send(read.folder.expect("a listing").paths.len());
        }
    });
    for answered in 0..7 {
        let songs = done.recv_timeout(crate::time_limits_for_tests::A_HANG);
        assert_eq!(songs, Ok(1), "answers before this one: {answered}");
    }
}

/// A walk's listener that asks the drive in memory.
struct OnTheDriveInMemory(Arc<DriveInMemory>);

impl BatchListener for OnTheDriveInMemory {
    fn how_folders_are_asked(&self) -> HowFoldersAreAsked {
        return HowFoldersAreAsked {
            drive: self.0.clone(),
            ..Default::default()
        };
    }

    fn on_batch(
        &mut self,
        _batch: &[PathBuf],
    ) {
    }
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
    assert_eq!(
        found,
        rows_in_walk_order(&drive),
        "the list keeps its order"
    );
    let counted = drive.counted.lock().expect("the counts are not poisoned");
    let folders: usize = drive.folders.len();
    assert_eq!(counted.asked, folders, "each folder is asked once");
    assert!(
        counted.longest <= folders / 4,
        "{} of {folders} questions had to be asked one after another",
        counted.longest
    );
}

/// An asker keeps its turn from one question to the next:
/// whoever looks while folders wait finds a question under way.
///
/// A gap there is what `judge_rate` takes for an asker with nothing to do,
/// which throws the window away.
/// Gaps at most answers kept the count small on the release's Windows job,
/// where a flat tree was then read a few folders at a time.
#[test]
fn an_asker_is_never_seen_idle_while_folders_wait() {
    let drive: Arc<DriveInMemory> = drive_of(&[100]);
    let how: HowFoldersAreAsked = OnTheDriveInMemory(Arc::clone(&drive)).how_folders_are_asked();
    let ahead: FoldersReadAhead = FoldersReadAhead::new(how, Path::new("/in-memory"));
    {
        let mut questions = ahead.shared.lock();
        // One asker, so any moment without a question is its own gap.
        questions.count = ReaderCount::new(1);
        // `.cloned()` copies each path, so the drive's list stays whole.
        for (number, folder) in drive.folders[Path::new("/in-memory")]
            .1
            .iter()
            .cloned()
            .enumerate()
        {
            let place: Vec<u32> = vec![u32::try_from(number).expect("a small tree")];
            questions
                .folders
                .insert(folder.clone(), Folder::Waiting(place.clone()));
            questions.waiting.insert((place, folder));
        }
        ahead.shared.start_askers(&mut questions);
    }
    wait_until("the first question is under way", || {
        return !ahead.shared.lock().in_flight.is_empty();
    });
    let mut idle: usize = 0;
    loop {
        let questions = ahead.shared.lock();
        if questions.waiting.is_empty() {
            break;
        }
        if questions.in_flight.is_empty() {
            idle += 1;
        }
        drop(questions);
        // Let the asker have the next turn.
        std::thread::yield_now();
    }
    assert_eq!(
        idle, 0,
        "looks that found no question under way while folders waited"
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

/// What:
///     A quit while folders are being walked starts no next folder question.
/// Why:
///     each folder question is a listing in the drive's kernel work,
///     and no new one may start after the quit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const drive = heldDrive([2], ['/in-memory']);
/// const walk = walkInThread(drive);
/// await rootAsked();
/// SweepGate.shared().close();
/// drive.release();
/// await walkDone();
/// expect(drive.asked()).toBe(1);
/// ```
#[test]
fn a_quit_while_folders_are_walked_starts_no_next_folder() {
    let drive: Arc<DriveWithAHeldFolder> = DriveWithAHeldFolder::holding(&[2], &["/in-memory"]);
    let asked_drive: Arc<DriveWithAHeldFolder> = Arc::clone(&drive);
    let (done_in, done) = std::sync::mpsc::channel::<Vec<PathBuf>>();
    let _walk = std::thread::spawn(move || {
        let mut listener = OnTheHeldDrive {
            drive,
            abandoned: Arc::new(AtomicBool::new(false)),
            heard: Arc::new(HeardFirst::default()),
            batches: Arc::default(),
        };
        let found: Vec<PathBuf> =
            scan_streaming(Path::new("/in-memory"), usize::MAX, &mut listener);
        let _ = done_in.send(found);
    });
    wait_until("the root folder is asked", || {
        return asked_drive.asked() >= 1;
    });
    // What: copy the question count before raising the quit sign.
    // Why: any question after it would be a folder read that started after the quit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const askedAtQuit = drive.asked();
    // ```
    let asked_at_quit: usize = asked_drive.asked();
    // What: `close` raises the shared quit sign.
    // Why: the walk and its askers must stop before another folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // SweepGate.shared().close();
    // ```
    crate::sweep_gate::SweepGate::shared().close();
    asked_drive.release();
    let _found: Vec<PathBuf> = done
        .recv_timeout(crate::time_limits_for_tests::A_HANG)
        .expect("the walk ends after the quit");
    assert_eq!(
        asked_drive.asked(),
        asked_at_quit,
        "another folder was asked for after the quit"
    );
}
