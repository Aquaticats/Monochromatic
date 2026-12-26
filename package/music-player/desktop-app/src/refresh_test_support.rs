//! What:
//!     Helpers shared by the refresh tests:
//! a disposable library folder,
//! a random generator,
//! and an in-memory disk.
//! Why:
//!      The planner,
//! the coalescer and the controller are tested over real folders (the oracle is the folder walk
//!           itself) and over a million in-memory tracks (the scale test),
//! and each needs the same small pieces.

/// Imports the set and map types that the fake disk keeps its entries in.
use std::collections::{
    BTreeSet,
    HashMap,
};
/// Imports the path types that name the fake disk's entries.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the disk interface and the entry kind that the fake disk implements.
use crate::disk_view::{
    Disk,
    Entries,
    EntryKind,
    Walked,
};

/// What:
/// `TempTree` is a unique folder under the build directory's test scratch root that is removed when it drops.
/// Why:
/// tests change files,
/// so they must never touch the user's music or each other's files.
pub(crate) struct TempTree {
    /// The folder every test file lives in.
    pub(crate) root: PathBuf,
}

/// Methods of `TempTree`.
impl TempTree {
    /// What:
    /// `new` makes the folder.
    /// Why:
    /// the process id,
    /// the tag and the clock make the name unique across parallel tests.
    pub(crate) fn new(tag: &str) -> TempTree {
        let nanos: u128 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| return elapsed.as_nanos());
        let root: PathBuf = crate::test_scratch::scratch_root()
            .join(format!("mp-refresh-{}-{nanos}-{tag}", std::process::id()));
        std::fs::create_dir_all(&root).expect("the test folder is created");
        return TempTree {
            root,
        };
    }

    /// What:
    /// `path` is the absolute path of a relative name.
    /// Why:
    /// tests talk in relative names.
    pub(crate) fn path(
        &self,
        relative: &str,
    ) -> PathBuf {
        return self.root.join(relative);
    }

    /// What:
    /// `write` creates or replaces a file with the given text,
    /// making its folders.
    /// Why:
    /// replacing a file keeps its path;
    /// the text decides its size.
    pub(crate) fn write(
        &self,
        relative: &str,
        text: &str,
    ) -> PathBuf {
        let path: PathBuf = self.path(relative);
        std::fs::create_dir_all(path.parent().expect("a file has a folder"))
            .expect("the folder is created");
        std::fs::write(&path, text).expect("the file is written");
        return path;
    }

    /// What:
    /// `try_write` creates a file when its path is free:
    /// false when a file is in the way of a folder or a folder is in the way of the file.
    /// Why:
    /// random trees collide on names,
    /// and a collision is skipped,
    /// not a failure.
    pub(crate) fn try_write(
        &self,
        relative: &str,
        text: &str,
    ) -> bool {
        let path: PathBuf = self.path(relative);
        let Some(parent) = path.parent() else {
            return false;
        };
        return std::fs::create_dir_all(parent).is_ok() && std::fs::write(&path, text).is_ok();
    }

    /// What:
    /// `walk` is the folder walk of the whole library:
    /// the oracle for every queue.
    /// Why:
    /// the queue is,
    /// by definition,
    /// this list.
    pub(crate) fn walk(&self) -> Vec<PathBuf> {
        return crate::playback::expand_paths(vec![self.root.clone()]);
    }
}

/// Removes the folder when the test ends.
impl Drop for TempTree {
    /// What:
    /// `drop` removes the folder with everything in it.
    /// Why:
    /// tests leave no files behind.
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.root).ok();
    }
}

/// What:
/// `folder_names_ignore_case` is true when the build directory's test scratch folder treats `a` and `A` as one name.
/// Why:
/// Windows and default macOS volumes do;
/// the random trees below then must not hold two names that differ only by case.
///      The answer is probed once,
/// in a throwaway folder.
fn folder_names_ignore_case() -> bool {
    /// The probed answer,
    /// kept so that the probe runs once per process.
    static ANSWER: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    return *ANSWER.get_or_init(|| {
        let probe = TempTree::new("case-probe");
        probe.write("probe-a", "x");
        return probe.path("PROBE-A").exists();
    });
}

/// What:
/// `pick_stem` is a random one of `all`,
/// leaving out later names that differ from an earlier one only by case when the disk ignores case.
/// Why:
/// `a` and `A` name two folders on Linux but one on Windows,
/// and a random tree that wrote both would not match the walk's paths.
/// On a case-sensitive disk the list is used as given,
/// so the sequences of random numbers stay as they were.
pub(crate) fn pick_stem(
    all: &[&'static str],
    rng: &mut Rng,
) -> &'static str {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let usable: Vec<&'static str> = all
        .iter()
        .copied()
        .filter(|stem| return !folder_names_ignore_case() || seen.insert(stem.to_lowercase()))
        .collect();
    return usable[rng.below(usable.len())];
}

/// What:
/// `Rng` is a 64-bit xorshift generator.
/// Why:
/// a fixed seed repeats a failing sequence of random edits exactly.
pub(crate) struct Rng(
    /// The current state of the generator,
    /// which its seed sets.
    pub(crate) u64,
);

/// Methods of `Rng`.
impl Rng {
    /// What:
    /// `below` is a number from zero up to `bound`,
    /// exclusive.
    /// Why:
    /// every random choice is a bounded index.
    pub(crate) fn below(
        &mut self,
        bound: usize,
    ) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        return usize::try_from(self.0 % (bound as u64)).unwrap_or(0);
    }
}

