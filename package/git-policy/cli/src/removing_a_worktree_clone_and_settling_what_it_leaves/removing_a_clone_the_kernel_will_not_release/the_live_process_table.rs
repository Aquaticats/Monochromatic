//! What:
//!  The live answer to one holder namespace's tasks:
//!  the kernel's own process table,
//!  read one namespace at a time.
//! Why:
//!  The act weighs every task of a holder namespace,
//!  so it needs the thread groups of a namespace and not the scan's one
//!  evidence thread,
//!  and a release reads `/proc` while a control reads a fixture tree,
//!  so the root travels with the value rather than being a constant here.
//!  This folder may not name the folder that owns the shared namespace walk
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`),
//!  so the walk of one namespace's threads is written here and reads nothing
//!  else of that folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tasks = new TheLiveProcessTable('/proc').theProcessesOf('mnt:[4026532001]');
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::MOST_BLOCKERS_ONE_ACT_HOLDS;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::namespace_owner::read_the_owner;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::{
    THE_LINE_LIMIT,
    the_path_the_line_prints,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    CONTROL_GROUP_FILE,
    DELETED_SUFFIX,
    DESCRIPTORS_FOLDER,
    HowItHolds,
    MAPPINGS_FILE,
    MAPPINGS_LIMIT,
    MOUNT_NAMESPACE_LINK,
    NAMESPACES_FOLDER,
    ROOT_LINK,
    TaskHolds,
    WORKING_DIRECTORY_LINK,
    WhyTheTaskWasNotRead,
    is_under,
};
use std::path::{
    Path,
    PathBuf,
};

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
        let processes: Vec<PathBuf> = the_processes_of_one_namespace(self.records_root, namespace)?;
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
    ) -> Result<String, WhyTheTaskWasNotRead> {
        let link: PathBuf = task.join(NAMESPACES_FOLDER).join(MOUNT_NAMESPACE_LINK);
        return std::fs::read_link(link.as_path())
            .map(|target| return target.to_string_lossy().into_owned())
            .map_err(|error| return why_the_task_was_not_read(link.as_path(), &error));
    }

    fn the_control_group_line_of(
        &self,
        task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        let file: PathBuf = task.join(CONTROL_GROUP_FILE);
        let text: String = read_plain_text_at(file.as_path(), THE_LINE_LIMIT)
            .map_err(|error| return why_the_task_was_not_read(file.as_path(), &error))?;
        return match the_path_the_line_prints(text.as_str()) {
            Some(_path) => Ok(text),
            None => Err(WhyTheTaskWasNotRead::Refused {
                at: file.display().to_string(),
                answer: String::from("it printed no unified control-group line"),
            }),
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
///  The reason one task's mappings could not be read,
///  in words a person can act on.
/// Why:
///  A table past the bound is neither a damaged file nor a blind spot:
///  it is a program whose own mapped files are more than this command reads,
///  and the one thing that shortens the table is that program's end,
///  so the sentence names the bound and the way forward
///  rather than the bare `it is larger than this command reads` a person cannot use
///  (the second-pass read's finding L5 of `0.6.1-alpha.59`).
///  The two states the plain-file read answers as `InvalidData` are named together,
///  because both are the same thing to a person here:
///  the kernel's table is one this command does not read whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = error.kind === 'invalidData'
///   ? `${file} is past the ${MAPPINGS_LIMIT} bytes ... close the program ...`
///   : `${file} (${error})`;
/// ```
fn the_reason_a_mappings_table_could_not_be_read(
    file: &Path,
    error: &std::io::Error,
) -> String {
    if error.kind() != std::io::ErrorKind::InvalidData {
        return format!("{} ({error})", file.display());
    }
    return format!(
        "{} is past the {MAPPINGS_LIMIT} bytes this command reads of one task's mapped files, or is not the text it reads, so whether that task holds the clone cannot be told: close the program whose process it is and run the removal again",
        file.display()
    );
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
///  Why one refused read of one file of a task answered nothing,
///  told by the kernel's own error.
/// Why:
///  `ENOENT` and `ESRCH` are the two answers a read of a task that ended gives,
///  which the weighing skips without a word,
///  and every other refusal is a read this process may not make,
///  which the weighing skips too and the removal's report names
///  (issue 6821).
///  The file travels beside the answer because a sentence that said only what
///  the kernel answered would not say which of the task's files was refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const why = isATaskThatEnded(error) ? 'the-task-ended' : { kind: 'refused', at: file, answer: error.message };
/// ```
fn why_the_task_was_not_read(
    file: &Path,
    error: &std::io::Error,
) -> WhyTheTaskWasNotRead {
    if is_a_task_that_ended(error) {
        return WhyTheTaskWasNotRead::TheTaskEnded;
    }
    return WhyTheTaskWasNotRead::Refused {
        at: file.display().to_string(),
        answer: error.to_string(),
    };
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
///  A line whose last field is no path (`[heap]`,
///  `[stack]`,
///  `[vdso]`) names no file and is skipped.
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
            the_reason_a_mappings_table_could_not_be_read(file.as_path(), &error),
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
///  Every process folder of one mount namespace,
///  one per thread group,
///  in the kernel's own order of their numbers.
/// Why:
///  A signal names a process and not a thread,
///  so a namespace's threads are folded to their thread groups here,
///  and the kernel's own order keeps a control's list stable.
///  A thread that took a mount namespace of its own is skipped:
///  its process's own folder names the namespace its other threads share,
///  so a process no thread of which is in the holder's namespace is one the
///  holder's copy does not need ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const byNumber = new Set(threads.map((t) => Number(t.thread.split('/')[2])));
/// return [...byNumber].sort((a, b) => a - b).map((n) => `${root}/${n}`);
/// ```
pub(super) fn the_processes_of_one_namespace(
    records_root: &Path,
    namespace: &str,
) -> Result<Vec<PathBuf>, String> {
    let entries = std::fs::read_dir(records_root).map_err(|refusal| {
        return format!("{} could not be listed ({refusal})", records_root.display());
    })?;
    let mut processes: std::collections::BTreeSet<PathBuf> = std::collections::BTreeSet::new();
    for listed in entries {
        let Ok(entry) = listed else {
            continue;
        };
        let process: PathBuf = entry.path();
        if !process
            .file_name()
            .and_then(|name| return name.to_str())
            .is_some_and(|name| return name.chars().all(|one| return one.is_ascii_digit()))
        {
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
