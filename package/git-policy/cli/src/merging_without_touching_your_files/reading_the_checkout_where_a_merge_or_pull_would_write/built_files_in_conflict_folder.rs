//! What:
//!  The separate folder one merge builds a branch's task in:
//!  a checkout of the merge tree from Git objects,
//!  the repository's installed dependencies copied beside it as links,
//!  a snapshot that says which files the task changed,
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
//! const before = await snapshot(folder.root); await runTask(folder); const after = await snapshot(folder.root);
//! ```

/// The questions an isolated merge asks Git,
/// awaited so a slow disk never holds a runtime worker.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_git_runner::{
    ContextRunner,
    GitReply,
    GitRunner,
};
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
/// A borrowed and an owned path,
/// and the system time a file's state records.
use std::path::{
    Path,
    PathBuf,
};
/// The state a file snapshot keeps for one path.
use std::time::SystemTime;
/// The map of a folder's files,
/// sorted so a report of changes reads in one order.
use std::collections::BTreeMap;
/// The list of entries in one folder and the map of its weak comparisons.
use std::fs::Metadata;
/// The modification time and inode fields Unix metadata carries.
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
/// The mode bits a built file's executable flag is read from.
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
/// An owned OS text for the environment the scratch folder is resolved from.
use std::ffi::OsString;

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
///  Dropping the value removes both,
///  so a failed merge leaves no build folder behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BuildFolder { root: string; index: string; [Symbol.dispose]() { rmSync(this.root, { recursive: true }); unlinkSync(this.index); } }
/// ```
pub(crate) struct BuildFolder {
    /// The folder the task runs in,
    ///  never the main checkout.
    pub(crate) root: PathBuf,
    /// The private index `checkout-index` read,
    ///  outside `root`.
    pub(crate) index: PathBuf,
}

impl Drop for BuildFolder {
    fn drop(&mut self) {
        let _root_removed = std::fs::remove_dir_all(self.root.as_path());
        let _index_removed = std::fs::remove_file(self.index.as_path());
    }
}

/// One file's state in a snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
enum FileState {
    /// A plain file with its length,
    /// modification time and identity.
    File {
        length: u64,
        modified: Option<SystemTime>,
        #[cfg(unix)]
        inode: u64,
        #[cfg(unix)]
        change_nanos: i64,
        #[cfg(unix)]
        modified_nanos: i64,
    },
    /// A symbolic link and the path it names.
    Link(PathBuf),
}

/// One snapshot of the files under the build folder,
/// keyed by their `/`-separated path below it,
/// without any `node_modules` folder.
#[derive(Clone, Debug)]
pub(crate) struct Snapshot {
    files: BTreeMap<String, FileState>,
}

/// The kind of one change a task made.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ChangeKind {
    /// A file that was not there before.
    Added,
    /// A file whose bytes or identity changed.
    Modified,
    /// A file that was there before and is gone.
    Deleted,
}

/// One path a task added,
/// changed or deleted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ChangedPath {
    /// Repository-relative,
    /// `/`-separated path.
    pub(crate) path: String,
    /// Which kind of change it is.
    pub(crate) kind: ChangeKind,
}

/// The state of one plain file or link,
/// or nothing for a directory.
fn state_of_entry(
    path: &Path,
    metadata: &Metadata,
) -> Option<FileState> {
    if metadata.is_dir() {
        return None;
    }
    if metadata.file_type().is_symlink() {
        return Some(FileState::Link(std::fs::read_link(path).ok()?));
    }
    return Some(FileState::File {
        length: metadata.len(),
        modified: metadata.modified().ok(),
        #[cfg(unix)]
        inode: metadata.ino(),
        #[cfg(unix)]
        change_nanos: i64::from(metadata.ctime()) * 1_000_000_000
            + i64::from(metadata.ctime_nsec()),
        #[cfg(unix)]
        modified_nanos: i64::from(metadata.mtime()) * 1_000_000_000
            + i64::from(metadata.mtime_nsec()),
    });
}

