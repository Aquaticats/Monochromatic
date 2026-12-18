//! What:
//!  Which tasks a holder namespace holds,
//!  and which of them something shows to hold the clone:
//!  a working directory,
//!  a root,
//!  an open file or a mapping under one of the clone's mount points,
//!  with the namespace,
//!  the control group and the lock of each read beside it.
//! Why:
//!  The scan names a holder by its mount namespace and keeps one thread as evidence that the namespace holds a copy
//!  (`the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder`),
//!  and a copied mount table alone does not show that any task uses the clone:
//!  a container helper,
//!  a sandbox supervisor or a background command may share a table whose copy nothing of it touches.
//!  So the act ends a task only where a read of that task shows it holds the clone,
//!  or where the namespace it is in is one the kernel locked,
//!  and its tasks are what free the copy,
//!  and this module is that read.
//!  The design names what counts as holding it:
//!  a working directory,
//!  an open file,
//!  an executable,
//!  a mapping or a root inside the clone
//!  (`holder_endings.rs`,
//!  `HolderKind::PathHolder`),
//!  and the fifth answer of 2026-11-28 has the detached child change to a
//!  directory outside the clone for the same reason.
//!  Every read here is the kernel's own text and changes nothing:
//!  no signal,
//!  no mount and no write.
//!  A read this account may not make is kept apart from a task that does not hold the clone,
//!  because the two mean different things to a person:
//!  one is a blind spot and the other is a task the act may leave alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tasks = namespaces.tasksOf('mnt:[4026532001]');
//! const holds = namespaces.whyThisTaskHolds(tasks[0], ['/srv/slot']);
//! // { kind: 'holds', how: 'working-directory' } | { kind: 'does-not-hold' } | { kind: 'unreadable', said }
//! ```

use std::path::{
    Path,
    PathBuf,
};

/// The folder under a task that names its working directory.
pub(crate) const WORKING_DIRECTORY_LINK: &str = "cwd";

/// The folder under a task that names its root.
pub(crate) const ROOT_LINK: &str = "root";

/// The folder under a task that holds its open descriptors.
pub(crate) const DESCRIPTORS_FOLDER: &str = "fd";

/// The file under a task that lists its mappings.
pub(crate) const MAPPINGS_FILE: &str = "maps";

/// The file under a task that prints its control-group memberships.
pub(crate) const CONTROL_GROUP_FILE: &str = "cgroup";

/// The folder under a task that holds the namespace links.
pub(crate) const NAMESPACES_FOLDER: &str = "ns";

/// The link that names a task's mount namespace.
pub(crate) const MOUNT_NAMESPACE_LINK: &str = "mnt";

/// The bound one task's mappings are read within.
/// Why:
///  A program with many shared objects has a long `maps`,
///  and a read that waited on it would decide how long the act takes;
///  a table past this bound is read as one this act could not make,
///  so the whole act refuses before any signal,
///  rather than ending a task on a guess.
///  Measured on this workstation on 2026-12-01,
///  in two runs twelve seconds apart,
///  by `package/git-policy/cli/doc/the-three-bounds-of-the-forced-act-and-what-each-rests-on-2026-12-01.md`'s
///  own program beside it:
///  1,324 and 1,336 tables read,
///  8,447 and 8,423 bytes and about 107 mapping lines each,
///  the largest 724,448 bytes in 7,599 lines and 724,600 in 7,601,
///  and none past this bound in either run,
///  so the bound holds about 11,000 mapping lines at those 95 bytes a line
///  and is 1.45 times the largest table met here.
///  A table past it is refused by the weighing before any signal,
///  and the sentence names the task,
///  its namespace,
///  the file the read stopped on,
///  and what a person can do about it (`the_live_process_table.rs`).
///  Not measured:
///  a browser or a virtual machine whose jar files make a longer table.
///  A clone one of those holds past the bound refuses the act,
///  and moving the bound is the owner's to weigh.
pub(crate) const MAPPINGS_LIMIT: u64 = 1024 * 1024;

