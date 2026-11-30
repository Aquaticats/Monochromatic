//! What:
//!  Which tasks a holder namespace holds,
//!  and which of them something shows to hold the clone:
//!  a working directory,
//!  a root,
//!  an open file or a mapping under one of the clone's mount points,
//!  with the namespace,
//!  the control group and the lock of each read beside it.
//! Why:
//!  The scan names a holder by its mount namespace and keeps one thread as
//!  evidence that the namespace holds a copy
//!  (`clone_holder_scan::namespace_holder`),
//!  and a copied mount table alone does not show that any task uses the clone:
//!  a container helper,
//!  a sandbox supervisor or a background command may share a table whose copy
//!  nothing of it touches.
//!  So the act ends a task only where a read of that task shows it holds the
//!  clone,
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
//!  A read this account may not make is kept apart from a task that does not
//!  hold the clone,
//!  because the two mean different things to a person:
//!  one is a blind spot and the other is a task the act may leave alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tasks = namespaces.tasksOf('mnt:[4026532001]');
//! const holds = namespaces.whyThisTaskHolds(tasks[0], ['/srv/slot']);
//! // { kind: 'holds', how: 'working-directory' } | { kind: 'does-not-hold' } | { kind: 'unreadable', said }
//! ```

use crate::foundation::plain_file::read_plain_text_at;
use crate::mount_namespace_scan::mount_namespace_tasks::{
    ListingRequest,
    MountNamespaceTasks,
    threads_by_mount_namespace,
};
use crate::worktree_clone_forced_removal::blocker_end::MOST_BLOCKERS_ONE_ACT_HOLDS;
use crate::worktree_clone_forced_removal::namespace_owner::read_the_owner;
use crate::worktree_clone_forced_removal::the_requesters_unit::{
    THE_LINE_LIMIT,
    the_path_the_line_prints,
};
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
///  so the task is left alone rather than ended on a guess.
pub(crate) const MAPPINGS_LIMIT: u64 = 1024 * 1024;

/// The suffix the kernel appends to a path that has been removed.
/// Why:
///  A working directory or a descriptor whose file was removed still holds the
///  clone,
///  and the kernel prints ` (deleted)` after its path,
///  so the suffix is taken off before the path is compared with a mount point.
pub(crate) const DELETED_SUFFIX: &str = " (deleted)";

/// What:
///  How one task was shown to hold the clone.
/// Why:
///  A person reading the act's line asks why the removal ended that process,
///  and each answer names the one read that showed it,
///  which is what the design's holder table calls a path holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HowItHolds = 'working-directory' | 'root' | 'open-file' | 'mapping';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HowItHolds {
    /// Its working directory is under the clone.
    WorkingDirectory,
    /// Its root is under the clone.
    Root,
    /// One of its descriptors names a file under the clone.
    OpenFile,
    /// One of its mappings names a file under the clone.
    Mapping,
    /// The kernel locked its namespace's copy,
    /// so no unmount reaches it and the namespace's tasks are what frees it.
    LockedNamespace,
}

impl HowItHolds {
    /// What:
    ///  The words the act's line and its journal entry use for this read.
    /// Why:
    ///  The journal's `found-by` field is what tells a reader which read found
    ///  a holder,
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
            HowItHolds::Mapping => "mapping",
            HowItHolds::LockedNamespace => "locked-namespace",
        };
    }

    /// What:
    ///  The words a sentence a person reads uses for this read.
    /// Why:
    ///  A sentence says "holds it in its working directory" and not
    ///  "holds it in its working-directory",
    ///  so the words a line and a journal entry carry are not the same text.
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
            HowItHolds::Mapping => "a mapping",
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
///  because only the first is a task the act may end and the last is a blind
///  spot a person has to know about.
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
    ///  and a signal, a working directory, a descriptor and a control group
    ///  are all the process's own,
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
    /// The link could not be read,
    /// which is a blind spot rather than a task that has gone.
    fn the_namespace_of(
        &self,
        task: &Path,
    ) -> Result<String, String>;

    /// The unified control-group line one task printed,
    /// whole,
    /// so a caller reads the path and the unit name from one text.
    ///
    /// # Errors
    /// The file could not be read,
    /// or it printed no unified line.
    fn the_control_group_line_of(
        &self,
        task: &Path,
    ) -> Result<String, String>;

    /// Whether the kernel locked every mount of one task's namespace,
    /// because a user namespace of its own owns that namespace.
    /// Why an owner this act cannot read answers false:
    ///  the locked row's ending ends a namespace's tasks even where nothing
    ///  shows they hold the clone,
    ///  so a namespace whose owner could not be proved takes the narrower
    ///  answer and only a task a read shows holding the clone is ended.
    fn is_locked(
        &self,
        task: &Path,
    ) -> bool;
}