/// Collect one folder's files into `files`,
/// skipping every `node_modules` folder.
fn walk_snapshot(
    root: &Path,
    folder: &Path,
    prefix: &str,
    files: &mut BTreeMap<String, FileState>,
) -> Result<(), String> {
    let entries = std::fs::read_dir(folder)
        .map_err(|error| return format!("cannot list {}: {error}", folder.display()))?;
    for entry_result in entries {
        let entry = entry_result.map_err(|error| {
            return format!("cannot read an entry of {}: {error}", folder.display());
        })?;
        let name: String = match entry.file_name().into_string() {
            Ok(text) => text,
            Err(_) => {
                return Err(format!(
                    "a name under {} is not UTF-8 text",
                    folder.display()
                ));
            }
        };
        if name == "node_modules" {
            continue;
        }
        let path: PathBuf = entry.path();
        let metadata = std::fs::symlink_metadata(path.as_path())
            .map_err(|error| return format!("cannot stat {}: {error}", path.display()))?;
        let relative: String = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if metadata.is_dir() && !metadata.file_type().is_symlink() {
            walk_snapshot(root, path.as_path(), relative.as_str(), files)?;
            continue;
        }
        if let Some(state) = state_of_entry(path.as_path(), &metadata) {
            files.insert(relative, state);
        }
    }
    let _ = root;
    return Ok(());
}

/// What:
///  Take the snapshot of every file and link under `root`,
///  excluding dependency folders.
/// Why:
///  Comparing the snapshots before and after a task tells every other file it wrote or deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotOf(root: string): Snapshot { const files = new Map(); walk(root, '', files); return files; }
/// ```
pub(crate) fn snapshot_of(root: &Path) -> Result<Snapshot, String> {
    let mut files: BTreeMap<String, FileState> = BTreeMap::new();
    walk_snapshot(root, root, "", &mut files)?;
    return Ok(Snapshot {
        files,
    });
}

/// Every path whose state differs between two snapshots.
pub(crate) fn changes_between(
    before: &Snapshot,
    after: &Snapshot,
) -> Vec<ChangedPath> {
    let mut changes: Vec<ChangedPath> = Vec::<ChangedPath>::new();
    for (path, before_state) in &before.files {
        match after.files.get(path) {
            None => changes.push(ChangedPath {
                path: path.clone(),
                kind: ChangeKind::Deleted,
            }),
            Some(after_state) if after_state != before_state => changes.push(ChangedPath {
                path: path.clone(),
                kind: ChangeKind::Modified,
            }),
            Some(_) => {}
        }
    }
    for path in after.files.keys() {
        if !before.files.contains_key(path) {
            changes.push(ChangedPath {
                path: path.clone(),
                kind: ChangeKind::Added,
            });
        }
    }
    changes.sort_by(|left, right| return left.path.cmp(&right.path));
    return changes;
}

/// What:
///  A symlink in the build folder that names a path in the main checkout's tree,
///  made absolute and moved onto the build folder's copy of that tree.
///  A symlink naming the dependency store stays absolute and shared.
/// Why:
///  The workspace links of pnpm are relative,
///  and a copied folder at another depth would resolve them outside the branch's merged tree;
///  the store links resolve against the home directory and must keep pointing at it.
fn copy_one_link(
    source_root: &Path,
    destination_root: &Path,
    entry: &Path,
    destination: &Path,
) -> Result<(), String> {
    let target: PathBuf = std::fs::read_link(entry)
        .map_err(|error| return format!("cannot read the link {}: {error}", entry.display()))?;
    let resolved: PathBuf = match std::fs::canonicalize(entry) {
        Ok(found) => found,
        Err(_) => target.clone(),
    };
    let wanted: PathBuf = match std::fs::canonicalize(source_root) {
        Ok(canonical_source) => match resolved.strip_prefix(canonical_source.as_path()) {
            Ok(inside) => destination_root.join(inside),
            Err(_) => resolved.clone(),
        },
        Err(_) => resolved.clone(),
    };
    let _ = target;
    return std::os::unix::fs::symlink(wanted.as_path(), destination).map_err(|error| {
        return format!("cannot make the link {}: {error}", destination.display());
    });
}

