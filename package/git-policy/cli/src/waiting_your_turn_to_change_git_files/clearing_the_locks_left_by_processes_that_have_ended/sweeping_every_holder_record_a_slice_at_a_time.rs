//! What:
//!  A sweep of the whole folder of lock-holder records,
//!  one slice at a time,
//!  with the note beside the folder that says whether such a sweep is due.
//! Why:
//!  A command's pass reads one bounded window of the folder,
//!  so that no start grows with what the folder holds,
//!  and a folder of half a million records needs a thousand such passes.
//!  The commit service has time no person waits for,
//!  and sweeps the folder whole with these slices.
//!  A slice removes a record whose holders are all gone and whose numbers stand beside no lock,
//!  and it looks for that lock in every worktree of the repository.
//!  Where it cannot see one of those Git directories whole,
//!  it removes nothing:
//!  unknown keeps.
//!  One sweep of a repository's records runs at a time,
//!  whatever the number of its services:
//!  a sweep holds the note (an exclusive `flock`) from its beginning to its end,
//!  and the system lets the hold go when its process ends.
//!  Sweeps side by side each read the folder,
//!  and each skips what another removed,
//!  so they close up and then work through the same records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sweep = WholeFolderSweep.beginIfDue(commonDir, times); while (sweep && !sweep.slice(limit).ended);
//! ```

/// Import the records of one reading and what a sweep of them did.
/// What:
///  `RecordedHolders` parses the records and removes the ones that explain nothing,
///  and `Swept` says how many went and which boots stand in the way.
/// Why:
///  A slice must judge by the very rule a command's pass judges by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RecordedHolders, type Swept } from './lock-holder-record-reads';
/// ```
use super::lock_holder_record_reads::{
    RecordedHolders,
    Swept,
};
/// Import the reading of one group of a listing.
/// What:
///  `next_group` reads the next entries of an open listing.
/// Why:
///  A command's pass and a sweep list the folder the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nextGroup } from './next-holder-records-for-cleanup';
/// ```
use super::next_holder_records_for_cleanup::{
    Group,
    next_group,
};
/// Import the reading of the numbers beside locks.
/// What:
///  `standing_lock_pids` reads the numbers the locks' PID files name,
///  and `LINKED_WORKTREES_FOLDER` is the folder of the linked worktrees' own Git directories.
/// Why:
///  A sweep serves all worktrees,
///  so a record that can explain a lock of any of them stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LINKED_WORKTREES_FOLDER, standingLockPids } from './abandoned-locks';
/// ```
use super::abandoned_locks::{
    LINKED_WORKTREES_FOLDER,
    standing_lock_pids,
};
/// Import the test of a lock file's name.
/// What:
///  `is_a_lock_name` is true of `index.lock` and false of the PID file beside it.
/// Why:
///  The search picks Git's lock files out of each directory by the same rule as every other search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isALockName } from './stale-ref-lock-names';
/// ```
use crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_names::is_a_lock_name;
/// Import the names of this program's data folder and of its worktree copy record folder.
/// What:
///  Each is a pair of names,
///  the `current` one and the `earlier` one.
/// Why:
///  Those folders hold this program's own records and no lock of Git's,
///  so the search passes over them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DATA_FOLDER, WORKTREE_COPY_RECORD_FOLDER } from './wrapper-names-old-and-new';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::{
    DATA_FOLDER,
    WORKTREE_COPY_RECORD_FOLDER,
};
/// Import the name of the folder where the package repair keeps displaced Cargo locks.
/// What:
///  `DISPLACED_DIRECTORY` is a folder directly below the common Git directory.
/// Why:
///  Its `Cargo.lock` files are saved copies and no lock of Git's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DISPLACED_DIRECTORY } from 'fix-packages-after-copying-a-folder';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_lock_names::DISPLACED_DIRECTORY;
/// Import the name of the file of stated boots.
/// What:
///  `ENDED_BOOTS_FILE` is that file's name below the common Git directory.
/// Why:
///  A newly written statement makes a sweep due.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ENDED_BOOTS_FILE } from './boots-a-person-says-are-over';
/// ```
use super::boots_a_person_says_are_over::ENDED_BOOTS_FILE;
/// Import the read,
/// the write and the open of a plain file.
/// What:
///  All open without waiting and without following a link,
///  and refuse a name that holds anything but a plain file.
///  `open_plain_file_to_hold` changes nothing in the file.
/// Why:
///  The note stands at a fixed name where a pipe or a link must neither stall nor redirect the service,
///  and a sweep takes its hold on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openPlainFileToHold, readPlainText, writePlainFile } from './plain-file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    open_plain_file_to_hold,
    read_plain_text,
    write_plain_file,
};
/// Import the warning line of the service's log.
/// What:
///  `warn` writes what went wrong.
/// Why:
///  A sweep that can take no hold does not run,
///  and nobody watches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { warn } from './service-timing-log-entry';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// Import the open of a folder that refuses a link.
/// What:
///  `open_folder` keeps the directory open for the calls that follow.
/// Why:
///  A folder renamed under the sweep cannot redirect a removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openFolder } from './entries-of-one-open-folder';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::open_folder;
/// Import the place of the records.
/// What:
///  `folder_of` is the record folder below a common Git directory.
/// Why:
///  The writer of the records names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderOf } from './lock-holder-records';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::folder_of;
/// Import the name of the record folder.
/// What:
///  `HOLDER_FOLDER` is that folder's name below the common Git directory.
/// Why:
///  It holds hundreds of thousands of records and no lock,
///  so the search for locks does not list it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOLDER_FOLDER } from './lock-holder-records';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::HOLDER_FOLDER;
/// Import the open directory listing.
/// What:
///  `Dir` is a listing that remembers where it stands.
/// Why:
///  One listing serves every slice of a sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { opendir, type Dir } from 'node:fs/promises';
/// ```
use rustix::fs::Dir;
/// Import the open file handle.
/// What:
///  `File` owns one open file or folder and closes it when it goes out of scope.
/// Why:
///  The sweep holds the folder for as long as it lasts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;
/// Import the reason an operating system call failed.
/// What:
///  `ErrorKind` sorts errors into kinds,
///  such as "not found".
/// Why:
///  A folder that is gone holds no lock,
///  and a folder that cannot be read may hold one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: error.code, such as 'ENOENT'.
/// ```
use std::io::ErrorKind;
/// Import the borrowed and the owned path.
/// What:
///  `Path` is lent,
///  `PathBuf` is owned.
/// Why:
///  A sweep outlives the call that began it,
///  so it keeps its own copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import a yes or no that threads share.
/// What:
///  `AtomicBool` is a boolean that several threads may change at once;
///  `Ordering` says how strictly such a change is ordered against other memory.
/// Why:
///  A process says only once that it can take no hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a module-level `let told = false`, since one thread runs the code.
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import a length of time and a moment of the wall clock.
/// What:
///  `Duration` is a span,
///  `SystemTime` a moment.
/// Why:
///  They space the sweeps out and decide nothing about any record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: milliseconds and Date.
/// ```
use std::time::{
    Duration,
    SystemTime,
};

