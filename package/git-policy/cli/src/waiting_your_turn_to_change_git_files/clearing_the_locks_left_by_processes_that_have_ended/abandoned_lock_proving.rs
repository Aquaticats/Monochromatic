//! What:
//!  The proof that one Git lock file is abandoned,
//!  and the one removal that acts on it.
//! Why:
//!  A lock whose holder is proven gone protects nothing,
//!  and the command that meets it must go on instead of waiting a minute and giving up.
//!  The proof is about the writer of the lock's PID file,
//!  never about the number alone (`lock_holder_record_reads.rs`,
//! `proved_gone_writer`):
//!  no live process may have the number the PID file names,
//!  and every record of this repository naming that number must be a process of this boot,
//!  this PID namespace and this machine that has ended.
//!  The PID file is bound to this lock by one of two readings,
//!  and nothing weaker (`evidence_of_the_pid_file`):
//!  born strictly after the lock,
//!  which is Git's own order,
//!  or carrying the lock's own birth stamp beside a record of this repository naming that number.
//!  One stamp is the state this volume gives two files one Git writes microseconds apart,
//!  so it is what a kill leaves here,
//!  and the two times alone prove nothing there:
//!  an equal time is never read as "later",
//!  which is what the reference-lock judgement does with it as well
//!  (`stale_ref_lock_judge.rs`,
//! `pid_file_standing`,
//!  and a review of `d189162e3e`).
//!  What decides the equal stamp is the same record the third fact reads,
//!  so a lock no record explains keeps the caution the equal stamp is for.
//!  A file system that records no birth time proves no order at all and keeps the lock.
//!  What each way the facts can disagree does here:
//!
//!  - a lock whose PID file carries its own birth stamp and which no record explains:
//!    nothing shows the file was written for this lock,
//!    so it stays.
//!  - a number used again:
//!    a live process has it,
//!    so the lock stays.
//!    Nothing tells the live Git that wrote the PID file from a later program that only has its number.
//!  - two records for one number:
//!    all of them must be gone.
//!    One record of another boot,
//!    namespace or machine keeps the lock.
//!  - a record written after the lock:
//!    it names a later process's birth,
//!    so the number is live or the record is another machine's,
//!    and the lock stays either way.
//!  - a lock made by a process that then became another program:
//!    the same number and the same birth,
//!    alive,
//!    so it stays.
//!  - a holder in another PID namespace or on another machine:
//!    its record judges unknown,
//!    so the lock stays.
//!  - a record whose parts are not the kinds of text a writer of this release leaves
//!    (the boot left out because it could not be read,
//!    a boot with the kernel's dashes,
//!    or a machine part with nothing in it):
//!    each part after the birth stands in its own place,
//!    so a text whose parts cannot be told apart judges unknown,
//!    and the lock stays.
//!  - the wrapper's own forwarded command:
//!    its `self` record carries the birth the exec'd Git keeps,
//!    so it stays.
//!  - a zombie,
//!    or a process that ended:
//!    it has no birth to compare,
//!    and it cannot have written anything since,
//!    so the record's judgement decides.
//!
//!  No time decides anything,
//!  so a correction of the clock moves no verdict.
//!  Four further facts must hold before the file goes,
//!  and each one is a way a live writer could still be inside it:
//!  no readable process has it open (a complete scan of this account),
//!  the name still refers to the very file that was opened and judged,
//!  the file system is one of this machine's (a file system another machine writes holds a Git whose
//!  numbers mean nothing here),
//!  and this process holds no descriptor on it but the one it is judging.
//!  Two commands that meet the same abandoned lock cannot both remove it and then both take it:
//!  each takes an exclusive `flock` of the lock file before its last look,
//!  so exactly one of them reaches the removal,
//!  and the one that does removes a file whose name it has just seen again and whose holder it has just proved gone;
//!  taking the lock afterwards is Git's own exclusive creation,
//!  so no second writer can take one that a first has taken.
//!  A lock carrying the commit service's marker is not judged by that proof:
//!  it is handed to the service's own reclaimer,
//!  which reads the marker's holder and takes its claim on the file
//!  (`service_index_reclaim.rs`,
//!  `StaleMark::HolderIsGone`).
//!  Nothing is restored after the removal,
//!  because there is nothing of the repository's to restore:
//!  every Git lock is a new file that Git fills and renames over its target,
//!  so a lock that never reached its rename holds only the dead holder's unfinished copy of the index,
//!  the reference list,
//!  `HEAD` or the shallow file,
//!  and the file that is really there is the one the repository had before.
//!
//! Every name the pass reads may have been made by another program,
//! and each read is opened so that a name of the wrong kind cannot hold it:
//!
//!  - the lock and its PID file:
//!    `symlink_metadata` for their identity and their times,
//!    which opens nothing and cannot wait;
//!  - the lock's bytes:
//!    `open_to_judge`,
//!    with `O_NOFOLLOW`,
//!    `O_NONBLOCK` and `O_CLOEXEC`,
//!    so a link is not followed and a pipe is never waited on;
//!  - the PID file's contents:
//!    `plain_file::read_plain_file`,
//!    which refuses anything but a plain file
//!    and bounds what it reads (`stopped_git_locks.rs`,
//!    `pid_file_contents`);
//!  - a record's bytes:
//!    `plain_file::read_plain_file`,
//!    the same way;
//!  - the marker inside a lock:
//!    the descriptor the lock was opened with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! clearOne({ lock, commonDir }); // { lock, pid, evidence } | undefined
//! ```

