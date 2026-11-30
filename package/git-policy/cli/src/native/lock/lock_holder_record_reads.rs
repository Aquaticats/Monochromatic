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

/// The record files and their lines.
use crate::lock_holder_records::{
    CHILD_KIND,
    SELF_KIND,
    folder_of,
};
/// Reading a small file without following a link and without waiting on a pipe.
use crate::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// The one judgement of a holder the commit service's marker also uses.
use crate::process_identity::process_birth_identity;
use crate::service_index_identity::{
    HolderState,
    holder_state,
};
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// How many record files one lookup reads,
/// so a folder a broken command filled cannot hold a command.
const MOST_RECORDS: usize = 512;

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

/// What:
///  Every holder every record of the repository names,
///  each with the file that names it,
///  in file-name order and at most `MOST_RECORDS` files.
/// Why:
///   A lookup and a sweep ask the same question of the same files,
///  so they read them once through one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of readdirSync(folder).sort()) { holders.push(...parseRecord(name)) }
/// ```
fn every_holder(common_dir: &Path) -> Vec<(PathBuf, Vec<(i64, String)>)> {
    let folder: PathBuf = folder_of(common_dir);
    let Ok(entries) = std::fs::read_dir(folder.as_path()) else {
        return Vec::new();
    };
    let mut names: Vec<std::ffi::OsString> = Vec::new();
    for entry in entries.flatten() {
        let kind: Option<std::fs::FileType> = entry.file_type().ok();
        if matches!(kind, Some(found) if found.is_file()) {
            names.push(entry.file_name());
        }
    }
    names.sort();
    let mut records: Vec<(PathBuf, Vec<(i64, String)>)> = Vec::new();
    for name in names.into_iter().take(MOST_RECORDS) {
        let path: PathBuf = folder.join(name);
        // A record is read as a plain file: a pipe planted at its name would hold the reader, and the bound above says what one
        //  read may take.
        let Ok(bytes) = read_plain_file(path.as_path(), RECORD_LIMIT) else {
            continue;
        };
        let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(bytes.as_slice());
        let holders: Vec<(i64, String)> = holders_of(text.as_ref());
        if !holders.is_empty() {
            records.push((path, holders));
        }
    }
    return records;
}

/// What:
///  Every record of one repository, read once,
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = RecordedHolders.read(commonDir); records.identitiesOf(42); records.provedGone(42);
/// ```
pub(crate) struct RecordedHolders {
    /// Every record file with the holders it names,
    ///  in file-name order.
    records: Vec<(PathBuf, Vec<(i64, String)>)>,
}

impl RecordedHolders {
    /// What:
    ///  The records of `common_dir`, read once.
    /// Why:
    ///  Every judgement of one pass takes this value,
    ///  so the folder is read once and every lock meets the same records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// RecordedHolders.read(commonDir); // { records: [...] }
    /// ```
    pub(crate) fn read(common_dir: &Path) -> Self {
        return Self {
            records: every_holder(common_dir),
        };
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
    pub(crate) fn identities_of(
        &self,
        pid: i64,
    ) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        for (_, holders) in &self.records {
            for (holder, identity) in holders {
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
    pub(crate) fn proved_gone(
        &self,
        pid: i64,
    ) -> Option<String> {
        return proved_gone_among(self.identities_of(pid).as_slice(), pid);
    }

    /// What:
    ///  Remove every record whose holders are all gone
    ///  and whose numbers no standing lock of the repository names.
    /// Why:
    ///  The sweep is the pass's last step,
    ///  and it decides from the picture the pass judged its locks against,
    ///  so it cannot remove a record a lock of that same pass still needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// records.sweep(pidsInUse);
    /// ```
    pub(crate) fn sweep(
        &self,
        pids_in_use: &[i64],
    ) {
        for (path, holders) in &self.records {
            let mut explainable: bool = false;
            for (pid, identity) in holders {
                if pids_in_use.contains(pid)
                    || holder_state(Some(&(*pid, identity.clone()))) != HolderState::Gone
                {
                    explainable = true;
                    break;
                }
            }
            if explainable {
                continue;
            }
            let _removed = std::fs::remove_file(path.as_path());
        }
    }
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
///  because this call reads the whole folder.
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
///    and nothing tells the live Git that wrote the PID file from a later
///    program that merely has the number).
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
///  One rule decides, and a pass that read the folder once asks it per lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// provedGoneAmong(identities, pid);
/// ```
fn proved_gone_among(
    identities: &[String],
    pid: i64,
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
    // Every record for the number must be a process of this boot, this PID namespace and this machine that has ended.
    for identity in identities {
        if holder_state(Some(&(pid, identity.clone()))) != HolderState::Gone {
            return None;
        }
    }
    return identities.first().cloned();
}

/// What:
///  Remove every record whose holders are all gone
///  and whose numbers no standing lock of the repository names.
/// Why:
///   A record is the proof a lock's holder is gone,
///  so it stays exactly as long as it can explain a lock;
///  a record whose commands are over and whose numbers stand beside no lock is litter.
///  Nothing here waits and nothing is renamed over another file,
///  so two commands sweeping at once remove the same litter harmlessly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [file, holders] of records) if (holders.every(dead) && !holders.some(inUse)) rm(file)
/// ```
pub fn sweep(
    common_dir: &Path,
    pids_in_use: &[i64],
) {
    RecordedHolders::read(common_dir).sweep(pids_in_use);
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
