//! What:
//!  The commit service's deletion of the renamed folder of an ordinary worktree.
//! Why:
//!  The person's command hands the folder over by one rename and answers;
//!  this handler deletes that folder later with the held-parent walk,
//!  at idle I/O priority and within the process's slow-work budget,
//!  after proving the opened folder is the object the record names.

// What:     `Verdict` is what a service handler answers the queue.
// Why:      The drain settles the record with this answer and reports a failure.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Verdict } from '../work_item_kinds_and_their_names';
// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
// What:     `WorkItem` is one queued job.
// Why:      The handler reads the hidden path and recorded identity from it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WorkItem } from '../work_item_record';
// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
// What:     `ObjectId` is the device, inode and birth time of an open directory.
// Why:      The service compares the opened folder's digest with the record's digest.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ObjectId } from '../fs_beneath_identity';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_of,
};
// What:     `open_root` and `open_directory_at` open a parent and one plain name below it without following a link.
// Why:      No path is resolved again between the identity check and the deletion.
//
// In TS you'd write (pseudocode):
// ```ts
// import { openDirectoryAt, openRoot } from '../fs_beneath_open';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_root,
};
// What:     `remove_tree_beneath` is the held-parent walk that never follows a link and never crosses a filesystem.
// Why:      It is the one walk every removal of this program uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { removeTreeBeneath, Removal } from '../removing_a_folder_tree_below_a_held_parent_folder';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::removing_a_folder_tree_below_a_held_parent_folder::{
    Removal,
    remove_tree_beneath,
};
// What:     `is_a_leaving_name` checks the hidden name's shape.
// Why:      A record can only delete a folder named the way this program names its leaving folders.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isALeavingName } from './worktree_removal_takes_its_pending_deletions';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_takes_its_pending_deletions::is_a_leaving_name;
// What:     `plain_folder_identity_digest` derives the forty-digit digest from an identity.
// Why:      The record stores only that digest and the service recomputes it from the folder it opened.
//
// In TS you'd write (pseudocode):
// ```ts
// import { plainFolderIdentityDigest } from './worktree_removal_plain_folder_hand_over';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_plain_folder_hand_over::plain_folder_identity_digest;
// What:     `run_on_runtime` enters the process runtime from a synchronous service thread.
// Why:      The deletion then runs as one job of the blocking pool inside its slow-work budget.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runOnRuntime } from '../lazy_runtime';
// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
// What:     `RuntimeError` is the refusal a runtime build gives.
// Why:      The test build's runtime is private to its module, so the error is named from the type's own file.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RuntimeError } from '../what_a_built_runtime_is';
// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::what_a_built_runtime_is::RuntimeError;
// What:     `run_a_slow_job_within_the_budget` takes a place of the slow-work budget and runs one job.
// Why:      The service's deletion is slow work nobody waits for.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runASlowJobWithinTheBudget } from '../blocking_jobs_within_the_budget';
// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_slow_job_within_the_budget;
// What:     `Phase` and `reach_transaction_phase` are the test-only pause point.
// Why:      A built-program control holds the service before its deletion to watch the command answer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Phase, reachTransactionPhase } from '../phase_markers_for_crash_tests';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
    reach_transaction_phase,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::fs::File;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     The `ioprio_set(2)` selector that names the calling thread.
/// Why:
///     The idle class belongs to the thread that unlinks,
///     not to the whole service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHO_PROCESS = 1;
/// ```
const WHO_PROCESS: libc::c_int = 1;

/// What:
///     The kernel's I/O priority value of class `idle`:
///     class 3 shifted by thirteen bits.
/// Why:
///     The constants are built here so the class and shift stay visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDLE = (3 << 13) | 0;
/// ```
const IDLE: libc::c_int = (3 << 13) | 0;

/// What:
///     Whether the kernel's answer is a priority it holds.
/// Why:
///     A refused `ioprio_get` answers negative and is no value to restore.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAPriority = (value) => value >= 0;
/// ```
fn is_a_priority(value: &libc::c_int) -> bool {
    return *value >= 0;
}