/// The note beside the record folder that says when it was last swept whole.
pub(crate) const SWEEP_NOTE_FILE: &str = "cli-git-lock-holders-sweep";

/// The first word of the note while a sweep runs.
const RUNNING: &str = "running";

/// The first word of the note once a sweep has met the end of the folder.
const DONE: &str = "done";

/// What:
///  How many directory entries the search for locks reads below one Git directory
///  before it gives that directory up as not seen whole.
///  The common Git directory and each linked worktree's own directory have this many each.
///  `usize` is the unsigned count type of lengths,
///  not `u32` or `u64`.
/// Why:
///  A service must not walk a folder a program filled without end.
///  The reason for the size is a measurement:
///  on 2026-12-24 the largest Git directory of this repository,
///  its common one,
///  held 10,480 entries with the wrapper's records of jobs,
///  and about 2,200 in the folders this search reads;
///  the largest linked worktree's held 241 with everything.
///  The bound is over a hundred times the 2,200,
///  because a directory above it stops every removal of records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_ENTRIES_OF_ONE_GIT_DIRECTORY = 262_144;
/// ```
const MOST_ENTRIES_OF_ONE_GIT_DIRECTORY: usize = 262_144;

/// What:
///  The folders,
///  at any depth outside `refs`,
///  that hold no lock of Git's state:
///  the object store,
///  the reflogs,
///  the recorded conflict resolutions and this program's lock-holder records.
///  `&[&str]` is a fixed list of texts built into the program.
/// Why:
///  They are where a Git directory holds most of its files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDERS_WITHOUT_LOCKS: readonly string[] = ['objects', 'logs', 'rr-cache', HOLDER_FOLDER];
/// ```
const FOLDERS_WITHOUT_LOCKS: &[&str] = &["objects", "logs", "rr-cache", HOLDER_FOLDER];

