//! What:
//!  The reference locks that can refuse the branch write of a held commit,
//!  the ones still standing,
//!  and whether the write may be tried now.
//! Why:
//!   A live holder lets go within its step,
//!  so a landing waits for one and lands;
//!  a command that merely resumes a held commit does not wait at all,
//!  it looks once and says what stands.
//!  Only the locks that can refuse this write are asked for,
//!  so a lock of another reference never keeps a settlement from trying.
//!  It sits in a file of its own because the settlement was over the limit the repository linter enforces
//!  (`monochromatic-lint.config.jsonc`,
//!  `rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const locks = standingLocks(candidates); if (locks.length === 0) return { ready: true };
//! ```

use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::finding_reference_lock_files::{
    Candidate,
    locks_that_can_refuse_a_write,
};
use crate::running_the_real_git_program::clearing_leftover_reference_locks::judging_one_reference_lock::Judge;
use crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference;
use crate::the_background_commit_helper::landing_commits::service_land_reference_lock::{
    Waiting,
    wait_out_the_reference_locks_of,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::SYSTEM;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal::{
    remove_if_unowned,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::Unheld;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::kept_for_an_unseen_git_words;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::{
    PidFile,
    host_pid_process,
    read_pid_file_evidence,
};
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence_holder_scans::{
    the_bounded_holder_scan_where_only_a_writer_counts,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_git_writer_look::live_git_writer_in_repository;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_names::pid_file_beside;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Instant;

use crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing;

/// The Git directories whose reference locks can refuse a batch's branch write:
/// the common one holds the references,
/// and a linked worktree keeps its own `HEAD.lock` in its own Git directory.
fn lock_roots(held: &Held) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = vec![held.common_dir.clone()];
    if held.git_dir != held.common_dir {
        roots.push(held.git_dir.clone());
    }
    return roots;
}

/// The locks of `candidates` that stand now.
fn standing_locks(candidates: &[Candidate]) -> Vec<PathBuf> {
    let mut locks: Vec<PathBuf> = Vec::new();
    for candidate in candidates {
        if candidate.lock.symlink_metadata().is_ok() {
            locks.push(candidate.lock.clone());
        }
    }
    return locks;
}

/// What:
///  The locks that stand now and can refuse a held commit's own branch write,
///  the index lock the settlement installs its entries under included.
/// Why:
///   The service watches these files while the commit waits and tries the settlement again when one changes;
///  a lock of another reference is not in its way and is not one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// locksNow(held) // [indexLock, mainLock, ...]
/// ```
pub(crate) fn locks_now(held: &Held) -> Vec<PathBuf> {
    let mut locks: Vec<PathBuf> = Vec::new();
    let index_lock: PathBuf = lock_path_of(held.index.as_path());
    if index_lock.symlink_metadata().is_ok() {
        locks.push(index_lock);
    }
    let candidates: Vec<Candidate> = locks_that_can_refuse_a_write(
        lock_roots(held).as_slice(),
        held.reference.bytes(),
        kept_reference(held.seq).as_bytes(),
    );
    locks.extend(standing_locks(candidates.as_slice()));
    locks.sort();
    locks.dedup();
    return locks;
}

/// What:
///  Whether an earlier held commit of the same branch and worktree still waits for a lock.
/// Why:
///   A person who reads the answer of a held commit is told that it lands after the earlier one
///   only when that earlier held commit really stands in front of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterAnEarlier(held): boolean {
///   return list(held.gitDir).some((other) => other.seq < held.seq && sameBranch(other, held) && locksNow(other).length > 0);
/// }
/// ```
pub(crate) fn after_an_earlier(held: &Held) -> bool {
    let (records, _damaged) = list(held.git_dir.as_path());
    for earlier in records {
        if earlier.seq < held.seq
            && earlier.git_dir == held.git_dir
            && earlier.reference.bytes() == held.reference.bytes()
            && !locks_now(&earlier).is_empty()
        {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether the branch write may be tried now,
///  and the locks in its way when it may not.
/// Why:
///   A live holder lets go within its step,
///  so a landing waits for one and lands;
///  a command that merely resumes a held commit does not wait at all,
///  it looks once and says what stands.
///  Under `Clearing::Proved` this is the landing's own wait with no time left in it,
///  which judges every lock in its way once and clears the ones the proof reaches.
///  Only the locks that can refuse this write are asked for (`locks_that_can_refuse`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const locks = standingLocks(candidates); if (locks.length === 0) return { ready: true }; ... { ready: false, locks }
/// ```
/// One file's identity at a look.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct FileIdentity {
    /// The path that was looked at.
    pub(crate) path: PathBuf,
    /// The device the file sits on.
    pub(crate) device: u64,
    /// The inode of the file.
    pub(crate) inode: u64,
    /// The change time in seconds.
    pub(crate) ctime_s: i64,
    /// The change time's nanoseconds.
    pub(crate) ctime_ns: i64,
}

/// The process a lock's evidence named,
/// with the start that tells it from a reused number.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct HolderIdentity {
    /// The process number.
    pub(crate) pid: i64,
    /// The kernel's start ticks for that process,
    /// stable from one read to the next.
    pub(crate) start_ticks: i64,
}

/// What a look at a waiting held commit sees without running a settlement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct WaitingState {
    /// The locks that stand now.
    pub(crate) locks: Vec<PathBuf>,
    /// The locks and their pid files,
    /// with the identity of each file that exists.
    pub(crate) files: Vec<(PathBuf, Option<FileIdentity>)>,
    /// The live Git the pid files name,
    /// when one does.
    pub(crate) pid_holder: Option<HolderIdentity>,
}

fn file_identity(path: &Path) -> Option<FileIdentity> {
    let metadata: std::fs::Metadata = std::fs::symlink_metadata(path).ok()?;
    return Some(FileIdentity {
        path: path.to_path_buf(),
        device: metadata.dev(),
        inode: metadata.ino(),
        ctime_s: metadata.ctime(),
        ctime_ns: metadata.ctime_nsec(),
    });
}

fn start_ticks_of(pid: i64) -> Option<i64> {
    #[cfg(target_os = "linux")]
    {
        let path: PathBuf = PathBuf::from(format!("/proc/{pid}/stat"));
        let stat: String = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(path.as_path(), 4096).ok()?;
        let (state, ticks) = monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::when_a_process_started::parse_linux_stat(stat.as_str())?;
        if state == "Z" {
            return None;
        }
        return Some(ticks);
    }
    #[cfg(not(target_os = "linux"))]
    {
        return match monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::when_a_process_started::resolve_process_start(pid) {
            monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::when_a_process_started::ProcessStart::Running { started_at_ms, .. } => Some(started_at_ms.round() as i64),
            _ => None,
        };
    }
}

fn holder_of_pid(pid: i64) -> Option<HolderIdentity> {
    return Some(HolderIdentity {
        pid,
        start_ticks: start_ticks_of(pid)?,
    });
}

/// Whether `holder` still names the same running process.
pub(crate) fn holder_alive(holder: &HolderIdentity) -> bool {
    return start_ticks_of(holder.pid) == Some(holder.start_ticks);
}

/// The lock and pid-file paths of `held` that a waiting look compares.
fn watched_paths_of(held: &Held) -> Vec<PathBuf> {
    let index_lock: PathBuf = lock_path_of(held.index.as_path());
    let mut locks: Vec<PathBuf> = locks_now(held);
    if index_lock.symlink_metadata().is_ok() && !locks.contains(&index_lock) {
        locks.push(index_lock);
    }
    let mut paths: Vec<PathBuf> = Vec::new();
    for lock in &locks {
        if !paths.contains(lock) {
            paths.push(lock.clone());
        }
    }
    let mut pid_paths: Vec<PathBuf> = vec![lock_pid_path(held.index.as_path())];
    for lock in &locks {
        let pid_path: PathBuf = pid_file_beside(lock.as_path());
        if !pid_paths.contains(&pid_path) {
            pid_paths.push(pid_path);
        }
    }
    for pid_path in pid_paths {
        if !paths.contains(&pid_path) {
            paths.push(pid_path);
        }
    }
    return paths;
}

/// The live Git the pid files beside the locks name,
/// when one does.
pub(crate) fn pid_holder_of(held: &Held) -> Option<HolderIdentity> {
    let pid_paths: Vec<PathBuf> = {
        let mut paths: Vec<PathBuf> = vec![lock_pid_path(held.index.as_path())];
        for lock in locks_now(held) {
            let pid_path: PathBuf = pid_file_beside(lock.as_path());
            if !paths.contains(&pid_path) {
                paths.push(pid_path);
            }
        }
        paths
    };
    for pid_path in pid_paths {
        if let PidFile::Owner(pid, process) =
            read_pid_file_evidence(pid_path.as_path(), host_pid_process)
            && process.names_git()
        {
            return holder_of_pid(pid);
        }
    }
    return None;
}

/// The live Git writer of the index lock that started at or before it,
/// when there is one.
pub(crate) fn live_git_holder(held: &Held) -> Option<HolderIdentity> {
    let index_lock: PathBuf = lock_path_of(held.index.as_path());
    let metadata: std::fs::Metadata = std::fs::symlink_metadata(index_lock.as_path()).ok()?;
    let ctime_ms: i64 = metadata.ctime() * 1000 + metadata.ctime_nsec() / 1_000_000;
    let pid: i64 = live_git_writer_in_repository(held.index.as_path(), ctime_ms)?;
    return holder_of_pid(pid);
}

/// The cheap state of a waiting held commit:
/// its refs,
/// its locks and their PID files.
pub(crate) fn waiting_state_now(held: &Held) -> WaitingState {
    let files: Vec<(PathBuf, Option<FileIdentity>)> = watched_paths_of(held)
        .into_iter()
        .map(|path| {
            let identity: Option<FileIdentity> = file_identity(path.as_path());
            return (path, identity);
        })
        .collect();
    return WaitingState {
        locks: locks_now(held),
        files,
        pid_holder: pid_holder_of(held),
    };
}

pub(crate) fn readiness(
    held: &Held,
    clearing: Clearing,
) -> Result<(), Vec<PathBuf>> {
    let index_lock: PathBuf = lock_path_of(held.index.as_path());
    if index_lock.symlink_metadata().is_ok() {
        if matches!(clearing, Clearing::Proved) {
            let outcome = remove_if_unowned(
                &SYSTEM,
                held.index.as_path(),
                &the_bounded_holder_scan_where_only_a_writer_counts,
            );
            if let Unheld::KeptForAnUnseenGit = &outcome {
                service_error_line(kept_for_an_unseen_git_words(index_lock.as_path()).as_str());
            }
            if matches!(outcome, Unheld::Removed(_)) {
                // The lock is set aside, so the branch may move.
            } else if index_lock.symlink_metadata().is_ok() {
                return Err(vec![index_lock]);
            }
        } else {
            return Err(vec![index_lock]);
        }
    }
    let candidates: Vec<Candidate> = locks_that_can_refuse_a_write(
        lock_roots(held).as_slice(),
        held.reference.bytes(),
        kept_reference(held.seq).as_bytes(),
    );
    if matches!(clearing, Clearing::Proved) {
        let waiting =
            wait_out_the_reference_locks_of(candidates.as_slice(), &Judge::here(), Instant::now());
        if matches!(waiting, Waiting::Gone) {
            return Ok(());
        }
    }
    let locks: Vec<PathBuf> = standing_locks(candidates.as_slice());
    return if locks.is_empty() { Ok(()) } else { Err(locks) };
}
