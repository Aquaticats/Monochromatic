//! What:
//!  The worktree work the handlers run after a commit:
//!  emptying the trash a snapshot-made worktree set aside,
//!  filling a new worktree's Cargo build directories,
//!  relinking its copied package state,
//!  deleting what a removal handed over:
//!  the subvolume it renamed out of the person's way,
//!  or the whole worktree a handed-over record names,
//!  making a snapshot ahead of the next add,
//!  and running the repository's automatic upkeep.
//! Why:
//!   Every one of these starts a child or waits for the kernel,
//!  so each is run from the service's own thread,
//!  with no person waiting for it,
//!  and each awaited face keeps the synchronous one's record and reasons.
//!  They share one file because they are the one step a landed commit leaves behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function trashAwaiting(handlers: GitHandlers, item: WorkItem): Promise<Verdict> { /* ... */ }
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::landed_sweep_one_per_repository::{
    LandedSweepIsRunning,
    begin_a_landed_sweep,
};
use super::service_work_git_handlers::GitHandlers;
use super::service_work_handlers_and_verdicts::WorkHandlers;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedSweepControl;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::the_background_commit_helper::landing_commits::maintenance_run::{
    AutoMaintenanceOutcome,
    run_auto_maintenance_with_awaiting,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::time::Duration;

/// The thread name one removal of a whole worktree carries in a process listing,
/// so a removal that gave no answer is recognisable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REMOVAL_THREAD_NAME = 'cli-git-worktree-removal';
/// ```
const REMOVAL_THREAD_NAME: &str = "cli-git-worktree-removal";

/// The thread name one landed sweep carries in a process listing,
/// so a sweep that gave no answer is recognisable.
const LANDED_SWEEP_THREAD_NAME: &str = "cli-git-landed-sweep";

/// The process table a removal reads to see whether anything works in the worktree.
const PROCESS_TABLE: &str = "/proc";

pub(crate) fn trash(item: &WorkItem) -> Verdict {
    return crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_dispose::empty_trash(item);
}

/// What:
///  The same emptying,
/// its entry removals awaited on the runtime.
/// Why:
///   The drain of a round is a task of the runtime,
/// and the synchronous face enters the runtime for `remove_entries`,
/// which is refused there:
/// the trash would stay and the item would settle as failed.
/// The record and the reasons are the synchronous face's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// trashAwaiting(item) { return emptyTrashAwaiting(item); }
/// ```
pub(super) fn trash_awaiting<'a>(
    item: &'a WorkItem
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
    return Box::pin(async move {
        return crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_dispose_awaiting::empty_trash_awaiting(item).await;
    });
}

/// What:
///  Fill the Cargo build directories a new worktree's record names,
/// its clone and its clean awaited on the runtime.
/// Why:
///   The add hands this work over instead of waiting for it
/// (`package_repair_prewarm.rs`),
/// and the round is a task of the runtime,
/// so the tree clone and the Cargo child are awaited here rather than entered from a synchronous face.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// prewarmAwaiting(item) { return prewarmAwaiting(item); }
/// ```
#[cfg(target_os = "linux")]
pub(super) fn prewarm_awaiting<'a>(
    item: &'a WorkItem
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
    return Box::pin(async move {
        // What: the bounds and the search path one tool runs under, built in the program whose figures they are.
        // Why:  the repair library names no program constant, so every bound arrives from here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = theEnvironmentOfThisProcess();
        // ```
        let environment: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment =
            crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job::the_environment_of_this_process();
        return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job::prewarm_awaiting_with(
            item,
            &environment,
        )
        .await;
    });
}

/// What:
///  Relink the copied package state a new worktree's record names,
/// each tool's own install awaited on the runtime.
/// Why:
///   The add hands this work over instead of waiting for it
/// (`package_repair_relink.rs`),
/// and the round is a task of the runtime,
/// so each tool is awaited here rather than started from a synchronous face.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relinkAwaiting(item) { return relinkAwaiting(item); }
/// ```
#[cfg(target_os = "linux")]
pub(super) fn relink_awaiting<'a>(
    item: &'a WorkItem
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
    return Box::pin(async move {
        // What: the bounds and the search path one tool runs under, built here for the same reason as `prewarm_awaiting`'s.
        // Why:  the repair library names no program constant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = theEnvironmentOfThisProcess();
        // ```
        let environment: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment =
            crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job::the_environment_of_this_process();
        return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_job::relink_with(item, &environment).await;
    });
}

