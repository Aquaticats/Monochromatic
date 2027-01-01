//! The controls of the free-room rule deleting a batch at a time:
//! several removals are under way at once,
//! the batches follow the age order and stop once room is restored,
//! and every guard holds for each folder of a batch.

use std::{
    fs,
    fs::File,
    io::Write,
    os::unix::fs::{
        MetadataExt,
        symlink,
    },
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
    },
    sync::{
        Arc,
        Mutex,
        atomic::{
            AtomicBool,
            AtomicUsize,
            Ordering,
        },
    },
    thread::JoinHandle,
};

use rustix::fs::{
    FlockOperation,
    Mode,
    OFlags,
    flock,
    major,
    minor,
};

use super::deletion_workers::worker_count;
use super::lean_build_folders_removal_tests::{
    Gate,
    blocked_deleter,
};
use crate::lean_build_folders::{
    FolderClaimDeleter,
    FolderCollection,
    FolderCollectionRequest,
    FolderKeepCause,
    FolderVerdict,
    collect_build_folders,
    start_build_folders,
};
use crate::lean_build_trees::{
    Tree,
    list_trees,
};
use crate::lean_guard::GuardEnvironment;
use crate::lean_identity::{
    Deadline,
    now_seconds,
};
use crate::lean_policy::{
    DAY_SECONDS,
    FREE_SPACE_BOUND_BYTES,
};
use crate::lean_removal::{
    TRASH_DIRECTORY_NAME,
    allocated_bytes_of,
    delete_claimed,
};
use crate::lean_test_support::{
    BUILD_LOCK,
    DAY,
    HOUR,
    a_deadline_that_does_not_pass,
    age_everything,
    make_tree,
    real_environment,
};
use crate::test_scratch::scratch;

/// A clock two days ahead of the real one,
/// so a fresh fixture's status-change time does not decide its age.
fn test_now() -> i64 {
    return now_seconds() + 2 * DAY;
}

/// A free-room reading that never has room.
fn no_room() -> Box<dyn FnMut() -> Option<u64> + Send> {
    return Box::new(|| return Some(0));
}

/// The batch a machine with this many young folders left takes.
/// Every control asks the rule's own count,
/// so no control names a number of workers.
fn batch_size() -> usize {
    return worker_count(usize::MAX);
}

/// `count` young folders,
/// the first the longest unused.
/// Their names run against their ages,
/// so an order taken from the names is told apart from the order by age.
fn young_folders(
    base: &Path,
    count: usize,
) -> Vec<PathBuf> {
    let now: i64 = test_now();
    let mut folders: Vec<PathBuf> = Vec::new();
    for index in 0..count {
        let key: String = format!("{:014x}", count - index);
        let tree: PathBuf = make_tree(base, &format!("ab/{key}"), None);
        age_everything(&tree, now - HOUR - (count - index) as i64);
        folders.push(tree);
    }
    return folders;
}

/// Runs the rule over a fixture base.
fn collect(
    base: &Path,
    environment: &GuardEnvironment,
    free_room: Box<dyn FnMut() -> Option<u64> + Send>,
    deadline: &Deadline,
    deleter: Option<FolderClaimDeleter>,
) -> FolderCollection {
    let trees: Vec<Tree> =
        list_trees(base, &a_deadline_that_does_not_pass()).expect("a fixture base is listed whole");
    return collect_build_folders(
        FolderCollectionRequest {
            owners: &Default::default(),
            base,
            trees: &trees,
            age_bar_seconds: DAY_SECONDS,
            environment,
            now: test_now(),
            drive_total_bytes: 4 * FREE_SPACE_BOUND_BYTES,
            free_room,
            dry_run: false,
            deadline,
            deleter,
        },
        &mut Vec::new(),
    );
}

/// The verdict one fixture folder got.
fn verdict_of(
    collection: &FolderCollection,
    folder: &Path,
) -> FolderVerdict {
    for outcome in &collection.outcomes {
        if outcome.folder == folder {
            return outcome.verdict.clone();
        }
    }
    panic!("no outcome for {}", folder.display());
}

/// Whether the folder stayed for this cause.
fn kept_for(
    collection: &FolderCollection,
    folder: &Path,
    cause: FolderKeepCause,
) -> bool {
    return folder.exists()
        && matches!(verdict_of(collection, folder), FolderVerdict::Keep(reason) if reason.cause == cause);
}

