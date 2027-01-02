//! What:
//!  What the wrapper's records of the processes it started say about a lock's holder:
//!  the identity one record names for a process number,
//!  the proof that a holder is gone,
//!  and the removal of the records that explain nothing.
//! Why:
//!  A number alone proves nothing,
//!  so the proof is a record of this repository naming that number with a birth identity,
//!  and a process table that has no process with that identity.
//!  An identity of another boot is gone,
//!  because a boot that ended ended every process in it;
//!  an identity of another PID namespace or another machine answers unknown,
//!  and nothing is ever cleared on an unknown.
//!  So does a text whose parts are not the kinds a writer of this release leaves,
//!  because a part read as another of the reader's own would name a boot that has ended
//!  (`service_index_identity.rs`,
//!  `holder_state_in`).
//!  The spelling,
//! the parts and the judgement are the commit service's own
//!  (`service_index_identity.rs`),
//!  so one rule decides both a service's marked lock and a record the wrapper wrote.
//!  The writing side is `lock_holder_records.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const identity = recordedIdentity(commonDir, pid); const gone = provenGone(commonDir, pid); sweep(commonDir, pidsInUse);
//! ```

/// The purpose of one reading and the lister of record files.
use crate::the_proof_that_says_which_process_holds_a_lock::next_holder_records_for_cleanup::{Reading, listed_records};
/// Import the boots a person has said are over.
/// What:
///  `EndedBoots` is the one reading of that file,
///  and it judges a record's holder with it.
/// Why:
///  The lock proof and the sweep must judge a record the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EndedBoots } from './boots-a-person-says-are-over';
/// ```
use crate::the_proof_that_says_which_process_holds_a_lock::boots_a_person_says_are_over::EndedBoots;
/// Opens the record folder and reads or removes entries within it.
use crate::saving_files_so_a_crash_leaves_no_half_file::{
    entries_of_one_open_folder::{open_folder, open_entry_for_reading, read_entry_bytes},
    publishing_entries_in_one_open_folder::remove_entry,
};
/// The largest record file the reader will read whole.
use crate::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT;
/// The relative metadata lookup and the file type flags the record check uses.
use rustix::fs::{statat, AtFlags, FileType};
/// The open file type of the record entries.
use std::fs::File;
/// The owned operating-system text of a record entry name.
use std::ffi::OsString;
/// The state of a lock holder that the record proof judges.
use crate::the_proof_that_says_which_process_holds_a_lock::service_index_identity::HolderState;
/// The record files and their lines.
use crate::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::{
    CHILD_KIND,
    SELF_KIND,
    folder_of,
};
/// The one judgement of a holder the commit service's marker also uses.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::split_identity;
/// Reads the birth identity of a process from its process number.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
/// A borrowed filesystem path:
/// the repository folder and record paths.
use std::path::Path;

/// How many entries of the record folder one reading lists,
/// which is also the most records one pass reads and the most one pass can sweep.
/// Why this many:
///  A pass judged a lock against at most 512 records before this round,
///  which `MOST_RECORDS` named while the bound was the taking's,
///  so a repository whose folder holds no more than that is read whole,
///  as it always was,
///  and the bound now falls on the reading rather than on the taking.
///  A folder a broken command filled buys one window of records per pass:
///  reading the 1,756,015 records in issue 6923 takes at least 3,430 passes at this bound.
///  An unknown holder stays even after the pass reads its name.
///  Measured on a rented machine's btrfs,
///  one reading of a folder of 20,000 records lists it in the same number of listing calls as one of 4,000,
///  which is the count this bound and not the folder sets;
///  the measurement and the arms are in
///  `doc/the-record-folder-one-pass-lists-a-bounded-window-and-later-passes-walk-the-rest-2026-12-06.md`.
pub const MOST_ENTRIES_READ: usize = 512;

/// The longest record one read takes.
const RECORD_LIMIT: u64 = SMALL_FILE_LIMIT;