/// What:
///  The folders directly below a Git directory that the search of that directory passes over:
///  this program's data folder and worktree copy records,
///  under both of their names,
///  the displaced Cargo locks,
///  and the linked worktrees' folder.
/// Why:
///  The first three are this program's own state,
///  and each linked worktree's directory is searched as a directory of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PASSED_OVER_AT_THE_TOP: readonly string[] = [...];
/// ```
const PASSED_OVER_AT_THE_TOP: &[&str] = &[
    DATA_FOLDER.current,
    DATA_FOLDER.earlier,
    WORKTREE_COPY_RECORD_FOLDER.current,
    WORKTREE_COPY_RECORD_FOLDER.earlier,
    DISPLACED_DIRECTORY,
    LINKED_WORKTREES_FOLDER,
];

/// What:
///  One sweep in progress:
///  the repository,
///  the open folder,
///  the listing's place in it and the hold on the note.
/// Why:
///  Slices run one after another with pauses between,
///  and each goes on where the last one stopped.
///  No other sweep begins while this value lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WholeFolderSweep = { commonDir: string; folder: FileHandle; listing: Dir; hold: FileHandle; stated: number };
/// ```
pub(crate) struct WholeFolderSweep {
    /// The common Git directory whose records are swept.
    common_dir: PathBuf,
    /// The record folder,
    /// held open.
    folder: File,
    /// Where the listing stands.
    listing: Dir,
    /// The note,
    /// held exclusively until this value is gone.
    hold: File,
    /// When the file of stated boots was written,
    /// as it was when this sweep began.
    stated: u128,
    /// How many entries the search for locks reads below one Git directory.
    /// A field so a control can meet the bound with a few files.
    most_entries: usize,
}

/// What:
///  What one slice did.
/// Why:
///  The caller stops at the end and tells a person what stays in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Slice = { read: number; removed: number; unjudged: string[]; ended: boolean };
/// ```
pub(crate) struct Slice {
    /// How many records were read.
    pub(crate) read: usize,
    /// How many records went.
    pub(crate) removed: usize,
    /// The boot of each record kept because no command can judge it.
    pub(crate) unjudged: Vec<String>,
    /// Whether the folder has no entry left to read.
    pub(crate) ended: bool,
}

/// What:
///  `impl Drop for ..` is code that runs when a value of the type goes out of scope,
///  much like the end of a TS `using` block.
/// Why:
///  The hold is let go by name and not by closing the file alone:
///  a child program that another thread starts at that moment shares the open file until it has started,
///  and would keep the hold that long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { flock(this.hold, LOCK_UN); }
/// ```
impl Drop for WholeFolderSweep {
    /// What:
    ///  Give up the hold.
    ///  `let _released` discards the answer on purpose.
    /// Why:
    ///  A hold that cannot be given up goes with the file a moment later.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// try { flock(this.hold, LOCK_UN); } catch {}
    /// ```
    fn drop(&mut self) {
        let _released: std::io::Result<()> = self.hold.unlock();
    }
}

impl WholeFolderSweep {
    /// What:
    ///  Start a sweep of the records of `common_dir`,
    ///  or nothing where there is no folder to sweep or another sweep holds the note.
    ///  `Option<Self>` is `WholeFolderSweep | undefined`.
    /// Why:
    ///  A link at the folder's name selects no files,
    ///  and one sweep at a time reads them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static begin(commonDir: string): WholeFolderSweep | undefined
    /// ```
    pub(crate) fn begin(common_dir: &Path) -> Option<Self> {
        // What: `.ok()?` turns a `Result` into an `Option` and returns `None` at once on failure.
        // Why:  A folder that cannot be opened or listed is not swept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let folder; try { folder = openFolder(folderOf(commonDir)); } catch { return undefined; }
        // ```
        let folder: File = open_folder(folder_of(common_dir).as_path()).ok()?;
        // What: `?` on an `Option` returns `None` at once when there is no hold.
        // Why:  It is asked after the folder, so a repository without records gets no note.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hold = holdOfTheSweep(commonDir); if (!hold) return undefined;
        // ```
        let hold: File = hold_of_the_sweep(common_dir)?;
        let listing: Dir = Dir::read_from(&folder).ok()?;
        // What: `Some(Self { ... })` is "here is a sweep"; `.to_path_buf()` makes an owned copy of the path.
        // Why:  The sweep keeps what it needs for later slices.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { commonDir, folder, listing, hold, stated: statedAt(commonDir) };
        // ```
        return Some(Self {
            common_dir: common_dir.to_path_buf(),
            folder,
            listing,
            hold,
            stated: stated_at(common_dir),
            most_entries: MOST_ENTRIES_OF_ONE_GIT_DIRECTORY,
        });
    }

