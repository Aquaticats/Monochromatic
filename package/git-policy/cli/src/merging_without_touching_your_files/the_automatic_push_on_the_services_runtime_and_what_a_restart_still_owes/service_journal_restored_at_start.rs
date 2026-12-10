//! What:
//!  The plan of the pushes waiting for a new try and the repositories an earlier service was woken for,
//! read from this instance's journal on a thread of its own,
//! and nothing learned when that thread gives no answer within its ceiling.
//! Why:
//!  Both are storage:
//! the plan is one file per waiting branch and the watch one file per repository,
//! and a filesystem that
//!  stopped answering holds a read of either in the kernel with no end.
//! The landing thread reads neither itself,
//! so a journal that is slow delays
//!  the after-commit work and never the greeting of a client or the answer to a commit.
//! A read that gives no answer leaves the
//!  service with nothing read yet,
//! which loses no commit:
//! the plan only repeats a push the person's failure record already names,
//! and the
//!  watch only saves a wake.
//! Both keep the directory they are read from,
//! so this service writes its own plans and notes where the next one reads them,
//! and both reads are made again after a pause that doubles with each attempt whose job outlasted its ceiling
//!  (`PushRetries::restore` and `ClaimWatch::retry`),
//! so a journal that answers later does not leave a promised retry to a start that nothing requires to arrive.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [retries, watch] = readTheJournalWithin(ceiling, planDirectory, watchDirectory, instance);
//! ```

use crate::pushing_after_a_commit_and_pushing_by_hand::keeping_the_git_directories_the_service_was_woken_for::service_claim_watch::ClaimWatch;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retrying_a_stopped_push::PushRetries;
use std::path::PathBuf;
use std::time::Duration;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// What:
///  The point at which the start reads the plan kept in `plan_directory`,
///  for a control that holds that read (`service_fault_hooks_test_support.rs`).
/// Why:
///   The point names the plan directory whose read it is,
///  so two controls of one process hold the read of their own start and neither answers the other (issue 6497),
///  as `collection_point` names the directory it collects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readAtAStartPoint = (planDirectory: string) => `the-read-at-a-start-of-${planDirectory}`;
/// ```
#[cfg(test)]
pub(crate) fn read_at_a_start_point(plan_directory: &std::path::Path) -> String {
    return format!("the-read-at-a-start-of-{}", plan_directory.display());
}

/// What:
///  `plan_directory`'s plan and `watch_directory`'s notes,
/// read on a thread of their own and awaited no longer than `ceiling`,
/// and a service that starts without them when that thread gives no answer,
///  knowing where both are kept and reading them again after a pause.
/// Why:
///   See the module description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = workWithin(ceiling, () => [PushRetries.restored(planDirectory), ClaimWatch.restored(watchDirectory, instance)]);
/// const [retries, watch] = read ?? [PushRetries.unread(planDirectory), ClaimWatch.unread(watchDirectory, instance)];
/// ```
pub fn restored_within(
    ceiling: Duration,
    plan_directory: PathBuf,
    watch_directory: PathBuf,
    instance: Option<String>,
) -> (PushRetries, ClaimWatch) {
    let (plan_of_the_read, watch_of_the_read, instance_of_the_read): (
        PathBuf,
        PathBuf,
        Option<String>,
    ) = (
        plan_directory.clone(),
        watch_directory.clone(),
        instance.clone(),
    );
    let restored =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::work_awaited_within_a_ceiling::work_within(ceiling, move || {
            // A control holds this read on the thread that runs it, which is this read's own and not the thread that set the hold.
            #[cfg(test)]
            {
                let held_point: String = read_at_a_start_point(plan_of_the_read.as_path());
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::run_on_any_thread(held_point.as_str());
            }
            let retries: PushRetries =
                PushRetries::restored_from_environment(plan_of_the_read.as_path());
            let watch: ClaimWatch =
                ClaimWatch::restored(watch_of_the_read.as_path(), instance_of_the_read.as_deref());
            return (retries, watch);
        });
    return match restored {
        Some(pair) => pair,
        None => {
            warn(format!(
                "the plan of the pushes waiting for a new try and the repositories an earlier service was woken for gave no answer within {ceiling:?}, so this service starts without having read them: the plan is kept in {} and the repositories in {}, this service writes the plan it makes and the repositories it looks at there, and both are read again after a pause until they answer",
                plan_directory.display(),
                watch_directory.display()
            ).as_str());
            (
                PushRetries::unread_from_environment(plan_directory.as_path()),
                ClaimWatch::unread(watch_directory.as_path(), instance.as_deref()),
            )
        }
    };
}

/// Controls for the journal read at a service's start stay out of the release executable.
#[cfg(test)]
#[path = "service_journal_restored_at_start_tests.rs"]
mod tests;
