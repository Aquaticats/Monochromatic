//! What:
//!  The separate folder one merge builds a branch's task in:
//!  a checkout of the merge tree from Git objects,
//!  the main checkout's packages linked beside it by chromapm,
//!  and the removal that leaves the main checkout untouched.
//! Why:
//!  The owner's answer of 2026-12-16 says the folder is not the main checkout:
//!  a task that fails,
//!  runs too long or writes files other than its built ones must leave the main checkout as it was.
//!  The folder lives in the program's own per-user scratch directory,
//!  and checkout-index writes it from a private index so neither the main worktree nor its index is written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const folder = await materialize({ environment, tree, runner, mainRoot }); // { root, index }
//! ```

/// The questions an isolated merge asks Git,
/// awaited so a slow disk never holds a runtime worker.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_git_runner::ContextRunner;
/// The bounds and runner the commands of this merge build use.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::built_files_in_conflict_task::{
    BUILT_FILE_TASK_BOUNDS,
    run_command_under_bounds,
};
/// The start directory chromapm's path lookup resolves relative entries from.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
/// Collapsing one program's failure words onto one line.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::one_line;
/// The program that owns every package-manager question,
/// found as the other chromapm calls find it.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::find_chromapm_for_folder;
/// The names the program's scratch places are made under.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
/// The private per-user scratch directory and the creators of private folders.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places::prepare_user_scratch;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory;
/// A unique folder name for one merge.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// Running filesystem work off the runtime's worker thread.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget;
/// A borrowed and an owned path.
use std::path::{
    Path,
    PathBuf,
};
/// An owned OS text for the environment the scratch folder is resolved from.
use std::ffi::OsString;
/// Starting a program with its own standard input and capturing its output.
use std::process::{
    Command,
    Stdio,
};

/// What:
///  One separate folder a merge builds in,
///  and the private index that checks it out.
/// Why:
///  Dropping the value removes all three,
///  so a failed merge leaves no build folder,
///  index or build state behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BuildFolder { root: string; index: string; state: string; rootGone: boolean; [Symbol.dispose]() { if (!this.rootGone) rmSync(this.root, { recursive: true }); unlinkSync(this.index); rmSync(this.state, { recursive: true }); } }
/// ```
pub(crate) struct BuildFolder {
    /// The folder the task runs in,
    ///  never the main checkout.
    pub(crate) root: PathBuf,
    /// The private index `checkout-index` read,
    ///  outside `root`.
    pub(crate) index: PathBuf,
    /// Scratch state for this build's checkout,
    ///  removed with the folder.
    pub(crate) state: PathBuf,
    /// Whether the build tree was already removed by its parallel removal.
    root_gone: bool,
}

impl BuildFolder {
    /// Remove the build tree in parallel on the runtime,
    /// as the last step of a rebuild that has finished its work.
    pub(crate) async fn remove_root_now(&mut self) {
        match crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_removal::remove_tree_split_awaiting(
            self.root.as_path(),
        )
        .await
        {
            Ok(()) => {
                self.root_gone = true;
            }
            Err(error) => {
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                    "builtFilesConflict",
                    format!(
                        "the build folder's tree stayed for the ordinary removal: {error}"
                    )
                    .as_str(),
                );
            }
        }
    }
}

impl Drop for BuildFolder {
    fn drop(&mut self) {
        if !self.root_gone {
            let _root_removed = std::fs::remove_dir_all(self.root.as_path());
        }
        let _index_removed = std::fs::remove_file(self.index.as_path());
        let _state_removed = std::fs::remove_dir_all(self.state.as_path());
    }
}

/// What:
///  The first non-empty stream of one failed program,
///  turned into one line naming its reason.
/// Why:
///  A failure said beside the merge must stay one line,
///  and chromapm writes its reason on standard error unless only standard output holds one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failureLine = (stderr, stdout) => oneLine((stderr.trim() || stdout.trim()));
/// ```
fn failure_line(
    stderr: &[u8],
    stdout: &[u8],
) -> String {
    let errors: String = String::from_utf8_lossy(stderr).into_owned();
    let reason: String = if errors.trim().is_empty() {
        String::from_utf8_lossy(stdout).into_owned()
    } else {
        errors
    };
    return one_line(reason.as_str());
}