#[test]
fn several_removals_are_under_way_at_once_while_room_is_short() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let size: usize = batch_size();
    assert!(
        size > 1,
        "this machine runs one deletion worker, so there is nothing to show"
    );
    let folders: Vec<PathBuf> = young_folders(&base, size + 2);
    let trees: Vec<Tree> = list_trees(&base, &a_deadline_that_does_not_pass())
        .expect("a fixture base is listed whole");
    let gate: Arc<Gate> = Arc::new(Gate::new());
    let started = start_build_folders(FolderCollectionRequest {
        owners: &Default::default(),
        base: &base,
        trees: &trees,
        age_bar_seconds: DAY_SECONDS,
        environment: &real_environment(),
        now: test_now(),
        drive_total_bytes: 4 * FREE_SPACE_BOUND_BYTES,
        free_room: no_room(),
        dry_run: false,
        deadline: &a_deadline_that_does_not_pass(),
        deleter: Some(blocked_deleter(Arc::clone(&gate))),
    });
    // Every deletion waits at the gate, so this returns only when a whole batch is under way together.
    gate.wait_until_entered(size);
    let still_in_place: Vec<&PathBuf> = folders
        .iter()
        .filter(|folder| return folder.exists())
        .collect();
    assert_eq!(
        still_in_place,
        folders.iter().skip(size).collect::<Vec<&PathBuf>>(),
        "one batch is claimed, the oldest, and nothing younger"
    );
    gate.release();
    let collection: FolderCollection = started.job.expect("the background job").finish().collection;
    assert_eq!(collection.removed_for_room, size + 2, "{collection:?}");
}

/// A deleter that records the name and the claim number of every folder it deletes.
/// A claim's name in the trash is `version-process-time-number-...-folder`.
fn recording_deleter(claims: Arc<Mutex<Vec<(u64, String)>>>) -> FolderClaimDeleter {
    return Arc::new(move |path: &Path, identity| {
        let name: String = path
            .file_name()
            .expect("a claim has a name")
            .to_string_lossy()
            .to_string();
        let parts: Vec<&str> = name.split('-').collect();
        let number: u64 = parts[3].parse().expect("the claim's number");
        claims
            .lock()
            .expect("claims")
            .push((number, String::from(parts[parts.len() - 1])));
        return delete_claimed(path, identity, allocated_bytes_of);
    });
}

#[test]
fn folders_are_claimed_in_the_order_of_their_age_across_batches() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let folders: Vec<PathBuf> = young_folders(&base, 2 * batch_size() + 1);
    let claims: Arc<Mutex<Vec<(u64, String)>>> = Arc::new(Mutex::new(Vec::new()));
    let collection: FolderCollection = collect(
        &base,
        &real_environment(),
        no_room(),
        &a_deadline_that_does_not_pass(),
        Some(recording_deleter(Arc::clone(&claims))),
    );
    let mut made: Vec<(u64, String)> = claims.lock().expect("claims").clone();
    made.sort_unstable();
    let claimed: Vec<String> = made.into_iter().map(|claim| return claim.1).collect();
    let oldest_first: Vec<String> = folders
        .iter()
        .map(|folder| {
            return folder
                .file_name()
                .expect("a name")
                .to_string_lossy()
                .to_string();
        })
        .collect();
    assert_eq!(claimed, oldest_first, "{collection:?}");
}

#[test]
fn removal_stops_after_the_batch_that_restored_the_room() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let size: usize = batch_size();
    let folders: Vec<PathBuf> = young_folders(&base, 2 * size + 1);
    let removed: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let counted: Arc<AtomicUsize> = Arc::clone(&removed);
    let deleter: FolderClaimDeleter = Arc::new(move |path: &Path, identity| {
        counted.fetch_add(1, Ordering::SeqCst);
        return delete_claimed(path, identity, allocated_bytes_of);
    });
    let seen: Arc<AtomicUsize> = Arc::clone(&removed);
    // The first removal restores the room: everything beyond it is the overshoot, at most one batch less one.
    let free_room = move || {
        if seen.load(Ordering::SeqCst) == 0 {
            return Some(0);
        }
        return Some(FREE_SPACE_BOUND_BYTES);
    };
    let collection: FolderCollection = collect(
        &base,
        &real_environment(),
        Box::new(free_room),
        &a_deadline_that_does_not_pass(),
        Some(deleter),
    );
    assert_eq!(collection.removed_for_room, size, "{collection:?}");
    for (index, folder) in folders.iter().enumerate() {
        assert_eq!(
            folder.exists(),
            index >= size,
            "folder {index}: {collection:?}"
        );
    }
    assert!(
        kept_for(&collection, &folders[size], FolderKeepCause::WithinADay),
        "{collection:?}"
    );
}

