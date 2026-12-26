//! What:
//!  One walk of a mounted clone on several threads that puts a write watch on every folder
//!  and reads every entry's change time.
//! Why:
//!  A clone ZFS itself wrote into after it was made counts more written space although nobody changed anything:
//!  mounting it frees the files that were removed while a program still held them open when its snapshot was taken
//!  (`package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md`).
//!  Those files have no name in the clone,
//!  so no entry's change time moves for them,
//!  while every write,
//!  new name,
//!  rename,
//!  removal,
//!  mode change and extended attribute moves the change time of a file or of its folder.
//!  One `stat` per entry is therefore the whole question,
//!  and no second copy is made to answer it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { watch, changed } = await watchEveryFolderReadingChangeTimes(cloneRoot, madeAt);
//! ```

use super::add_proof_writes_after_the_comparison::{
    CHANGES_THIS_WATCH_REPORTS,
    WritesAfterTheComparison,
};
/// Import the walker that opens folders without following a link.
/// What:
///  `DirectoryChain` keeps open handles of the folders on the way to the one asked for.
/// Why:
///  Each thread walks its folders through its own chain,
///  so a folder swapped for a link during the walk is not followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DirectoryChain } from './fs_beneath_directory_chain';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
/// Import the reader of an entry's facts through its folder's handle.
/// What:
///  `SiblingMetadata` reads the facts of names inside one open folder.
/// Why:
///  Every entry's change time is read through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SiblingMetadata } from './fs_beneath_entries';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::SiblingMetadata;
/// Import the opener of the clone's own folder.
/// What:
///  `open_root` opens a folder without following a link.
/// Why:
///  Every chain starts at the clone root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openRoot } from './fs_beneath_open';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
/// Import the lister of one open folder.
/// What:
///  `entry_names` answers the names an open folder holds.
/// Why:
///  The walk visits each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entryNames } from './entries_of_one_open_folder';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names;
/// Import the reading of what the machine can spare.
/// What:
///  `HostResources` is the processors and free memory of this process,
///  and `sliced_workers` answers how many threads a job of so many pieces gets.
/// Why:
///  The walk takes no more threads than the machine can give it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HostResources, slicedWorkers } from 'parallel-work-within-a-budget';
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::{
    HostResources,
    sliced_workers,
};
/// Import the runner of one job per thread.
/// What:
///  `run_all_side_by_side` runs a function once for each input,
///  each on a scoped thread,
///  and gives the answers back in order.
/// Why:
///  The threads borrow the list of folders of one depth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const results = await Promise.allSettled(inputs.map(job));
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::run_all_side_by_side;
/// Import the watch-to-folder table.
/// What:
///  `HashMap` is the standard key-value table.
/// Why:
///  An event names its watch,
///  and the table names the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = new Map<number, string>();
/// ```
use std::collections::HashMap;
/// Import the one reading every test-only switch goes through.
/// What:
///     `test_only_switches` answers a variable's value in a build made for tests.
/// Why:
///     A release never reads the variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as testOnlySwitches from './test_only_switches';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches;
/// Import the NUL-terminated string the kernel reads.
/// What:
///  `CString` is a string ending in a zero byte,
///  where `String` holds its length instead.
/// Why:
///  `inotify_add_watch` takes a C string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string is passed to Node's fs.watch.
/// ```
use std::ffi::CString;
/// Import the operating system's own string.
/// What:
///  `OsString` is a file name as its bytes,
///  where `String` must be valid UTF-8.
/// Why:
///  A file name need not be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer file names.
/// ```
use std::ffi::OsString;
/// Import the raw descriptor of an open file.
/// What:
///  `as_raw_fd` gives the number the kernel knows a handle by.
/// Why:
///  A watched folder is named by `/proc/self/fd/<number>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fileHandle.fd
/// ```
use std::os::fd::AsRawFd as _;
/// Import the taking of ownership of a raw descriptor.
/// What:
///  `from_raw_fd` makes a handle that closes the number when dropped.
/// Why:
///  The new inotify descriptor must be closed on every path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `await using` a file handle.
/// ```
use std::os::fd::FromRawFd as _;
/// Import the owning descriptor type.
/// What:
///  `OwnedFd` closes its descriptor when it goes out of scope.
/// Why:
///  The watch is closed with the value that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: FileHandle
/// ```
use std::os::fd::OwnedFd;
/// Import the bytes of a name.
/// What:
///  `as_bytes` gives a path's bytes.
/// Why:
///  The kernel's events carry bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from(path)
/// ```
use std::os::unix::ffi::OsStrExt as _;
/// Import the change time of a file's facts.
/// What:
///  `MetadataExt` adds `ctime` and `ctime_nsec`,
///  the seconds and nanoseconds at which the file's content or facts last changed.
/// Why:
///  It is what the walk compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: stats.ctimeNs
/// ```
use std::os::unix::fs::MetadataExt as _;
/// Import the number the threads take folders by.
/// What:
///  `AtomicUsize` is a whole number several threads may raise at once,
///  and `Ordering::Relaxed` asks nothing of the memory around it.
/// Why:
///  Each folder goes to one thread without a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a shared index into a queue.
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Import the borrowed and the owned path.
/// What:
///  `Path` is a borrowed view and `PathBuf` owns its bytes.
/// Why:
///  The folders of the next depth are owned,
///  the root is borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The most threads the walk takes.
/// Why:
///  On this project's workstation at a load of 31 to 35 on 30 processors,
///  this walk of a checkout of about two million entries took 16.5 to 60.3 s with eight threads
///  and 13.2 to 35.8 s with sixteen,
///  turns taken in one run,
///  so sixteen showed no gain beyond the spread,
///  measured 2026-12-24.
const WALK_MAX_WORKERS: usize = 8;