/// What:
///  Ask `chromapm package-links` to link the main checkout's packages into the build folder.
/// Why:
///  The wrapper knows no package manager but chromapm;
///  a missing,
///  old or failing chromapm leaves the build folder as it is and answers the reason the merge reports if the task fails,
///  and the command's own output stays captured unless it failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await packageLinks(destination, source);
/// ```
async fn package_links(
    destination: &Path,
    source: &Path,
) -> Result<(), String> {
    let start_directory: Result<PathBuf, String> =
        StartDirectory::read_from_the_process().into_outcome();
    let search_path: Option<OsString> = std::env::var_os("PATH");
    let Some(program): Option<PathBuf> =
        find_chromapm_for_folder(source, search_path.as_deref(), &start_directory)
    else {
        return Err(String::from(
            "chromapm was not found; the merge build folder got no package links",
        ));
    };
    let mut command: Command = Command::new(program.as_path());
    command
        .arg("package-links")
        .arg("--folder")
        .arg(destination)
        .arg("--from")
        .arg(source)
        .stdin(Stdio::null());
    if let Ok(directory) = start_directory.as_ref() {
        command.current_dir(directory.as_path());
    }
    let output: std::process::Output = match run_command_under_bounds(
        &mut command,
        BUILT_FILE_TASK_BOUNDS,
    )
    .await
    {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "chromapm package-links --folder {} --from {} could not be run ({error}); the merge build folder got no package links",
                destination.display(),
                source.display()
            ));
        }
    };
    if output.status.success() {
        return Ok(());
    }
    if output.status.code() == Some(2) {
        return Err(String::from(
            "chromapm is too old to answer package-links; the merge build folder got no package links. Update chromapm and run the command again",
        ));
    }
    let reason: String = failure_line(output.stderr.as_slice(), output.stdout.as_slice());
    let status: String = match output.status.code() {
        Some(code) => code.to_string(),
        None => String::from("signal"),
    };
    return Err(format!(
        "chromapm package-links --folder {} --from {} failed ({status}): {reason}; the merge build folder got no package links",
        destination.display(),
        source.display()
    ));
}

/// The scratch directory the program keeps short-lived folders in.
fn scratch_directory(environment: Vec<(OsString, OsString)>) -> Result<PathBuf, String> {
    return match prepare_user_scratch(environment.as_slice(), SCRATCH_PLACES) {
        Ok(found) => Ok(found),
        Err(reason) => Err(format!("the scratch folder could not be made: {reason}")),
    };
}

/// Make one private build folder from the scratch directory.
fn make_private_folder(root: &Path) -> Result<(), String> {
    return match create_private_directory(root) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!("the build folder could not be made: {error}")),
    };
}

/// What:
///  Check `tree` out into a new folder of the program's private scratch,
///  have chromapm link the main checkout's packages beside it,
///  and hand back the folder,
///  its guard and the reason chromapm gave when it could not link them.
/// Why:
///  `checkout-index` reads a private index and writes only the new folder,
///  so no byte of the main checkout's worktree or index changes before the merge lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function materialize({ environment, tree, runner, mainRoot }): Promise<[BuildFolder, string | undefined]>;
/// ```
pub(crate) async fn materialize_build_folder(
    environment: &[(OsString, OsString)],
    tree: &str,
    runner: &ContextRunner<'_>,
    main_root: &Path,
) -> Result<(BuildFolder, Option<String>), String> {
    let owned_environment: Vec<(OsString, OsString)> = environment.to_vec();
    let scratch: PathBuf = match run_blocking_job_within_the_budget(move || {
        return scratch_directory(owned_environment);
    })
    .await
    {
        Ok(Ok(found)) => found,
        Ok(Err(reason)) => return Err(reason),
        Err(refusal) => return Err(format!("the scratch folder could not be made: {refusal}")),
    };
    let name: String = match random_uuid() {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "no unique build folder name could be made: {}",
                error.0
            ));
        }
    };
    let folder: BuildFolder = BuildFolder {
        root: scratch.join(format!("built-files-{name}")),
        index: scratch.join(format!("built-files-{name}.index")),
        state: scratch.join(format!("built-files-{name}-build-state")),
        root_gone: false,
    };
    let root: PathBuf = folder.root.clone();
    match run_blocking_job_within_the_budget(move || return make_private_folder(root.as_path()))
        .await
    {
        Ok(Ok(())) => {}
        Ok(Err(reason)) => return Err(reason),
        Err(refusal) => return Err(format!("the build folder could not be made: {refusal}")),
    }
    match crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::built_files_in_conflict_folder_checkout::checkout_tree(
        runner,
        tree,
        folder.root.as_path(),
        folder.index.as_path(),
        folder.state.as_path(),
    )
    .await
    {
        Ok(()) => {}
        Err(reason) => return Err(reason),
    }
    let package_links_failure: Option<String> =
        package_links(folder.root.as_path(), main_root).await.err();
    return Ok((folder, package_links_failure));
}

/// The folder helpers' own controls stay out of the release executable.
#[cfg(test)]
#[path = "built_files_in_conflict_folder_tests.rs"]
mod tests;
