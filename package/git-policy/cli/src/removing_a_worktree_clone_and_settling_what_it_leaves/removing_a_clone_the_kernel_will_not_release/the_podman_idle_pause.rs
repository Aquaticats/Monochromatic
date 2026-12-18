//! What:
//!  Whether one holder namespace is held by Podman's idle pause process alone,
//!  and the words that name that process and the command that frees its copy.
//! Why:
//!  A rootless Podman pause process stands in a user namespace of its own,
//!  so the kernel locked every mount its namespace copied
//!  (`copy_mnt_ns` in `fs/namespace.c` sets `MNT_LOCKED`),
//!  and an unmount from outside answers `EINVAL`
//!  (measured on Linux 6.8 through `setns(CLONE_NEWNS)` and `umount2` with `MNT_DETACH`).
//!  No removal may signal that process,
//!  because the same process is the one every running container of its account joined,
//!  and `podman system migrate` stops every running container of the account before it replaces the pause process.
//!  So a removal held only by that process refuses and names it and the command a person runs,
//!  and the copy stays as proof demands until the person runs that command.
//!  A namespace with a running container or any second process is no such holder,
//!  and keeps the refusal or the act it had before.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pid = theOnlyPodmanIdlePause(holder.task, namespace, '/proc');   // undefined when another process is there
//! const words = thePodmanPauseRefusalWords(namespace, mounts, pid);
//! ```

use super::the_tasks_a_holder_namespace_has::the_processes_of_one_namespace;
use super::the_tasks_a_holder_namespace_has::the_number_of_a_process_folder;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::podman_idle_pause_process::a_podman_idle_pause_process;
use std::path::Path;

/// The plain words that name the process a rootless Podman leaves standing.
pub(crate) const PODMAN_IDLE_PROCESS_WORD: &str = "Podman's idle pause process";

/// The command that frees the pause process's copies,
/// with the tradeoff a person has to know before typing it.
pub(crate) const PODMAN_SYSTEM_MIGRATE_SENTENCE: &str = "Run `podman system migrate` as the account that started Podman: it stops that idle process and frees every copy it held. That command also stops every running container of that account, so run it only when none is running, and then run the removal again.";

/// What:
///  The process number of the one process in a holder namespace,
///  when that process is Podman's idle pause process and nothing else is in the namespace.
/// Why:
///  The scan keeps one task as evidence for a namespace,
///  and a namespace whose only process is the pause process is the one state this removal names as Podman's.
///  The environment marker is read from the scan's evidence task first,
///  so a namespace of any other process costs one small read and no walk of the process table;
///  the walk then proves no second process stands in the same namespace.
///  A namespace whose task list cannot be read,
///  or that holds a second process,
///  answers nothing and keeps the treatment every holder had before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pid = theOnlyPodmanIdlePause(evidenceTask, namespace, '/proc');
/// ```
pub(crate) fn the_only_podman_idle_pause(
    evidence_task: &Path,
    namespace: &str,
    records_root: &Path,
) -> Option<i32> {
    if !a_podman_idle_pause_process(evidence_task) {
        return None;
    }
    let processes: Vec<std::path::PathBuf> =
        the_processes_of_one_namespace(records_root, namespace).ok()?;
    if processes.len() != 1 {
        return None;
    }
    let task: &Path = processes[0].as_path();
    if !a_podman_idle_pause_process(task) {
        return None;
    }
    return the_number_of_a_process_folder(task);
}

/// What:
///  The sentence that names Podman's idle pause process as the only holder of a clone,
///  every copy it keeps,
///  and the command that frees them.
/// Why:
///  A person reads what holds the worktree and what to type,
///  and the sentence says both without claiming anything was stopped or signalled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = thePodmanPauseRefusalWords(namespace, mounts, pid);
/// ```
pub(crate) fn the_podman_pause_refusal_words(
    namespace: &str,
    mounts: &[(u64, String)],
    pid: i32,
) -> String {
    let mut copies: Vec<String> = Vec::with_capacity(mounts.len());
    for (mount_id, point) in mounts {
        copies.push(format!("`{point}` (mount {mount_id})"));
    }
    return format!(
        "{PODMAN_IDLE_PROCESS_WORD} (process {pid}) in mount namespace {namespace} keeps a copy at {} and is the only holder of the clone; the kernel locked that copy, so no other process can unmount it, and this removal stops and signals no process. {PODMAN_SYSTEM_MIGRATE_SENTENCE}",
        copies.join(", ")
    );
}

/// What:
///  The line one fresh scan prints for a namespace whose only process is Podman's idle pause process.
/// Why:
///  A scan before a delete still refuses the clone while the pause process holds its copy,
///  and its line names where the copy stands,
///  that the process is Podman's,
///  and the command a person runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = thePodmanPauseHolderLine({ namespace, point, mountId, task, pid });
/// ```
pub(crate) fn the_podman_pause_holder_line(
    namespace: &str,
    point: &str,
    mount_id: u64,
    task: &str,
    pid: i32,
) -> String {
    return format!(
        "namespace {namespace} holds it at {point} (mount {mount_id}, read through task {task}), and {PODMAN_IDLE_PROCESS_WORD} (process {pid}) is the only process in that namespace. {PODMAN_SYSTEM_MIGRATE_SENTENCE}"
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_podman_idle_pause_tests.rs"]
mod tests;
