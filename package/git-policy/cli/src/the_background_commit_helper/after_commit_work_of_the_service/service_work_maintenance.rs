//! What:
//!  The automatic upkeep the handlers of the commit service run after a commit:
//!  Git's maintenance in a repository that may be shallow,
//!  the line said once for a shallow spell,
//!  the references kept for unlanded commits pruned by age and size,
//!  the removal plan pass,
//!  and the two looks started beside the drain.
//! Why:
//!   Every one of these starts a child or waits for the kernel,
//!  so each is run from the service's own thread,
//!  with no person waiting for it,
//!  and each awaited face keeps the synchronous one's record and reasons.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! maintenance(handlers, item) { return runOnRuntime(handlers.maintenanceAwaiting(item)); }
//! ```

use super::service_work_git_handlers::GitHandlers;
use super::service_work_handlers_and_verdicts::WorkHandlers;
use crate::the_background_commit_helper::landing_commits::maintenance_run::{
    AutoMaintenanceOutcome,
    run_auto_maintenance_with_awaiting,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::{
    log,
    warn,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_prune::prune;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_limits_of_the_saved_copies::discarded_prune_limits::Limits;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::load_repository_config;
use monochromatic_waits_logs_and_checksums::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::{
    COMMIT_TIMING_LOG,
    WORKTREE_ADD_TIMING_LOG,
};
use monochromatic_waits_logs_and_checksums::how_long_the_program_waits_for_git_steps::longest_waits::AFTER_COMMIT_STATE_CEILING;
use monochromatic_waits_logs_and_checksums::lines_printed_for_the_person::log_generations_kept_to_a_bound::{
    UNPINNED_LOG,
    trim_generations,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::{
    TheAnswerOfAJobAwaited,
    run_a_job_awaited_no_longer_than,
};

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
///  Keep the try count an unfinished-add record carries,
///  for the look it starts or shares.
/// Why:
///  One upkeep run settles every maintenance record of a repository,
///  so each of their records still hands its slot's try count to the look.
pub(super) fn note_unfinished_add_try(item: &WorkItem) {
    if item.branch_ref
        == crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::UNFINISHED_ADD_REFERENCE
        && !item.parent.is_empty()
    {
        crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_ask_the_commit_service::note_the_try_count(
            common_directory_of(item.git_dir.as_path()).as_path(),
            item.parent.as_str(),
            item.tries,
        );
    }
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
pub(super) fn maintenance_while_shallow(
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

/// What:
///  The limits of the folder of saved copies,
///  from the settings file of the worktree the commit was made in,
///  else from the one of the main checkout,
///  else the defaults.
/// Why:
///  The worktree of a commit is often gone when its upkeep runs,
///  and a repository that keeps its copies for longer says so in the main checkout too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function limitsOfTheSavedCopies(worktree: string, common: string): Limits; // throws when a settings file cannot be read
/// ```
///
/// # Errors
/// A settings file is there and cannot be read.
fn limits_of_the_saved_copies(
    worktree: &std::path::Path,
    common: &std::path::Path,
) -> Result<Limits, String> {
    let main_checkout: Option<&std::path::Path> = common
        .file_name()
        .filter(|name| return *name == ".git")
        .and(common.parent());
    for root in [Some(worktree), main_checkout].into_iter().flatten() {
        match load_repository_config(root) {
            Ok(loaded) if loaded.source.is_some() => return Ok(loaded.config.discarded),
            Ok(_no_settings_file) => {}
            Err(error) => {
                return Err(format!(
                    "the settings of {} could not be read ({error})",
                    root.display()
                ));
            }
        }
    }
    return Ok(Limits::default());
}

/// What:
///  Applies the age and size limits to the folder of saved copies of one repository.
/// Why:
///  A landing sets dead index locks aside there,
///  and no command a person waits for runs the pass.
///  Settings that cannot be read stop the pass until a later commit:
///  the defaults could remove what those settings keep.
///  The log gets a line only when a copy went or could not go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pruneTheSavedCopies([worktree, common]: [string, string]): void;
/// ```
fn prune_the_saved_copies((worktree, common): (std::path::PathBuf, std::path::PathBuf)) {
    let limits: Limits = match limits_of_the_saved_copies(worktree.as_path(), common.as_path()) {
        Ok(found) => found,
        Err(reason) => {
            warn(format!("no saved copy was removed: {reason}").as_str());
            return;
        }
    };
    let elapsed: std::time::Duration = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let now_ms: i64 = i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX);
    let outcome = prune(common.as_path(), now_ms, limits, None);
    if !outcome.removed.is_empty() {
        log(format!("saved copies: {} removed", outcome.removed.len()).as_str());
    }
    if let Some(first) = outcome.problems.first() {
        warn(
            format!(
                "saved copies: {} problems, the first: {}",
                outcome.problems.len(),
                first.message().trim_end()
            )
            .as_str(),
        );
    }
}

/// What:
///  Brings the timing logs of commits and of worktree adds under their history bound.
/// Why:
///  A rotation starts the same pass on a thread of the command that logged,
///  and a command that ends first ends the thread,
///  so these two logs grew far beyond the bound.
///  The service outlives the pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trimTheTimingLogs(common: string): void;
/// ```
fn trim_the_timing_logs(common: &std::path::Path) {
    for log in [COMMIT_TIMING_LOG.current, WORKTREE_ADD_TIMING_LOG.current] {
        if let Err(error) = trim_generations(common.join(log).as_path(), &UNPINNED_LOG) {
            warn(format!("the old files of {log} could not be listed: {error}").as_str());
        }
    }
}

/// Removes what the limits of the timing logs and of the saved copies let go,
/// as one job,
/// because both only list and remove in the common Git folder while no command waits.
fn prune_the_timing_logs_and_the_saved_copies(folders: (std::path::PathBuf, std::path::PathBuf)) {
    trim_the_timing_logs(folders.1.as_path());
    prune_the_saved_copies(folders);
}

/// What:
///  Runs the daily pass over the commit services of removed worktrees in its state and runtime folders,
///  at idle disk priority.
/// Why:
///  The pass reads every instance of the account,
///  and the job runs on a blocking thread so no work a person waits for reads behind it.
///  `(runtime, state)` is the pair of owned folders the job takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopUnitsPassInAJob([runtime, state]: [string, string]): void
/// ```
fn stop_units_pass_in_a_job((runtime_dir, state_dir): (std::path::PathBuf, std::path::PathBuf)) {
    // What: lowers this thread's disk priority until the guard goes out of scope.
    // Why:  the sweep reads the account's state at idle priority so a person's work reads first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using quiet = LoweredIoPriority.lower();
    // ```
    let _quiet: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::idle_io_priority::LoweredIoPriority =
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::idle_io_priority::LoweredIoPriority::lower();
    // What: the runtime and state folders as the sweep's `UnitFolders` borrows them.
    // Why:  the sweep names both places for every instance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = { runtimeDir: runtime, stateDir: state };
    // ```
    let folders =
        crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::UnitFolders {
            runtime_dir: runtime_dir.as_path(),
            state_dir: Some(state_dir.as_path()),
        };
    // What: runs the pass when its note says one is due.
    // Why:  the pass itself decides from its note whether a day has passed or another service holds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runTheStopUnitsPassIfDue(folders, new Date(), SHIPPED_LIMITS);
    // ```
    let _ran: bool = crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_stop_units_pass::run_the_stop_units_pass_if_due(
        &folders,
        std::time::SystemTime::now(),
        &crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_stop_units_pass::SHIPPED_LIMITS,
    );
}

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
        // What: the main checkout's service brings the repository's functions index up to date after a landing,
        //       on a blocking job at idle I/O priority.
        // Why:  main may have moved, and no person waits for the index; a service that is not the main checkout's looks at none of it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (common === item.gitDir) await inABlockingJob(() => updateTheFunctionsIndexInAJob([handlers.context, item.repository, item.gitDir]));
        // ```
        if common.as_path() == item.git_dir.as_path() {
            let folders: (monochromatic_waits_logs_and_checksums::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext, std::path::PathBuf, std::path::PathBuf) =
                (handlers.context.clone(), item.repository.clone(), item.git_dir.clone());
            match run_a_job_awaited_no_longer_than(
                AFTER_COMMIT_STATE_CEILING,
                folders,
                crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_functions_index::update_the_functions_index_in_a_job,
            )
            .await
            {
                TheAnswerOfAJobAwaited::Ran(Ok(update)) => log(format!(
                    "the functions index of main: rebuilt={} changed_files={} files_read={} source_bytes_read={}",
                    update.rebuilt, update.changed_files, update.files_read, update.source_bytes_read
                ).as_str()),
                TheAnswerOfAJobAwaited::Ran(Err(reason)) => warn(format!(
                    "the functions index of main was not brought up to date: {reason}"
                ).as_str()),
                TheAnswerOfAJobAwaited::NotRun => warn(
                    "the functions index of main was not brought up to date: no place of the blocking pool came in time",
                ),
                TheAnswerOfAJobAwaited::NoAnswer => warn(
                    "the functions index of main goes on beside the upkeep",
                ),
            }
        }
        // A job of the blocking pool, because a folder of many copies takes long to remove and a mount can stop answering.
        match run_a_job_awaited_no_longer_than(
            AFTER_COMMIT_STATE_CEILING,
            (item.repository.clone(), common.clone()),
            prune_the_timing_logs_and_the_saved_copies,
        )
        .await
        {
            TheAnswerOfAJobAwaited::Ran(()) => {}
            TheAnswerOfAJobAwaited::NotRun => {
                warn(
                    "no saved copy and no old timing log was removed: no place of the blocking pool came in time",
                );
            }
            TheAnswerOfAJobAwaited::NoAnswer => {
                warn(
                    "the pass over the timing logs and the saved copies goes on beside the upkeep",
                );
            }
        }
        // What: runs the daily stop-units pass when this service knows the account's folders.
        // Why:  a removed worktree's journal, note and socket go without a person typing the command.
        //       It is a slow job, so a commit or a push that waits never reads behind it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (handlers.accountFolders) await runInABlockingJob(() => stopUnitsPassInAJob(handlers.accountFolders));
        // ```
        if let Some((runtime_dir, state_dir)) = handlers.account_folders() {
            let folders: (std::path::PathBuf, std::path::PathBuf) =
                (runtime_dir.to_path_buf(), state_dir.to_path_buf());
            match run_a_job_awaited_no_longer_than(
                AFTER_COMMIT_STATE_CEILING,
                folders,
                stop_units_pass_in_a_job,
            )
            .await
            {
                TheAnswerOfAJobAwaited::Ran(()) => {}
                TheAnswerOfAJobAwaited::NotRun => {
                    warn(
                        "no pass over the commit services of removed worktrees ran: no place of the blocking pool came in time",
                    );
                }
                TheAnswerOfAJobAwaited::NoAnswer => {
                    warn(
                        "the pass over the commit services of removed worktrees goes on beside the upkeep",
                    );
                }
            }
        }
        for line in crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::finish_the_removal_plans_live_and_watch(
            common.as_path(),
        ) {
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log(
                format!("the removal plan pass: {line}").as_str(),
            );
        }
        note_unfinished_add_try(item);
        // The two looks read the disk for many minutes at lowered priority, so they start on their own threads
        //  and this upkeep returns at once for the repository's relink, sweep and trash to go on.
        let _started: bool = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_looks_beside_the_drain::start_the_looks_beside_the_service(
            common.as_path(),
            handlers.context.real_git.as_path(),
            handlers.busy(),
        );
        return answer;
    });
}