/// One file call of a removal handed to the blocking pool,
///  so a disk that makes it wait holds no worker of the runtime.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget;
/// The commit service's marker,
/// whose locks belong to the landing's own reclaimer.
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::marker_of_file;
/// The platform whose scans and placements this process uses.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::SYSTEM;
/// The open that never waits,
/// the comparison of one file with the name it was reached by,
/// and the service's reclaimer.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::removing_a_stale_index_lock::{
    Reclaimed,
    StaleMark,
    open_to_judge,
    reclaim_if,
    same_file,
};
/// The scan of the processes that hold one file open,
/// which the proof is answered from where the kernel offers no lease.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_scan_evidence::HolderEvidence;
/// The lock's metadata and its identity without following a link.
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::read_lock_metadata;
#[cfg(not(target_os = "linux"))]
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence_holder_scans::the_bounded_holder_scan_where_only_a_writer_counts;
/// The one reason a removal may act through:
/// another account owns the process whose descriptors the kernel refused.
#[cfg(not(target_os = "linux"))]
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::index_lock_holders_accounts::OTHER_ACCOUNTS_PROCESS_REASON;
/// The proof a record of this repository gives about the writer of a PID file,
/// and the one read of every record of the repository a pass judges its locks against.
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_record_reads::RecordedHolders;
/// How a lock's PID file is read and judged,
/// and the file systems a lock of this machine sits on.
use crate::running_the_real_git_program::clearing_leftover_reference_locks::judging_one_reference_lock::Judge;
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_judge_limits::LOCAL_FILE_SYSTEMS;
/// The name a lock's PID file has,
/// and the read of it this proof holds.
use crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_names::{
    pid_file_beside,
    pid_file_contents,
    pid_named_in,
};
/// How the file system holding a lock is looked at.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::read_mount_facts;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// The instant after the abandoned lock was unlinked and before its PID file is,
///  where a control acts as a Git that takes the freed name.
pub(crate) const UNLINKED_THE_LOCK: &str = "abandoned-lock-unlinked";

/// How long a command that met another command's removal of the same lock waits for it to finish.
/// Exempt from a citation under `LQM` (class:
/// pacing of a removal):
/// the holder works for the microseconds between its last look and its unlink,
/// and nothing else in the repository ever takes this advisory lock.
const REMOVAL_CLAIM_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

/// The pause between two attempts at the removal's claim.
const REMOVAL_CLAIM_PAUSE: std::time::Duration = std::time::Duration::from_millis(2);

