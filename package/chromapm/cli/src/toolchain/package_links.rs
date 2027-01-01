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

/// Imports the owned operating-system text type and its borrowed sibling.
use std::ffi::{
    OsStr,
    OsString,
};
/// Imports the file-system module for reading and writing the two trees.
use std::fs;
/// Imports the byte-copy function for regular files.
use std::io;
/// Imports `OsStrExt`,
/// which lends a path's own bytes to the one cache rule.
use std::os::unix::ffi::OsStrExt as _;
/// Imports the borrowed and owned path types.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// Imports the parsed workspace file so package folders come from `pnpm-workspace.yaml`.
use monochromatic_catalog_specifier::WorkspaceCatalog;

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// Imports the one cache rule `leaves-out` also uses.
use super::leaves_out::matches_cache_rule;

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
/// skipped while finding them.
/// Why:
/// The walk must not descend into installed packages,
/// Cargo build output or tool caches.
const SKIPPED_TRAVERSAL_NAMES: [&str; 6] =
    ["node_modules", "target", ".cache", ".gradle", ".kotlin", ".zig-cache"];

/// What:
/// Whether one path is an existing folder that is not a symbolic link.
/// Why:
/// The walk and the dependency roots must not follow a link out of the source.
fn is_real_directory(path: &Path) -> bool {
    return match fs::symlink_metadata(path) {
        Ok(found) => return found.file_type().is_dir(),
        Err(_) => return false,
    };
}

/// What:
/// Normalizes one `--leave-out` path and refuses one that climbs out or names nothing.
/// Why:
/// Every leave-out is relative to the source root,
/// so a parent or root component could name outside it.
fn normalized_leave_out(text: &str) -> Result<PathBuf, String> {
    let path: &Path = Path::new(text);
    let mut normalized: PathBuf = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => normalized.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!(
                    "--leave-out {} climbs out of the source folder",
                    shown_in_a_sentence(path)
                ));
            }
        }
    }
    if normalized.as_os_str().is_empty() {
        return Err(format!(
            "--leave-out {} names no path below the source folder",
            shown_in_a_sentence(path)
        ));
    }
    return Ok(normalized);
}

/// What:
/// One file,
/// link or folder path already written below the destination.
/// Why:
/// A failure halfway says what it wrote,
/// so a caller knows what stands.
fn describe_written(written: &[PathBuf]) -> String {
    if written.is_empty() {
        return String::from("nothing");
    }
    let mut text: String = String::from("wrote ");
    for (index, path) in written.iter().enumerate() {
        if index > 0 {
            text.push_str(", ");
        }
        text.push_str(shown_in_a_sentence(path).as_str());
    }
    return text;
}

/// What:
/// Finds every folder below `source` whose manifest the workspace file selects,
/// in sorted order.
/// Why:
/// The workspace patterns select packages at any depth,
/// never a fixed depth.
fn package_directories(
    source: &Path,
    workspace: &WorkspaceCatalog,
) -> Result<Vec<PathBuf>, String> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
        let directory: PathBuf = source.join(relative.as_path());
        let entries = fs::read_dir(directory.as_path()).map_err(|error| {
            return format!(
                "cannot list {}: {error}",
                shown_in_a_sentence(directory.as_path())
            );
        })?;
        let mut children: Vec<PathBuf> = Vec::new();
        let mut holds_git: bool = false;
        let mut holds_manifest: bool = false;
        for entry_result in entries {
            let entry = entry_result.map_err(|error| {
                return format!(
                    "cannot read an entry of {}: {error}",
                    shown_in_a_sentence(directory.as_path())
                );
            })?;
            let name: OsString = entry.file_name();
            if name.as_os_str() == OsStr::new(MANIFEST_FILE_NAME) {
                holds_manifest = true;
                continue;
            }
            if name.as_os_str() == OsStr::new(".git") {
                holds_git = true;
                continue;
            }
            let Some(name_text) = name.to_str() else {
                continue;
            };
            if SKIPPED_TRAVERSAL_NAMES.contains(&name_text) {
                continue;
            }
            if is_real_directory(entry.path().as_path()) {
                children.push(relative.join(name));
            }
        }
        if !relative.as_os_str().is_empty() && holds_git {
            continue;
        }
        if holds_manifest && !relative.as_os_str().is_empty() {
            let manifest: PathBuf = relative.join(MANIFEST_FILE_NAME);
            if let Some(manifest_text) = manifest.to_str()
                && workspace.is_member(manifest_text)
            {
                found.push(relative.clone());
            }
        }
        pending.extend(children);
    }
    found.sort();
    return Ok(found);
}