/// What:
/// `MemoryDisk` answers the planner's questions from a set of file paths and counts the questions.
/// Why:
/// the million-track test cannot create a million files,
/// and the counts prove the planner asked few questions.
pub(crate) struct MemoryDisk {
    /// Every track on the pretend disk.
    pub(crate) files: BTreeSet<PathBuf>,
    /// How many times each question was asked:
    /// `kind`,
    /// `entries`,
    /// `walk`.
    pub(crate) asked: std::cell::RefCell<HashMap<&'static str, usize>>,
    /// The root,
    /// so folders can be derived from file paths.
    pub(crate) root: PathBuf,
    /// Folders that answer every question with an input or output error.
    pub(crate) silent: BTreeSet<PathBuf>,
    /// Folders whose listing breaks off after its first half.
    pub(crate) broken: BTreeSet<PathBuf>,
    /// After this many questions the whole drive stops answering,
    /// as when the root vanishes between two of them.
    pub(crate) gone_after: Option<usize>,
}

/// The pretend drive's failures.
impl MemoryDisk {
    /// Count one question.
    fn count(
        &self,
        question: &'static str,
    ) {
        *self.asked.borrow_mut().entry(question).or_insert(0) += 1;
    }

    /// Whether the drive has stopped answering by now.
    fn gone(&self) -> bool {
        let asked: usize = self.asked.borrow().values().sum();
        return self.gone_after.is_some_and(|limit| return asked > limit);
    }

    /// Whether the drive gives no answer about this path.
    fn no_answer(
        &self,
        path: &Path,
    ) -> bool {
        return self.gone()
            || self
                .silent
                .iter()
                .any(|folder| return path.starts_with(folder));
    }
}

/// Methods of the pretend disk.
impl Disk for MemoryDisk {
    /// What:
    /// `kind` is `Track` for a listed file,
    /// `Folder` for a prefix of one,
    /// else `Missing`.
    /// Why:
    /// the pretend disk has only files;
    /// folders exist as their parents.
    fn kind(
        &self,
        path: &Path,
    ) -> EntryKind {
        self.count("kind");
        if self.no_answer(path) {
            return EntryKind::Unanswered;
        }
        if self.files.contains(path) {
            return EntryKind::Track;
        }
        let prefix: PathBuf = path.join("");
        let is_folder: bool = self
            .files
            .range(prefix.clone()..)
            .next()
            .is_some_and(|first| return first.starts_with(path) && first != path);
        return if is_folder {
            EntryKind::Folder
        } else {
            EntryKind::Missing
        };
    }

    /// What:
    /// `entries` lists the files and folders directly under a folder.
    /// Why:
    /// a folder event is answered from the folder's own entries.
    fn entries(
        &self,
        folder: &Path,
    ) -> Entries {
        self.count("entries");
        if self.no_answer(folder) {
            return Entries {
                found: Vec::new(),
                unanswered: vec![folder.to_path_buf()],
                held_something: false,
            };
        }
        let mut found: BTreeSet<(PathBuf, bool)> = BTreeSet::new();
        for file in self
            .files
            .range(folder.to_path_buf()..)
            .take_while(|file| return file.starts_with(folder))
        {
            let Ok(below) = file.strip_prefix(folder) else {
                continue;
            };
            let mut parts = below.components();
            let Some(first) = parts.next() else { continue };
            let is_file: bool = parts.next().is_none();
            found.insert((folder.join(first.as_os_str()), is_file));
        }
        let mut listed: Vec<(PathBuf, EntryKind)> = found
            .into_iter()
            .map(|(path, is_file)| {
                return (
                    path,
                    if is_file {
                        EntryKind::Track
                    } else {
                        EntryKind::Folder
                    },
                );
            })
            .collect();
        let held_something: bool = !listed.is_empty();
        let mut unanswered: Vec<PathBuf> = Vec::new();
        if self.broken.contains(folder) {
            listed.truncate(listed.len() / 2);
            unanswered.push(folder.to_path_buf());
        }
        return Entries {
            found: listed,
            unanswered,
            held_something,
        };
    }

    /// What:
    /// `walk` lists every file under a folder in queue order.
    /// Why:
    /// a new folder is read once.
    fn walk(
        &self,
        folder: &Path,
    ) -> Walked {
        self.count("walk");
        if self.no_answer(folder) {
            return Walked {
                tracks: Vec::new(),
                unanswered: vec![folder.to_path_buf()],
            };
        }
        let mut found: Vec<PathBuf> = self
            .files
            .iter()
            .filter(|file| return file.starts_with(folder))
            .cloned()
            .collect();
        found.sort_by(|left, right| return crate::walk_order::walk_cmp(&self.root, left, right));
        let mut unanswered: Vec<PathBuf> = Vec::new();
        for silent in self
            .silent
            .iter()
            .filter(|silent| return silent.starts_with(folder))
        {
            found.retain(|file| return !file.starts_with(silent));
            unanswered.push(silent.clone());
        }
        for broken in self
            .broken
            .iter()
            .filter(|broken| return broken.starts_with(folder))
        {
            let below: Vec<PathBuf> = found
                .iter()
                .filter(|file| return file.starts_with(broken))
                .cloned()
                .collect();
            found.retain(|file| return !below[below.len() / 2..].contains(file));
            unanswered.push(broken.clone());
        }
        return Walked {
            tracks: found,
            unanswered,
        };
    }
}
/// How long a test waits for another thread before it calls it hung.
/// A forced write can take seconds on a slow or busy disk and many are queued behind each other,
/// so the limit is one that only a hang reaches;
/// a test that passes never waits for it.
pub(crate) const HANG_LIMIT: std::time::Duration = std::time::Duration::from_secs(600);
