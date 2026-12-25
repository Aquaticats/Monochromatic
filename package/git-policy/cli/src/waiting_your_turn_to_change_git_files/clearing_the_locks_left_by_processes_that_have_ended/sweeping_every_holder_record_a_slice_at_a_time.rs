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
//!  A slice removes exactly what a command's pass would remove:
//!  a record whose holders are all gone and whose numbers stand beside no lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (sweepIsDue(commonDir)) { const sweep = WholeFolderSweep.begin(commonDir); while (!sweep.slice(limit).ended); }
//! ```

/// Import the records of one reading.
/// What:
///  `RecordedHolders` parses the records and removes the ones that explain nothing.
/// Why:
///  A slice must judge by the very rule a command's pass judges by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RecordedHolders } from './lock-holder-record-reads';
/// ```
use super::lock_holder_record_reads::RecordedHolders;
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
/// Import the finding of locks and of the numbers beside them.
/// What:
///  `walked` finds the lock files of Git directories,
///  `standing_lock_pids` reads the numbers their PID files name,
///  and `LINKED_WORKTREES_FOLDER` is the folder of the linked worktrees' own Git directories.
/// Why:
///  A sweep serves all worktrees,
///  so a record that can explain a lock of any of them stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LINKED_WORKTREES_FOLDER, standingLockPids, walked } from './abandoned-locks';
/// ```
use super::abandoned_locks::{
    LINKED_WORKTREES_FOLDER,
    standing_lock_pids,
    walked,
};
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
/// Import the read and the write of a plain file.
/// What:
///  Both open without waiting and without following a link,
///  and refuse a name that holds anything but a plain file.
/// Why:
///  The note stands at a fixed name where a pipe or a link must neither stall nor redirect the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainText, writePlainFile } from './plain-file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    read_plain_text,
    write_plain_file,
};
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
///  One sweep in progress:
///  the repository,
///  the open folder and the listing's place in it.
/// Why:
///  Slices run one after another with pauses between,
///  and each goes on where the last one stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WholeFolderSweep = { commonDir: string; folder: FileHandle; listing: Dir; stated: number };
/// ```
pub(crate) struct WholeFolderSweep {
    /// The common Git directory whose records are swept.
    common_dir: PathBuf,
    /// The record folder,
    /// held open.
    folder: File,
    /// Where the listing stands.
    listing: Dir,
    /// When the file of stated boots was written,
    /// as it was when this sweep began.
    stated: u128,
}

/// What:
///  What one slice did.
/// Why:
///  The caller stops at the end and tells a person what stays in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Slice = { removed: number; unjudged: string[]; ended: boolean };
/// ```
pub(crate) struct Slice {
    /// How many records went.
    pub(crate) removed: usize,
    /// The boot of each record kept because no command can judge it.
    pub(crate) unjudged: Vec<String>,
    /// Whether the folder has no entry left to read.
    pub(crate) ended: bool,
}

impl WholeFolderSweep {
    /// What:
    ///  Start a sweep of the records of `common_dir`,
    ///  or nothing where there is no folder to sweep.
    ///  `Option<Self>` is `WholeFolderSweep | undefined`.
    /// Why:
    ///  A link at the folder's name selects no files.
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
        let listing: Dir = Dir::read_from(&folder).ok()?;
        // What: `Some(Self { ... })` is "here is a sweep"; `.to_path_buf()` makes an owned copy of the path.
        // Why:  The sweep keeps what it needs for later slices.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { commonDir, folder, listing, stated: statedAt(commonDir) };
        // ```
        return Some(Self {
            common_dir: common_dir.to_path_buf(),
            folder,
            listing,
            stated: stated_at(common_dir),
        });
    }

    /// What:
    ///  Read the next `limit` entries and remove the records among them that explain nothing.
    ///  `&mut self` lets the listing advance.
    /// Why:
    ///  The locks are looked for after the records are read:
    ///  a holder that is gone takes no lock later,
    ///  so a lock it left is there to be seen.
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
        // What: `try_clone` makes a second handle to the same open folder; `let Ok(..) else` leaves on failure.
        // Why:  The records take a handle of their own. Without one the sweep stops.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handle = folder.dup();
        // ```
        let Ok(folder) = self.folder.try_clone() else {
            return Slice {
                removed: 0,
                unjudged: Vec::new(),
                ended: true,
            };
        };
        let records: RecordedHolders =
            RecordedHolders::of_names(self.common_dir.as_path(), folder, group.names);
        let pids: Vec<i64> = standing_lock_pids_of_the_repository(self.common_dir.as_path());
        let removed: usize = records.sweep(pids.as_slice());
        return Slice {
            removed,
            unjudged: records.unjudged_boots(),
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
///  The numbers that stand beside any lock of the repository whose common Git directory is `common_dir`,
///  in every worktree.
/// Why:
///  A sweep of the whole record folder serves all of them.
///  A command's pass reads only its own worktree's locks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pids = standingLockPidsOfTheRepository(commonDir);
/// ```
fn standing_lock_pids_of_the_repository(common_dir: &Path) -> Vec<i64> {
    // What: `vec![x]` is a list holding one value; `mut` lets it grow.
    // Why:  The walk of the common directory passes over the linked worktrees, so each is a root of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const roots = [commonDir, ...readdirSync(join(commonDir, 'worktrees'))];
    // ```
    let mut roots: Vec<PathBuf> = vec![common_dir.to_path_buf()];
    // What: `if let Ok(..)` runs only when the folder can be listed; `.flatten()` drops the entries that fail.
    // Why:  A repository without linked worktrees has no such folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readdirSync(folder)) roots.push(join(folder, entry));
    // ```
    if let Ok(linked) = std::fs::read_dir(common_dir.join(LINKED_WORKTREES_FOLDER)) {
        for entry in linked.flatten() {
            roots.push(entry.path());
        }
    }
    return standing_lock_pids(walked(roots.as_slice()).locks.as_slice());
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
///  Whether a sweep of the records of `common_dir` should start now.
/// Why:
///  Every service of a repository asks,
///  and one of them sweeping once in `between_sweeps` is enough.
///  A note that says a sweep runs is believed while it is fresher than `abandoned_after`,
///  because a service can end in the middle of a sweep.
///  No clock decides what a record says:
///  a clock set back only makes a sweep start early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sweepIsDue(commonDir: string, betweenSweeps: number, abandonedAfter: number): boolean
/// ```
pub(crate) fn sweep_is_due(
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