    /// What:
    ///  `begin`,
    ///  and nothing where the note says no sweep is due.
    ///  `Duration` is a length of time.
    /// Why:
    ///  The note is asked while the hold is taken,
    ///  so a service that asked as another one finished reads that one's last word,
    ///  and no half-written note of this release is read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static beginIfDue(commonDir: string, betweenSweeps: number, abandonedAfter: number): WholeFolderSweep | undefined
    /// ```
    pub(crate) fn begin_if_due(
        common_dir: &Path,
        between_sweeps: Duration,
        abandoned_after: Duration,
    ) -> Option<Self> {
        let sweep: Self = Self::begin(common_dir)?;
        // What: `.then_some(x)` is `condition ? x : undefined`; the value not handed out is dropped here.
        // Why:  Dropping the sweep lets its hold go.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sweepIsDue(...) ? sweep : release(sweep);
        // ```
        return sweep_is_due(common_dir, between_sweeps, abandoned_after).then_some(sweep);
    }

    /// What:
    ///  Read the next `limit` entries and remove the records among them that explain nothing.
    ///  `&mut self` lets the listing advance.
    /// Why:
    ///  The locks are looked for after the records are read:
    ///  a holder that is gone takes no lock later,
    ///  so a lock it left is there to be seen.
    ///  A search that could not see every Git directory whole cannot say that no lock stands,
    ///  so the slice then removes nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// slice(limit: number): Slice
    /// ```
    pub(crate) fn slice(
        &mut self,
        limit: usize,
    ) -> Slice {
        let group: Group = next_group(&self.folder, &mut self.listing, limit);
        // What: `.len()` is the list's length.
        // Why:  The names are moved into the records next, so they are counted first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = group.names.length;
        // ```
        let read: usize = group.names.len();
        // What: `try_clone` makes a second handle to the same open folder; `let Ok(..) else` leaves on failure.
        // Why:  The records take a handle of their own. Without one the sweep stops.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handle = folder.dup();
        // ```
        let Ok(folder) = self.folder.try_clone() else {
            return Slice {
                read: 0,
                removed: 0,
                unjudged: Vec::new(),
                ended: true,
            };
        };
        let records: RecordedHolders =
            RecordedHolders::of_names(self.common_dir.as_path(), folder, group.names);
        let search: LockSearch =
            locks_of_the_repository(self.common_dir.as_path(), self.most_entries);
        // What: `.then(..)` runs the closure `|| ...` (TS `() => ...`) only when the flag is true,
        //       and gives its answer inside `Some`, else `None`.
        // Why:  Unknown keeps: without a whole search there is no list of numbers, and nothing goes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pids = search.whole ? standingLockPids(search.locks) : undefined;
        // ```
        let pids: Option<Vec<i64>> = search
            .whole
            .then(|| return standing_lock_pids(search.locks.as_slice()));
        // What: `.as_deref()` lends the list inside the `Option` without copying it.
        // Why:  The records only read it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const swept = records.sweepNamingUnjudgedBoots(pids);
        // ```
        let swept: Swept = records.sweep_naming_unjudged_boots(pids.as_deref());
        return Slice {
            read,
            removed: swept.removed,
            unjudged: swept.unjudged,
            ended: group.ended,
        };
    }

    /// Say in the note that this sweep runs now,
    /// so another service of the repository leaves the folder alone.
    pub(crate) fn note_running(&self) {
        write_note(self.common_dir.as_path(), RUNNING, self.stated);
    }

    /// Say in the note that this sweep met the end of the folder.
    pub(crate) fn note_done(&self) {
        write_note(self.common_dir.as_path(), DONE, self.stated);
    }
}