/// What:
///  One lock this pass removed,
///  and the evidence it acted on.
/// Why:
///  The caller tells the person one line per removal,
///  and the sweep of the records needs the numbers that stood beside a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Clearance = { lock: string; pid: number; evidence: 'pid-file' | 'service-marker' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Clearance {
    /// The lock file that was removed.
    pub lock: PathBuf,
    /// The number the removal acted on:
    /// the PID file's,
    /// or the number the service's marker named.
    pub pid: i64,
    /// What named that number,
    ///  which the line for the person says.
    pub evidence: Evidence,
}

/// What:
///  The evidence a removal acted on,
///  in the terms the person reads.
/// Why:
///   A lock's PID file is one fact,
///  the same file at the same birth stamp as the lock is another,
///  and the commit service's marker is a third:
///  the line must say which of them named the holder,
///  or it describes a file that does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Evidence = 'pid-file' | 'pid-file-at-the-lock-s-stamp' | 'service-marker';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Evidence {
    /// The lock's own PID file,
    ///  written because `core.lockfilePid` is on,
    ///  and born strictly after the lock,
    ///  so its order names this lock's holder.
    PidFile,
    /// The lock's own PID file at the lock's own birth stamp,
    ///  so the two times prove no order,
    ///  and the record of this repository's commands is what proves the number's process gone.
    PidFileAtTheLocksStamp,
    /// The commit service's marker,
    ///  which the service itself wrote into the lock.
    ServiceMarker,
}

/// What:
///  Remove the lock at `lock` when the writer of its PID file is proved gone,
///  and report what was acted on.
/// Why:
///   One function decides,
///  so every command that meets a lock decides by one proof and one sequence,
///  and a control can drive the proof without a repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearOne({ lock, commonDir }): Clearance | undefined;
/// ```
pub fn clear_one(
    lock: &Path,
    common_dir: &Path,
) -> Option<Clearance> {
    return clear_one_against(lock, &RecordedHolders::read(common_dir));
}