/// What:
///  The holders one record file names:
///  their numbers and the identities it wrote for them.
/// Why:
///   A record that cannot be read names nobody,
///  and a line that is not one of the two kinds is dropped,
///  so a file a person edited decides nothing.
///  Both spellings a writer of this branch has used are read,
///  one space after the kind and two,
///  because a record of the two-space form is still on disk wherever
///  this branch has run and the writer wrote exactly that for a forwarded command's own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseRecord(text) // [[pid, identity], ...]
/// ```
fn holders_of(text: &str) -> Vec<(i64, String)> {
    let mut holders: Vec<(i64, String)> = Vec::new();
    for line in text.lines().skip(1) {
        // The kind and the rest of the line, with whatever spacing the writer used: the first form wrote two spaces
        //  after `self` (`self  <pid> <identity>`), and records of it are on disk wherever this branch has run.
        let Some((kind, rest)) = line.split_once(' ') else {
            continue;
        };
        if kind != SELF_KIND && kind != CHILD_KIND {
            continue;
        }
        let Some((pid, identity)) = rest.trim_start().split_once(' ') else {
            continue;
        };
        let (Ok(number), false) = (pid.trim().parse::<i64>(), identity.trim().is_empty()) else {
            continue;
        };
        holders.push((number, identity.trim().to_owned()));
    }
    return holders;
}

/// One record in a specific open directory.
struct HolderRecord {
    /// A single name from that directory's own listing.
    name: OsString,
    /// The file number at listing time distinguishes a replacement already at this name.
    inode: u64,
    /// A writer with no parseable line never enters the removal set.
    holders: Vec<(i64, String)>,
}

/// What:
///  Each holder named by the given entries,
///  with the file that names it,
///  in file-name order.
/// Why:
///  The initial listing and a later cleanup window use the same parser and the same holder checks.
///  A file still being written does not supply a holder and stays in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = names.sort().flatMap(readPlainHolderRecord);
/// ```
fn records_of(
    folder: &File,
    mut names: Vec<(OsString, u64)>,
) -> Vec<HolderRecord> {
    names.sort();
    let mut records: Vec<HolderRecord> = Vec::new();
    for (name, inode) in names {
        // This read stays under the same directory and never waits for a pipe or follows a link.
        let Ok(mut file) = open_entry_for_reading(folder, &name) else {
            continue;
        };
        let Ok(bytes) = read_entry_bytes(&mut file, RECORD_LIMIT) else {
            continue;
        };
        let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(bytes.as_slice());
        let holders: Vec<(i64, String)> = holders_of(text.as_ref());
        // A record that names nobody explains no lock, and it is also the state a writer leaves: `note` in
        //  `lock_holder_records.rs` creates a record with one exclusive create and writes its first line afterwards, so a
        //  start in another process reads a zero-length file there. The sweep removes what is in this picture and has no
        //  explainable holder, so a record kept here with nobody in it would be unlinked: the record of a holder that
        //  still runs would go, and the proof of that holder's lock could never come back. So the reading leaves it out.
        if !holders.is_empty() {
            records.push(HolderRecord {
                name,
                inode,
                holders,
            });
        }
    }
    return records;
}

/// What:
///  What a sweep of one group of records did.
///  `usize` is the unsigned count type of lengths,
///  not `u32`.
///  `Vec<String>` is a list of owned texts.
/// Why:
///  The sweep of the whole folder counts what went and tells a person which boots stand in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Swept = { removed: number; unjudged: string[] };
/// ```
pub struct Swept {
    /// How many records went.
    pub removed: usize,
    /// The boot of each record kept because no command can judge it,
    /// one entry per record.
    pub unjudged: Vec<String>,
}

/// What:
///  Every record one reading of this repository's record folder listed,
///  with the holders it names,
///  so one pass judges every lock of a Git directory against one picture of what the
///  commands of this repository started.
/// Why:
///  A pass judges every lock file it found and asks the same question of the same folder each time,
///  and a lookup that reads the whole folder per lock costs whatever the folder holds for every lock
///  (`abandoned_locks.rs`,
///  `clear_abandoned_locks`).
///  One read serves them all,
///  and every lock of the pass is judged against the same records,
///  so a record a sweep removes between two locks cannot make two locks of one pass disagree.
///  The folder is read once per pass even when it does not exist,
///  which is the one failed lookup a repository that holds no lock pays.
///  The read takes a window of the folder's names and not the whole folder,
///  and only a pass without a lock to judge resumes cleanup at its saved position,
///  because a pass that walked the whole folder cost a command whatever the folder held (issue 6923).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = RecordedHolders.read(commonDir); records.identitiesOf(42); records.provedGone(42);
/// ```
pub struct RecordedHolders {
    /// Hold this descriptor through cleanup so a rename cannot redirect a later removal.
    folder: Option<File>,
    /// Records with at least one holder in file-name order.
    records: Vec<HolderRecord>,
    /// The boots a person has said are over,
    /// read once with the records.
    ended: EndedBoots,
}