/// What:
///  Write the note.
/// Why:
///  It only spaces the sweeps out:
///  a note that cannot be written,
///  or is half written,
///  costs a sweep too many or too late and never a record,
///  so nothing is made durable and a failure is passed over.
///  Only the sweep that holds the note writes it.
///  A service of an earlier release takes no hold and goes by the words alone,
///  which is why a running sweep still writes that it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(commonDir, SWEEP_NOTE_FILE), `${state} ${stated}\n`);
/// ```
fn write_note(
    common_dir: &Path,
    state: &str,
    stated: u128,
) {
    // What: `let _written =` discards the result on purpose; `format!` builds a text from a template.
    // Why:  See the function's own comment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writeFileSync(path, text); } catch {}
    // ```
    let _written: std::io::Result<()> = write_plain_file(
        common_dir.join(SWEEP_NOTE_FILE).as_path(),
        format!("{state} {stated}\n").as_bytes(),
    );
}

/// What:
///  What one search for the lock files of a repository found.
///  `PathBuf` is an owned path,
///  not the borrowed `&Path`,
///  because the list outlives the reading that made it.
/// Why:
///  "No lock stands" may be said only where every Git directory was seen whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockSearch = { locks: string[]; whole: boolean; foldersRead: number };
/// ```
struct LockSearch {
    /// The lock files found.
    locks: Vec<PathBuf>,
    /// Whether every Git directory was seen whole.
    whole: bool,
    /// How many directories were listed,
    /// counted for the control of what a search costs.
    #[cfg(test)]
    folders_read: usize,
}

impl LockSearch {
    /// What:
    ///  List one directory,
    ///  or nothing when it cannot be listed.
    ///  `Option<ReadDir>` is a listing or `undefined`.
    /// Why:
    ///  A directory that is gone,
    ///  or a name that is no directory,
    ///  holds no lock.
    ///  Any other failure may hide one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// list(directory: string): Dirent[] | undefined
    /// ```
    fn list(
        &mut self,
        directory: &Path,
    ) -> Option<std::fs::ReadDir> {
        // What: `#[cfg(test)]` keeps the next line in test builds only.
        // Why:  The count is for a control.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (TEST) this.foldersRead += 1;
        // ```
        #[cfg(test)]
        {
            self.folders_read += 1;
        }
        // What: `match` takes the listing out of `Ok`, or looks at the error in `Err`.
        // Why:  See the function's own comment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return readdirSync(directory); } catch (error) { ... }
        // ```
        match std::fs::read_dir(directory) {
            Ok(entries) => return Some(entries),
            Err(error) => {
                // What: `matches!` is true when the value is one of the listed kinds; `!` turns it round.
                // Why:  Only those two kinds prove that no lock is in there.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (error.code !== 'ENOENT' && error.code !== 'ENOTDIR') this.whole = false;
                // ```
                if !matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) {
                    self.whole = false;
                }
                return None;
            }
        }
    }

    /// What:
    ///  Add the lock files below the Git directory `root`,
    ///  reading at most `most_entries` entries.
    /// Why:
    ///  Each Git directory has the bound to itself,
    ///  so a large one cannot keep the others from being read.
    ///  Links are not followed,
    ///  so the walk ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// searchRoot(root: string, mostEntries: number): void
    /// ```
    fn search_root(
        &mut self,
        root: &Path,
        most_entries: usize,
    ) {
        let mut entries_read: usize = 0;
        // What: `vec![..]` is a list; each item is a tuple: a directory, whether it is below `refs`, whether it is the root.
        // Why:  The directories still to read are kept in a list instead of by recursion.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pending: [string, boolean, boolean][] = [[root, false, true]];
        // ```
        let mut pending: Vec<(PathBuf, bool, bool)> = vec![(root.to_path_buf(), false, true)];
        // What: `while let Some(..) = pending.pop()` takes the last item until the list is empty.
        // Why:  That reads every directory once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (pending.length) { const [directory, inRefs, atRoot] = pending.pop()!; ... }
        // ```
        while let Some((directory, in_refs, at_root)) = pending.pop() {
            let Some(entries) = self.list(directory.as_path()) else {
                continue;
            };
            for read in entries {
                entries_read += 1;
                if entries_read > most_entries {
                    self.whole = false;
                    return;
                }
                // What: `let Ok(..) else` leaves this round on failure; `.file_type()` says file, folder or link.
                // Why:  An entry that cannot be read may be a lock.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let entry, kind; try { ... } catch { this.whole = false; continue; }
                // ```
                let Ok(entry) = read else {
                    self.whole = false;
                    continue;
                };
                let Ok(kind) = entry.file_type() else {
                    self.whole = false;
                    continue;
                };
                // What: `OsString` is a file name as the system gives it; `.to_string_lossy()` reads it as text.
                // Why:  The names are compared with texts.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const name = entry.name;
                // ```
                let file_name: std::ffi::OsString = entry.file_name();
                let name = file_name.to_string_lossy();
                if kind.is_dir() {
                    // A branch may be named like any of these folders.
                    if !in_refs
                        && (FOLDERS_WITHOUT_LOCKS.contains(&name.as_ref())
                            || (at_root && PASSED_OVER_AT_THE_TOP.contains(&name.as_ref())))
                    {
                        continue;
                    }
                    pending.push((entry.path(), in_refs || name == "refs", false));
                } else if kind.is_file() && is_a_lock_name(name.as_ref()) {
                    self.locks.push(entry.path());
                }
            }
        }
    }
}