/// The suffix the kernel appends to a path that has been removed.
/// Why:
///  A working directory or a descriptor whose file was removed still holds the clone,
///  and the kernel prints ` (deleted)` after its path,
///  so the suffix is taken off before the path is compared with a mount point.
pub(crate) const DELETED_SUFFIX: &str = " (deleted)";

/// What:
///  How one task was shown to hold the clone.
/// Why:
///  A person reading the act's line asks why the removal ended that process,
///  and each answer names the one read that showed it,
///  which is what the design's holder table calls a path holder.
///  The seven reads the design names are spoken here:
///  the last two were added by the round that ends a path holder of the command's own namespace,
///  because the read that finds one answers a running program and a bound socket,
///  and no word of this table named either
///  (`the_path_holders_the_command_ends.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HowItHolds = 'working-directory' | 'root' | 'open-file' | 'running-program' | 'mapping' | 'socket' | 'locked-namespace';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HowItHolds {
    /// Its working directory is under the clone.
    WorkingDirectory,
    /// Its root is under the clone.
    Root,
    /// One of its descriptors names a file under the clone.
    OpenFile,
    /// The program it runs is a file under the clone.
    RunningProgram,
    /// One of its mappings names a file under the clone.
    Mapping,
    /// One of its descriptors is a socket whose address lies under the clone.
    Socket,
    /// The kernel locked its namespace's copy,
    /// so no unmount reaches it and the namespace's tasks are what frees it.
    LockedNamespace,
}

impl HowItHolds {
    /// What:
    ///  The words the act's line and its `blocker-ended` line use for this read.
    /// Why:
    ///  The `blocker-ended` line's `found-by` field tells a reader which read found a holder,
    ///  so each kind of holding needs one stable spelling a reader can search.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const word = how; // 'working-directory'
    /// ```
    pub(crate) fn word(self) -> &'static str {
        return match self {
            HowItHolds::WorkingDirectory => "working-directory",
            HowItHolds::Root => "root",
            HowItHolds::OpenFile => "open-file",
            HowItHolds::RunningProgram => "running-program",
            HowItHolds::Mapping => "mapping",
            HowItHolds::Socket => "socket",
            HowItHolds::LockedNamespace => "locked-namespace",
        };
    }

    /// What:
    ///  The words a sentence a person reads uses for this read.
    /// Why:
    ///  A sentence says "holds it in its working directory" and not "holds it in its working-directory",
    ///  so the words a line and a `blocker-ended` line carry are not the same text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const said = { 'working-directory': 'its working directory', ... }[how];
    /// ```
    pub(crate) fn said(self) -> &'static str {
        return match self {
            HowItHolds::WorkingDirectory => "its working directory",
            HowItHolds::Root => "its root",
            HowItHolds::OpenFile => "an open file",
            HowItHolds::RunningProgram => "the program it runs",
            HowItHolds::Mapping => "a mapping",
            HowItHolds::Socket => "a bound socket",
            HowItHolds::LockedNamespace => {
                "a copy the kernel locked, which its namespace's tasks free"
            }
        };
    }
}

/// What:
///  What one read of one task said about the clone,
///  including that the task ended while it was read.
/// Why:
///  Three answers must stay apart:
///  a task something shows to hold the clone,
///  a task nothing shows to hold it,
///  and a task this account may not read,
///  because only the first is a task the act may end and the last is a blind spot a person has to know about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TaskHolds = { kind: 'holds'; how } | { kind: 'does-not-hold' } | { kind: 'unreadable'; said };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum TaskHolds {
    /// Something under the clone names this task.
    Holds(HowItHolds),
    /// No read of this task named anything under the clone.
    DoesNotHold,
    /// A read of this task was refused,
    /// so whether it holds the clone is unknown.
    Unreadable(String),
    /// The task ended while it was read,
    /// which is churn and neither a holder nor a blind spot.
    Gone,
}