/// Builds the bounded reading of record files in a repository folder.
impl RecordedHolders {
    /// What:
    ///  A bounded reading anchored to the directory used for every later file operation.
    /// Why:
    ///  A link to another directory supplies no evidence.
    ///  A failed open cannot fall back to reading an unverified path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const folder = openFolderNoFollow(path); return {folder, records: readFrom(folder, purpose)};
    /// ```
    fn in_folder(
        common_dir: &Path,
        purpose: Reading,
    ) -> Self {
        let path = folder_of(common_dir);
        let ended: EndedBoots = EndedBoots::read(common_dir);
        let Ok(folder) = open_folder(path.as_path()) else {
            return Self {
                folder: None,
                records: Vec::new(),
                ended,
            };
        };
        let names = listed_records(&folder, MOST_ENTRIES_READ, purpose).unwrap_or_default();
        let records = records_of(&folder, names);
        return Self {
            folder: Some(folder),
            records,
            ended,
        };
    }

    /// What:
    ///  The records among `names` of the open record folder `folder`,
    ///  each name with the file number the listing gave.
    ///  `File` is an open handle that this value now owns.
    /// Why:
    ///  A sweep of the whole folder lists it itself,
    ///  a slice at a time,
    ///  and must judge and remove exactly as a command's pass does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const records = RecordedHolders.ofNames(commonDir, folder, names);
    /// ```
    pub fn of_names(
        common_dir: &Path,
        folder: File,
        names: Vec<(OsString, u64)>,
    ) -> Self {
        let records = records_of(&folder, names);
        return Self {
            folder: Some(folder),
            records,
            ended: EndedBoots::read(common_dir),
        };
    }

    /// What:
    ///  The first reading of `common_dir` for a lock decision.
    /// Why:
    ///  Every judgement of one pass takes this value,
    ///  so the folder is read once and every lock meets the same records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// RecordedHolders.read(commonDir); // { records: [...] }
    /// ```
    pub fn read(common_dir: &Path) -> Self {
        return Self::in_folder(common_dir, Reading::LockProof);
    }

    /// What:
    ///  A bounded reading for a pass that found no Git lock to judge.
    /// Why:
    ///  The saved position can move cleanup beyond a full page of retained records.
    ///  It must never decide what a lock proof sees,
    ///  even if another process writes it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const records = RecordedHolders.forCleanupOnly(commonDir);
    /// ```
    pub fn for_cleanup_only(common_dir: &Path) -> Self {
        return Self::in_folder(common_dir, Reading::Cleanup);
    }