/// What:
///  `clear_one` for a pass that has already read the records of `common_dir`.
/// Why:
///  One pass judges every lock file of a Git directory,
///  so reading the folder of records once per lock costs whatever the folder holds for each of them
///  (`abandoned_locks.rs`,
///  `clear_abandoned_locks`),
///  and a start that costs more the more files a repository holds is the defect the reading exists to remove.
///  Whether the number is free is asked of the process table per lock,
///  so one pass cannot prove one number free and another lock's holder alive from one stale answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearOneAgainst(lock, records): Clearance | undefined;
/// ```
pub(crate) fn clear_one_against(
    lock: &Path,
    records: &RecordedHolders,
) -> Option<Clearance> {
    // Judged by its metadata alone: this process holds no descriptor on the file while the scan looks for a holder, so a
    //  second command's own look is not mistaken for a live writer holding the lock.
    let judged = read_lock_metadata(lock).ok()??;
    if !sits_on_this_machine(lock) {
        return None;
    }
    if let Some(marked) = marker_of(lock) {
        // The service's own reclaimer judges its marker, holds its claim on the file, and removes it only once the holder the
        //  marker names is gone.
        return match reclaim_if(&SYSTEM, lock, StaleMark::HolderIsGone) {
            Reclaimed::Removed => {
                let pid: i64 = match marked.holder {
                    Some((number, _identity)) => number,
                    None => 0,
                };
                Some(Clearance {
                    lock: lock.to_path_buf(),
                    pid,
                    evidence: Evidence::ServiceMarker,
                })
            }
            _ => None,
        };
    }
    let born: Option<std::time::SystemTime> = born_of(lock);
    // A first PID file equal to the lock's own stamp is this lock's holder as well: an earlier holder's file is strictly
    //  earlier than a lock a later holder made, and nothing but a Git killed between its lock and its PID file leaves the two
    //  the same file's two births apart (see `evidence_of_the_pid_file`).
    let (pid, evidence): (i64, Evidence) = evidence_of_the_pid_file(lock, born, records)?;
    // The writer of this PID file must be proved gone. A number a live process has now is no proof of anything.
    records.proved_gone(pid)?;
    // Nothing may be able to write into the file when its name goes:
    //  the kernel's read lease is refused while any program has it open for writing,
    //  and the scan of a platform without leases is the whole answer there.
    let proof: ProofNothingCanWrite = nothing_can_write_into(lock, judged.device, judged.inode)?;
    let file: std::fs::File = open_to_judge(lock).ok()?;
    if !claim_the_removal(&file) {
        return None;
    }
    // The last looks before the removal: the name still refers to the very file that was judged, nothing wrote into it while
    //  the removal claimed it, and the PID file still names the number the record explained.
    let after: crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::LockMetadata = read_lock_metadata(lock).ok()??;
    if after.device != judged.device
        || after.inode != judged.inode
        || after.ctime_ms != judged.ctime_ms
    {
        return None;
    }
    if !same_file(lock, &file).unwrap_or(false) || marker_of_file(&file).is_some() {
        return None;
    }
    let pid_file: PathBuf = pid_file_beside(lock);
    // The contents the PID file has when it is judged, byte for byte, and the number they name. One read gives both, and
    //  the removal holds it until its last look, where the file is unlinked only if these very bytes are still there.
    let judged_contents: Vec<u8> = pid_file_contents(pid_file.as_path())?;
    if pid_named_in(judged_contents.as_slice()) != Some(i32::try_from(pid).ok()?) {
        return None;
    }
    let pid_file_judged: Option<crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::LockMetadata> =
        pid_file_metadata(pid_file.as_path());
    std::fs::remove_file(lock).ok()?;
    // A control reaches here to act as a Git that takes the freed name at this instant.
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach(UNLINKED_THE_LOCK);
    // The contents are read again here, after the lock's name has gone, because the device, the inode and the change time
    //  are not enough on their own: a program that takes the freed lock and writes over the judged PID file truncates that
    //  very file, so its device, inode and millisecond change time can all be the judged ones and only the contents tell it
    //  apart (gitbutlerapp/grit does exactly that: `write_lock_pid_file` opens with create and truncate, called from
    //  `IndexLockFile::acquire` after the lock was taken). It compares the file's contents byte for byte with the contents it
    //  judged, and the one case left open is a program that writes the very same bytes back, and the instant between the last
    //  read and the unlink. The read is the bounded one `pid_file_contents` makes of a file that holds `pid <number>`.
    let still_the_judged_contents: bool =
        matches!(pid_file_contents(pid_file.as_path()), Some(later) if later == judged_contents);
    // The PID file goes with the lock it belongs to only when it is still the very file that was judged: its device,
    //  inode and change time as read before the unlink, and the contents it held. Git's own PID file cannot stand at that
    //  name while the judged one does, because it creates `<name>~pid.lock` with `O_EXCL` and writes none when that is
    //  refused (`lockfile.c`, `create_lock_pid_file`, Git 2.56.1), so a Git that takes the freed name has none of its own
    //  to lose. A program that writes other bytes there is kept, and one that writes the very same bytes back is not told
    //  apart: the file is gone then, and it names the holder that was just proved gone
    //  (issue 6342, `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`, cause L).
    if let Some(judged_pid_file) = pid_file_judged
        && still_the_judged_contents
        && matches!(pid_file_metadata(pid_file.as_path()), Some(still) if still.device == judged_pid_file.device && still.inode == judged_pid_file.inode && still.ctime_ms == judged_pid_file.ctime_ms)
    {
        let _removed = std::fs::remove_file(pid_file.as_path());
    }
    // The lease, where this platform offers one, is released only now: both names are gone.
    drop(proof);
    return Some(Clearance {
        lock: lock.to_path_buf(),
        pid,
        evidence,
    });
}

