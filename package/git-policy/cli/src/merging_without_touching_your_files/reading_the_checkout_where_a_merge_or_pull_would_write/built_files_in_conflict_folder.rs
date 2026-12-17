//! What:
//!  The separate folder one merge builds a branch's task in:
//!  a checkout of the merge tree from Git objects,
//!  the repository's installed dependencies copied beside it as links,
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
/// The names the program's scratch places are made under.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
/// The private per-user scratch directory and the creators of private folders.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places::prepare_user_scratch;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory;
/// A unique folder name for one merge.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// The reader of a plain file that cannot wait on a named pipe.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
/// Running filesystem work off the runtime's worker thread.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget;
/// A borrowed and an owned path.
use std::path::{
    Path,
    PathBuf,
};
/// The mode bits a built file's executable flag is read from.
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
/// An owned OS text for the environment the scratch folder is resolved from.
use std::ffi::OsString;
use std::time::Instant;

fn say_timing(
    started: Instant,
    label: &str,
) {
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
        "builtFilesConflictTiming",
        format!("{label}: {:.3} s", started.elapsed().as_secs_f64()).as_str(),
    );
}

/// The most bytes one built file may hold when its bytes are taken into the merge tree.
/// Measured on 2026-12-16:
/// the largest committed plugin bundle on this tree was `claude-spawn/bundle/node/cli.mjs` at 611,527 bytes,
/// so 64 MiB is over a hundred times the largest and holds any bundle the build could write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILT_FILE_LIMIT = 64 * 1024 * 1024;
/// ```
pub(crate) const BUILT_FILE_LIMIT: u64 = 64 * 1024 * 1024;

/// What:
///  One separate folder a merge builds in,
///  and the private index that checks it out.
/// Why:
///  Dropping the value removes all three,
///  so a failed merge leaves no build folder,
///  index or mise state behind.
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
    /// Where mise keeps its state for this build,
    ///  removed with the folder instead of writing into the person's trusted-configs list.
    pub(crate) state: PathBuf,
    /// Whether the build tree was already removed by its parallel removal.
    root_gone: bool,
}

impl BuildFolder {
    /// Remove the build tree in parallel on the runtime,
    /// as the last step of a rebuild that has finished its work.
    pub(crate) async fn remove_root_now(&mut self) {
        let started = Instant::now();
        match crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_removal::remove_tree_split_awaiting(
            self.root.as_path(),
        )
        .await
        {
            Ok(()) => self.root_gone = true,
            Err(error) => crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "builtFilesConflict",
                format!(
                    "the build folder's tree stayed for the ordinary removal: {error}"
                )
                .as_str(),
            ),
        }
        say_timing(started, "parallel-remove-root");
    }
}

impl Drop for BuildFolder {
    fn drop(&mut self) {
        let drop_started = Instant::now();
        if !self.root_gone {
            let _root_removed = std::fs::remove_dir_all(self.root.as_path());
        }
        let _index_removed = std::fs::remove_file(self.index.as_path());
        let _state_removed = std::fs::remove_dir_all(self.state.as_path());
        say_timing(drop_started, "drop-removal");
    }
}

/// The absolute destination a copied dependency link names:
/// the build folder's copy of a path inside the main checkout,
/// or the store path the link resolved to outside it.
fn link_destination(
    source_root: &Path,
    destination_root: &Path,
    entry: &Path,
) -> Result<PathBuf, String> {
    let resolved: PathBuf = match std::fs::canonicalize(entry) {
        Ok(found) => found,
        Err(_) => match std::fs::read_link(entry) {
            Ok(target) => target,
            Err(error) => return Err(format!("cannot read the link {}: {error}", entry.display())),
        },
    };
    let canonical_source: PathBuf = match std::fs::canonicalize(source_root) {
        Ok(found) => found,
        Err(error) => return Err(format!("cannot resolve {}: {error}", source_root.display())),
    };
    return match resolved.strip_prefix(canonical_source.as_path()) {
        Ok(inside) => Ok(destination_root.join(inside)),
        Err(_) => Ok(resolved),
    };
}

/// Copy one symlink of the installed dependencies,
/// pointing it at the build folder's tree when it names a path inside the main checkout.
fn copy_one_link(
    source_root: &Path,
    destination_root: &Path,
    entry: &Path,
    destination: &Path,
) -> Result<(), String> {
    let wanted: PathBuf = link_destination(source_root, destination_root, entry)?;
    return match std::os::unix::fs::symlink(wanted.as_path(), destination) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "cannot make the link {}: {error}",
            destination.display()
        )),
    };
}

/// The dependency entries a build never reads as input:
/// the root `node_modules/.cache` and `node_modules/.monochromatic` folders this checkout holds.
/// Measured on 2026-12-17:
/// they held 16,121 files and 730 MB of the 23,618 files and 796 MB under the installed dependencies,
/// and copying them cost part of the 7.4 to 13.1 seconds one merge's dependency copy took;
/// a build folder starts without them and a task that writes a cache makes its own there.
fn skipped_dependency_name(name: &std::ffi::OsStr) -> bool {
    return name == ".cache" || name == ".monochromatic";
}

