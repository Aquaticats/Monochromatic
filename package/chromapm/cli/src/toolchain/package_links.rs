//! What:
//! `chromapm package-links --folder <destination> --from <source> [--leave-out <relative>]...`:
//! copies the package links of one folder into another folder,
//! rewriting a link whose target lies in the source to the destination tree
//! and keeping a link whose target lies outside it.
//! Why:
//! The Git program's merge build folder asks chromapm for its package links,
//! so the wrapper knows no package manager but chromapm.
//! The command writes only below the destination,
//! starts no program and opens no connection,
//! and leaves no installed-folder record,
//! allowance,
//! store marker or fetch record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! copyPackageLinks(destination, source, leaveOuts);
//! ```

/// Imports the file-system module for reading and writing the two trees.
use std::fs;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the parsed workspace file so package folders come from `pnpm-workspace.yaml`.
use monochromatic_catalog_specifier::WorkspaceCatalog;

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The copy of one dependency tree.
mod the_copy_of_dependency_trees;
/// The folders that hold packages and the leave-out path checks.
mod the_package_folders;
/// The entries pnpm puts in a `node_modules` folder beside the packages.
mod the_pnpm_entries_a_node_modules_holds;

/// Imports the dependency-tree copier and the cleanup helpers.
use self::the_copy_of_dependency_trees::{
    copy_dependencies,
    ensure_directory_in_destination,
    remove_created,
};
/// Imports the workspace reader,
/// package folder finder and leave-out normalizer.
use self::the_package_folders::{
    is_real_directory,
    normalized_leave_out,
    package_directories,
    workspace_of,
};

/// What:
/// The workspace file that names the folders holding packages.
/// Why:
/// The command reads the same file pnpm's workspace reads.
const WORKSPACE_FILE_NAME: &str = "pnpm-workspace.yaml";
/// What:
/// The dependency folder name of the root and each package.
/// Why:
/// Those are the folders this command copies.
const NODE_MODULES_NAME: &str = "node_modules";
/// What:
/// The manifest file name a folder holding a package has.
/// Why:
/// A folder is tested as a workspace member through its manifest path.
const MANIFEST_FILE_NAME: &str = "package.json";
/// What:
/// Directory names never holding a workspace package,
/// skipped while finding them below a `**` pattern.
/// Why:
/// A wildcard walk must not descend into installed packages,
/// Cargo build output or tool caches.
const SKIPPED_TRAVERSAL_NAMES: [&str; 6] = [
    "node_modules",
    "target",
    ".cache",
    ".gradle",
    ".kotlin",
    ".zig-cache",
];

/// What:
/// Copies the package links of `source` into `destination`.
/// Why:
/// The Git wrapper's merge build folder calls this instead of knowing `node_modules` itself.
///
/// # Errors
///
/// One sentence when a folder is missing or refused,
/// the workspace file cannot be read,
/// a leave-out climbs out,
/// or a copy fails halfway and says that nothing was left or which folder could not be removed.
pub fn copy_package_links(
    destination: &Path,
    source: &Path,
    leave_outs: &[String],
) -> Result<(), String> {
    let mut normalized_leave_outs: Vec<PathBuf> = Vec::new();
    for leave_out in leave_outs {
        normalized_leave_outs.push(normalized_leave_out(leave_out.as_str())?);
    }
    let canonical_source: PathBuf = fs::canonicalize(source).map_err(|error| {
        return format!(
            "cannot read the source folder {}: {error}",
            shown_in_a_sentence(source)
        );
    })?;
    if !canonical_source.is_dir() {
        return Err(format!(
            "the source {} is not a folder",
            shown_in_a_sentence(source)
        ));
    }
    let canonical_destination: PathBuf = fs::canonicalize(destination).map_err(|error| {
        return format!(
            "cannot read the destination folder {}: {error}",
            shown_in_a_sentence(destination)
        );
    })?;
    if !canonical_destination.is_dir() {
        return Err(format!(
            "the destination {} is not a folder",
            shown_in_a_sentence(destination)
        ));
    }
    if canonical_destination.starts_with(canonical_source.as_path()) {
        return Err(format!(
            "the destination {} is the source folder {} or lies in it",
            shown_in_a_sentence(destination),
            shown_in_a_sentence(source)
        ));
    }
    let workspace: Option<WorkspaceCatalog> = workspace_of(canonical_source.as_path())?;
    let packages: Vec<PathBuf> = match workspace.as_ref() {
        Some(catalog) => package_directories(canonical_source.as_path(), catalog)?,
        None => Vec::new(),
    };
    let destination_root_modules: PathBuf = canonical_destination.join(NODE_MODULES_NAME);
    if fs::symlink_metadata(destination_root_modules.as_path()).is_ok() {
        return Err(format!(
            "the destination {} already holds {}",
            shown_in_a_sentence(destination),
            shown_in_a_sentence(destination_root_modules.as_path())
        ));
    }
    let mut roots: Vec<PathBuf> = Vec::new();
    let root_dependencies: PathBuf = PathBuf::from(NODE_MODULES_NAME);
    if is_real_directory(canonical_source.join(root_dependencies.as_path()).as_path()) {
        roots.push(root_dependencies);
    }
    for package in &packages {
        let package_dependencies: PathBuf = package.join(NODE_MODULES_NAME);
        let destination_package_modules: PathBuf =
            canonical_destination.join(package_dependencies.as_path());
        if fs::symlink_metadata(destination_package_modules.as_path()).is_ok() {
            return Err(format!(
                "the destination {} already holds {}",
                shown_in_a_sentence(destination),
                shown_in_a_sentence(destination_package_modules.as_path())
            ));
        }
        if is_real_directory(
            canonical_source
                .join(package_dependencies.as_path())
                .as_path(),
        ) {
            roots.push(package_dependencies);
        }
    }
    let mut roots_written: Vec<PathBuf> = Vec::new();
    let mut made_parents: Vec<PathBuf> = Vec::new();
    for root in &roots {
        let source_root: PathBuf = canonical_source.join(root.as_path());
        let destination_root: PathBuf = canonical_destination.join(root.as_path());
        if let Err(reason) = ensure_directory_in_destination(
            canonical_destination.as_path(),
            destination_root.as_path(),
            &mut made_parents,
        ) {
            return Err(after_failure(
                reason,
                roots_written.as_slice(),
                made_parents.as_slice(),
            ));
        }
        roots_written.push(destination_root.clone());
        if let Err(reason) = copy_dependencies(
            canonical_source.as_path(),
            canonical_destination.as_path(),
            root.as_path(),
            source_root.as_path(),
            destination_root.as_path(),
            normalized_leave_outs.as_slice(),
        ) {
            return Err(after_failure(
                reason,
                roots_written.as_slice(),
                made_parents.as_slice(),
            ));
        }
    }
    return Ok(());
}

/// What:
/// The failure sentence after removing what this run made.
/// Why:
/// A caller learns the cause and whether anything was left behind.
fn after_failure(
    reason: String,
    roots: &[PathBuf],
    parents: &[PathBuf],
) -> String {
    return match remove_created(roots, parents) {
        Some(failed) => format!(
            "{reason}; the folder {} could not be removed",
            shown_in_a_sentence(failed.as_path())
        ),
        None => format!("{reason}; nothing was left"),
    };
}