/// What:
///  The number the PID file beside `lock` names,
///  and the evidence that names it,
///  where this lock's own holder is what it names.
/// Why:
///  Two readings of one file bind a number to a lock,
///  and only these two do:
///
///  - born strictly after the lock.
///    Git creates its PID file after it took the lock,
///    so a file born later is this lock's,
///    and one born strictly earlier is an earlier holder's
///    (`Judge::pid_file_state`,
///    `PidFile::Names`,
///    `PidFile::Older`).
///  - the same birth stamp as the lock,
///    under a record of this repository's own commands.
///    A file system may record births in ticks coarse enough that the two files one Git writes microseconds apart
///    share one,
///    and this volume is one of them:
///    measured 2026-11-30,
///    eight files made one after another carry one birth stamp,
///    and a Git killed while it holds a lock leaves its lock and its PID file equal.
///    From the two times alone that state proves nothing,
///    because an editor's live commit and a killed Git's leftover look the same there,
///    which is what the equal-birth caution exists for (a review of `d189162e3e`).
///    The record settles it:
///    a command of this repository writes down every Git it starts and the birth identity it started,
///    before that Git can take a lock,
///    and its own line names the process that replaced it when it handed itself to real Git
///    (`lock_holder_records.rs`).
///    So a record naming this number proves the PID file beside this lock was written for it,
///    and a lock no such record explains keeps the old caution and stays.
///    An earlier holder's file cannot carry a lock's own stamp,
///    because a lock born later than that file is later than it by the whole life of the lock it held.
///
///  A time the file system does not record proves neither order,
///  and so does a lock that could not be looked at,
///  and both name nobody here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// evidenceOfThePidFile(lock, born, records) // [pid, 'pid-file'] | [pid, 'pid-file-at-the-locks-stamp'] | undefined
/// ```
fn evidence_of_the_pid_file(
    lock: &Path,
    born: Option<std::time::SystemTime>,
    records: &RecordedHolders,
) -> Option<(i64, Evidence)> {
    return match Judge::pid_file_state(lock, born) {
        crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_found::PidFile::Names(pid) => Some((pid, Evidence::PidFile)),
        crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_found::PidFile::Unproven(pid)
            if born.is_some()
                && born_of(pid_file_beside(lock).as_path()) == born
                && !records.identities_of(pid).is_empty() =>
        {
            Some((pid, Evidence::PidFileAtTheLocksStamp))
        }
        _ => None,
    };
}

/// What:
///  The metadata of the PID file beside `lock`,
///  with a control's arm answering when it names that path.
/// Why:
///  The removal reads this file twice,
///  once before the lock's name goes and once at its last look,
///  and a control that makes one term of the comparison differ does it by answering here,
///  so the two reads and nothing else about the file change
///  (`lock_metadata_arm.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judged = pidFileMetadata(pidFile); // the arm's term changed on the later read
/// ```
fn pid_file_metadata(pid_file: &Path) -> Option<crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::LockMetadata>{
    let found: Option<crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::LockMetadata> =
        read_lock_metadata(pid_file).ok().flatten();
    #[cfg(test)]
    return crate::waiting_your_turn_to_change_git_files::clearing_the_locks_left_by_processes_that_have_ended::lock_metadata_arm::armed(pid_file, found);
    #[cfg(not(test))]
    return found;
}

/// What:
///  The service's marker in the file at `lock`,
///  read and closed at once,
///  so the judgement holds no descriptor while it looks for a holder.
/// Why:
///  The marker is the one fact that needs the file's bytes before the scan,
///  and a descriptor of this process on the lock would make the scan refuse its own removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const marked = markerOf(lock); // opened, read, closed
/// ```
fn marker_of(lock: &Path) -> Option<crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::Marked>{
    let file: std::fs::File = open_to_judge(lock).ok()?;
    return marker_of_file(&file);
}

/// What:
///  When the file at `path` was created,
///  where this file system records that.
/// Why:
///  Git creates a lock's PID file after the lock itself,
///  so the two times are what tells this lock's holder from an earlier one's,
///  and a time this file system does not record,
///  or one both files share,
///  proves neither order
///  (`lock_birth_times.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// statSync(path).birthtimeMs
/// ```
fn born_of(path: &Path) -> Option<std::time::SystemTime> {
    return crate::running_the_real_git_program::clearing_leftover_reference_locks::lock_birth_times::birth_time_of(path);
}

