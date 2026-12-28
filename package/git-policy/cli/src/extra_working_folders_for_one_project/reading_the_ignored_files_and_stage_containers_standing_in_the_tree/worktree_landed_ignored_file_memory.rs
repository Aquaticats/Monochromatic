//! What:
//!  The memory of regular-file comparisons a landed sweep already made,
//!  keyed by the identity of both files,
//!  bounded in how much it keeps,
//!  and forgetting worktrees that are gone.
//! Why:
//!  One worktree a sweep keeps is examined again by every later round,
//!  and comparing a large copied ignored file byte for byte again cost 10,423 MB of reads in 241 s
//!  while the worktree stayed for a reason that was not a file difference (issue 7332).
//!  A comparison is remembered by both files' device,
//!  inode,
//!  size,
//!  change time and modification time,
//!  and made again when any one of them changed.
//!  A file changed within the last moments can keep an equal timestamp after a second write,
//!  so a stamp `stamp_is_settled` says is not settled is never remembered or trusted.
//!  The memory lives in the commit service's process and nowhere on disk,
//!  and worktrees that are gone are forgotten.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const memory = new ComparisonMemory();
//! memory.lookup(worktree, left, right, leftIdentity, rightIdentity);
//! memory.forgetGoneWorktrees();
//! ```

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_file_copying::stamp_is_settled;
#[cfg(test)]
use std::cell::Cell;
use std::collections::{
    HashMap,
    VecDeque,
};
use std::path::{
    Path,
    PathBuf,
};
use std::sync::{
    Mutex,
    OnceLock,
};

/// What:
///  How many worktrees one service remembers at once.
/// Why:
///  Issue 7332 saw at least ten kept worktrees standing together,
///  so 32 leaves room for several repositories' kept worktrees without an unbounded map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_REMEMBERED_WORKTREES = 32;
/// ```
const MAX_REMEMBERED_WORKTREES: usize = 32;

/// What:
///  How many file pairs one worktree remembers at once.
/// Why:
///  A kept worktree can hold many ignored files,
///  and 512 pairs of two 56-byte identities with their paths keeps one worktree's part of the memory a few hundred kilobytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_REMEMBERED_FILES_PER_WORKTREE = 512;
/// ```
const MAX_REMEMBERED_FILES_PER_WORKTREE: usize = 512;

/// What:
///  The identity of one regular file that decides whether a remembered comparison still holds:
///  its device,
///  inode,
///  size,
///  change time and modification time.
///  `u64` holds the device,
///  inode and size the kernel reports;
///  `i64` siblings `u32` and `u64` are the seconds and nanoseconds a stat answers.
/// Why:
///  Any write,
///  rename,
///  mode change or replacement moves at least one of these fields,
///  so a remembered equality or difference is reused only while both files are still the same pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileIdentity = { device: bigint; inode: bigint; size: bigint; changed: [number, number]; modified: [number, number] };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FileIdentity {
    /// The file system's device number.
    device: u64,
    /// The inode number on that device.
    inode: u64,
    /// The file's size in bytes.
    size: u64,
    /// The change time,
    /// seconds and nanoseconds.
    changed: (i64, i64),
    /// The modification time,
    /// seconds and nanoseconds.
    modified: (i64, i64),
}

impl FileIdentity {
    /// What:
    ///  The identity of one file's own metadata,
    ///  or nothing on a platform whose metadata has no change time.
    /// Why:
    ///  A file system that reports no such identity can always be compared afresh.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// FileIdentity.ofMetadata(metadata) // FileIdentity | undefined
    /// ```
    #[cfg(unix)]
    fn of_metadata(metadata: &std::fs::Metadata) -> FileIdentity {
        use std::os::unix::fs::MetadataExt as _;
        return FileIdentity {
            device: metadata.dev(),
            inode: metadata.ino(),
            size: metadata.len(),
            changed: (metadata.ctime(), metadata.ctime_nsec()),
            modified: (metadata.mtime(), metadata.mtime_nsec()),
        };
    }

    /// What:
    ///  Whether `stamp_is_settled` trusts this identity's change time.
    /// Why:
    ///  A stamp from the last moment can equal a second write's stamp,
    ///  so only an old one proves the bytes did not change unseen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// identity.settled // now - changed >= RECENT_CHANGE_NANOS
    /// ```
    fn is_settled(self) -> bool {
        return stamp_is_settled(self.changed);
    }
}

/// What:
///  The identity of the file at `path`,
///  read without following a link,
///  or nothing when it cannot be read or the platform has no change time.
/// Why:
///  Every comparison checks both files before and after reading them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identityOfPath = (path: string) => { try { return FileIdentity.ofMetadata(lstatSync(path)); } catch { return undefined; } };
/// ```
pub(crate) fn identity_of_path(path: &Path) -> Option<FileIdentity> {
    #[cfg(test)]
    if let Some(pinned) = PINNED_IDENTITY.with(Cell::get) {
        return Some(pinned);
    }
    #[cfg(unix)]
    {
        let metadata: std::fs::Metadata = std::fs::symlink_metadata(path).ok()?;
        return Some(FileIdentity::of_metadata(&metadata));
    }
    #[cfg(not(unix))]
    {
        let _unreadable_path = path;
        return None;
    }
}