    /// What:
    ///  Every identity these records name for `pid`,
    ///  in file-name order.
    /// Why:
    ///  Two records may name one number:
    ///  the process that had it before,
    ///  and a later one after a reuse,
    ///  and a caller deciding a lock judges them all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// records.identitiesOf(42); // ['linux:1234#…', …]
    /// ```
    pub fn identities_of(
        &self,
        pid: i64,
    ) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        for record in &self.records {
            for (holder, identity) in &record.holders {
                if *holder == pid && !found.contains(identity) {
                    found.push(identity.clone());
                }
            }
        }
        return found;
    }

    /// What:
    ///  `proved_gone_writer`'s answer from these records,
    ///  which asks the process table now.
    /// Why:
    ///  The proof is one rule,
    ///  and a pass that judged two locks at two instants must still read the process table at each of them:
    ///  a number that was free for the first lock may be taken when the second is judged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// records.provedGone(42); // 'linux:1234#…' | undefined
    /// ```
    pub fn proved_gone(
        &self,
        pid: i64,
    ) -> Option<String> {
        return proved_gone_among(self.identities_of(pid).as_slice(), pid, &self.ended);
    }

    /// What:
    ///  Remove every record of this reading whose holders are all gone
    ///  and whose numbers no standing lock of the repository names.
    /// Why:
    ///  The sweep is the pass's last step,
    ///  and it decides from the picture the pass judged its locks against,
    ///  so it cannot remove a record a lock of that same pass still needs.
    ///  A live or unknown holder stays even when the next cleanup advances beyond its record.
    ///  Two commands sweeping at once remove the same litter harmlessly,
    ///  and nothing here writes a name down,
    ///  so no pass holds a lock over the folder.
    ///  The answer is how many records went.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// records.sweep(pidsInUse);
    /// ```
    pub fn sweep(
        &self,
        pids_in_use: &[i64],
    ) -> usize {
        let mut removed: usize = 0;
        let Some(folder) = self.folder.as_ref() else {
            return removed;
        };
        for record in &self.records {
            let mut explainable: bool = false;
            for (pid, identity) in &record.holders {
                if pids_in_use.contains(pid)
                    || self.ended.state_of(*pid, identity) != HolderState::Gone
                {
                    explainable = true;
                    break;
                }
            }
            if explainable {
                continue;
            }
            if removed_if_unchanged(folder, record) {
                removed += 1;
            }
        }
        return removed;
    }

    /// What:
    ///  `sweep` for a sweep of the whole folder,
    ///  which also names the boot of each record no command can judge.
    ///  `Option<&[i64]>` is the borrowed list of numbers beside locks,
    ///  or `None` where not every lock could be looked for,
    ///  which removes nothing.
    /// Why:
    ///  A person can only say that a boot is over when told which boots stand in the way,
    ///  and both answers need the same question about each holder.
    ///  Asked once,
    ///  it reads the process table once a holder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// records.sweepNamingUnjudgedBoots(pidsInUse); // { removed: 3, unjudged: ['9f…'] }
    /// ```
    pub fn sweep_naming_unjudged_boots(
        &self,
        pids_in_use: Option<&[i64]>,
    ) -> Swept {
        // What: `Vec::new()` is an empty list inside the answer; `mut` lets both fields change.
        // Why:  The loop counts into it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const swept = { removed: 0, unjudged: [] as string[] };
        // ```
        let mut swept: Swept = Swept {
            removed: 0,
            unjudged: Vec::new(),
        };
        for record in &self.records {
            // What: `.is_none()` asks whether no list of numbers came.
            // Why:  Without one, every record stays.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let kept = pidsInUse === undefined;
            // ```
            let mut kept: bool = pids_in_use.is_none();
            // What: `Option<&str>` is a borrowed text or nothing.
            // Why:  A record counts once, under the first boot that keeps it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let boot: string | undefined;
            // ```
            let mut boot: Option<&str> = None;
            for (pid, identity) in &record.holders {
                let state: HolderState = self.ended.state_of(*pid, identity);
                // What: `.is_some_and(..)` is true when there is a list and the closure is true of it;
                //       `|numbers| numbers.contains(pid)` is `numbers => numbers.includes(pid)`.
                // Why:  A holder not proved gone, or a number beside a lock, keeps the record.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // kept ||= state !== 'gone' || (pidsInUse?.includes(pid) ?? false);
                // ```
                if state != HolderState::Gone
                    || pids_in_use.is_some_and(|numbers| return numbers.contains(pid))
                {
                    kept = true;
                }
                if state == HolderState::Unknown && boot.is_none() {
                    boot = split_identity(identity).boot;
                }
                // Nothing a further holder says would change either answer.
                if kept && boot.is_some() {
                    break;
                }
            }
            // What: `if let Some(..)` runs only when a boot was found; `.to_owned()` copies the borrowed text.
            // Why:  The answer outlives these records.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (boot !== undefined) swept.unjudged.push(boot);
            // ```
            if let Some(found) = boot {
                swept.unjudged.push(found.to_owned());
            }
            // What: `let Some(..) = .. && ..` takes the open folder and then asks the two conditions.
            // Why:  Only a record nothing keeps goes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (folder && !kept && removedIfUnchanged(folder, record)) swept.removed += 1;
            // ```
            if let Some(folder) = self.folder.as_ref()
                && !kept
                && removed_if_unchanged(folder, record)
            {
                swept.removed += 1;
            }
        }
        return swept;
    }
}

/// What:
///  Remove the file of `record` from `folder` when it is still the file that was read,
///  and say whether it went.
/// Why:
///  The file may have been replaced since the reading,
///  and an uncertain or changed name stays.
///  A process could still replace the same name between this check and the removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removedIfUnchanged(folder: FileHandle, record: HolderRecord): boolean
/// ```
fn removed_if_unchanged(
    folder: &File,
    record: &HolderRecord,
) -> bool {
    // What: `let Ok(..) else` leaves on a failure; `statat` looks at a name inside the open folder.
    // Why:  A name that cannot be looked at stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current; try { current = lstatSync(join(folder, record.name)); } catch { return false; }
    // ```
    let Ok(current) = statat(folder, &record.name, AtFlags::SYMLINK_NOFOLLOW) else {
        return false;
    };
    return current.st_ino == record.inode
        && FileType::from_raw_mode(current.st_mode) == FileType::RegularFile
        && remove_entry(folder, &record.name).is_ok();
}