/// What:
///  The live answer:
///  this machine's process table under the root the caller names.
/// Why:
///  A release reads `/proc`,
///  and a control reads a fixture tree,
///  so the root travels with the value rather than being a constant here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaces = new TheLiveProcessTable('/proc');
/// ```
pub(crate) struct TheLiveProcessTable<'a> {
    /// The tree the kernel's process records are read under.
    pub(crate) records_root: &'a Path,
}

impl AHolderNamespacesTasks for TheLiveProcessTable<'_> {
    fn the_processes_of(
        &self,
        namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        let listing = threads_by_mount_namespace(&ListingRequest {
            proc_root: self.records_root,
            readers_root: None,
        })
        .map_err(|refusal| {
            return format!(
                "{} could not be listed ({})",
                refusal.path.display(),
                refusal.reason
            );
        })?;
        for group in &listing.namespaces {
            if group.namespace != namespace {
                continue;
            }
            let processes: Vec<PathBuf> = the_process_folders_of(group);
            if processes.is_empty() {
                return Err(format!(
                    "no thread of {namespace} was listed, so the act has nothing to read"
                ));
            }
            // What: a namespace with more processes than one act ends holders for is refused rather than read past the
            //       act's own bound.
            // Why:  the bound is the one the signal stage holds, so a longer list could never be served, and reading it
            //  would decide how long the act takes on a host nobody measured.
            //  It counts processes and not threads: this machine's own run holds thousands of threads in one namespace
            //  (3811 read on 2026-11-30) and a few hundred processes, and the act ends processes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (processes.length > MOST_BLOCKERS_ONE_ACT_HOLDS) throw new Error('...');
            // ```
            if processes.len() > MOST_BLOCKERS_ONE_ACT_HOLDS {
                return Err(format!(
                    "{namespace} holds {} processes, and one act ends at most {MOST_BLOCKERS_ONE_ACT_HOLDS}",
                    processes.len()
                ));
            }
            return Ok(processes);
        }
        return Err(format!(
            "no task of {namespace} is in this process table any more"
        ));
    }

    fn why_this_task_holds(
        &self,
        task: &Path,
        mount_points: &[PathBuf],
    ) -> TaskHolds {
        let mut refused: Option<String> = None;
        let mut ended: bool = false;
        for (link, how) in [
            (WORKING_DIRECTORY_LINK, HowItHolds::WorkingDirectory),
            (ROOT_LINK, HowItHolds::Root),
        ] {
            match the_path_one_link_names(task, link) {
                Ok(path) => {
                    if is_under(&path, mount_points) {
                        return TaskHolds::Holds(how);
                    }
                }
                Err(failure) => {
                    ended = ended || failure.2;
                    if refused.is_none() {
                        refused = Some(failure.1);
                    }
                }
            }
        }
        match the_paths_the_descriptors_name(task) {
            Ok(paths) => {
                if paths.iter().any(|path| return is_under(path, mount_points)) {
                    return TaskHolds::Holds(HowItHolds::OpenFile);
                }
            }
            Err(failure) => {
                ended = ended || failure.2;
                if refused.is_none() {
                    refused = Some(failure.1);
                }
            }
        }
        match the_paths_the_mappings_name(task) {
            Ok(paths) => {
                if paths.iter().any(|path| return is_under(path, mount_points)) {
                    return TaskHolds::Holds(HowItHolds::Mapping);
                }
            }
            Err(failure) => {
                ended = ended || failure.2;
                if refused.is_none() {
                    refused = Some(failure.1);
                }
            }
        }
        if ended {
            // What: a task whose own links are gone ended while it was read.
            // Why:  churn is neither a holder nor a blind spot, so the act leaves it alone and does not stop for it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ended) return { kind: 'gone' };
            // ```
            return TaskHolds::Gone;
        }
        return match refused {
            Some(reason) => TaskHolds::Unreadable(reason),
            None => TaskHolds::DoesNotHold,
        };
    }

    fn the_namespace_of(
        &self,
        task: &Path,
    ) -> Result<String, String> {
        let link: PathBuf = task.join(NAMESPACES_FOLDER).join(MOUNT_NAMESPACE_LINK);
        return std::fs::read_link(link.as_path())
            .map(|target| return target.to_string_lossy().into_owned())
            .map_err(|error| return format!("{} ({error})", link.display()));
    }

    fn the_control_group_line_of(
        &self,
        task: &Path,
    ) -> Result<String, String> {
        let file: PathBuf = task.join(CONTROL_GROUP_FILE);
        let text: String = read_plain_text_at(file.as_path(), THE_LINE_LIMIT)
            .map_err(|error| return format!("{} ({error})", file.display()))?;
        return match the_path_the_line_prints(text.as_str()) {
            Some(_path) => Ok(text),
            None => Err(format!(
                "{} printed no unified control-group line",
                file.display()
            )),
        };
    }

    fn is_locked(
        &self,
        task: &Path,
    ) -> bool {
        let link: PathBuf = task.join(NAMESPACES_FOLDER).join(MOUNT_NAMESPACE_LINK);
        return match read_the_owner(link.as_path()) {
            Ok(owner) => owner.locked(),
            Err(_refusal) => false,
        };
    }
}

