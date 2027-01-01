//! What:
//!  Asking `chromapm leaves-out` for the package and build state one copy leaves out,
//!  and joining that question with the Git listing of the ignored roots.
//! Why:
//!  Chromapm owns every package manager's store,
//!  cache and build-state names,
//!  while the wrapper owns Git,
//!  worktrees and its own records.
//!  The question runs beside the listing,
//!  and any failure leaves out no package state and prints one line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [leaveOuts, selected] = await askPackageLeaveOutsBesideSelection(context, root, nested, selection, speaking);
//! ```

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_leaves_out::{
    PackageLeaveOuts,
    INDEX_UNREADABLE_NOTICE,
    first_words,
    kept_answer_paths,
    one_line,
    tracked_paths_from_git,
    tracked_paths_from_index,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::{
    CopySelection,
    select_roots,
    select_roots_for_a_job,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::find_chromapm_for_folder;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::run_beside_caller;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};
use std::sync::Arc;

/// The tag every line of this module's diagnostic log carries.
const TAG: &str = "worktreeCopyLeavesOut";

/// What:
///  The answer one copy asks chromapm for,
///  and one line to print when there is no answer.
/// Why:
///  The copy path calls this once;
///  every failure leaves out nothing for package reasons and says so in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageLeaveOuts(folder: string, trackedPaths: string[], wholeBuildFolders: boolean, searchPath?: string, startDirectory = cwd()): [PackageLeaveOuts, string?]
/// ```
pub(crate) fn package_leave_outs(
    folder: &Path,
    tracked_paths: &[Vec<u8>],
    whole_build_folders: bool,
    search_path: Option<&OsStr>,
    start_directory: &Result<PathBuf, String>,
) -> (PackageLeaveOuts, Option<String>) {
    let mut tracked_bytes: Vec<u8> = Vec::new();
    for path in tracked_paths {
        tracked_bytes.extend_from_slice(path.as_slice());
        tracked_bytes.push(0);
    }
    let mut tracked_file: tempfile::NamedTempFile = match tempfile::Builder::new()
        .prefix("monochromatic-chromapm-leaves-out-")
        .tempfile()
    {
        Ok(file) => file,
        Err(error) => {
            return (
                PackageLeaveOuts::none(),
                Some(format!(
                    "the tracked paths file for chromapm leaves-out could not be made ({error}); the ignored copy leaves out no package or build state"
                )),
            );
        }
    };
    if let Err(error) = tracked_file.write_all(tracked_bytes.as_slice()) {
        return (
            PackageLeaveOuts::none(),
            Some(format!(
                "the tracked paths file for chromapm leaves-out could not be written ({error}); the ignored copy leaves out no package or build state"
            )),
        );
    }
    let Some(program): Option<PathBuf> =
        find_chromapm_for_folder(folder, search_path, start_directory)
    else {
        return (
            PackageLeaveOuts::none(),
            Some(String::from(
                "chromapm was not found; the ignored copy leaves out no package or build state",
            )),
        );
    };
    let mut command: Command = Command::new(program.as_path());
    command
        .arg("leaves-out")
        .arg("--folder")
        .arg(folder)
        .arg("--tracked-paths")
        .arg(tracked_file.path())
        .stdin(Stdio::null());
    if whole_build_folders {
        command.arg("--whole-build-folders");
    }
    if let Ok(directory) = start_directory {
        command.current_dir(directory.as_path());
    }
    let output: std::process::Output = match output_of_within_bound(
        &mut command,
        PLUMBING_STEP_CEILING,
    ) {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (
                PackageLeaveOuts::none(),
                Some(String::from(
                    "chromapm was not found; the ignored copy leaves out no package or build state",
                )),
            );
        }
        Err(error) => {
            return (
                PackageLeaveOuts::none(),
                Some(format!(
                    "chromapm leaves-out --folder {} --tracked-paths {} could not be run ({error}); the ignored copy leaves out no package or build state",
                    folder.display(),
                    tracked_file.path().display()
                )),
            );
        }
    };
    if output.status.success() {
        let (paths, dropped): (BTreeSet<Vec<u8>>, Option<String>) =
            kept_answer_paths(output.stdout.as_slice(), tracked_paths);
        let notice: Option<String> = dropped.map(|path| {
            return format!(
                "chromapm leaves-out named {path}, which is tracked or leaves the folder; it is not left out"
            );
        });
        return (
            PackageLeaveOuts {
                paths,
            },
            notice,
        );
    }
    if output.status.code() == Some(2) {
        return (
            PackageLeaveOuts::none(),
            Some(String::from(
                "chromapm is too old to answer leaves-out; the ignored copy leaves out no package or build state. Update chromapm and run the command again",
            )),
        );
    }
    let reason: String = one_line(first_words(
        output.stderr.as_slice(),
        output.stdout.as_slice(),
    ));
    return (
        PackageLeaveOuts::none(),
        Some(format!(
            "chromapm leaves-out --folder {} --tracked-paths {} failed ({}): {reason}; the ignored copy leaves out no package or build state",
            folder.display(),
            tracked_file.path().display(),
            output.status.code().map_or_else(
                || return String::from("signal"),
                |code| return code.to_string(),
            ),
        )),
    );
}