/// What:
/// Reads the source's workspace file,
/// if there is one.
/// Why:
/// A source with no workspace file has only the root package's dependencies.
fn workspace_of(source: &Path) -> Result<Option<WorkspaceCatalog>, String> {
    let path: PathBuf = source.join(WORKSPACE_FILE_NAME);
    let bytes: Vec<u8> = match fs::read(path.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "cannot read {}: {error}",
                shown_in_a_sentence(path.as_path())
            ));
        }
    };
    let catalog: WorkspaceCatalog = WorkspaceCatalog::from_yaml(bytes.as_slice())
        .map_err(|reason| return format!("could not read {WORKSPACE_FILE_NAME}: {reason}"))?;
    return Ok(Some(catalog));
}

/// What:
/// Makes every folder of `destination` below `root` as a real folder,
/// refusing to pass through a link or a file.
/// Why:
/// The command follows no link out of the destination while it writes.
fn ensure_directory_in_destination(
    root: &Path,
    destination: &Path,
    written: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let relative: &Path = destination.strip_prefix(root).map_err(|_error| {
        return format!(
            "the path {} lies outside the destination {}",
            shown_in_a_sentence(destination),
            shown_in_a_sentence(root)
        );
    })?;
    let mut current: PathBuf = root.to_path_buf();
    for component in relative.components() {
        let Component::Normal(part) = component else {
            continue;
        };
        current.push(part);
        match fs::symlink_metadata(current.as_path()) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.is_dir() {
                    return Err(format!(
                        "the destination path {} is not a folder",
                        shown_in_a_sentence(current.as_path())
                    ));
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(current.as_path()).map_err(|create_error| {
                    return format!(
                        "cannot make {}: {create_error}",
                        shown_in_a_sentence(current.as_path())
                    );
                })?;
                written.push(current.clone());
            }
            Err(error) => {
                return Err(format!(
                    "cannot read {}: {error}",
                    shown_in_a_sentence(current.as_path())
                ));
            }
        }
    }
    return Ok(());
}

/// What:
/// Copies one symbolic link,
/// rewriting a target inside the source and keeping an outside target.
/// Why:
/// A workspace link makes the build read the merged tree,
/// while a store link stays shared.
/// A dangling link keeps its own text and is said on one line.
fn copy_one_link(
    source_root: &Path,
    destination_root: &Path,
    from: &Path,
    to: &Path,
    written: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let target: PathBuf = match fs::canonicalize(from) {
        Ok(resolved) => match resolved.strip_prefix(source_root) {
            Ok(inside) => destination_root.join(inside),
            Err(_) => resolved,
        },
        Err(_) => {
            let raw: PathBuf = fs::read_link(from).map_err(|error| {
                return format!(
                    "cannot read the link {}: {error}",
                    shown_in_a_sentence(from)
                );
            })?;
            crate::notices::say(&format!(
                "chromapm package-links: dangling link {} -> {}",
                shown_in_a_sentence(to),
                shown_in_a_sentence(raw.as_path())
            ));
            raw
        }
    };
    std::os::unix::fs::symlink(target.as_path(), to).map_err(|error| {
        return format!(
            "cannot make the link {}: {error}",
            shown_in_a_sentence(to)
        );
    })?;
    written.push(to.to_path_buf());
    return Ok(());
}

/// What:
/// Copies one regular file with its mode,
/// creating the destination file anew.
/// Why:
/// `create_new` refuses an existing destination path or a dangling link there,
/// so the write cannot follow a link out of the destination.
fn copy_regular_file(
    from: &Path,
    to: &Path,
    metadata: &fs::Metadata,
    written: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let mut source_file: fs::File = fs::File::open(from).map_err(|error| {
        return format!(
            "cannot open {}: {error}",
            shown_in_a_sentence(from)
        );
    })?;
    let mut destination_file: fs::File = fs::File::options()
        .write(true)
        .create_new(true)
        .open(to)
        .map_err(|error| {
            return format!(
                "cannot make {}: {error}",
                shown_in_a_sentence(to)
            );
        })?;
    written.push(to.to_path_buf());
    io::copy(&mut source_file, &mut destination_file).map_err(|error| {
        return format!(
            "cannot copy {} to {}: {error}",
            shown_in_a_sentence(from),
            shown_in_a_sentence(to)
        );
    })?;
    fs::set_permissions(to, metadata.permissions()).map_err(|error| {
        return format!(
            "cannot set the mode of {}: {error}",
            shown_in_a_sentence(to)
        );
    })?;
    return Ok(());
}