/// What:
///  The process folders one namespace's group holds,
///  one per process,
///  in the kernel's own order of their folders.
/// Why:
///  The kernel names a namespace by its threads,
///  and several threads of one namespace are one process,
///  so the process number is the first component of a thread's folder
///  (`/proc/<pid>/task/<tid>`)
///  and the folder the act reads is `/proc/<pid>`.
///  A thread that took a mount namespace of its own is skipped here:
///  its process's own folder names the namespace its other threads share,
///  so a process no thread of which is in the holder's namespace is one the
///  holder's copy does not need ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const byNumber = new Set(group.threads.map((t) => Number(t.thread.split('/')[2])));
/// return [...byNumber].sort((a, b) => a - b).map((n) => `/proc/${n}`);
/// ```
fn the_process_folders_of(group: &MountNamespaceTasks) -> Vec<PathBuf> {
    let mut processes: std::collections::BTreeSet<PathBuf> = std::collections::BTreeSet::new();
    for thread in &group.threads {
        // What: the process's own folder, which is the thread's folder's parent's parent.
        // Why:  the thread's own folder is `<root>/<pid>/task/<tid>`, so two steps up names the process under whatever
        //  root the walk was pointed at, and a fixture tree keeps its own folders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const process = thread.thread.split('/').slice(0, -2).join('/');
        // ```
        let Some(process) = thread.thread.parent().and_then(|task| return task.parent()) else {
            continue;
        };
        if the_number_of_a_process_folder(process).is_none() {
            continue;
        }
        processes.insert(process.to_path_buf());
    }
    return processes.into_iter().collect();
}

/// What:
///  The path one link of a task names,
///  with the kernel's removal suffix taken off.
/// Why:
///  A working directory or a root whose file was removed still holds the clone,
///  and the suffix would hide it from a comparison with a mount point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = readlink(`${task}/${link}`).replace(/ \(deleted\)$/, '');
/// ```
fn the_path_one_link_names(
    task: &Path,
    link: &str,
) -> Result<PathBuf, (PathBuf, String, bool)> {
    let at: PathBuf = task.join(link);
    return std::fs::read_link(at.as_path())
        .map(|target| return without_the_removal_suffix(target))
        .map_err(|error| {
            return (
                at.clone(),
                format!("{} ({error})", at.display()),
                is_a_task_that_ended(&error),
            );
        });
}