/// Copy one directory of installed dependencies,
/// keeping only links and small launcher files.
fn copy_dependencies(
    source_root: &Path,
    destination_root: &Path,
    source: &Path,
    destination: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(destination)
        .map_err(|error| return format!("cannot make {}: {error}", destination.display()))?;
    let entries = std::fs::read_dir(source)
        .map_err(|error| return format!("cannot list {}: {error}", source.display()))?;
    for entry_result in entries {
        let entry = entry_result.map_err(|error| {
            return format!("cannot read an entry of {}: {error}", source.display());
        })?;
        let from: PathBuf = entry.path();
        let to: PathBuf = destination.join(entry.file_name());
        let metadata = std::fs::symlink_metadata(from.as_path())
            .map_err(|error| return format!("cannot stat {}: {error}", from.display()))?;
        if metadata.file_type().is_symlink() {
            copy_one_link(source_root, destination_root, from.as_path(), to.as_path())?;
        } else if metadata.is_dir() {
            copy_dependencies(source_root, destination_root, from.as_path(), to.as_path())?;
        } else if metadata.is_file() {
            std::fs::copy(from.as_path(), to.as_path())
                .map_err(|error| return format!("cannot copy {}: {error}", from.display()))?;
            std::fs::set_permissions(to.as_path(), metadata.permissions()).map_err(|error| {
                return format!("cannot set the mode of {}: {error}", to.display());
            })?;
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
    let Ok(groups) = std::fs::read_dir(packages.as_path()) else {
        return Ok(());
    };
    for group in groups.flatten() {
        let Ok(group_metadata) = std::fs::symlink_metadata(group.path()) else {
            continue;
        };
        if !group_metadata.is_dir() || group_metadata.file_type().is_symlink() {
            continue;
        }
        let Ok(members) = std::fs::read_dir(group.path()) else {
            continue;
        };
        for member in members.flatten() {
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
    let owned_environment: Vec<(OsString, OsString)> = environment.to_vec();
    let scratch: PathBuf = match run_blocking_job_within_the_budget(move || {
        return prepare_user_scratch(owned_environment.as_slice(), SCRATCH_PLACES);
    })
    .await
    {
        Ok(Ok(found)) => found,
        Ok(Err(reason)) => return Err(format!("the scratch folder could not be made: {reason}")),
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
    };
    let root: PathBuf = folder.root.clone();
    match run_blocking_job_within_the_budget(move || {
        return create_private_directory(root.as_path());
    })
    .await
    {
        Ok(Ok(())) => {}
        Ok(Err(error)) => return Err(format!("the build folder could not be made: {error}")),
        Err(refusal) => return Err(format!("the build folder could not be made: {refusal}")),
    }
    let read: GitReply = runner
        .run(&["read-tree", tree], None, Some(folder.index.as_path()))
        .await
        .map_err(|error| return format!("git read-tree failed: {error}"))?;
    if read.code != Some(0) {
        return Err(format!(
            "git read-tree failed: {}",
            String::from_utf8_lossy(read.stderr.as_slice()).trim()
        ));
    }
    let prefix: String = match folder.root.to_str() {
        Some(text) => format!("{text}/"),
        None => return Err(String::from("the build folder's path is not UTF-8 text")),
    };
    let checked: GitReply = runner
        .run(
            &[
                "checkout-index",
                "--all",
                "--force",
                "--prefix",
                prefix.as_str(),
            ],
            None,
            Some(folder.index.as_path()),
        )
        .await
        .map_err(|error| return format!("git checkout-index failed: {error}"))?;
    if checked.code != Some(0) {
        return Err(format!(
            "git checkout-index failed: {}",
            String::from_utf8_lossy(checked.stderr.as_slice()).trim()
        ));
    }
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
    return Ok(folder);
}

/// The bytes of one built file,
/// read as a plain file under `BUILT_FILE_LIMIT`.
pub(crate) fn read_built_file(path: &Path) -> Result<Vec<u8>, String> {
    return read_plain_file(path, BUILT_FILE_LIMIT)
        .map_err(|error| return format!("{} could not be read: {error}", path.display()));
}

/// The Git mode a signed-in built file is recorded with:
/// a symbolic link,
/// an executable plain file,
/// or an ordinary one.
pub(crate) fn built_file_mode(path: &Path) -> Result<u32, String> {
    let metadata = std::fs::symlink_metadata(path)
        .map_err(|error| return format!("{} could not be stat-ed: {error}", path.display()))?;
    if metadata.file_type().is_symlink() {
        return Ok(0o120000);
    }
    #[cfg(unix)]
    if metadata.permissions().mode() & 0o111 != 0 {
        return Ok(0o100755);
    }
    let _ = metadata;
    return Ok(0o100644);
}

/// The folder helpers' own controls stay out of the release executable.
#[cfg(test)]
#[path = "built_files_in_conflict_folder_tests.rs"]
mod tests;