/// What:
///  One remembered comparison:
///  the identity of each file when it was made,
///  and whether the two held the same bytes then.
/// Why:
///  A later look answers without opening either file only when both identities still agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RememberedComparison = { left: FileIdentity; right: FileIdentity; same: boolean };
/// ```
#[derive(Clone, Copy)]
struct RememberedComparison {
    /// The identity of the first file.
    left: FileIdentity,
    /// The identity of the second file.
    right: FileIdentity,
    /// Whether the two files held the same bytes.
    same: bool,
}

/// What:
///  The comparisons remembered for one worktree root.
/// Why:
///  Keeping them under the worktree makes forgetting a removed worktree one removal from the map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorktreeComparisons = Map<string, RememberedComparison>;
/// ```
struct WorktreeComparisons {
    /// Each comparison by the pair of paths it compared.
    files: HashMap<(PathBuf, PathBuf), RememberedComparison>,
}

/// What:
///  The state behind the memory lock:
///  the comparisons of every remembered worktree,
///  and the worktrees in the order they were last used.
/// Why:
///  The order bounds the memory by forgetting the least recently used worktree whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MemoryState = { worktrees: Map<string, WorktreeComparisons>; order: string[] };
/// ```
struct MemoryState {
    /// Every remembered worktree.
    worktrees: HashMap<PathBuf, WorktreeComparisons>,
    /// The worktree roots from least to most recently used.
    order: VecDeque<PathBuf>,
}

/// What:
///  The process's memory of regular-file comparisons,
///  bounded,
///  and forgetting worktrees that are gone.
/// Why:
///  The commit service runs every landed sweep in one process,
///  so this memory survives between rounds without a file on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ComparisonMemory { #state: Mutex<MemoryState>; remembered(...); remember(...); forgetGoneWorktrees(); }
/// ```
pub(crate) struct ComparisonMemory {
    /// The map and its order behind one lock.
    state: Mutex<MemoryState>,
}

/// The process's one memory for the service's landed sweeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_MEMORY = new ComparisonMemory();
/// ```
static SERVICE_MEMORY: OnceLock<ComparisonMemory> = OnceLock::new();

impl ComparisonMemory {
    /// What:
    ///  An empty memory of its own,
    ///  which a control uses so no other control's comparisons reach it.
    /// Why:
    ///  A crate's tests share one process and one thread runs a control's code alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new ComparisonMemory()
    /// ```
    pub(crate) fn new() -> ComparisonMemory {
        return ComparisonMemory {
            state: Mutex::new(MemoryState {
                worktrees: HashMap::new(),
                order: VecDeque::new(),
            }),
        };
    }