/// What:
///  The lock files of the repository whose common Git directory is `common_dir`,
///  in every worktree.
/// Why:
///  A sweep of the whole record folder serves all of them.
///  A command's pass reads only its own worktree's locks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locksOfTheRepository(commonDir: string, mostEntries: number): LockSearch
/// ```
fn locks_of_the_repository(
    common_dir: &Path,
    most_entries: usize,
) -> LockSearch {
    // What: `LockSearch { .. }` builds the value; `Vec::new()` is an empty list.
    // Why:  The search starts with nothing found and nothing missed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const search = { locks: [], whole: true, foldersRead: 0 };
    // ```
    let mut search: LockSearch = LockSearch {
        locks: Vec::new(),
        whole: true,
        #[cfg(test)]
        folders_read: 0,
    };
    // The search of the common directory passes over the linked worktrees, so each is a root of its own.
    let mut roots: Vec<PathBuf> = vec![common_dir.to_path_buf()];
    // What: `if let Some(..)` runs only when the folder could be listed.
    // Why:  A repository without linked worktrees has no such folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of search.list(folder) ?? []) roots.push(join(folder, entry));
    // ```
    if let Some(linked) = search.list(common_dir.join(LINKED_WORKTREES_FOLDER).as_path()) {
        for read in linked {
            let Ok(entry) = read else {
                search.whole = false;
                continue;
            };
            roots.push(entry.path());
        }
    }
    for root in &roots {
        search.search_root(root.as_path(), most_entries);
    }
    return search;
}

/// How long after 1970 the moment `written` is,
/// or nothing for an earlier moment.
fn since_1970(written: SystemTime) -> Option<Duration> {
    return written.duration_since(SystemTime::UNIX_EPOCH).ok();
}

/// The span `since` in nanoseconds.
fn nanoseconds_of(since: Duration) -> u128 {
    return since.as_nanos();
}

/// How long ago the moment `written` was,
/// or nothing for a moment that lies ahead.
fn age_of(written: SystemTime) -> Option<Duration> {
    return written.elapsed().ok();
}

/// The number `word` spells,
/// or nothing.
fn number_of(word: &str) -> Option<u128> {
    return word.parse::<u128>().ok();
}

/// What:
///  The hold that lets one sweep of a repository's records run at a time:
///  an exclusive `flock` on the note,
///  or nothing while another sweep holds it.
///  `Option<File>` is the open,
///  held file or `undefined`;
///  closing the file lets the hold go.
/// Why:
///  A note's words are read and written in two steps,
///  so services that look together all read that no sweep runs.
///  The system gives the hold to one of them and takes it back from a process that ends,
///  so no service waits for a note to grow old.
///  Nobody waits for the hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdOfTheSweep(commonDir: string): FileHandle | undefined
/// ```
fn hold_of_the_sweep(common_dir: &Path) -> Option<File> {
    let note: PathBuf = common_dir.join(SWEEP_NOTE_FILE);
    // What: `match` takes the file out of `Ok`, or the reason out of `Err`.
    // Why:  A name that cannot be held is told once and not swept around.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let held; try { held = openPlainFileToHold(note); } catch (error) { sayNoHold(note, error); return undefined; }
    // ```
    let held: File = match open_plain_file_to_hold(note.as_path()) {
        Ok(opened) => opened,
        Err(error) => {
            say_no_hold(note.as_path(), &error);
            return None;
        }
    };
    // What: `try_lock` asks for an exclusive hold without waiting.
    //       `WouldBlock` is "another open file holds it", which also covers another one in this process.
    // Why:  A sweep that runs is left alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tryFlock(held) ? held : undefined;
    // ```
    return match held.try_lock() {
        Ok(()) => Some(held),
        Err(std::fs::TryLockError::WouldBlock) => None,
        Err(std::fs::TryLockError::Error(error)) => {
            say_no_hold(note.as_path(), &error);
            None
        }
    };
}