/// The variable a control sets to make every look at every entry take at least that many milliseconds.
pub const LOOK_TAKES_VARIABLE: &str = "CLI_GIT_TEST_ONLY_ZFS_ADD_LOOK_AT_EVERY_ENTRY_TAKES_MS";

/// What:
///     `text` answers the variable's value in a build made for tests and nothing in a release;
///     `parse::<u64>` reads a whole number that is not negative and answers `Err` for anything else.
///     `let ... else` leaves the function when there is nothing to read.
/// Why:
///     A look at every entry of a large checkout takes minutes,
///     and a fixture's takes a moment,
///     so a control that times the command plants the minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function takeAsLongAsATestAsks(): Promise<void>
/// ```
fn take_as_long_as_a_test_asks() {
    let Some(text) = test_only_switches::text(LOOK_TAKES_VARIABLE) else {
        return;
    };
    let Ok(milliseconds) = text.parse::<u64>() else {
        return;
    };
    // `Duration::from_millis` makes a span of time,
    // and `sleep` stops this thread for it.
    std::thread::sleep(std::time::Duration::from_millis(milliseconds));
}

/// A change time:
/// whole seconds since 1970 and the nanoseconds beyond them.
pub(crate) type ChangeTime = (i64, i64);

/// What one thread found in the folders it read.
struct FoldersRead {
    /// Each folder's watch number with its path below the root.
    watches: Vec<(i32, Vec<u8>)>,
    /// The folders inside them,
    /// for the next depth.
    folders: Vec<PathBuf>,
    /// One entry changed at or after the asked time,
    /// when there is one.
    changed: Option<Vec<u8>>,
}

/// What one thread reads of one depth.
#[derive(Clone, Copy)]
struct Share<'a> {
    /// The clone root.
    root: &'a Path,
    /// The inotify descriptor's number.
    watch_descriptor: libc::c_int,
    /// The folders of the depth,
    /// below the root.
    folders: &'a [PathBuf],
    /// The number of the next folder no thread has taken.
    /// Each thread takes one folder at a time,
    /// so no thread waits idle beside another that drew the large folders.
    next: &'a AtomicUsize,
    /// The time from which a change counts.
    since: ChangeTime,
}

