//! What:
//!  How one reference lock is judged:
//! too new,
//! held,
//! stale on a proof,
//! or unproven.
//! Why:
//!  Git writes no holder into a lock,
//! so only a few facts prove a holder gone;
//! everything else is left alone.
//! The order of the checks and the reason for each are in `SPEC.md`,
//! "Reference locks left by a Git that was killed".
//! A time stamp is not among the proofs:
//! a correction of the wall clock moves every time that a lock and the boot are compared by (finding S-2 of
//!  the cross-vendor review of 2026-11-03T11:33:50-05:00).
//! Neither is a pid file:
//!  Git writes it with a process number and no namespace,
//! and only the birth order of the two files could tie that number to this lock,
//! which a step of the clock turns around,
//! so the pid file is read for the words of the notice and decides nothing
//! (cross-vendor review of 2026-11-09,
//! finding 3).
//! The only removal left here is the staging file of the packed references.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const examined = judge.examine(lockPath); // { verdict, pidFile, size, born, identity }
//! ```

/// A name another program chose,
/// shown so no byte of it can act on the line it lands in,
/// and the parentheses that line puts around it.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::git_command_name::names_git_command;
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_found::PidFile;
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_found::Verdict;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::identity_of_a_lock_file_when_judged::Identity;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::identity_of_a_lock_file_when_judged::identity_of;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_judge_environment::{
    PROC_MOUNT_POINT,
    boot_time,
    newest_time,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_judge_limits::LOCAL_FILE_SYSTEMS;
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_judge_limits::MARGIN;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_judge_words::{
    looks_older_than_boot,
    process_state_words,
};
use crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_names::{
    pid_file_beside,
    pid_named_by,
};
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::which_programs_use_a_file_or_folder::processes_using_through;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::{
    ProcessUser,
    UseScan,
    UseTarget,
};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::read_mount_facts;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// The evidence a judgement may use,
/// and the limits of what it can see.
#[derive(Clone, Debug)]
pub struct Judge {
    /// The process table.
    pub proc_root: PathBuf,
    /// How old a lock must be before it is judged at all.
    pub margin: Duration,
    /// When the machine booted by the wall clock,
    /// where known.
    /// Used only to say that a lock looks older than the boot,
    ///  never as a proof:
    /// a correction of the clock moves it.
    pub boot: Option<SystemTime>,
    /// The file system types a lock may sit on.
    pub local_file_systems: Vec<String>,
    /// The process numbers a scan for open holders may consider,
    /// where a caller judges one fixture and nothing else.
    /// Every process of the machine is evidence about a lock,
    /// so a control that plants its own would depend on every other program's,
    /// a Git the account cannot look into vetoing the clearance whatever repository it works in.
    /// `None` is every process of the table,
    /// which is what the wrapper itself reads.
    pub scan_scope: Option<Vec<i64>>,
}

/// Everything one judgement found out.
#[derive(Clone, Debug)]
pub struct Examined {
    /// The conclusion.
    pub verdict: Verdict,
    /// What the pid file beside the lock says.
    pub pid_file: PidFile,
    /// The lock's identity when it was judged.
    pub identity: Identity,
    /// When the lock was born,
    /// where known.
    pub born: Option<SystemTime>,
}

/// What:
///  What one PID file says about the lock beside it,
///  from the two births alone.
/// Why:
///   Git creates the PID file after it takes the lock,
///  so a PID file born strictly later is this lock's,
///  and one born strictly earlier is an earlier holder's.
///  A file system may record the two in one tick of its clock,
///  or record no birth time at all,
///  and then the order is not proven:
///  an equal time is never read as "later",
/// and a missing one is never read as "earlier" (`AGENTS.md`,
/// rule `NHP`;
///  a review of `d189162e3e` found the equal case removing a live Git's editor-phase lock,
///  which this file measured at one tick of this volume's clock).
///  Everything else is that unproven state,
///  which the reference-lock judgement reads as "keep it",
///  because the two times are all the evidence it has.
///  The removal of a lock file reads one fact more,
///  a record of this repository naming the number,
///  and clears an equal birth under such a record
///  (`abandoned_lock_proving.rs`,
///  `evidence_of_the_pid_file`);
///  a lock whose PID file carries the lock's own stamp and no record explains stays,
///  which is what this function's own answer is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pidFileStanding(lockBorn, pidBorn, pid) // later ? Names : earlier ? Older : Unproven
/// ```
pub(crate) fn pid_file_standing(
    lock_born: Option<SystemTime>,
    pid_born: Option<SystemTime>,
    pid: i64,
) -> PidFile {
    return match (lock_born, pid_born) {
        (Some(lock_at), Some(pid_at)) if pid_at > lock_at => PidFile::Names(pid),
        (Some(lock_at), Some(pid_at)) if pid_at < lock_at => PidFile::Older(pid),
        _ => PidFile::Unproven(pid),
    };
}

/// What:
///  The verdict that a live process has the judged file open,
///  as the sentence that names it:
///  its number and the program it runs,
///  the program shown so no byte of it can act on the line.
/// Why:
///  A program sets its own name to any bytes it likes (`/proc/<pid>/comm`),
///  and this verdict is how a person finds the program that keeps a lock:
///  an escape in the name would move the cursor or erase the line,
///  and a `)` would end the parentheses that say whose name it is.
///  The staging judgement of a half-written file says the same sentence through this one,
///  so one process is named one way wherever a person meets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdict = (pid, command) => `process ${pid} (${shownSoItCannotRewriteTheLine(command ?? '', TheWrappingAroundTheName.Parentheses)}) has the file open`;
/// ```
pub(crate) fn a_held_file_verdict(
    pid: i64,
    command: Option<&str>,
) -> String {
    return format!(
        "process {pid} ({}) has the file open",
        shown_so_it_cannot_rewrite_the_line(
            command.unwrap_or(""),
            TheWrappingAroundTheName::Parentheses
        )
    );
}

impl Judge {
    /// The judge of this process:
    /// the real process table,
    /// the real boot time,
    /// and the filesystems this boot mounts.
    pub fn here() -> Self {
        let mut local_file_systems: Vec<String> = Vec::new();
        for &name in LOCAL_FILE_SYSTEMS {
            local_file_systems.push(String::from(name));
        }
        return Self {
            proc_root: PathBuf::from(PROC_MOUNT_POINT),
            margin: MARGIN,
            boot: boot_time(),
            local_file_systems,
            scan_scope: None,
        };
    }

    /// The processes that may use `identity`'s file,
    /// among every process of the table or only among the numbers this judge was given.
    /// A file is looked for by the device number and the inode it has,
    /// which a descriptor of any process carries whatever mount it was reached through.
    /// A reason about a process outside the scope is dropped with the process it names:
    /// what the scan could not read of another program cannot be a holder this judgement is about.
    pub(crate) fn users_of(
        &self,
        identity: &Identity,
    ) -> UseScan {
        let target: UseTarget = UseTarget::File {
            device: identity.device,
            inode: identity.inode,
            who: monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::WhoCountsAsHolder::OnlyAWriterOfALock,
        };
        let mut scan: UseScan =
            processes_using_through(self.proc_root.as_path(), &target, std::process::id());
        let Some(scope) = self.scan_scope.as_ref() else {
            return scan;
        };
        let mut users: Vec<ProcessUser> = Vec::new();
        for user in scan.users {
            if scope.contains(&user.pid) {
                users.push(user);
            }
        }
        scan.users = users;
        let mut unreadable: Vec<String> = Vec::new();
        for reason in scan.unreadable {
            let Some(pid) = pid_of_reason(reason.as_str()) else {
                continue;
            };
            if scope.contains(&pid) {
                unreadable.push(reason);
            }
        }
        scan.unreadable = unreadable;
        let mut unresolved: Vec<String> = Vec::new();
        for reason in scan.unresolved {
            let Some(pid) = pid_of_reason(reason.as_str()) else {
                continue;
            };
            if scope.contains(&pid) {
                unresolved.push(reason);
            }
        }
        scan.unresolved = unresolved;
        return scan;
    }

    /// Whether the file system holding `path` is on the local list;
    /// the reason when it is not or cannot be told.
    pub(crate) fn local_check(
        &self,
        path: &Path,
    ) -> Result<(), String> {
        let facts = read_mount_facts(path)?;
        let Some(mount) = facts else {
            return Err(String::from(
                "the file system that holds it is not in the mount table",
            ));
        };
        if self.local_file_systems.contains(&mount.filesystem_type) {
            return Ok(());
        }
        return Err(format!(
            "it sits on a `{}` file system, which a Git on another machine may share",
            mount.filesystem_type
        ));
    }

    /// The pid file beside `lock`,
    /// as evidence about this lock's holder.
    pub(crate) fn pid_file_state(
        lock: &Path,
        lock_born: Option<SystemTime>,
    ) -> PidFile {
        let pid_path: PathBuf = pid_file_beside(lock);
        let Some(pid) = pid_named_by(pid_path.as_path()) else {
            return PidFile::Absent;
        };
        return pid_file_standing(
            lock_born,
            crate::running_the_real_git_program::clearing_leftover_reference_locks::lock_birth_times::birth_time_of(pid_path.as_path()),
            i64::from(pid),
        );
    }

    /// The first process of this account that the scan could not look into and that is a Git (or whose name cannot be read
    ///  back):
    /// a program that is not Git,
    /// such as the user's service manager,
    /// cannot hold a Git lock.
    /// The reason text of the scan starts `PID <number>`.
    fn unreadable_git(
        &self,
        scan: &UseScan,
    ) -> Option<String> {
        for reason in &scan.unreadable {
            let Some(pid) = pid_of_reason(reason.as_str()) else {
                return Some(reason.clone());
            };
            let command: Option<String> =
                std::fs::read_to_string(self.proc_root.join(pid.to_string()).join("comm")).ok();
            match command {
                None => {}
                Some(name) if !names_git_command(name.trim()) => {}
                Some(_) => return Some(reason.clone()),
            }
        }
        return None;
    }

    /// Judge the lock at `lock`;
    /// nothing when it is not a regular file any more.
    pub fn examine(
        &self,
        lock: &Path,
    ) -> Option<Examined> {
        let identity: Identity = identity_of(lock)?;
        let metadata: std::fs::Metadata = std::fs::symlink_metadata(lock).ok()?;
        let born: Option<SystemTime> = crate::running_the_real_git_program::clearing_leftover_reference_locks::lock_birth_times::birth_time_of(lock);
        let pid_file: PidFile = Self::pid_file_state(lock, born);

        if !metadata.is_file() {
            return verdict_with(Verdict::TooNew, pid_file.clone(), identity, born);
        }
        let newest: SystemTime = newest_time(born, &identity);
        if SystemTime::now().duration_since(newest).unwrap_or_default() < self.margin {
            return verdict_with(Verdict::TooNew, pid_file.clone(), identity, born);
        }
        if let Err(reason) = self.local_check(lock) {
            return verdict_with(Verdict::Unproven(reason), pid_file.clone(), identity, born);
        }
        let scan: UseScan = self.users_of(&identity);
        if let Some(reason) = scan.unavailable {
            return verdict_with(
                Verdict::Unproven(format!("the process table could not be listed: {reason}")),
                pid_file.clone(),
                identity,
                born,
            );
        }
        if let Some(user) = scan.users.first() {
            return verdict_with(
                Verdict::Held(a_held_file_verdict(user.pid, user.command.as_deref())),
                pid_file.clone(),
                identity,
                born,
            );
        }
        if let Some(reason) = self.unreadable_git(&scan) {
            return verdict_with(
                Verdict::Unproven(format!(
                    "a Git process of this account could not be looked into ({reason}), so it may hold the lock"
                )),
                pid_file.clone(),
                identity,
                born,
            );
        }
        if let Some(reason) = scan.unresolved.first() {
            return verdict_with(
                Verdict::Unproven(format!(
                    "a descriptor whose record names this file could not be copied out of the process that holds it ({reason}), so that process may hold the lock"
                )),
                pid_file.clone(),
                identity,
                born,
            );
        }
        // A pid file is read for these words and decides nothing: its number names a process of the writer's own PID
        // namespace, Git records no namespace, and only the birth order of the two files could tie the number to this lock,
        // which a correction of the clock turns around (cross-vendor review of 2026-11-09, finding 3).
        let mut why: String = match pid_file {
            PidFile::Names(pid) => format!(
                "a pid file beside it names process {pid}, which {}, and nothing ties that number to this lock: Git writes a number and no namespace, and only the times of the two files could tie them, which a correction of the clock turns around",
                process_state_words(self.proc_root.as_path(), pid)
            ),
            PidFile::Older(pid) => format!(
                "the pid file beside it names process {pid}, which {}, and its times are earlier than the lock's, which fits an earlier holder as well as a correction of the clock, so it proves nothing",
                process_state_words(self.proc_root.as_path(), pid)
            ),
            PidFile::Unproven(pid) => format!(
                "a pid file beside it names process {pid}, which {}, and nothing proves it was written for this lock: its own birth time and the lock's cannot be told apart, or this file system records no birth time for one of them",
                process_state_words(self.proc_root.as_path(), pid)
            ),
            PidFile::Absent => String::from(
                "no pid file beside it names a holder (Git writes one only under `core.lockfilePid`), and no process has it open",
            ),
        };
        if looks_older_than_boot(self.boot, born, &identity) {
            why.push_str("; its times are earlier than the start of this boot, which a reboot would explain, but so would a correction of the clock, so the times alone prove nothing");
        }
        return verdict_with(Verdict::Unproven(why), pid_file.clone(), identity, born);
    }
}

/// The process number an unreadable process's reason starts with,
/// as the scan words it (`PID <number> ...`).
fn pid_of_reason(reason: &str) -> Option<i64> {
    let rest: &str = reason.strip_prefix("PID ")?;
    return rest.split(' ').next()?.parse::<i64>().ok();
}

/// The result of judging one file:
/// the verdict with the facts gathered on the way.
pub(crate) fn verdict_with(
    verdict: Verdict,
    pid_file: PidFile,
    identity: Identity,
    born: Option<SystemTime>,
) -> Option<Examined> {
    return Some(Examined {
        verdict,
        pid_file,
        identity,
        born,
    });
}

/// Controls on the margins stay out of the release executable.
#[cfg(test)]
#[path = "judging_one_reference_lock_tests.rs"]
mod tests;