/// What:
///  The service's own call for one handed-over record,
///  as the release runs it:
///  the delete of `delete_subvolume_of_with` over this machine's own process table (`/proc`),
///  with no Git setup handed in,
///  so the removal finds the Git this process resolves.
/// Why:
///  Nothing in the release picks a process table or a Git setup,
///  so the call that does the work takes both as arguments and this one supplies the machine's,
///  and every caller that must see the real processes and the release's own Git keeps reading them.
///  A control calls `delete_subvolume_of_with` and hands in the setup of its fixture (issue 6571).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deleteSubvolumeOf = (item) => deleteSubvolumeOfWith(undefined, item, '/proc');
/// ```
pub fn delete_subvolume_of(item: &WorkItem) -> Verdict {
    return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::delete_subvolume_of_with(
        None,
        item,
        Path::new(PROCESS_TABLE),
    );
}

/// What:
///  Delete the subvolume a removal renamed out of the person's way.
/// Why:
///  The removal records the path and returns,
/// so this is where the one kernel call happens,
/// with no person waiting for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// subvolumeDelete(item) { return deleteSubvolumeOf(item); }
/// ```
pub(super) fn subvolume_delete(item: &WorkItem) -> Verdict {
    return delete_subvolume_of(item);
}

/// What:
///  The same delete,
///  run on a thread of its own that no runtime owns.
/// Why:
///  The removal of a whole worktree starts Git,
///  and a step the wrapper watches is waited for through the runtime,
///  which refuses a call made from inside itself,
///  while a thread of the blocking pool still carries that runtime with it.
///  So the removal gets a thread of its own,
///  and the round awaits its answer no longer than a bulk Git step may take:
///  a thread the system refuses,
/// and one that gives no answer at the ceiling,
/// are both a removal that did not run,
///  and the record keeps its lease for the next round.
///  Before this,
/// every removal the service made answered "the runtime that runs this command's waits was asked for
///  from inside itself",
///  which read as ignored files nothing could vouch for,
///  and the service kept every worktree it was handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// subvolumeDeleteAwaiting(item) { return await withAnOwnThreadWithin(OBJECT_STEP_CEILING, () => deleteSubvolumeOf(item)); }
/// ```
pub(super) fn subvolume_delete_awaiting<'a>(
    item: &'a WorkItem
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
    return Box::pin(async move {
        let held: WorkItem = item.clone();
        let (sender, receiver): (
            tokio::sync::oneshot::Sender<Verdict>,
            tokio::sync::oneshot::Receiver<Verdict>,
        ) = tokio::sync::oneshot::channel::<Verdict>();
        let started = std::thread::Builder::new()
            .name(String::from(REMOVAL_THREAD_NAME))
            .spawn(move || {
                // A round that stopped waiting is gone with its receiver, and the verdict goes with the send.
                let _sent = sender.send(delete_subvolume_of(&held));
            });
        if started.is_err() {
            return Verdict::Retry(format!(
                "the system refused a thread for the removal of {}",
                item.repository.display()
            ));
        }
        return match tokio::time::timeout(
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OBJECT_STEP_CEILING,
            receiver,
        )
        .await
        {
            Ok(Ok(verdict)) => verdict,
            // The thread went without a verdict, which a removal cannot do while it runs.
            Ok(Err(_dropped)) => Verdict::Retry(format!(
                "the removal of {} gave no verdict",
                item.repository.display()
            )),
            Err(_expired) => Verdict::Retry(format!(
                "the removal of {} gave no answer within {:?}",
                item.repository.display(),
                crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OBJECT_STEP_CEILING
            )),
        };
    });
}

/// What:
///  Run one merge's landed sweep with the Git setup of these handlers.
/// Why:
///  The sweep reads the record the merge wrote,
///  examines every candidate worktree and records what was removed or left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landedSweep(handlers, item) { return handleLandedSweep(handlers.context, item, '/proc'); }
/// ```
pub(super) fn landed_sweep(
    handlers: &GitHandlers,
    item: &WorkItem,
) -> Verdict {
    return crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep(
        Some(&handlers.context),
        item,
        Path::new(PROCESS_TABLE),
    );
}