/// Whether these facts say a change at or after `since`.
fn changed_since(
    facts: &std::fs::Metadata,
    since: ChangeTime,
) -> bool {
    return (facts.ctime(), facts.ctime_nsec()) >= since;
}

/// Watch one folder,
/// read its own facts and then each entry's.
/// The watch comes first,
/// so a change made before it shows in the facts read after it,
/// and a change made after it is queued.
fn read_one_folder(
    share: Share<'_>,
    chain: &mut DirectoryChain,
    relative: &Path,
    found: &mut FoldersRead,
) -> Result<(), String> {
    let here: PathBuf = share.root.join(relative);
    let shown = here.display();
    let components: Vec<OsString> = relative.iter().map(OsString::from).collect();
    let folder: &std::fs::File = match chain.directory(components.as_slice()) {
        Ok(folder) => folder,
        Err(error) => {
            return Err(format!(
                "the clone folder {} cannot be opened for its write watch ({error})",
                shown
            ));
        }
    };
    let folder_name: String = format!("/proc/self/fd/{}", folder.as_raw_fd());
    let c_name: CString = match CString::new(folder_name) {
        Ok(named) => named,
        Err(_interior_nul) => {
            return Err(format!(
                "the clone folder {} cannot be named for its write watch",
                shown
            ));
        }
    };
    // SAFETY: `c_name` is a NUL-terminated string that outlives the call, and the descriptor is the walk's own.
    let watch: libc::c_int = unsafe {
        libc::inotify_add_watch(
            share.watch_descriptor,
            c_name.as_ptr(),
            CHANGES_THIS_WATCH_REPORTS,
        )
    };
    if watch < 0 {
        return Err(format!(
            "the clone folder {} cannot be watched for writes after the comparison ({})",
            shown,
            std::io::Error::last_os_error()
        ));
    }
    found
        .watches
        .push((watch, relative.as_os_str().as_bytes().to_vec()));
    let own: std::fs::Metadata = match folder.metadata() {
        Ok(own) => own,
        Err(error) => {
            return Err(format!(
                "the clone folder {} cannot be read for its change time ({error})",
                shown
            ));
        }
    };
    if found.changed.is_none() && changed_since(&own, share.since) {
        found.changed = Some(relative.as_os_str().as_bytes().to_vec());
    }
    let names: Vec<OsString> = match entry_names(folder) {
        Ok(names) => names,
        Err(error) => {
            return Err(format!(
                "the clone folder {} cannot be listed for its write watch ({error})",
                shown
            ));
        }
    };
    let mut siblings: SiblingMetadata = SiblingMetadata::new(folder);
    for name in names {
        let facts: std::fs::Metadata = match siblings.read(name.as_os_str()) {
            Ok(facts) => facts,
            Err(error) => {
                return Err(format!(
                    "the clone entry {} cannot be read for its write watch ({error})",
                    here.join(&name).display()
                ));
            }
        };
        if found.changed.is_none() && changed_since(&facts, share.since) {
            found.changed = Some(relative.join(&name).as_os_str().as_bytes().to_vec());
        }
        if facts.is_dir() {
            found.folders.push(relative.join(&name));
        }
    }
    return Ok(());
}

/// One thread's job:
/// read the depth's folders nobody else has taken,
/// through a chain of its own.
fn read_a_share(share: Share<'_>) -> Result<FoldersRead, String> {
    let shown = share.root.display();
    let root_file: std::fs::File = match open_root(share.root) {
        Ok(file) => file,
        Err(error) => {
            return Err(format!(
                "the clone folder {shown} cannot be opened for its write watch ({error})"
            ));
        }
    };
    let mut chain: DirectoryChain = match DirectoryChain::new(&root_file) {
        Ok(chain) => chain,
        Err(error) => {
            return Err(format!(
                "the clone folder {shown} cannot be inspected for its write watch ({error})"
            ));
        }
    };
    let mut found = FoldersRead {
        watches: Vec::new(),
        folders: Vec::new(),
        changed: None,
    };
    while let Some(relative) = share
        .folders
        .get(share.next.fetch_add(1, Ordering::Relaxed))
    {
        read_one_folder(share, &mut chain, relative.as_path(), &mut found)?;
    }
    return Ok(found);
}