#[test]
fn nothing_is_removed_for_room_that_cannot_be_read() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let folders: Vec<PathBuf> = young_folders(&base, 2);
    let collection: FolderCollection = collect(
        &base,
        &real_environment(),
        Box::new(|| return None),
        &a_deadline_that_does_not_pass(),
        None,
    );
    for folder in &folders {
        assert!(folder.exists(), "{collection:?}");
    }
    assert_eq!(collection.removed_for_room, 0, "{collection:?}");
}

/// A child that is stopped when the guard drops.
struct Sleeper {
    /// The child.
    child: Child,
}

impl Drop for Sleeper {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn each_folder_of_a_batch_is_judged_by_its_own_locks_and_programs() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // Four guarded folders come first, then more unguarded ones than one batch holds.
    let folders: Vec<PathBuf> = young_folders(&base, batch_size() + 5);
    let held: File = File::open(folders[0].join("debug").join(BUILD_LOCK)).expect("lock file");
    flock(&held, FlockOperation::NonBlockingLockExclusive).expect("take like a build");
    let waited: fs::Metadata =
        fs::metadata(folders[1].join("debug").join(BUILD_LOCK)).expect("lock file");
    let lock_table: PathBuf = root.path().join("locks");
    fs::write(
        &lock_table,
        format!(
            "1: -> FLOCK  ADVISORY  WRITE 4242 {:02x}:{:02x}:{} 0 EOF\n",
            major(waited.dev()),
            minor(waited.dev()),
            waited.ino()
        ),
    )
    .expect("a lock table with a waiter");
    let unlockable: PathBuf = folders[2].join("debug").join(BUILD_LOCK);
    fs::remove_file(&unlockable).expect("remove the lock file");
    fs::create_dir(&unlockable).expect("a folder at the lock's name");
    // Making and removing entries moved the folder's times, so its age is stated again.
    age_everything(&folders[2], test_now() - HOUR - (folders.len() - 2) as i64);
    let child: Child = Command::new("sleep")
        .arg("120")
        .current_dir(folders[3].join("debug").join("build"))
        .spawn()
        .expect("start sleep");
    let _holder: Sleeper = Sleeper {
        child,
    };
    let environment: GuardEnvironment = GuardEnvironment {
        lock_table,
        ..real_environment()
    };
    let collection: FolderCollection = collect(
        &base,
        &environment,
        no_room(),
        &a_deadline_that_does_not_pass(),
        None,
    );
    let expected: [FolderKeepCause; 4] = [
        FolderKeepCause::BuildLockHeld,
        FolderKeepCause::BuildLockHeld,
        FolderKeepCause::Other,
        FolderKeepCause::RunningProgram,
    ];
    for (folder, cause) in folders.iter().zip(expected) {
        assert!(
            kept_for(&collection, folder, cause),
            "{cause:?}: {collection:?}"
        );
    }
    for folder in folders.iter().skip(expected.len()) {
        assert!(!folder.exists(), "{collection:?}");
    }
}

/// A process table of one process whose command line is a named pipe,
/// so a control decides what each reading of the table sees.
struct ScriptedProcesses {
    /// The table's folder.
    proc_root: PathBuf,
    /// Set when the control is over.
    over: Arc<AtomicBool>,
    /// The thread that answers the readings.
    writer: Option<JoinHandle<()>>,
}

impl ScriptedProcesses {
    /// Makes the table.
    /// Reading number `n` (from 1) is answered by `answer(n)`,
    /// as the command line of the one process.
    fn start(
        root: &Path,
        mut answer: impl FnMut(usize) -> Vec<u8> + Send + 'static,
    ) -> ScriptedProcesses {
        let proc_root: PathBuf = root.join("proc");
        let process: PathBuf = proc_root.join("4242");
        fs::create_dir_all(&process).expect("a process entry");
        symlink("/", process.join("cwd")).expect("its working directory");
        let pipe: PathBuf = process.join("cmdline");
        let next: PathBuf = root.join("next-pipe");
        make_pipe(&pipe);
        let over: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let stop: Arc<AtomicBool> = Arc::clone(&over);
        let writer: JoinHandle<()> = std::thread::spawn(move || {
            let mut reading: usize = 0;
            loop {
                // Opening a pipe for writing waits for a reader.
                let mut end: File = File::options()
                    .write(true)
                    .open(&pipe)
                    .expect("open the pipe");
                if stop.load(Ordering::SeqCst) {
                    return;
                }
                // A new pipe takes the name before this reader is answered,
                // so the next reading cannot join this one.
                make_pipe(&next);
                fs::rename(&next, &pipe).expect("name the next pipe");
                reading += 1;
                end.write_all(&answer(reading)).expect("answer the reading");
            }
        });
        return ScriptedProcesses {
            proc_root,
            over,
            writer: Some(writer),
        };
    }