/// What:
///  The same sweep,
///  run on a thread of its own that no runtime owns.
/// Why:
///  The sweep starts Git and reads worktree records,
///  and a step the wrapper watches is waited for through the runtime,
///  which refuses a call made from inside itself.
///  So the sweep gets a thread of its own,
///  and the round awaits its answer no longer than a bulk Git step may take.
///  A thread the system refuses and one that gives no answer at the ceiling are both a sweep that did not finish,
///  and the record keeps its lease for the next round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landedSweepAwaiting(handlers, item) { return await withAnOwnThreadWithin(OBJECT_STEP_CEILING, () => landedSweep(handlers, item)); }
/// ```
pub(super) fn landed_sweep_awaiting<'a>(
    handlers: &'a GitHandlers,
    item: &'a WorkItem,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
    return landed_sweep_awaiting_within(
        handlers,
        item,
        PathBuf::from(PROCESS_TABLE),
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OBJECT_STEP_CEILING,
        None,
    );
}

/// What:
///  The same sweep awaited for no longer than `ceiling`,
///  with an optional stand-in that runs before each look at a worktree.
/// Why:
///  A control states a ceiling it can spend in a moment and makes one look slow.
///
pub(crate) fn landed_sweep_awaiting_within<'a>(
    handlers: &'a GitHandlers,
    item: &'a WorkItem,
    proc_root: PathBuf,
    ceiling: Duration,
    before_worktree: Option<Arc<dyn Fn(&Path) + Send + Sync>>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
    return Box::pin(async move {
        let Some(running) = begin_a_landed_sweep(item.git_dir.as_path()) else {
            return Verdict::Retry(format!(
                "another landed sweep of {} is running",
                item.repository.display()
            ));
        };
        let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
            handlers.context.clone();
        let held: WorkItem = item.clone();
        let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let sweep_stop: Arc<AtomicBool> = Arc::clone(&stop);
        let (sender, receiver): (
            tokio::sync::oneshot::Sender<Verdict>,
            tokio::sync::oneshot::Receiver<Verdict>,
        ) = tokio::sync::oneshot::channel::<Verdict>();
        let started = std::thread::Builder::new()
            .name(String::from(LANDED_SWEEP_THREAD_NAME))
            .spawn(move || {
                let _running: LandedSweepIsRunning = running;
                let control: LandedSweepControl = LandedSweepControl::with(sweep_stop, before_worktree);
                let _sent = sender.send(
                    crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep_with_control(
                        Some(&context),
                        &held,
                        proc_root.as_path(),
                        &control,
                    ),
                );
            });
        if started.is_err() {
            return Verdict::Retry(format!(
                "the system refused a thread for the landed sweep of {}",
                item.repository.display()
            ));
        }
        return match tokio::time::timeout(ceiling, receiver).await {
            Ok(Ok(verdict)) => verdict,
            Ok(Err(_dropped)) => Verdict::Retry(format!(
                "the landed sweep of {} gave no verdict",
                item.repository.display()
            )),
            Err(_expired) => {
                stop.store(true, Ordering::SeqCst);
                Verdict::Retry(format!(
                    "the landed sweep of {} gave no answer within {ceiling:?}",
                    item.repository.display()
                ))
            }
        };
    });
}

/// What:
///  Make one snapshot of a worktree ahead of the next add,
/// where the caller has no runtime to hand a job to.
/// Why:
///   The call is one btrfs ioctl and starts no child,
/// so a synchronous caller blocks here itself;
/// the round awaits it on the blocking pool through `snapshot_ahead_awaiting`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// snapshotAhead(item) { return makeOneAhead(item); }
/// ```
#[cfg(target_os = "linux")]
pub(super) fn snapshot_ahead(item: &WorkItem) -> Verdict {
    return crate::extra_working_folders_for_one_project::taking_a_copy_the_service_made_ahead_and_making_one::worktree_snapshot_ahead_job::snapshot_ahead(item);
}

/// What:
///  Make a snapshot of a worktree ahead of the next add,
/// on a thread of the blocking pool.
/// Why:
///  The ioctl waits for a btrfs transaction commit of the whole filesystem,
/// so a worker of the runtime must not hold it:
/// the commits queued behind this one would wait on it too.
/// The service's own thread is what takes the wait,
/// and the add that asked for the snapshot waits for the answer instead of for the kernel
/// (`worktree_snapshot_ahead.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// snapshotAheadAwaiting(item) { return makeOneAhead(item); }
/// ```
#[cfg(target_os = "linux")]
pub(super) fn snapshot_ahead_awaiting<'a>(
    item: &'a WorkItem
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
    return Box::pin(async move {
        let held: WorkItem = item.clone();
        return match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_slow_job_within_the_budget(
            move || {
                return crate::extra_working_folders_for_one_project::taking_a_copy_the_service_made_ahead_and_making_one::worktree_snapshot_ahead_job::snapshot_ahead(&held);
            },
        )
        .await
        {
            Ok(verdict) => verdict,
            // Nothing was made and nothing is lost: the record keeps its lease and the next round finds it.
            Err(reason) => Verdict::Retry(format!(
                "the snapshot ahead of {} did not run ({reason})",
                item.repository.display()
            )),
        };
    });
}