impl WritesAfterTheComparison {
    /// What:
    ///  Arm a watch on the clone root and on every folder below it.
    /// Why:
    ///  A directory watch reports a write to a file directly inside it,
    ///  and watching every folder means no entry's later change can escape notice.
    ///  Watches are added before the comparison walks the tree,
    ///  so a change before a folder's watch is visible to that walk
    ///  and a change after it is queued by this watch.
    ///
    /// # Errors
    /// The clone root or a folder below it cannot be opened or watched.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function watchEveryFolder(root: string): WritesAfterTheComparison;
    /// ```
    pub(crate) fn watch_every_folder(root: &Path) -> Result<WritesAfterTheComparison, String> {
        let (watch, _no_entry_is_that_new) =
            WritesAfterTheComparison::watch_every_folder_reading_change_times(root, (i64::MAX, 0))?;
        return Ok(watch);
    }

    /// What:
    ///  [`WritesAfterTheComparison::watch_every_folder`],
    ///  answering as well one entry whose change time is at or after `since`,
    ///  as its path below the root,
    ///  empty for the root.
    /// Why:
    ///  The same walk answers both,
    ///  so asking what changed costs no walk of its own.
    ///  The folders of one depth are shared between the threads,
    ///  and the walk goes on after the first changed entry,
    ///  because a comparison that follows needs every folder watched.
    ///
    /// # Errors
    /// A folder or entry cannot be opened,
    /// listed,
    /// read or watched.
    pub(crate) fn watch_every_folder_reading_change_times(
        root: &Path,
        since: ChangeTime,
    ) -> Result<(WritesAfterTheComparison, Option<Vec<u8>>), String> {
        // A test makes this look take as long as a large checkout's does,
        // so it can tell whether a command waited for it.
        take_as_long_as_a_test_asks();
        // SAFETY: `inotify_init1` takes flags only and returns a descriptor this process owns.
        let raw_descriptor: libc::c_int =
            unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
        if raw_descriptor < 0 {
            return Err(format!(
                "the write watch on the clone folder {} cannot be made ({})",
                root.display(),
                std::io::Error::last_os_error()
            ));
        }
        // SAFETY: the successful `inotify_init1` returned a descriptor nothing else owns yet.
        let descriptor: OwnedFd = unsafe { OwnedFd::from_raw_fd(raw_descriptor) };
        let host: HostResources = HostResources::read();
        let mut folders_by_watch: HashMap<i32, Vec<u8>> = HashMap::new();
        let mut changed: Option<Vec<u8>> = None;
        let mut depth: Vec<PathBuf> = vec![PathBuf::new()];
        while !depth.is_empty() {
            // `?` returns at once when a removal asked this thread's try to let go.
            crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::give_way_if_asked()?;
            let workers: usize = sliced_workers(depth.len(), WALK_MAX_WORKERS, &host).max(1);
            let taken: AtomicUsize = AtomicUsize::new(0);
            let shares: Vec<Share<'_>> = vec![
                Share {
                    root,
                    watch_descriptor: descriptor.as_raw_fd(),
                    folders: depth.as_slice(),
                    next: &taken,
                    since,
                };
                workers
            ];
            let mut next: Vec<PathBuf> = Vec::new();
            for answer in run_all_side_by_side(shares, read_a_share) {
                let Ok(read) = answer else {
                    return Err(format!(
                        "a reader of the clone folder {} panicked",
                        root.display()
                    ));
                };
                let found: FoldersRead = read?;
                folders_by_watch.extend(found.watches);
                next.extend(found.folders);
                changed = changed.or(found.changed);
            }
            depth = next;
        }
        return Ok((
            WritesAfterTheComparison {
                descriptor,
                folders_by_watch,
            },
            changed,
        ));
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_watching_every_folder_tests.rs"]
mod tests;