/// What:
/// Copies one dependency directory recursively,
/// leaving out cache paths and every `--leave-out` path.
/// Why:
/// The build folder starts without the caches the source's own tools rebuild there.
fn copy_dependencies(
    source_root: &Path,
    destination_root: &Path,
    relative_root: &Path,
    source: &Path,
    destination: &Path,
    leave_outs: &[PathBuf],
    written: &mut Vec<PathBuf>,
) -> Result<(), String> {
    ensure_directory_in_destination(destination_root, destination, written)?;
    let entries = fs::read_dir(source).map_err(|error| {
        return format!(
            "cannot list {}: {error}",
            shown_in_a_sentence(source)
        );
    })?;
    for entry_result in entries {
        let entry = entry_result.map_err(|error| {
            return format!(
                "cannot read an entry of {}: {error}",
                shown_in_a_sentence(source)
            );
        })?;
        let name: OsString = entry.file_name();
        let relative: PathBuf = relative_root.join(name.as_os_str());
        let mut left_out: bool = matches_cache_rule(relative.as_os_str().as_bytes());
        for leave_out in leave_outs {
            if relative == *leave_out {
                left_out = true;
            }
        }
        if left_out {
            continue;
        }
        let from: PathBuf = entry.path();
        let to: PathBuf = destination.join(name.as_os_str());
        let metadata = fs::symlink_metadata(from.as_path()).map_err(|error| {
            return format!(
                "cannot stat {}: {error}",
                shown_in_a_sentence(from.as_path())
            );
        })?;
        if metadata.file_type().is_symlink() {
            copy_one_link(
                source_root,
                destination_root,
                from.as_path(),
                to.as_path(),
                written,
            )?;
        } else if metadata.is_dir() {
            copy_dependencies(
                source_root,
                destination_root,
                relative.as_path(),
                from.as_path(),
                to.as_path(),
                leave_outs,
                written,
            )?;
        } else if metadata.is_file() {
            copy_regular_file(from.as_path(), to.as_path(), &metadata, written)?;
        }
    }
    return Ok(());
}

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
/// or a copy fails halfway and names what it wrote.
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
    if fs::symlink_metadata(canonical_destination.join(NODE_MODULES_NAME)).is_ok() {
        return Err(format!(
            "the destination {} already holds {}",
            shown_in_a_sentence(destination),
            shown_in_a_sentence(canonical_destination.join(NODE_MODULES_NAME).as_path())
        ));
    }
    let mut roots: Vec<PathBuf> = Vec::new();
    let root_dependencies: PathBuf = PathBuf::from(NODE_MODULES_NAME);
    if is_real_directory(canonical_source.join(root_dependencies.as_path()).as_path()) {
        roots.push(root_dependencies);
    }
    for package in &packages {
        let package_dependencies: PathBuf = package.join(NODE_MODULES_NAME);
        if fs::symlink_metadata(canonical_destination.join(package_dependencies.as_path()).as_path())
            .is_ok()
        {
            return Err(format!(
                "the destination {} already holds {}",
                shown_in_a_sentence(destination),
                shown_in_a_sentence(canonical_destination.join(package_dependencies.as_path()).as_path())
            ));
        }
        if is_real_directory(canonical_source.join(package_dependencies.as_path()).as_path()) {
            roots.push(package_dependencies);
        }
    }
    let mut written: Vec<PathBuf> = Vec::new();
    for root in &roots {
        let source_root: PathBuf = canonical_source.join(root.as_path());
        let destination_root: PathBuf = canonical_destination.join(root.as_path());
        if let Err(reason) = copy_dependencies(
            canonical_source.as_path(),
            canonical_destination.as_path(),
            root.as_path(),
            source_root.as_path(),
            destination_root.as_path(),
            normalized_leave_outs.as_slice(),
            &mut written,
        ) {
            return Err(format!(
                "{reason}; wrote {}",
                describe_written(written.as_slice())
            ));
        }
    }
    return Ok(());
}