/// What:
///  Run one job of the upkeep on a thread of its own,
///  wait for it up to the ceiling,
///  and write what it came to in the service's log.
///  `J: FnOnce() -> Vec<String> + Send + 'static` says the job is a function called once,
///  which may move to another thread and borrows nothing that could end before it.
/// Why:
///  Finishing an exchange starts Git,
///  which a thread of the blocking pool cannot do,
///  and both jobs may read every file of a clone,
///  which no worker of the runtime may do.
///  A job that outlasts the ceiling goes on,
///  and its records keep a second one from starting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function onAThreadOfItsOwn(threadName: string, what: string, job: () => string[]): Promise<void>;
/// ```
async fn on_a_thread_of_its_own_awaiting<J>(
    thread_name: &'static str,
    what: &'static str,
    job: J,
) where
    J: FnOnce() -> Vec<String> + Send + 'static,
{
    let (sender, receiver): (
        tokio::sync::oneshot::Sender<Vec<String>>,
        tokio::sync::oneshot::Receiver<Vec<String>>,
    ) = tokio::sync::oneshot::channel::<Vec<String>>();
    let started = std::thread::Builder::new()
        .name(String::from(thread_name))
        .spawn(move || {
            // Nobody waits for this work, so it yields the processor to everybody else; the thread ends with it,
            // and threads it starts inherit the same.
            // SAFETY: `setpriority` takes plain numbers and changes only the calling thread's scheduling.
            let _lowered: libc::c_int =
                unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, UPKEEP_NICENESS) };
            let _sent = sender.send(job());
        });
    let lines: Vec<String> = if started.is_err() {
        vec![String::from("the system refused a thread for it")]
    } else {
        match tokio::time::timeout(
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OBJECT_STEP_CEILING,
            receiver,
        )
        .await
        {
            Ok(Ok(found)) => found,
            Ok(Err(_dropped)) => vec![String::from("the job gave no answer")],
            Err(_expired) => vec![String::from("the job still runs")],
        }
    };
    for line in lines {
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log(
            format!("{what}: {line}").as_str(),
        );
    }
    return;
}

/// The name of the thread the unfinished adds are tried on.
const UNFINISHED_ADD_THREAD_NAME: &str = "unfinished-add";

/// The name of the thread the refused clones are settled and looked through on.
const REFUSED_CLONE_THREAD_NAME: &str = "refused-clone";

/// The lowest scheduling priority Linux gives a thread.
const UPKEEP_NICENESS: libc::c_int = 19;

/// The common Git directory of a worktree's own Git directory.
fn common_directory_of(git_dir: &std::path::Path) -> std::path::PathBuf {
    let Some(parent) = git_dir.parent() else {
        return git_dir.to_path_buf();
    };
    let is_worktrees = match parent.file_name() {
        Some(name) => name == "worktrees",
        None => false,
    };
    if is_worktrees && let Some(common) = parent.parent() {
        return common.to_path_buf();
    }
    return git_dir.to_path_buf();
}

/// What:
///  What one upkeep does about Git's maintenance in a repository that may be shallow:
///  whether to skip it,
///  and the line to log,
///  which only the first skip of a shallow spell carries.
///  `&Path` borrows the shared Git directory;
///  `&AtomicBool` borrows a true-or-false flag that threads may change without a lock
///  (its sibling `bool` cannot be changed through a shared borrow).
/// Why:
///  A shallow history hides commits,
///  and maintenance may drop what nothing it can see reaches (issue 7298).
///  Saying so after every commit would bury the service's log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maintenanceWhileShallow(common: string, said: { value: boolean }): { skip: boolean; line?: string };
/// ```
fn maintenance_while_shallow(
    common: &std::path::Path,
    said: &std::sync::atomic::AtomicBool,
) -> (bool, Option<String>) {
    let shallow: std::path::PathBuf = common.join("shallow");
    if !shallow.exists() {
        // `.store(false, ..)` writes the flag, so a later shallow spell is said again. `Ordering::Relaxed` asks for no
        //  ordering with other memory, which a flag that guards nothing does not need.
        said.store(false, std::sync::atomic::Ordering::Relaxed);
        // `(a, b)` is a pair; `None` is "no text".
        return (false, None);
    }
    // `.swap(true, ..)` writes `true` and answers what was there, in one step.
    if said.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return (true, None);
    }
    // `Some(..)` is the "present" case; `format!` builds the owned line.
    return (
        true,
        Some(format!(
            "no maintenance while the repository is shallow ({} cuts its history); `git fetch --unshallow` brings the whole history back",
            shallow.display()
        )),
    );
}