/// What:
///  Every identity the records of this repository name for `pid`,
///  in file-name order.
/// Why:
///   Two records may name one number:
///  the process that had it before,
///  and a later one after a reuse.
///  A caller deciding a lock judges them all,
///  because the first one found is not the only fact about the number.
///  A pass over many locks asks `RecordedHolders` instead,
///  because this call reads one window of the folder and a pass reads it once for every lock.
///  A record of a folder larger than one window that this call does not list names nobody here,
///  and an empty answer is what keeps a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identities = recordedIdentities(commonDir, pid); // ['linux:1234#…', …]
/// ```
pub fn identities_recorded(
    common_dir: &Path,
    pid: i64,
) -> Vec<String> {
    return RecordedHolders::read(common_dir).identities_of(pid);
}

/// What:
///  The identity a record names for `pid`,
///  when the writer of a lock whose PID file names `pid` is proved gone.
/// Why:
///  This is the whole proof of `abandoned_lock_proving.rs`,
///  and it is a proof about the writer of the PID file,
/// not about the number:
///
///  - a live process with that number keeps the lock,
///    whatever the records say.
///    Its birth either is a recorded one (then it is the recorded process,
///    and it runs),
///    or it is not (then the number was reused,
///    and the PID file cannot tell a live Git writer from a later program with that number).
///    A process table read that fails answers the same way:
///    keep.
///  - with the number free,
///    every record naming it must judge `gone`:
///    a record of another boot is gone,
///    because a boot that ended ends every process in it;
///    a record of another PID namespace or another machine is unknown,
///    and one unknown record keeps the lock,
///    because a Git of that namespace or machine may be the writer.
///  - no record at all is unknown,
///    and keeps it.
///
///  A zombie holds no number here:
///  `process_birth_identity` answers nothing for a process in an exited state,
///  and a process that has exited cannot have written anything since.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = pidIsFree(pid) && recordedIdentities(commonDir, pid).every((id) => holderState([pid, id]) === 'gone');
/// ```
pub fn proved_gone_writer(
    common_dir: &Path,
    pid: i64,
) -> Option<String> {
    return RecordedHolders::read(common_dir).proved_gone(pid);
}

/// What:
///  `proved_gone_writer` for the identities one read of the records gave.
/// Why:
///  One rule decides,
///  and a pass that read the folder once asks it per lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// provedGoneAmong(identities, pid);
/// ```
fn proved_gone_among(
    identities: &[String],
    pid: i64,
    ended: &EndedBoots,
) -> Option<String> {
    if identities.is_empty() {
        return None;
    }
    // A number a process has now is no proof of anything: it may be the recorded process that runs, or a later program
    //  that reused the number and wrote this very PID file. Either way the lock stays.
    match process_birth_identity(pid) {
        Ok(None) => {}
        Ok(Some(_live)) => return None,
        Err(_unreadable) => return None,
    }
    // Every record for the number must be a process that has ended: one of this boot, PID namespace and machine, or one
    //  of a boot that is over.
    for identity in identities {
        if ended.state_of(pid, identity) != HolderState::Gone {
            return None;
        }
    }
    return identities.first().cloned();
}

/// What:
///  Remove every record one reading of the folder gives whose holders are all gone
///  and whose numbers no standing lock of the repository names.
/// Why:
///   A record is the proof a lock's holder is gone,
///  so it stays exactly as long as it can explain a lock;
///  a record whose commands are over and whose numbers stand beside no lock is litter.
///  Nothing here waits,
///  nothing is renamed,
///  and the reading writes no name down,
///  so two commands sweeping at once remove the same litter harmlessly
///  and no pass holds a lock over the folder.
///  A folder that holds more records than one reading lists loses a reading's worth per pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [file, holders] of records) if (holders.every(dead) && !holders.some(inUse)) rm(file)
/// ```
pub fn sweep(
    common_dir: &Path,
    pids_in_use: &[i64],
) {
    if pids_in_use.is_empty() {
        RecordedHolders::for_cleanup_only(common_dir).sweep(pids_in_use);
    } else {
        RecordedHolders::read(common_dir).sweep(pids_in_use);
    }
}

/// What:
///  The words for one recorded holder that is gone,
///  in the person's terms.
/// Why:
///   The diagnostic names what was read and what it proved,
///  and nothing more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `PID ${pid}, which the record this repository's commands wrote names with a birth identity this boot no longer has`
/// ```
pub fn gone_holder_words(pid: i64) -> String {
    return format!(
        "PID {pid}, which a record this repository's own commands wrote names by a birth identity that this boot, this process table and this machine no longer have"
    );
}