/// What:
///  Whether one refused read of a task's own link means the task ended.
/// Why:
///  `ENOENT` and `ESRCH` are the two answers a read of a task that ended gives,
///  and every other refusal is a read this process may not make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = error.code === 'ENOENT' || error.code === 'ESRCH';
/// ```
fn is_a_task_that_ended(error: &std::io::Error) -> bool {
    return matches!(error.raw_os_error(), Some(libc::ENOENT) | Some(libc::ESRCH));
}

/// What:
///  The paths the descriptors of one task name.
/// Why:
///  An open file under the clone is the design's own proof that a task holds it,
///  and a descriptor that names a deleted file still holds what it opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = readdir(`${task}/fd`).map((fd) => readlink(`${task}/fd/${fd}`));
/// ```
fn the_paths_the_descriptors_name(task: &Path) -> Result<Vec<PathBuf>, (PathBuf, String, bool)> {
    let folder: PathBuf = task.join(DESCRIPTORS_FOLDER);
    let listing = std::fs::read_dir(folder.as_path()).map_err(|error| {
        return (
            folder.clone(),
            format!("{} ({error})", folder.display()),
            is_a_task_that_ended(&error),
        );
    })?;
    let mut paths: Vec<PathBuf> = Vec::new();
    for listed in listing {
        let Ok(open) = listed else {
            continue;
        };
        let at: PathBuf = folder.join(open.file_name());
        // A descriptor that ended between the listing and this read held nothing by then.
        let Ok(target) = std::fs::read_link(at.as_path()) else {
            continue;
        };
        paths.push(without_the_removal_suffix(target));
    }
    return Ok(paths);
}

/// What:
///  The paths the mappings of one task name.
/// Why:
///  A file of the clone mapped into a process holds the clone's data,
///  and the kernel prints the path as the last field of a mapping's line,
///  so one field per line is the whole read.
///  A line whose last field is no path (`[heap]`, `[stack]`, `[vdso]`) names
///  no file and is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = readText(`${task}/maps`).split('\n').map((line) => line.split(' ').slice(5).join(' ')).filter((p) => p.startsWith('/'));
/// ```
fn the_paths_the_mappings_name(task: &Path) -> Result<Vec<PathBuf>, (PathBuf, String, bool)> {
    let file: PathBuf = task.join(MAPPINGS_FILE);
    let text: String = read_plain_text_at(file.as_path(), MAPPINGS_LIMIT).map_err(|error| {
        return (
            file.clone(),
            format!("{} ({error})", file.display()),
            is_a_task_that_ended(&error),
        );
    })?;
    let mut paths: Vec<PathBuf> = Vec::new();
    for line in text.lines() {
        // The five fields before the path are the addresses, the permissions, the offset, the device and the inode.
        let Some(path) = line.splitn(6, ' ').nth(5) else {
            continue;
        };
        let trimmed: &str = path.trim();
        if !trimmed.starts_with('/') {
            continue;
        }
        paths.push(without_the_removal_suffix(PathBuf::from(trimmed)));
    }
    return Ok(paths);
}

/// What:
///  One path as the kernel printed it,
///  without the suffix it appends to a removed file.
/// Why:
///  The suffix is the kernel's note that the name is gone and not part of the
///  name,
///  so a path that kept it would never compare equal to a mount point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clean = text.endsWith(' (deleted)') ? text.slice(0, -' (deleted)'.length) : text;
/// ```
fn without_the_removal_suffix(path: PathBuf) -> PathBuf {
    let text: &str = match path.to_str() {
        Some(text) => text,
        None => return path,
    };
    let Some(clean) = text.strip_suffix(DELETED_SUFFIX) else {
        return path;
    };
    return PathBuf::from(clean);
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
    return mount_points
        .iter()
        .any(|point| return path.starts_with(point));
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
    return process
        .file_name()
        .and_then(|name| return name.to_str())
        .and_then(|text| return text.parse::<i32>().ok());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_tasks_a_holder_namespace_has_tests.rs"]
mod tests;