/// What:
///  Whether this service has said that it skips maintenance.
///  `static` is one value for the whole process;
///  `AtomicBool` is a flag threads may change without a lock.
/// Why:
///  One service serves many commits and says it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let saidTheShallowSkip = false;
/// ```
static SAID_THE_SHALLOW_SKIP: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub(crate) fn maintenance(
    handlers: &GitHandlers,
    item: &WorkItem,
) -> Verdict {
    return match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        handlers.maintenance_awaiting(item),
    ) {
        Ok(verdict) => verdict,
        Err(refusal) => Verdict::Failed(format!("the automatic upkeep could not run: {refusal}")),
    };
}

pub(crate) fn maintenance_awaiting<'a>(
    handlers: &'a GitHandlers,
    item: &'a WorkItem,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
    return Box::pin(async move {
        // `(skip, line)` takes the pair apart; `if let Some(..)` runs only where there is a line to log.
        let (skip, skip_line) = maintenance_while_shallow(
            common_directory_of(item.git_dir.as_path()).as_path(),
            &SAID_THE_SHALLOW_SKIP,
        );
        if let Some(said) = skip_line {
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log(
                said.as_str(),
            );
        }
        // A skipped maintenance is not tried again: the next landed commit queues another.
        let answer: Verdict = if skip {
            // `Skipped` settles the item like a finished one, and the drain does not write that maintenance ran.
            Verdict::Skipped(String::from("the repository is shallow"))
        } else {
            match run_auto_maintenance_with_awaiting(
                &handlers.context,
                item.repository.as_path(),
                None,
            )
            .await
            {
                Ok(AutoMaintenanceOutcome::Exited(code)) if code != 0 => {
                    Verdict::Failed(format!("it exited with status {code}"))
                }
                Ok(_) => Verdict::Done,
                Err(error) => Verdict::Failed(format!("{error:?}")),
            }
        };
        // The upkeep is where the wrapper prunes the references it keeps built commits on, by age and by size: the
        //  person's commit has returned, and nothing a command waits for is behind this step
        //  (`kept_reference_pass.rs`).
        crate::a_hidden_copy_of_git_data_for_preparing_commits::the_references_kept_for_unlanded_commits::kept_reference_pass::prune_after_a_commit(
            &handlers.context,
            item.git_dir.as_path(),
        )
        .await;
        let common: std::path::PathBuf = common_directory_of(item.git_dir.as_path());
        for line in crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::finish_the_removal_plans_live_and_watch(
            common.as_path(),
        ) {
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log(
                format!("the removal plan pass: {line}").as_str(),
            );
        }
        let for_the_clones: std::path::PathBuf = common.clone();
        on_a_thread_of_its_own_awaiting(
            REFUSED_CLONE_THREAD_NAME,
            "the proof-refused clone settle",
            move || {
                return crate::the_background_commit_helper::settling_a_proof_refused_clone_whose_worktree_is_gone::the_live_settling_proof_refused_clones::settle_the_live_proof_refused_clones(
                    for_the_clones.as_path(),
                );
            },
        )
        .await;
        let real_git: std::path::PathBuf = handlers.context.real_git.clone();
        on_a_thread_of_its_own_awaiting(
            UNFINISHED_ADD_THREAD_NAME,
            "the unfinished add settle",
            move || {
                return crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::unfinished_add_attempts::settle_the_unfinished_adds_no_command_waits_for(
                    common.as_path(),
                    real_git.as_path(),
                );
            },
        )
        .await;
        return answer;
    });
}

/// The shallow skip's controls stay out of the release executable.
#[cfg(test)]
#[path = "service_work_worktree_upkeep_tests.rs"]
mod tests;