    /// What:
    ///  The one memory this process's commit service remembers comparisons in.
    /// Why:
    ///  Every landed sweep of the service reads it,
    ///  and nothing on disk outlives a restart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ComparisonMemory.service() // the module's singleton
    /// ```
    pub(crate) fn service() -> &'static ComparisonMemory {
        return SERVICE_MEMORY.get_or_init(ComparisonMemory::new);
    }

    /// What:
    ///  The answer remembered for this pair of files,
    ///  when both files still have the remembered identity and it is settled.
    /// Why:
    ///  An equal identity pair that is old enough proves the remembered comparison is still the answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// memory.lookup(root, leftPath, rightPath, leftId, rightId) // boolean | undefined
    /// ```
    pub(crate) fn lookup(
        &self,
        worktree_root: &Path,
        left_path: &Path,
        right_path: &Path,
        left: FileIdentity,
        right: FileIdentity,
    ) -> Option<bool> {
        if !left.is_settled() || !right.is_settled() {
            return None;
        }
        let mut state = self.state.lock().ok()?;
        let files: &WorktreeComparisons = state.worktrees.get(worktree_root)?;
        let key: (PathBuf, PathBuf) = (left_path.to_path_buf(), right_path.to_path_buf());
        let remembered: &RememberedComparison = files.files.get(&key)?;
        if remembered.left != left || remembered.right != right {
            return None;
        }
        let same: bool = remembered.same;
        touch_worktree(&mut state, worktree_root);
        return Some(same);
    }

    /// What:
    ///  Remember one comparison when both identities are settled,
    ///  replacing the pair's earlier answer otherwise.
    /// Why:
    ///  An unsettled identity cannot prove a second write left its stamps equal,
    ///  so only settled identities are stored and a changed pair drops its old answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// memory.remember(root, a, b, leftId, rightId, same);
    /// ```
    pub(crate) fn remember(
        &self,
        worktree_root: &Path,
        left_path: &Path,
        right_path: &Path,
        left: FileIdentity,
        right: FileIdentity,
        same: bool,
    ) {
        if !left.is_settled() || !right.is_settled() {
            self.forget_pair(worktree_root, left_path, right_path);
            return;
        }
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        touch_worktree(&mut state, worktree_root);
        let files: &mut WorktreeComparisons = state
            .worktrees
            .entry(worktree_root.to_path_buf())
            .or_insert_with(WorktreeComparisons::empty);
        let key: (PathBuf, PathBuf) = (left_path.to_path_buf(), right_path.to_path_buf());
        if !files.files.contains_key(&key) && files.files.len() >= MAX_REMEMBERED_FILES_PER_WORKTREE
        {
            return;
        }
        files.files.insert(
            key,
            RememberedComparison {
                left,
                right,
                same,
            },
        );
    }

    /// What:
    ///  Forget the remembered comparison of these two files.
    /// Why:
    ///  A pair whose identity moved or did not settle must not keep a stale answer that could match again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// memory.forgetPair(root, a, b);
    /// ```
    pub(crate) fn forget_pair(
        &self,
        worktree_root: &Path,
        left_path: &Path,
        right_path: &Path,
    ) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        if let Some(files) = state.worktrees.get_mut(worktree_root) {
            let key: (PathBuf, PathBuf) = (left_path.to_path_buf(), right_path.to_path_buf());
            files.files.remove(&key);
        }
    }

    /// What:
    ///  Forget every comparison remembered for one worktree.
    /// Why:
    ///  A removed worktree's entries could never be read again and only hold memory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// memory.forgetWorktree(root);
    /// ```
    pub(crate) fn forget_worktree(
        &self,
        worktree_root: &Path,
    ) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        state.worktrees.remove(worktree_root);
        state
            .order
            .retain(|one| return one.as_path() != worktree_root);
    }

    /// What:
    ///  Forget every remembered worktree whose folder is no longer there.
    /// Why:
    ///  Worktrees come and go between rounds,
    ///  and the memory may hold neither their comparisons nor their slots.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const root of worktrees) if (!existsSync(root)) forgetWorktree(root);
    /// ```
    pub(crate) fn forget_gone_worktrees(&self) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        let gone: Vec<PathBuf> = state
            .worktrees
            .keys()
            .filter(|root| return !matches!(root.as_path().try_exists(), Ok(true)))
            .cloned()
            .collect();
        for root in gone {
            state.worktrees.remove(root.as_path());
            state.order.retain(|one| return one != &root);
        }
    }

    /// What:
    ///  How many worktrees this memory holds,
    ///  for a control of the bound and of forgetting.
    /// Why:
    ///  A bounded memory that never forgot would pass a control that only checked answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// memory.rememberedWorktrees().length
    /// ```
    #[cfg(test)]
    pub(crate) fn remembered_worktrees(&self) -> usize {
        let Ok(state) = self.state.lock() else {
            return 0;
        };
        return state.worktrees.len();
    }
}

impl WorktreeComparisons {
    /// An empty comparison map for one worktree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Map()
    /// ```
    fn empty() -> WorktreeComparisons {
        return WorktreeComparisons {
            files: HashMap::new(),
        };
    }
}

/// What:
///  Mark `worktree_root` as most recently used,
///  creating it when it is new and dropping the least recently used worktree past the bound.
/// Why:
///  Recency keeps the worktrees a service looks at now,
///  and the bound keeps memory from growing with every worktree ever seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function touchWorktree(state, root) { state.order = state.order.filter(x => x !== root).concat(root); while (state.order.length > MAX) state.worktrees.delete(state.order.shift()); }
/// ```
fn touch_worktree(
    state: &mut MemoryState,
    worktree_root: &Path,
) {
    state
        .order
        .retain(|one| return one.as_path() != worktree_root);
    state.order.push_back(worktree_root.to_path_buf());
    state
        .worktrees
        .entry(worktree_root.to_path_buf())
        .or_insert_with(WorktreeComparisons::empty);
    while state.order.len() > MAX_REMEMBERED_WORKTREES {
        if let Some(oldest) = state.order.pop_front() {
            state.worktrees.remove(oldest.as_path());
        }
    }
}

/// What:
///  Fix the identity every file reads on this thread to `identity` until the returned guard drops.
/// Why:
///  A control proves that a file changed while the stamps a remembered comparison holds stayed equal,
///  without depending on the kernel's timestamp granularity for a second write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pin = identityReads(fixedIdentity);
/// ```
#[cfg(test)]
pub(crate) fn identity_reads(identity: FileIdentity) -> IdentityPin {
    PINNED_IDENTITY.with(|slot| {
        slot.set(Some(identity));
    });
    return IdentityPin;
}

/// Ends the pinned identity reading of this thread when dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pin[Symbol.dispose]();
/// ```
#[cfg(test)]
pub(crate) struct IdentityPin;

#[cfg(test)]
impl Drop for IdentityPin {
    fn drop(&mut self) {
        PINNED_IDENTITY.with(|slot| {
            slot.set(None);
        });
    }
}

#[cfg(test)]
thread_local! {
    /// The identity a control made every file read on this thread,
    /// or nothing outside a control.
    static PINNED_IDENTITY: Cell<Option<FileIdentity>> = const { Cell::new(None) };
}

/// Controls of the memory stay out of the release executable.
#[cfg(test)]
#[path = "worktree_landed_ignored_file_memory_tests.rs"]
mod tests;
