//! What:
//!  Fill the Cargo build directories a new worktree's prewarm record asks for,
//!  inside the commit service,
//!  after the add that queued it has returned,
//!  and read the Cargo look record that shares this queue kind.
//! Why:
//!  The clone of a source checkout's build directory is the heaviest step the package repair does,
//! and it only ever fills a directory the new worktree does not have yet,
//! so nothing about the worktree's correctness depends on it finishing inside the add
//! (`package_repair_prewarm.rs`).
//! The filling is three steps per workspace:
//! clone the source's build directory into a staging directory beside the destination,
//! clean the worktree's own crates out of the staging copy,
//! and publish the staging copy under the destination's name by a rename that never replaces.
//! Both directories the clean reads and writes are named here,
//! so the filling deletes nothing from the worktree itself:
//! its only effects there are the one rename that publishes a directory the worktree did not have
//! and the `Cargo.lock` the checked-out one goes back over,
//! because Cargo resolves the worktree's workspace for the clean.
//! That lock is never written by the clean:
//! it runs with `--locked`,
//! a lock such a clean refuses is resolved by Cargo first,
//! and the checked-out bytes go back only when the file still holds exactly what that resolution wrote,
//! so a write of the person's lands in their own file and stays there.
//! Nothing of the filling starts before the directory the record names is proved to be a registration of this
//! repository,
//! and the proof is made again before every workspace,
//! so a worktree a removal took between the queue and the drain is left exactly as it is and its folder is not put back.
//! A removal of the worktree holds its claimed record exclusively while it runs,
//! so between two folders the filling waits on that hold and starts no further folder,
//! and the removal finds no process of the copy left in the worktree.
//! A destination that exists means a build got there first,
//! so the staging copy is dropped and the build keeps everything it made.
//! The staging directory,
//! the clean's target directory and the marker beside them are names of this job's own,
//! and the marker holding this job's own text is what proves a directory at one of them is its leftover:
//! anything at those names without that proof is somebody's work and is never removed,
//! so a workspace whose usual names are taken is filled under names of this run's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await prewarmAwaiting(item); // for each entry: clone to the staging name, clean it, publish it unless the destination exists
//! ```
//!
//! The filling loop,
//! the worktree proof and the pause live in `package_repair_prewarm_job_fill.rs`,
//! so a Cargo look record's own filling uses the same code without a file loop.
//! This file holds the environment of this process,
//! the dispatch between a prewarm record and a look record,
//! and the control helper that enters the runtime.

/// Import what one work item came to.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
/// Import the one item a record of the service holds.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
/// Import the record's entries and the reading of them.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_entry::{
    PrewarmEntry,
    decode,
};
/// Import the filling loop and the worktree proof shared with a Cargo look record.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job_fill::fill_the_entries_awaiting_with;
/// Import the filling work a control enters the runtime for.
#[cfg(test)]
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_filling::{
    Fill,
    Filled,
};
/// Import what the process offers a filling.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::{
    PATH_VARIABLE,
    REPAIR_TOOL_CEILING,
    RepairEnvironment,
    TOOL_QUIET_WINDOW,
    workers_for,
};
/// Import the six bounds a tool of a repair runs under;
/// this module reads four of them from here,
/// the window a silent open connection is stopped at among them.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    CONNECTED_PUSH_QUIET_WINDOW,
    REPAIR_NOTICE_WRITE_CEILING,
    REPAIR_TOOL_NOTICE_AFTER,
    REPAIR_TOOL_START_CEILING,
};
/// Import the owned filesystem path the Cargo home is built as.
use std::path::PathBuf;