/// Copy one directory of installed dependencies,
/// keeping only links and small launcher files.
fn copy_dependencies(
    source_root: &Path,
    destination_root: &Path,
    source: &Path,
    destination: &Path,
) -> Result<(), String> {
    if let Err(error) = std::fs::create_dir_all(destination) {
        return Err(format!("cannot make {}: {error}", destination.display()));
    }
    let entries = match std::fs::read_dir(source) {
        Ok(found) => found,
        Err(error) => return Err(format!("cannot list {}: {error}", source.display())),
    };
    for entry_result in entries {
        let entry = match entry_result {
            Ok(found) => found,
            Err(error) => {
                return Err(format!(
                    "cannot read an entry of {}: {error}",
                    source.display()
                ));
            }
        };
        let from: PathBuf = entry.path();
        if skipped_dependency_name(entry.file_name().as_os_str()) {
            continue;
        }
        let to: PathBuf = destination.join(entry.file_name());
        let metadata = match std::fs::symlink_metadata(from.as_path()) {
            Ok(found) => found,
            Err(error) => return Err(format!("cannot stat {}: {error}", from.display())),
        };
        if metadata.file_type().is_symlink() {
            copy_one_link(source_root, destination_root, from.as_path(), to.as_path())?;
        } else if metadata.is_dir() {
            copy_dependencies(source_root, destination_root, from.as_path(), to.as_path())?;
        } else if metadata.is_file() {
            if let Err(error) = std::fs::copy(from.as_path(), to.as_path()) {
                return Err(format!("cannot copy {}: {error}", from.display()));
            }
            if let Err(error) = std::fs::set_permissions(to.as_path(), metadata.permissions()) {
                return Err(format!("cannot set the mode of {}: {error}", to.display()));
            }
        }
    }
    return Ok(());
}

/// Copy every `node_modules` folder of the main checkout into the build folder.
fn copy_node_modules(
    source_root: &Path,
    destination_root: &Path,
) -> Result<(), String> {
    let root_dependencies: PathBuf = source_root.join("node_modules");
    if root_dependencies.is_dir() {
        copy_dependencies(
            source_root,
            destination_root,
            root_dependencies.as_path(),
            destination_root.join("node_modules").as_path(),
        )?;
    }
    let packages: PathBuf = source_root.join("package");
    let groups = match std::fs::read_dir(packages.as_path()) {
        Ok(found) => found,
        Err(_) => return Ok(()),
    };
    for group_result in groups {
        let Ok(group) = group_result else {
            continue;
        };
        let Ok(group_metadata) = std::fs::symlink_metadata(group.path()) else {
            continue;
        };
        if !group_metadata.is_dir() || group_metadata.file_type().is_symlink() {
            continue;
        }
        let members = match std::fs::read_dir(group.path()) {
            Ok(found) => found,
            Err(_) => continue,
        };
        for member_result in members {
            let Ok(member) = member_result else {
                continue;
            };
            let Ok(member_metadata) = std::fs::symlink_metadata(member.path()) else {
                continue;
            };
            if !member_metadata.is_dir() || member_metadata.file_type().is_symlink() {
                continue;
            }
            let dependencies: PathBuf = member.path().join("node_modules");
            if !dependencies.is_dir() {
                continue;
            }
            let member_path: PathBuf = member.path();
            let Ok(relative) = member_path.strip_prefix(source_root) else {
                continue;
            };
            copy_dependencies(
                source_root,
                destination_root,
                dependencies.as_path(),
                destination_root
                    .join(relative)
                    .join("node_modules")
                    .as_path(),
            )?;
        }
    }
    return Ok(());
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
///  copy the main checkout's dependency links beside it,
///  and hand back the folder and its guard.
/// Why:
///  `checkout-index` reads a private index and writes only the new folder,
///  so no byte of the main checkout's worktree or index changes before the merge lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function materialize({ environment, tree, runner, mainRoot }): Promise<BuildFolder>;
/// ```
pub(crate) async fn materialize_build_folder(
    environment: &[(OsString, OsString)],
    tree: &str,
    runner: &ContextRunner<'_>,
    main_root: &Path,
) -> Result<BuildFolder, String> {
    let materialize_started = Instant::now();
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
        state: scratch.join(format!("built-files-{name}-mise-state")),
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
    say_timing(materialize_started, "folder-created");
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
    let copy_started = Instant::now();
    let source: PathBuf = main_root.to_path_buf();
    let destination: PathBuf = folder.root.clone();
    match run_blocking_job_within_the_budget(move || {
        return copy_node_modules(source.as_path(), destination.as_path());
    })
    .await
    {
        Ok(Ok(())) => {}
        Ok(Err(reason)) => return Err(reason),
        Err(refusal) => return Err(format!("the dependencies could not be copied: {refusal}")),
    }
    say_timing(copy_started, "copy-node-modules");
    return Ok(folder);
}

/// The bytes of one built file,
/// read as a plain file under `BUILT_FILE_LIMIT`.
pub(crate) fn read_built_file(path: &Path) -> Result<Vec<u8>, String> {
    return match read_plain_file(path, BUILT_FILE_LIMIT) {
        Ok(bytes) => Ok(bytes),
        Err(error) => Err(format!("{} could not be read: {error}", path.display())),
    };
}

/// The Git mode a signed-in built file is recorded with:
/// a symbolic link,
/// an executable plain file,
/// or an ordinary one.
pub(crate) fn built_file_mode(path: &Path) -> Result<u32, String> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(error) => return Err(format!("{} could not be stat-ed: {error}", path.display())),
    };
    if metadata.file_type().is_symlink() {
        return Ok(0o120000);
    }
    #[cfg(unix)]
    if metadata.permissions().mode() & 0o111 != 0 {
        return Ok(0o100755);
    }
    return Ok(0o100644);
}

/// The folder helpers' own controls stay out of the release executable.
#[cfg(test)]
#[path = "built_files_in_conflict_folder_tests.rs"]
mod tests;