/// What:
///  Say in the log,
///  once a process,
///  that no hold could be taken on `note`.
///  `&std::io::Error` lends the reason.
/// Why:
///  A service asks every minute and the reason stays the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayNoHold(note: string, error: Error): void
/// ```
fn say_no_hold(
    note: &Path,
    error: &std::io::Error,
) {
    static TOLD: AtomicBool = AtomicBool::new(false);
    // What: `swap` sets the flag and gives its earlier value in one step; `Relaxed` orders nothing else.
    // Why:  Only the first caller sees `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!told) { told = true; warn(...); }
    // ```
    if !TOLD.swap(true, Ordering::Relaxed) {
        warn(
            format!(
                "the lock-holder records are not swept whole: no hold can be taken on {}: {error}",
                note.display()
            )
            .as_str(),
        );
    }
}

/// What:
///  When the file of stated boots was last written,
///  in nanoseconds since 1970,
///  or zero where there is none.
///  `u128` is a whole number wide enough for that count;
///  `u64` would also do,
///  and `as_nanos` answers `u128`.
/// Why:
///  A sweep is due again as soon as a person has stated another boot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statedAt(commonDir: string): bigint
/// ```
fn stated_at(common_dir: &Path) -> u128 {
    let Ok(metadata) = std::fs::symlink_metadata(common_dir.join(ENDED_BOOTS_FILE)) else {
        return 0;
    };
    // What: `.and_then` chains a second step that can fail; `.map_or(0, ..)` gives zero for any failure.
    // Why:  A time before 1970 or one the platform cannot give counts as none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return metadata.mtimeNs ?? 0n;
    // ```
    return metadata
        .modified()
        .ok()
        .and_then(since_1970)
        .map_or(0, nanoseconds_of);
}

/// What:
///  Whether a sweep of the records of `common_dir` should start now,
///  asked by the holder of the note.
/// Why:
///  Every service of a repository asks,
///  and one of them sweeping once in `between_sweeps` is enough.
///  A note that says a sweep runs is believed while it is fresher than `abandoned_after`:
///  its writer may be a service of an earlier release,
///  which takes no hold,
///  and either kind of service can end in the middle of a sweep.
///  No clock decides what a record says:
///  a clock set back only makes a sweep start early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sweepIsDue(commonDir: string, betweenSweeps: number, abandonedAfter: number): boolean
/// ```
fn sweep_is_due(
    common_dir: &Path,
    between_sweeps: Duration,
    abandoned_after: Duration,
) -> bool {
    let note = common_dir.join(SWEEP_NOTE_FILE);
    let (Ok(text), Ok(metadata)) = (
        read_plain_text(note.as_path()),
        std::fs::symlink_metadata(note.as_path()),
    ) else {
        return true;
    };
    // What: `.elapsed()` is the time since that moment, an error when the moment lies ahead.
    // Why:  A note from the future is taken as old.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const age = Date.now() - metadata.mtimeMs; if (age < 0) return true;
    // ```
    let Some(age) = metadata.modified().ok().and_then(age_of) else {
        return true;
    };
    let mut words = text.split_whitespace();
    // What: `match` picks the arm for the first word; `Some(RUNNING)` is "there is a word and it is \`running\`".
    // Why:  A running sweep, a finished one and a damaged note are answered differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state === 'running') ...; else if (state === 'done') ...; else return true;
    // ```
    match words.next() {
        Some(RUNNING) => return age >= abandoned_after,
        Some(DONE) => {
            let seen: Option<u128> = words.next().and_then(number_of);
            return age >= between_sweeps || seen != Some(stated_at(common_dir));
        }
        _ => return true,
    }
}

/// Planted folders swept slice by slice,
/// and the note that spaces sweeps out.
#[cfg(test)]
#[path = "sweeping_every_holder_record_a_slice_at_a_time_tests.rs"]
mod tests;