/// What:
///  The package leave-outs one copy uses,
///  read from this process's search path and start directory,
///  with a missing,
///  old or failing chromapm said in one line.
/// Why:
///  Every copy path asks the same question and prints the same line;
///  the process values are read here once per question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = chromapmLeaveOutsOrNone(folder, trackedPaths, wholeBuildFolders);
/// ```
pub(crate) fn package_leave_outs_for_copy(
    folder: &Path,
    tracked_paths: &[Vec<u8>],
    whole_build_folders: bool,
) -> Arc<PackageLeaveOuts> {
    let (answer, notice): (PackageLeaveOuts, Option<String>) =
        package_leave_outs_in_this_process(folder, tracked_paths, whole_build_folders);
    if let Some(line) = notice {
        warn(TAG, line.as_str());
    }
    return Arc::new(answer);
}

/// What:
///  The package leave-outs a snapshot or clone asks from its captured index,
///  asking chromapm nothing and printing one line when that index cannot be read.
/// Why:
///  The clone and snapshot routes read tracked paths from their index instead of starting Git,
///  and an unreadable index must not make chromapm leave out a tracked path.
///
pub(crate) fn package_leave_outs_from_index(
    folder: &Path,
    index_bytes: &[u8],
    hash_length: usize,
    whole_build_folders: bool,
) -> Arc<PackageLeaveOuts> {
    let Some(tracked_paths): Option<Vec<Vec<u8>>> =
        tracked_paths_from_index(index_bytes, hash_length)
    else {
        warn(TAG, INDEX_UNREADABLE_NOTICE);
        return Arc::new(PackageLeaveOuts::none());
    };
    return package_leave_outs_for_copy(folder, tracked_paths.as_slice(), whole_build_folders);
}

/// What:
///   as one job another thread runs beside a proof or index step.
/// Why:
///  The snapshot and clone ask chromapm while they run that other wait.
///
pub(crate) fn package_leave_outs_from_index_in_thread(
    (folder, index_bytes, hash_length, whole_build_folders): (PathBuf, Vec<u8>, usize, bool)
) -> Arc<PackageLeaveOuts> {
    return package_leave_outs_from_index(
        folder.as_path(),
        index_bytes.as_slice(),
        hash_length,
        whole_build_folders,
    );
}

/// What:
///  The chromapm question with this process's search path and start directory,
///  before the one line a missing,
///  old or failing answer gives.
/// Why:
///  The copy path prints that line once and the count before a plain add reads the same answer without a second line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [answer, notice] = packageLeaveOutsInThisProcess(folder, trackedPaths, wholeBuildFolders);
/// ```
fn package_leave_outs_in_this_process(
    folder: &Path,
    tracked_paths: &[Vec<u8>],
    whole_build_folders: bool,
) -> (PackageLeaveOuts, Option<String>) {
    let start: StartDirectory = StartDirectory::read_from_the_process();
    let start_directory: Result<PathBuf, String> = start.into_outcome();
    let search_path: Option<std::ffi::OsString> = std::env::var_os("PATH");
    return package_leave_outs(
        folder,
        tracked_paths,
        whole_build_folders,
        search_path.as_deref(),
        &start_directory,
    );
}

/// What:
///  The chromapm question as one job another thread runs beside a walk,
///  with `speaking` saying whether its one notice line is printed.
/// Why:
///  The copy asks chromapm while Git lists the ignored roots;
///  both are waits on a program and neither reads the other's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = packageLeaveOutsInThread([folder, trackedPaths, wholeBuildFolders, speaking]);
/// ```
pub(crate) fn package_leave_outs_in_thread(
    (folder, tracked_paths, whole_build_folders, speaking): (PathBuf, Vec<Vec<u8>>, bool, bool)
) -> Arc<PackageLeaveOuts> {
    if speaking {
        return package_leave_outs_for_copy(
            folder.as_path(),
            tracked_paths.as_slice(),
            whole_build_folders,
        );
    }
    let (answer, _notice): (PackageLeaveOuts, Option<String>) = package_leave_outs_in_this_process(
        folder.as_path(),
        tracked_paths.as_slice(),
        whole_build_folders,
    );
    return Arc::new(answer);
}

/// What:
///  The Git listing of the ignored roots beside the chromapm question,
///  with `speaking` saying whether chromapm's one notice line is printed.
/// Why:
///  A count and a copy must ask the same question;
///  when Git cannot list the tracked paths the reason is shown and no package state is left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [leaveOuts, selected] = askBesideSelection(context, root, nested, selection, speaking);
/// ```
pub(crate) fn ask_package_leave_outs_beside_selection(
    (context, source_root, excluded_roots, selection, speaking): (
        &GitContext,
        &Path,
        &[PathBuf],
        &CopySelection,
        bool,
    )
) -> (
    Arc<PackageLeaveOuts>,
    Result<Vec<Vec<u8>>, WorktreeCopyError>,
) {
    let whole_build_folders: bool = selection.asks_for_whole_cargo_build_folders();
    let tracked_paths: Vec<Vec<u8>> = match tracked_paths_from_git(context, source_root) {
        Ok(paths) => paths,
        Err(reason) => {
            let line: String = format!(
                "Git could not list the tracked paths of {} ({}); the ignored copy leaves out no package or build state",
                source_root.display(),
                one_line(reason)
            );
            warn(TAG, line.as_str());
            return (
                Arc::new(PackageLeaveOuts::none()),
                select_roots(context, source_root, excluded_roots, selection),
            );
        }
    };
    let (threaded, selected) = run_beside_caller(
        (
            (
                source_root.to_path_buf(),
                tracked_paths,
                whole_build_folders,
                speaking,
            ),
            package_leave_outs_in_thread,
        ),
        (
            (context, source_root, excluded_roots, selection),
            select_roots_for_a_job,
        ),
    );
    let leave_outs: Arc<PackageLeaveOuts> = match threaded {
        Ok(found) => found,
        Err(payload) => std::panic::resume_unwind(payload),
    };
    return (leave_outs, selected);
}