/// What:
///  Why one read of one task answered nothing:
///  the task ended while it was read,
///  or the kernel refused a read this account may not make.
/// Why:
///  The two mean different things to a person,
///  and a message alone could not tell them apart,
///  which is what let the act's weighing skip both in silence
///  (issue 6821):
///  a task that ended is churn the removal leaves alone without a word,
///  and a read it was refused is a task the removal did not weigh,
///  which its report names,
///  with the file and the kernel's answer.
///  The hold reads already tell the two apart (`TaskHolds::Gone` beside `TaskHolds::Unreadable`),
///  and this is the same distinction for the two reads
///  that place a task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhyTheTaskWasNotRead = 'the-task-ended' | { kind: 'refused'; at; answer };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum WhyTheTaskWasNotRead {
    /// The task ended while it was read,
    /// which is churn and neither a holder nor a blind spot.
    TheTaskEnded,
    /// The kernel refused the read,
    /// or the file printed no line this act can use.
    Refused {
        /// The file the read was made of,
        /// which the report's line names.
        at: String,
        /// What the file or the kernel answered.
        answer: String,
    },
}

/// What:
///  The reads the act makes of one holder namespace and its tasks.
/// Why:
///  Every read is the kernel's or a fixture's,
///  and a control has to state them without a mount,
///  a user namespace or another account's process,
///  so the act asks a value rather than calling `/proc` itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface AHolderNamespacesTasks {
///   tasksOf(namespace: string): string[];
///   whyThisTaskHolds(task: string, mountPoints: string[]): TaskHolds;
///   theNamespaceOf(task: string): string;
///   theCgroupOf(task: string): string;
///   isLocked(task: string): boolean;
/// }
/// ```
pub(crate) trait AHolderNamespacesTasks {
    /// The processes one mount namespace holds,
    /// as this account may read them,
    /// each as the folder `/proc` keeps that process under.
    /// Why a process and not a thread:
    ///  the kernel lists a namespace by its threads,
    ///  and a signal,
    /// a working directory,
    /// a descriptor and a control group are all the process's own,
    ///  so one entry per process is what the act reads and ends.
    ///
    /// # Errors
    /// The `/proc` root could not be listed,
    /// no thread of it is in that namespace any more,
    /// or the namespace holds more threads than one act ends holders for.
    fn the_processes_of(
        &self,
        namespace: &str,
    ) -> Result<Vec<PathBuf>, String>;

    /// What one task's own links say about the clone.
    fn why_this_task_holds(
        &self,
        task: &Path,
        mount_points: &[PathBuf],
    ) -> TaskHolds;

