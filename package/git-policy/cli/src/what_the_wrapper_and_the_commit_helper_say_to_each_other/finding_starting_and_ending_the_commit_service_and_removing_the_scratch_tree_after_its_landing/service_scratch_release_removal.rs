//! What:
//!  The removal of a scratch tree once the landing that read it is over:
//!  a commit's own scratch directory,
//!  and a tree the service drew out of its pool and handed to a command.
//! Why:
//!  A request names the private index inside its tree,
//!  and the landing reads the tree's contents,
//!  so only that landing says when the tree is no one's
//!  (`service_server.rs`,
//! `remove_the_trees`).
//!  Tying the removal to a connection instead took it from under a client killed while its request was still queued.
//!  The removal is a recursive one,
//!  and the record holds an `unlinkat` of a shaped tree at 2.5 s
//!  (`doc/planning/cli-git-commit-latency-under-many-agents.md`),
//!  so waiting for it inside the landing loop would make every commit queued behind it wait for it too.
//!  It runs beside the loop,
//!  bounded by `SCRATCH_REMOVAL_CEILING`,
//!  and a removal that cannot finish says so in the journal rather than nowhere.
//!  What such a removal leaves is reached by the sweep that owns the folder it sits in,
//!  and the two folders differ:
//!  a commit's own tree is inside the repository scratch directory,
//!  which the sweep of a later command covers,
//!  and a drawn tree is inside this worktree's drawn folder,
//!  which only `sweep_drawn` covers (`shadow_drawn.rs`).
//!  A tree of a request the landing answered as not landed is not removed here:
//!  that request's command still reads the private index of the attempt that captured its change,
//!  so it is the command's to release beside itself
//!  (`service_prepare_ready_shapes.rs`,
//!  `HandedBackTree`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const start = (path: string) => { void (async () => { ... })(); };
//! ```

/// Queue a released tree before starting its blocking job.
/// Otherwise a batch that fills the removal threads leaves the rest to a later sweep.
/// The slow-work lane keeps a place for commands when the budget permits.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_slow_job_within_the_budget;
/// The service's own runtime,
/// which runs the removal beside the landing loop.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime;
/// The bounded removal and what it came to.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::{
    Removal,
    SCRATCH_REMOVAL_CEILING,
    remove_within,
};
/// A path and the span the removal is reported in.
use std::path::PathBuf;
use std::time::Duration;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// What:
///  The commit's scratch tree that a request names,
///  when the name it gives is one of the wrapper's own trees of the worktree.
/// Why:
///   A request carries the tree it prepared in its own field,
///  and deriving the tree from another path it carries names a directory that is not one,
///  so the removal of a landed commit's tree never started.
///  The service must still never remove a directory the wrapper did not make,
///  so the name is checked here even though the decoder checks it too:
///  a request built in this process reaches this function without that decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = theTreeOf(request.scratch, request.gitDir); // undefined when it is not the wrapper's
/// ```
pub fn the_tree_of(
    named: &std::path::Path,
    git_dir: &std::path::Path,
) -> Option<PathBuf> {
    if !crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::is_scratch_path(named, git_dir) {
        return None;
    }
    return Some(named.to_path_buf());
}

/// What:
///  Starts the removal of one released scratch directory,
///  beside the service's landing loop.
/// Why:
///   The loop must be free to land the next batch while a recursive removal waits on the device,
///  and nothing after the release needs the directory.
///  A process whose runtime cannot take the task leaves the directory to the sweep,
///  and says so:
///  a directory left behind silently is one nobody looks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// start(path) // returns at once
/// ```
pub fn start(path: PathBuf) {
    let named: String = path.display().to_string();
    let started: Option<tokio::task::JoinHandle<()>> = spawn_on_runtime(remove(path));
    if started.is_none() {
        warn(format!(
            "the released scratch directory {named} is left to the sweep: this service has no multi-threaded runtime to remove it on"
        ).as_str());
    }
}

/// One released scratch directory removed,
/// bounded,
/// with a line when it does not finish.
async fn remove(path: PathBuf) {
    let named: String = path.display().to_string();
    let outcome: Result<Removal, monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError> =
        run_a_slow_job_within_the_budget(move || {
            return remove_within(path.as_path(), SCRATCH_REMOVAL_CEILING);
        })
        .await;
    let ceiling: Duration = SCRATCH_REMOVAL_CEILING;
    match outcome {
        Ok(Removal::Finished) => {}
        Ok(Removal::Unfinished) => {
            // What: the line this state writes, built beside the call that writes it.
            // Why:  the sentence has two states to name, so that a control reads the words the release prints rather than a
            //       copy of them; the write itself is the one `warn` makes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const said = theLineOfARemovalThatDidNotFinish(named, ceiling);
            // ```
            let said: String = the_line_of_a_removal_that_did_not_finish(named.as_str(), ceiling);
            // What: one warning line in the service's journal, holding the sentence built above.
            // Why:  the macro is this file's door to the log, and a format argument that names one value keeps the
            //       write at the priority every other warning of the service takes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // serviceWarn(said);
            // ```
            warn(format!("{said}").as_str());
        }
        Ok(Removal::Failed(error)) => {
            warn(
                format!("the released scratch directory {named} could not be removed: {error}")
                    .as_str(),
            );
        }
        Err(error) => {
            warn(format!(
                "the removal of the released scratch directory {named} could not be started: {error}"
            ).as_str());
        }
    }
}

/// What:
///  The line the service's log gets when a released tree's removal passed its ceiling,
///  naming the sweep that reaches whatever it left.
/// Why:
///  Two kinds of tree are released to this removal,
///  and each is reached by a different sweep:
///  a commit's own scratch directory by the sweep of the repository scratch directory,
///  and a drawn tree by the sweep of this worktree's drawn folder,
///  which is the only thing that reaches one (`shadow_drawn.rs`).
///  A line that named the repository scratch directory's sweep alone would send a person to a sweep that never
///  reaches a drawn tree,
///  and the word "drawn" is the one a person matches against the folder the tree stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = (named, ceiling) => `the released scratch directory ${named} was still being removed after ${ceiling}; ...`;
/// ```
pub(super) fn the_line_of_a_removal_that_did_not_finish(
    named: &str,
    ceiling: Duration,
) -> String {
    // What: one sentence naming the tree, the ceiling it passed, and the sweep that owns the folder it sits in.
    // Why:  a person reading the log has to know whether the sweep they trust reaches this tree, and only the
    //       folder's own sweep does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the released scratch directory ${named} was still being removed after ${ceiling:?}; what is left stands where the sweep that owns its folder reaches it: the sweep of the repository scratch directory for a commit's own tree, and the sweep of this worktree's drawn folder for a tree the service drew`;
    // ```
    return format!(
        "the released scratch directory {named} was still being removed after {ceiling:?}; what is left stands \
         where the sweep that owns its folder reaches it: the sweep of the repository scratch directory for a \
         commit's own tree, and the sweep of this worktree's drawn folder for a tree the service drew"
    );
}

/// The removal and its line are controlled in the test module.
#[cfg(test)]
#[path = "service_scratch_release_removal_tests.rs"]
mod tests;