/// What:
///     This thread's I/O priority now,
///     or nothing when the kernel will not say.
/// Why:
///     The drop restores the value read here,
///     and a write without a read could leave idle behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const priorityHere = () => ioprioGet(0) >= 0 ? ioprioGet(0) : undefined;
/// ```
fn priority_here() -> Option<libc::c_int> {
    // SAFETY: `syscall` reads two integers and writes nothing in this process.
    let found: libc::c_long =
        unsafe { libc::syscall(libc::SYS_ioprio_get, WHO_PROCESS, 0 as libc::c_int) };
    return libc::c_int::try_from(found).ok().filter(is_a_priority);
}

/// What:
///     Ask the kernel to set this thread's I/O priority to `value`.
/// Why:
///     A filesystem without per-thread priority refuses,
///     and the deletion still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setPriorityHere = (value) => ioprioSet(0, value) === 0;
/// ```
fn set_priority_here(value: libc::c_int) -> bool {
    // SAFETY: `syscall` reads three integers and writes nothing in this process.
    let answered: libc::c_long =
        unsafe { libc::syscall(libc::SYS_ioprio_set, WHO_PROCESS, 0 as libc::c_int, value) };
    return answered == 0;
}

/// What:
///  This thread's I/O priority at idle for as long as the value lives,
///  and restored when it drops.
/// Why:
///  A pool thread is reused for other service work,
///  so the priority must return to what it was.
struct LoweredIoPriority {
    /// The priority read before lowering,
    /// when the kernel answered.
    before: Option<libc::c_int>,
    /// Whether this thread was actually lowered.
    lowered: bool,
}

impl LoweredIoPriority {
    /// Lower this thread to the idle I/O class when the kernel allows it.
    fn lower() -> LoweredIoPriority {
        let before: Option<libc::c_int> = priority_here();
        let lowered: bool = before.is_some() && set_priority_here(IDLE);
        return LoweredIoPriority {
            before,
            lowered,
        };
    }
}

impl Drop for LoweredIoPriority {
    fn drop(&mut self) {
        if self.lowered
            && let Some(value) = self.before
        {
            let _restored: bool = set_priority_here(value);
        }
    }
}

/// What:
///  The inputs of one plain-folder deletion,
///  owned so the blocking job can take them.
/// Why:
///  The job runs on the blocking pool and needs the parent path,
///  name,
///  expected identity and digest.
struct PlainDeletion {
    /// The path of the hidden folder,
    /// for messages.
    path: PathBuf,
    /// The parent directory's path.
    parent_path: PathBuf,
    /// The hidden folder's plain name below its parent.
    name: OsString,
    /// The forty-digit digest the record stores.
    expected_digest: String,
}