/// What:
///  Whether the file system holding `lock` is one of this machine's.
/// Why:
///  A lock on a network or user-space file system can be written by a Git on another machine,
///  whose process numbers mean nothing here,
///  so nothing is cleared there and the lock is reported as it is today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const local = LOCAL_FILE_SYSTEMS.includes(readMountFacts(path).filesystemType);
/// ```
fn sits_on_this_machine(lock: &Path) -> bool {
    let Ok(Some(facts)) = read_mount_facts(lock) else {
        return false;
    };
    return LOCAL_FILE_SYSTEMS.contains(&facts.filesystem_type.as_str());
}

/// What:
///  Whether this process now holds the exclusive `flock` of the lock file,
///  which is what keeps two commands from removing the same lock.
/// Why:
///  An advisory lock covers the smallest unit that matters here,
/// the one lock file,
///  and it is held for the moment between the last look and the removal.
///  The kernel gives it to one holder;
///  a second command waits for that holder,
/// bounded,
/// instead of running Git into the refusal it was about to remove.
///  When the holder is done the name is gone,
/// so the second command's own last look refuses the removal and it goes on with a clear repository.
///  A file system that has no `flock` gives an answer that is not a lock,
///  which leaves the file alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// flock(fd, LOCK_EX | LOCK_NB) === 0 // retried for at most REMOVAL_CLAIM_WAIT
/// ```
fn claim_the_removal(file: &std::fs::File) -> bool {
    use std::os::fd::AsRawFd as _;
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        // SAFETY: `flock` takes a descriptor of a file this function was given and a flag word, and touches no memory of this
        //  process. The descriptor stays open for as long as the file value lives, which is past the removal.
        let taken: libc::c_int =
            unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        if taken == 0 {
            return true;
        }
        let error: std::io::Error = std::io::Error::last_os_error();
        // Only a lock another command holds is worth waiting for; a file system without `flock` answers something else.
        if error.raw_os_error() != Some(libc::EWOULDBLOCK) || began.elapsed() >= REMOVAL_CLAIM_WAIT
        {
            return false;
        }
        std::thread::sleep(REMOVAL_CLAIM_PAUSE);
    }
}

/// What:
///  Whether a program holds the lock open for writing now,
///  which is what keeps a lock whose records prove its writer gone from being removed.
/// Why:
///  The person's line must say what actually stands in the way:
///  a writer the kernel refuses this command's lease is a live program at work,
///  and its own command ends by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aWriterHoldsItOpen(lock) // the lease was refused
/// ```
pub(crate) fn a_writer_holds_it_open(lock: &Path) -> bool {
    let Ok(Some(judged)) = read_lock_metadata(lock) else {
        return false;
    };
    return nothing_can_write_into(lock, judged.device, judged.inode).is_none();
}

/// What:
///  The proof that nothing but this command can write into one file,
///  held for as long as the name of that file is being removed.
/// Why:
///   Removing a file's last name loses whatever a program still holding it writes afterwards,
/// and a scan of `/proc` cannot read the descriptors of a program of this account that is not dumpable,
///  so such a program could hold the file and write into an inode no name reaches
///  (a Kimi K3.1 Pro audit of `0.6.1-alpha.12`,
/// its first finding).
/// A read lease is what the kernel refuses while any program has the file open for writing,
/// and one that is held keeps a later writer's open from reaching the file before the name goes,
///  so the kernel's answer is a proof the scan cannot give.
///  A file system that offers no leases answers nothing,
/// and the file is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProofNothingCanWrite = { lease?: Handle }; // dropped to let a later open through
/// ```
pub(crate) enum ProofNothingCanWrite {
    /// The open file whose read lease keeps a writer out until this is dropped.
    #[cfg(target_os = "linux")]
    KernelLease(std::fs::File),
    /// A scan that looked at every process this platform can read and found none holding the file,
    /// which is all a symbolic link's removal needs and all a platform without leases has.
    Scan,
}