/// What:
///  The environment this process hands every repair it starts:
///  the person's search path,
///  the six bounds a tool of a repair runs under,
///  the most threads the repairs use together,
///  Cargo's four placement variables and home,
///  and the directory this process was started in.
/// Why:
///   The values are the process's,
///  so a caller that starts a repair builds its environment here,
///  reading the directory and the search path as it does,
///  and hands that one value to every repair it starts:
///  no file of the repair reads the process's directory,
///  and no file of the repair names a ceiling,
///  so the library they are placed in stands alone.
///  The ceilings the program owns come from `wait_ceilings.rs`,
///  and the two the repair owns come from its own request file,
///  so each number keeps one owner.
///  The directory arrives as the two outcomes `PathBuf` and `String` carry,
///  because a library may name no file of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theEnvironmentOfThisProcess = () => ({
///   searchPath: process.env.PATH,
///   quietWindow: TOOL_QUIET_WINDOW,
///   connectedWindow: CONNECTED_PUSH_QUIET_WINDOW,
///   ceiling: REPAIR_TOOL_CEILING,
///   noticeAfter: REPAIR_TOOL_NOTICE_AFTER,
///   startCeiling: REPAIR_TOOL_START_CEILING,
///   noticeWriteCeiling: REPAIR_NOTICE_WRITE_CEILING,
///   workers: workersFor(hardwareConcurrency()),
///   cargoBuildBuildDir: process.env.CARGO_BUILD_BUILD_DIR,
///   cargoBuildTargetDir: process.env.CARGO_BUILD_TARGET_DIR,
///   cargoTargetDir: process.env.CARGO_TARGET_DIR,
///   cargoHome: cargoHomeOfThisProcess(),
///   startDirectory: cwdOrError(),
/// });
/// ```
pub(crate) fn the_environment_of_this_process() -> RepairEnvironment {
    let available: usize =
        std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
    let start: crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory =
        crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::read_from_the_process();
    return RepairEnvironment {
        search_path: std::env::var_os(PATH_VARIABLE),
        quiet_window: TOOL_QUIET_WINDOW,
        connected_window: CONNECTED_PUSH_QUIET_WINDOW,
        ceiling: REPAIR_TOOL_CEILING,
        notice_after: REPAIR_TOOL_NOTICE_AFTER,
        start_ceiling: REPAIR_TOOL_START_CEILING,
        notice_write_ceiling: REPAIR_NOTICE_WRITE_CEILING,
        workers: workers_for(available),
        cargo_build_build_dir: std::env::var_os("CARGO_BUILD_BUILD_DIR"),
        cargo_build_target_dir: std::env::var_os("CARGO_BUILD_TARGET_DIR"),
        cargo_target_dir: std::env::var_os("CARGO_TARGET_DIR"),
        cargo_home: cargo_home_of_this_process(),
        start_directory: start.into_outcome(),
    };
}

/// What:
///  Cargo's home directory for this process,
///  from `CARGO_HOME` or the home directory's `.cargo` folder,
///  and nothing when it cannot be named as an absolute path.
/// Why:
///  The Cargo build-directory placement reading looks for the user-level config file there,
///  and a Cargo home it cannot name could hold a setting it would miss.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cargoHome = () => process.env.CARGO_HOME ? (isAbsolute(process.env.CARGO_HOME) ? process.env.CARGO_HOME : undefined) : process.env.HOME && isAbsolute(process.env.HOME) ? join(process.env.HOME, '.cargo') : undefined;
/// ```
fn cargo_home_of_this_process() -> Option<PathBuf> {
    if let Some(named) = std::env::var_os("CARGO_HOME") {
        let path: PathBuf = PathBuf::from(named);
        if path.as_os_str().is_empty() || !path.is_absolute() {
            return None;
        }
        return Some(path);
    }
    let home: std::ffi::OsString = std::env::var_os("HOME")?;
    let home_path: PathBuf = PathBuf::from(home);
    if home_path.as_os_str().is_empty() || !home_path.is_absolute() {
        return None;
    }
    return Some(home_path.join(".cargo"));
}

/// What:
///  Fill the work one prewarm record names,
///  or look at the workspaces a Cargo look record names,
///  awaited by the service's round.
/// Why:
///   Both records travel as the prewarm kind because a removal's pause holds that kind;
///  a look payload is the object shape and a prewarm payload is the array shape.
///  The environment arrives as the value the program built,
///  so the library asks the process for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// prewarmAwaitingWith(item, environment);
/// ```
pub(crate) async fn prewarm_awaiting_with(
    item: &WorkItem,
    environment: &RepairEnvironment,
) -> Verdict {
    if monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_look_request::looks_like_a_look(
        item.parent.as_str(),
    ) {
        return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_cargo_look_job::look_awaiting_with(
            item,
            environment,
        )
        .await;
    }
    let entries: Vec<PrewarmEntry> = match decode(item.parent.as_str()) {
        Ok(decoded) => decoded,
        Err(reason) => return Verdict::Failed(reason),
    };
    return fill_the_entries_awaiting_with(item, entries.as_slice(), environment).await;
}

/// What:
///  `fill_one` for a control,
///  which may not be a task of the runtime.
/// Why:
///   The filling awaits a tree clone and a Cargo child,
///  so a control enters the process's runtime once and waits there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fillOneInAControl = (fill, entry) => runOnRuntime(fillOne(fill, entry));
/// ```
#[cfg(test)]
pub(crate) fn fill_one_in_a_control(
    fill: &Fill,
    entry: &PrewarmEntry,
) -> Result<Filled, String> {
    return match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_filling::fill_one(fill, entry)) {
        Ok(filled) => filled,
        Err(refusal) => Err(format!("the filling could not run ({refusal})")),
    };
}

/// The filling's controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_prewarm_job_tests.rs"]
mod tests;

/// The control of a workspace whose copied build state is staged before the add answers,
/// which compares the folder it found with this file's own name for it.
#[cfg(test)]
#[path = "a_staged_workspace_waits_at_its_prewarm_name_tests.rs"]
mod a_staged_workspace_waits_at_its_prewarm_name_tests;