    /// The guard environment that reads this table and an empty lock table.
    fn environment(
        &self,
        root: &Path,
    ) -> GuardEnvironment {
        let lock_table: PathBuf = root.join("locks");
        fs::write(&lock_table, b"").expect("empty lock table");
        return GuardEnvironment {
            lock_table,
            proc_root: self.proc_root.clone(),
            own_pid: -1,
        };
    }
}

impl Drop for ScriptedProcesses {
    fn drop(&mut self) {
        self.over.store(true, Ordering::SeqCst);
        // A reader that does not wait lets the writer out of its open; it stays open until the writer ended.
        let reader = rustix::fs::open(
            self.proc_root.join("4242").join("cmdline"),
            OFlags::RDONLY | OFlags::NONBLOCK,
            Mode::empty(),
        );
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
        drop(reader);
    }
}

/// Makes a named pipe.
fn make_pipe(path: &Path) {
    let made = Command::new("mkfifo")
        .arg(path)
        .status()
        .expect("run mkfifo");
    assert!(made.success(), "mkfifo {}", path.display());
}

/// The reading that is made for the second young folder:
/// the first reading is the one for the whole pass,
/// the second is for the first young folder.
const READING_FOR_THE_SECOND_FOLDER: usize = 3;

#[test]
fn a_program_that_starts_between_two_claims_of_a_batch_keeps_its_folder() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let folders: Vec<PathBuf> = young_folders(&base, 2);
    let named: PathBuf = folders[1].join("debug").join(BUILD_LOCK);
    let processes: ScriptedProcesses = ScriptedProcesses::start(root.path(), move |reading| {
        if reading < READING_FOR_THE_SECOND_FOLDER {
            return b"idle\0".to_vec();
        }
        return format!("uses\0{}\0", named.display()).into_bytes();
    });
    let collection: FolderCollection = collect(
        &base,
        &processes.environment(root.path()),
        no_room(),
        &a_deadline_that_does_not_pass(),
        None,
    );
    assert!(!folders[0].exists(), "{collection:?}");
    assert!(
        kept_for(&collection, &folders[1], FolderKeepCause::RunningProgram),
        "{collection:?}"
    );
}

#[test]
fn what_the_deadline_stopped_from_being_deleted_stays_claimed_for_the_next_run() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let folders: Vec<PathBuf> = young_folders(&base, 2);
    static TIME_IS_UP: AtomicBool = AtomicBool::new(false);
    let deadline: Deadline = Deadline::passing_when(&TIME_IS_UP);
    // The deadline passes while the process table is read for the second folder,
    // after the first was claimed and before its deletion started.
    let processes: ScriptedProcesses = ScriptedProcesses::start(root.path(), move |reading| {
        if reading == READING_FOR_THE_SECOND_FOLDER {
            TIME_IS_UP.store(true, Ordering::SeqCst);
        }
        return b"idle\0".to_vec();
    });
    let collection: FolderCollection = collect(
        &base,
        &processes.environment(root.path()),
        no_room(),
        &deadline,
        None,
    );
    assert!(collection.cut, "{collection:?}");
    assert_eq!(collection.removed_for_room, 0, "{collection:?}");
    assert!(
        matches!(
            verdict_of(&collection, &folders[0]),
            FolderVerdict::LeftInTrash { .. }
        ),
        "{collection:?}"
    );
    assert!(folders[1].exists(), "{collection:?}");
    assert!(
        matches!(verdict_of(&collection, &folders[1]), FolderVerdict::Skip(why) if why.contains("deadline")),
        "{collection:?}"
    );
    let claims: usize = fs::read_dir(base.join(TRASH_DIRECTORY_NAME))
        .expect("the trash")
        .count();
    assert_eq!(claims, 1);
}