impl ProofNothingCanWrite {
    /// What:
    ///  Remove the file this proof is about,
    ///  while the proof holds.
    /// Why:
    ///   The name goes while the lease keeps a writer out,
    /// and the lease is released only after the name is gone,
    ///  so no program can open the file between the proof and the removal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remove(aside) { const outcome = rm(aside); close(this.lease); return outcome; }
    /// ```
    pub(crate) fn remove(
        self,
        aside: &Path,
    ) -> std::io::Result<()> {
        let outcome: std::io::Result<()> = std::fs::remove_file(aside);
        #[cfg(target_os = "linux")]
        if let Self::KernelLease(lease) = self {
            // Closing the descriptor releases the lease; the name is already gone.
            drop(lease);
        }
        return outcome;
    }

    /// What:
    ///  Remove the file this proof is about,
    ///  as a job of the blocking pool,
    ///  with the proof held until the job's own end.
    /// Why:
    ///   A removal is a file call that can wait on a disk,
    /// so a step that runs on a task hands it to the pool,
    ///  and the lease travels into the job,
    ///  so it is released only once the name is gone.
    /// A refused thread answers an error,
    /// because the name may still be there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const outcome = await proof.removeOnTheBlockingPool(aside); // rm(aside) with this.lease held in the job
    /// ```
    pub(crate) async fn remove_on_the_blocking_pool(
        self,
        aside: &Path,
    ) -> std::io::Result<()> {
        let named: PathBuf = aside.to_path_buf();
        return match run_blocking_job_within_the_budget(move || return self.remove(named.as_path()))
            .await
        {
            Ok(outcome) => outcome,
            // The system gave the pool no thread: the name was not removed here, and the queued job may remove it later.
            Err(refused) => Err(std::io::Error::other(refused.to_string())),
        };
    }
}

/// What:
///  Stop the kernel's lease-break notice from ending this command.
/// Why:
///   A program that opens a file this command holds a lease on makes the kernel send `SIGIO`,
/// whose default action is to terminate,
///  and this command asks for no asynchronous notification of its own:
/// the lease is taken to learn whether a writer holds the file and is released a step later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.once('SIGIO', () => {}); // the kernel's break notice says nothing this command waits for
/// ```
#[cfg(target_os = "linux")]
fn ignore_the_lease_break_notice() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(ignore_the_lease_break_notice_once);
}

/// What:
///  Ignore the kernel's lease-break notice,
///  which is the one step of `ignore_the_lease_break_notice`.
/// Why:
///  A once-guard takes a function rather than a closure that captures nothing;
/// the signal's disposition is the process's,
///  so one call is all it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ignoreOnce = () => { const previous = ignoreSignal('SIGIO'); };
/// ```
#[cfg(target_os = "linux")]
fn ignore_the_lease_break_notice_once() {
    // SAFETY: `signal` with `SIG_IGN` for a signal this process never asks to receive, and the call is made once.
    let _previous = unsafe { libc::signal(libc::SIGIO, libc::SIG_IGN) };
}