    /// The mount namespace one task is in now.
    ///
    /// # Errors
    /// `WhyTheTaskWasNotRead::TheTaskEnded` where the link has gone,
    /// which the act's weighing skips without a word because it is churn,
    /// and `WhyTheTaskWasNotRead::Refused` where this account may not read the link,
    /// which the weighing skips too and names in the removal's report,
    /// with the file and the kernel's answer,
    /// so a task it could not weigh is one a person reads about
    /// (`the_tasks_the_act_weighs.rs`).
    fn the_namespace_of(
        &self,
        task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead>;

    /// The unified control-group line one task printed,
    /// whole,
    /// so a caller reads the path and the unit name from one text.
    ///
    /// # Errors
    /// `WhyTheTaskWasNotRead::TheTaskEnded` where the file has gone,
    /// and `WhyTheTaskWasNotRead::Refused` where the file could not be read or printed no unified line,
    /// which the weighing skips and names in the removal's report.
    fn the_control_group_line_of(
        &self,
        task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead>;

    /// Whether the kernel locked every mount of one task's namespace,
    /// because a user namespace of its own owns that namespace.
    /// Why an owner this act cannot read answers false:
    ///  the locked row's ending ends a namespace's tasks even where nothing shows they hold the clone,
    ///  so a namespace whose owner could not be proved takes the narrower
    ///  answer and only a task a read shows holding the clone is ended.
    fn is_locked(
        &self,
        task: &Path,
    ) -> bool;
}

/// What:
///  Whether one path stands under one of the clone's mount points.
/// Why:
///  The mount points are the clone as that namespace spells them,
///  and a working directory,
///  a descriptor or a mapping inside the clone begins with one of them,
///  so a component-wise comparison is the whole test and a name that merely
///  starts with the same letters is not inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inside = mountPoints.some((point) => path === point || path.startsWith(`${point}/`));
/// ```
pub(crate) fn is_under(
    path: &Path,
    mount_points: &[PathBuf],
) -> bool {
    for point in mount_points.iter() {
        if path.starts_with(point) {
            return true;
        }
    }
    return false;
}

/// What:
///  The process number one process folder names.
/// Why:
///  The folder the act reads is `/proc/<pid>`,
///  so its own name is the number a record and a signal take,
///  and nothing else has to be read to know it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pid = Number(process.split('/').at(-1));
/// ```
pub(crate) fn the_number_of_a_process_folder(process: &Path) -> Option<i32> {
    let Some(name) = process.file_name() else {
        return None;
    };
    let Some(text) = name.to_str() else {
        return None;
    };
    return match text.parse::<i32>() {
        Ok(number) => Some(number),
        Err(_) => None,
    };
}

/// What:
///  Every process folder of one mount namespace,
///  one per thread group,
///  in the kernel's own order of their numbers.
/// Why:
///  A signal names a process and not a thread,
///  so a namespace's threads are folded to their thread groups here,
///  and the kernel's own order keeps a control's list stable.
///  A thread that took a mount namespace of its own is skipped:
///  its process's own folder names the namespace its other threads share,
///  so a process no thread of which is in the holder's namespace is one the holder's copy does not need ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const byNumber = new Set(threads.map((t) => Number(t.thread.split('/')[2])));
/// return [...byNumber].sort((a, b) => a - b).map((n) => `${root}/${n}`);
/// ```
pub(crate) fn the_processes_of_one_namespace(
    records_root: &Path,
    namespace: &str,
) -> Result<Vec<PathBuf>, String> {
    let entries = match std::fs::read_dir(records_root) {
        Ok(entries) => entries,
        Err(refusal) => {
            return Err(format!(
                "{} could not be listed ({refusal})",
                records_root.display()
            ));
        }
    };
    let mut processes: std::collections::BTreeSet<PathBuf> = std::collections::BTreeSet::new();
    for listed in entries {
        let Ok(entry) = listed else {
            continue;
        };
        let process: PathBuf = entry.path();
        let Some(file_name) = process.file_name() else {
            continue;
        };
        let Some(name) = file_name.to_str() else {
            continue;
        };
        let mut all_digits: bool = true;
        for character in name.chars() {
            if !character.is_ascii_digit() {
                all_digits = false;
                break;
            }
        }
        if !all_digits {
            continue;
        }
        // What: every thread of that process, read through the folder the kernel keeps them in.
        // Why:  a namespace is named by its threads, and a process whose every thread left this namespace is no task of it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const thread of readdir(`${process}/task`)) { if (readlink(`${process}/task/${thread}/ns/mnt`) === namespace) { hit = true; } }
        // ```
        let Ok(threads) = std::fs::read_dir(process.join("task")) else {
            continue;
        };
        let mut holds_the_namespace: bool = false;
        for one_thread in threads {
            let Ok(thread) = one_thread else {
                continue;
            };
            let link: PathBuf = thread
                .path()
                .join(NAMESPACES_FOLDER)
                .join(MOUNT_NAMESPACE_LINK);
            let Ok(now) = std::fs::read_link(link) else {
                continue;
            };
            if now.to_string_lossy() == namespace {
                holds_the_namespace = true;
                break;
            }
        }
        if holds_the_namespace {
            processes.insert(process);
        }
    }
    if processes.is_empty() {
        return Err(format!(
            "no thread of {namespace} is in this process table any more"
        ));
    }
    return Ok(processes.into_iter().collect());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_tasks_a_holder_namespace_has_tests.rs"]
mod tests;