/// What:
///  Delete the folder the record names if the opened folder is that object.
/// Why:
///  This runs on the blocking pool,
///  at idle priority,
///  and uses the held-parent walk.
fn delete_the_plain_folder_on_the_pool(state: PlainDeletion) -> Verdict {
    let _lowered: LoweredIoPriority = LoweredIoPriority::lower();
    let parent: File = match open_root(state.parent_path.as_path()) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Verdict::Done,
        Err(error) => {
            return Verdict::Retry(format!(
                "the directory {} cannot be opened ({error})",
                state.parent_path.display()
            ));
        }
    };
    let standing: File = match open_directory_at(&parent, state.name.as_os_str()) {
        Ok(opened) => opened,
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                || error.kind() == std::io::ErrorKind::NotADirectory =>
        {
            return Verdict::Done;
        }
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => {
            return Verdict::Failed(format!(
                "{} is not the folder the record names and is a link, so it was left as it is",
                state.path.display()
            ));
        }
        Err(error) => {
            return Verdict::Retry(format!(
                "{} cannot be opened ({error})",
                state.path.display()
            ));
        }
    };
    let actual: ObjectId = match identity_of(&standing) {
        Ok(found) => found,
        Err(error) => {
            return Verdict::Retry(format!(
                "the identity of {} cannot be read ({error})",
                state.path.display()
            ));
        }
    };
    let actual_digest: String = plain_folder_identity_digest(&actual);
    if actual_digest != state.expected_digest {
        return Verdict::Failed(format!(
            "{} is not the folder the record names ({} instead of {}), so it was left as it is; remove it by hand if it is yours",
            state.path.display(),
            actual_digest,
            state.expected_digest
        ));
    }
    if let Err(error) = reach_transaction_phase(Phase::PlainRemovalDeleting, None) {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
            "worktreeRemovalPlainFolderForTheService",
            format!(
                "the phase marker before deleting the plain folder {} failed ({error})",
                state.path.display()
            )
            .as_str(),
        );
    }
    return match remove_tree_beneath(
        state.parent_path.as_path(),
        &parent,
        state.name.as_os_str(),
        Some(actual),
    ) {
        Ok(Removal::Removed | Removal::Absent) => Verdict::Done,
        Err(reason) => Verdict::Retry(format!(
            "the folder {} cannot be removed ({reason})",
            state.path.display()
        )),
    };
}

/// What:
///  Run `delete_the_plain_folder_on_the_pool` on the runtime and within the slow-work budget.
/// Why:
///  A synchronous service thread cannot hold the plain deletion itself while other work needs the pool.
fn delete_with_budget(state: PlainDeletion) -> Verdict {
    let for_job: PlainDeletion = PlainDeletion {
        path: state.path.clone(),
        parent_path: state.parent_path.clone(),
        name: state.name.clone(),
        expected_digest: state.expected_digest.clone(),
    };
    return match run_on_runtime(async move {
        return run_a_slow_job_within_the_budget(move || {
            return delete_the_plain_folder_on_the_pool(for_job);
        })
        .await;
    }) {
        Ok(Ok(verdict)) => verdict,
        Ok(Err(refused)) => Verdict::Retry(format!(
            "the deletion of {} did not run ({refused})",
            state.path.display()
        )),
        Err(RuntimeError::Nested) => delete_the_plain_folder_on_the_pool(state),
        Err(refused) => Verdict::Failed(format!(
            "the deletion of {} cannot start ({refused})",
            state.path.display()
        )),
    };
}

/// What:
///  The service's deletion of one renamed plain worktree folder.
/// Why:
///  The record names an absolute hidden path and the identity digest it must hold;
///  any other folder is left alone and named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteThePlainFolderOf(item: WorkItem): Verdict
/// ```
pub(crate) fn delete_the_plain_folder_of(item: &WorkItem) -> Verdict {
    let path: PathBuf = PathBuf::from(item.parent.as_str());
    if !path.is_absolute() {
        return Verdict::Failed(format!(
            "the record names no absolute path to delete: {}",
            item.parent
        ));
    }
    if !is_a_leaving_name(path.as_path()) {
        return Verdict::Failed(format!(
            "the record names {}, which is not a name a removal gives the folder it renames aside, so it was left as it is",
            path.display()
        ));
    }
    let Some(parent_path) = path.parent() else {
        return Verdict::Failed(format!(
            "the record names no directory to delete below: {}",
            item.parent
        ));
    };
    let Some(name) = path.file_name() else {
        return Verdict::Failed(format!(
            "the record names no directory to delete: {}",
            item.parent
        ));
    };
    if item.oid.len() != 40 || !item.oid.as_bytes().iter().all(u8::is_ascii_hexdigit) {
        return Verdict::Failed(format!(
            "the record of {} names no folder identity digest ({:?}), so nothing proves which folder stands there and it was left as it is",
            path.display(),
            item.oid
        ));
    }
    return delete_with_budget(PlainDeletion {
        path: path.clone(),
        parent_path: parent_path.to_path_buf(),
        name: name.to_os_string(),
        expected_digest: item.oid.clone(),
    });
}