/// What:
///  The proof that nothing can write into one aside,
///  from the kernel where it offers leases and from the scan where it does not.
/// Why:
///   The kernel's answer covers a writer this command cannot inspect,
/// and a platform without leases has only the scan:
/// a file whose scan found a holder,
///  or was cut at its bound,
/// or could not list the processes,
/// has no proof and is kept.
///  A symbolic link is not opened for writing by anyone,
/// so the scan's answer is the whole of what a link's removal needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theProofThatNothingCanWriteInto = (aside, scanned) => lstat(aside).isSymbolicLink() ? (scanProved(scanned) ? { kind: 'scan' } : undefined) : leaseOrUndefined(aside);
/// ```
pub(crate) fn the_proof_that_nothing_can_write_into(
    aside: &Path,
    scanned: &HolderEvidence,
) -> Option<ProofNothingCanWrite> {
    #[cfg(target_os = "linux")]
    {
        let _ = scanned;
        if matches!(std::fs::symlink_metadata(aside), Ok(found) if !found.file_type().is_file()) {
            return Some(ProofNothingCanWrite::Scan);
        }
        // A read lease, because the person may have made the file unwritable: it is refused while any program has the file open
        //  for writing, which is the only open that can change it, and it keeps a later writer out while the name goes.
        ignore_the_lease_break_notice();
        use std::os::fd::AsRawFd;
        let lease: std::fs::File = std::fs::File::open(aside).ok()?;
        // SAFETY: the descriptor is open for the call, and this command holds the only claim on it.
        let refused: libc::c_int =
            unsafe { libc::fcntl(lease.as_raw_fd(), libc::F_SETLEASE, libc::F_RDLCK) };
        if refused != 0 {
            return None;
        }
        return Some(ProofNothingCanWrite::KernelLease(lease));
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(target_os = "linux"))]
    {
        let _ = aside;
        // A process another account owns cannot write into a file of this account's, and the scan of a platform without leases
        //  cannot see its descriptors: those reasons are the limit a removal acts through.
        let unruled_out: bool = scanned
            .partial
            .iter()
            .any(|reason| !reason.starts_with(OTHER_ACCOUNTS_PROCESS_REASON));
        if scanned.holders.is_empty() && !unruled_out && !scanned.unresolved() {
            return Some(ProofNothingCanWrite::Scan);
        }
        return None;
    }
}

/// What:
///  The proof that nothing can write into the lock while its name is removed:
///  the kernel's own answer where it offers leases,
///  and the scan of every readable process where it does not.
/// Why:
///  A scan of `/proc` cannot read the descriptors of a program of this account that is not dumpable,
///  so a program that holds the lock open for writing could write into an inode no name reaches
///  (a Kimi K3.1 Pro audit of `0.6.1-alpha.12`,
/// its first finding).
///  A read lease is refused while any program has the file open for writing,
///  whatever account owns it and whether or not it is dumpable,
///  and holding it keeps a later writer out until the name is gone,
///  as the merge's asides are removed under the same proof.
///  A platform without leases has only the scan:
///  a file whose scan found a holder,
///  was cut at its bound,
///  or could not list the processes has no proof and is kept,
///  and another account's refusal is the one reason a removal acts through there,
///  because such a process cannot write into a file of this account's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proof = leaseOrScan(lock, scanned); // undefined keeps the lock
/// ```
fn nothing_can_write_into(
    lock: &Path,
    device: u64,
    inode: u64,
) -> Option<ProofNothingCanWrite> {
    #[cfg(target_os = "linux")]
    {
        let _ = (device, inode);
        return the_proof_that_nothing_can_write_into(lock, &empty_evidence());
    }
    #[cfg(not(target_os = "linux"))]
    {
        let scanned: HolderEvidence =
            the_bounded_holder_scan_where_only_a_writer_counts(lock, device, inode);
        if !scanned.holders.is_empty() || !scanned.unresolvable.is_empty() {
            return None;
        }
        for reason in &scanned.partial {
            if !reason.starts_with(OTHER_ACCOUNTS_PROCESS_REASON) {
                return None;
            }
        }
        return the_proof_that_nothing_can_write_into(lock, &scanned);
    }
}

/// What:
///  A scan's answer with nothing in it,
///  which the kernel's own proof needs and never reads.
/// Why:
///  The lease is the whole proof where it exists,
///  and saying so here is cheaper than a scan of the process table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const empty = { method: 'lease', holders: [], partial: [], unresolvable: [] };
/// ```
#[cfg(target_os = "linux")]
fn empty_evidence() -> monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_scan_evidence::HolderEvidence{
    return monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_scan_evidence::HolderEvidence {
        method: "lease",
        holders: Vec::new(),
        partial: Vec::new(),
        unresolvable: Vec::new(),
    };
}
