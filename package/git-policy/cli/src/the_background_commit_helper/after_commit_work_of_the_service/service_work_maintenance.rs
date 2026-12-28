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
///  Applies the age and size limits of the folder of saved copies for one repository,
///  reading the limits from the configuration of the repository the service serves.
/// Why:
///  The folder still receives dead index locks set aside by a landing,
///  and no command runs the pass any more,
///  so the pass belongs in the service's housekeeping where nothing a person waits for is behind it.
///  A configuration the service cannot read is said in the service log,
///  and the pass uses the defaults there rather than skipping the limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pruneDiscardedCopiesAfterACommit(item, commonDir): void {
///   const limits = readLimits(item.repository, commonDir);
///   prune(commonDir, nowMs(), limits, undefined);
/// }
/// ```
pub(super) fn prune_discarded_copies_after_a_commit(
    item: &WorkItem,
    common: &std::path::Path,
) {
    use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_limits_of_the_saved_copies::discarded_prune_limits::Limits;
    let limits: Limits = match crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::load_repository_config(
        item.repository.as_path(),
    ) {
        Ok(loaded) => loaded.config.discarded,
        Err(error) => {
            // The worktree may be gone while its common directory remains: the main worktree above `.git` is the
            //  nearest place that can still hold the repository's configuration.
            let mut loaded_from_main: Option<crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::LoadedConfig> = None;
            if let Some(name) = common.file_name()
                && name == ".git"
                && let Some(main_root) = common.parent()
                && main_root != item.repository.as_path()
                && let Ok(loaded) = crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::load_repository_config(main_root)
            {
                loaded_from_main = Some(loaded);
            }
            match loaded_from_main {
                Some(loaded) => {
                    warn(format!(
                        "the configuration of {} could not be read ({error}); the discarded copies pass uses the configuration of its main worktree",
                        item.repository.display()
                    ).as_str());
                    loaded.config.discarded
                }
                None => {
                    warn(format!(
                        "the configuration of {} could not be read ({error}); the discarded copies pass uses the defaults",
                        item.repository.display()
                    ).as_str());
                    Limits::default()
                }
            }
        }
    };
    let elapsed: std::time::Duration = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let now_ms: i64 = i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX);
    let outcome = crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_prune::prune(
        common,
        now_ms,
        limits,
        None,
    );
    log(format!(
        "discarded copies: {} removed, {} problems",
        outcome.removed.len(),
        outcome.problems.len()
    )
    .as_str());
    for problem in &outcome.problems {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "discardedPrune",
            problem.message().as_str(),
        );
    }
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
        let _unused = prune_discarded_copies_after_a_commit as fn(&WorkItem, &std::path::Path);
        for line in crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::finish_the_removal_plans_live_and_watch(
            common.as_path(),
        ) {
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log(
                format!("the removal plan pass: {line}").as_str(),
            );
        }
        if item.branch_ref
            == crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::UNFINISHED_ADD_REFERENCE
            && !item.parent.is_empty()
        {
            crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_ask_the_commit_service::note_the_try_count(
                common.as_path(),
                item.parent.as_str(),
                item.tries,
            );
        }
        // The two looks read the disk for many minutes at lowered priority, so they start on their own threads
        //  and this upkeep returns at once for the repository's relink, prewarm, sweep and trash to go on.
        let _started: bool = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_looks_beside_the_drain::start_the_looks_beside_the_service(
            common.as_path(),
            handlers.context.real_git.as_path(),
            handlers.busy(),
        );
        return answer;
    });
}
