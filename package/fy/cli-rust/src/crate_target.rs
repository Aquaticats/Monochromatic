//! What:
//!     Finds the called crate and reads its package name and library target from Cargo metadata.
//! Why:
//!     Cargo metadata names the crate's target folder,
//!     its workspace lockfile and the library target name,
//!     which can differ from the package name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function locateCrate(argument: string): CrateTarget
//! ```

/// What:
///     `CliError` carries a lookup failure message for standard error.
/// Why:
///     Every refusal names the crate argument or manifest that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `find_package_manifests_in_repository` searches this repository's `package/*/*/Cargo.toml` manifests by name.
/// Why:
///     A bare package name missing from the current workspace can name a crate elsewhere in this checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findPackageManifestsInRepository } from './repository_crate_search.ts';
/// ```
use crate::repository_crate_search::find_package_manifests_in_repository;
/// What:
///     `Metadata`,
///     `MetadataCommand`,
///     `Package` and `TargetKind` are the typed view of `cargo metadata` output and its command builder.
///     Their sibling shape is parsing the JSON output by hand.
/// Why:
///     The tool reads the package name,
///     library target,
///     target directory,
///     build directory and workspace root from one typed Cargo answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MetadataCommand } from 'cargo_metadata';
/// ```
use cargo_metadata::{
    Metadata,
    MetadataCommand,
    Package,
    TargetKind,
};
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` owns one.
/// Why:
///     The argument is borrowed while the found paths are stored for the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     The facts about the called crate that the rest of the tool needs.
/// Why:
///     They come from Cargo metadata instead of guessing from folder or package names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateTarget = {
///   manifestPath: string;
///   packageName: string;
///   libraryName: string;
///   crateDirectory: string;
///   workspaceLockPath: string;
///   targetDirectory: string;
///   buildDirectory: string | undefined;
/// };
/// ```
pub(crate) struct CrateTarget {
    /// Canonical path of the crate's Cargo.toml.
    pub(crate) manifest_path: PathBuf,
    /// Cargo package name used as the dependency key in the generated manifest.
    pub(crate) package_name: String,
    /// Library target name used as the Rust path prefix in generated code.
    pub(crate) library_name: String,
    /// Folder holding the crate's Cargo.toml.
    pub(crate) crate_directory: PathBuf,
    /// Cargo.lock governing the crate's workspace.
    pub(crate) workspace_lock_path: PathBuf,
    /// Cargo target directory named by metadata.
    pub(crate) target_directory: PathBuf,
    /// Cargo build directory named by metadata,
    /// when the Cargo version reports it.
    pub(crate) build_directory: Option<PathBuf>,
}

/// What:
///     `WorkspaceLookup` is the current Cargo workspace's answer for one bare package name.
/// Why:
///     A missing package or unreadable workspace lets repository lookup run,
///     while an ambiguous workspace is refused at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkspaceLookup =
///   | { kind: 'found'; target: CrateTarget }
///   | { kind: 'no-match'; error: CliError };
/// ```
enum WorkspaceLookup {
    /// The workspace holds exactly one package with the requested name.
    Found(
        /// The resolved crate facts.
        CrateTarget,
    ),
    /// The workspace has no such package,
    /// or could not be read at all.
    NoMatch(
        /// The refusal to return when no repository package or folder matches.
        CliError,
    ),
}

/// What:
///     `locate_crate` resolves the positional crate argument.
/// Why:
///     A path looks like a path by its shape;
///     a bare word is tried in the current Cargo workspace,
///     then in this repository's `package/*/*/Cargo.toml` manifests,
///     and an existing folder falls back to path lookup when no package has that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locateCrate(argument: string): CrateTarget {
///   if (looksLikePath(argument)) return locateByPath(argument);
///   const workspace = locateInCurrentWorkspace(argument);
///   if (workspace.kind === 'found') return workspace.target;
///   const repository = locateInRepository(argument);
///   if (repository !== undefined) return repository;
///   if (existsSync(argument)) return locateByPath(argument);
///   throw workspace.error;
/// }
/// ```
pub(crate) fn locate_crate(argument: &Path) -> Result<CrateTarget, CliError> {
    // Words with path shape are paths immediately.
    if looks_like_path(argument) {
        return locate_by_path(argument);
    }
    // `to_str` refuses a non-UTF-8 package name; Cargo package names are UTF-8 text.
    let package_name: &str = match argument.to_str() {
        Some(name) => name,
        None => {
            if argument.exists() {
                return locate_by_path(argument);
            }
            return Err(CliError::new(format!(
                "crate argument {} is not valid UTF-8",
                argument.display()
            )));
        }
    };
    // The working folder anchors both the workspace lookup and the repository-root walk.
    let current_directory: PathBuf = match std::env::current_dir() {
        Ok(directory) => directory,
        Err(error) => {
            if argument.exists() {
                return locate_by_path(argument);
            }
            return Err(CliError::new(format!(
                "cannot read the current directory: {error}"
            )));
        }
    };
    // A workspace package wins over a repository package and over a same-named folder.
    let workspace_error: CliError =
        match locate_in_current_workspace(package_name, &current_directory) {
            Ok(WorkspaceLookup::Found(target)) => return Ok(target),
            // An ambiguous workspace has packages of that name, so it is refused without searching elsewhere.
            Err(error) => return Err(error),
            Ok(WorkspaceLookup::NoMatch(error)) => error,
        };
    // A single repository package is resolved through its manifest; ambiguity is refused with both paths.
    match locate_in_repository(package_name, &current_directory) {
        Ok(Some(target)) => return Ok(target),
        Ok(None) => {}
        Err(error) => return Err(error),
    }
    // A folder on disk keeps its old fallback when neither workspace nor repository has the name.
    if argument.exists() {
        return locate_by_path(argument);
    }
    return Err(workspace_error);
}

/// What:
///     `looks_like_path` says whether the crate word has path shape.
/// Why:
///     A bare word may name a workspace package even when a same-named folder exists;
///     separators,
///     absolute paths,
///     `.` and `..`,
///     and `.toml` names always mean paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function looksLikePath(argument: string): boolean {
///   return isAbsolute(argument) || argument.includes('/') || argument.endsWith('.toml');
/// }
/// ```
fn looks_like_path(argument: &Path) -> bool {
    // An absolute path always names a path on disk.
    if argument.is_absolute() {
        return true;
    }
    // More than one component means a separator appeared in the word.
    if argument.components().count() > 1 {
        return true;
    }
    // `.`, `..` and a `.toml` word are path spellings even when the file is missing.
    if let Some(text) = argument.to_str()
        && (text == "." || text == ".." || text.ends_with(".toml"))
    {
        return true;
    }
    return false;
}

/// What:
///     `locate_by_path` finds the package whose manifest the path names.
/// Why:
///     A manifest path or crate folder works from any folder and any Cargo workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locateByPath(argument: string): CrateTarget {
///   const manifest = canonicalize(isDirectory(argument) ? join(argument, 'Cargo.toml') : argument);
///   const metadata = cargoMetadata({ manifestPath: manifest, noDeps: true });
///   return crateTarget(metadata, packageAt(metadata, manifest));
/// }
/// ```
fn locate_by_path(argument: &Path) -> Result<CrateTarget, CliError> {
    // A folder names its Cargo.toml; any other path is passed to Cargo as the manifest.
    let manifest_candidate: PathBuf = if argument.is_dir() {
        argument.join("Cargo.toml")
    } else {
        argument.to_path_buf()
    };
    // `canonicalize` reports a missing or unreadable path with the operating system's message.
    let manifest_path: PathBuf = match std::fs::canonicalize(&manifest_candidate) {
        Ok(path) => path,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot read crate manifest {}: {error}",
                manifest_candidate.display()
            )));
        }
    };
    // `no_deps` keeps metadata fast because the called crate's dependencies are not needed yet.
    let metadata: Metadata = match MetadataCommand::new()
        .manifest_path(&manifest_path)
        .no_deps()
        .exec()
    {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(CliError::new(format!(
                "cargo metadata failed for {}: {error}",
                manifest_path.display()
            )));
        }
    };
    // A workspace root manifest without a package names no callable library.
    let mut matched_package: Option<&Package> = None;
    for package in &metadata.packages {
        if Path::new(package.manifest_path.as_str()) == manifest_path.as_path() {
            matched_package = Some(package);
            break;
        }
    }
    let package: &Package = match matched_package {
        Some(package) => package,
        None => {
            return Err(CliError::new(format!(
                "{} does not name a package in its Cargo workspace",
                manifest_path.display()
            )));
        }
    };
    return crate_target_from_package(&metadata, package);
}

/// What:
///     `locate_in_current_workspace` finds a package by name in the current workspace.
/// Why:
///     Cargo's own metadata answers which packages the current folder's workspace holds,
///     and a folder with no ancestor `Cargo.toml` has no workspace to ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locateInCurrentWorkspace(name: string, cwd: string): WorkspaceLookup {
///   if (!ancestors(cwd).some(dir => existsSync(join(dir, 'Cargo.toml')))) return { kind: 'no-match', error };
///   const metadata = cargoMetadata({ noDeps: true });
///   const matches = metadata.packages.filter(package => workspaceMembers.includes(package.id) && package.name === name);
///   if (matches.length === 0) return { kind: 'no-match', error };
///   if (matches.length > 1) throw new Error(...);
///   return { kind: 'found', target: crateTarget(metadata, matches[0]) };
/// }
/// ```
fn locate_in_current_workspace(
    name: &str,
    current_directory: &Path,
) -> Result<WorkspaceLookup, CliError> {
    // Without an ancestor manifest there is no Cargo workspace to ask, so skip the metadata process.
    if !has_cargo_manifest_ancestor(current_directory) {
        return Ok(WorkspaceLookup::NoMatch(CliError::new(format!(
            "cannot find package {name:?}: the current folder is not in a readable Cargo workspace (no Cargo.toml at or above {})",
            current_directory.display()
        ))));
    }
    // Metadata without dependencies reads the workspace Cargo finds from the current folder.
    let metadata: Metadata = match MetadataCommand::new().no_deps().exec() {
        Ok(metadata) => metadata,
        Err(error) => {
            return Ok(WorkspaceLookup::NoMatch(CliError::new(format!(
                "cannot find package {name:?}: the current folder is not in a readable Cargo workspace ({error})"
            ))));
        }
    };
    // Only workspace members count; metadata can list other packages in dependency graphs.
    let mut matches: Vec<&Package> = Vec::new();
    for package in &metadata.packages {
        if metadata.workspace_members.contains(&package.id) && package.name.as_ref() == name {
            matches.push(package);
        }
    }
    // `match` picks the empty, single and ambiguous cases.
    match matches.as_slice() {
        [] => {
            return Ok(WorkspaceLookup::NoMatch(CliError::new(format!(
                "no package named {name:?} is in the Cargo workspace at {}",
                metadata.workspace_root
            ))));
        }
        [package] => {
            // The workspace match is resolved through the same metadata reader as path lookup.
            return Ok(WorkspaceLookup::Found(crate_target_from_package(
                &metadata, package,
            )?));
        }
        _ => {
            return Err(CliError::new(format!(
                "more than one package named {name:?} is in the Cargo workspace at {}",
                metadata.workspace_root
            )));
        }
    }
}

/// What:
///     `has_cargo_manifest_ancestor` says whether `start` or an ancestor holds a `Cargo.toml` file.
/// Why:
///     `cargo metadata` can only answer inside a workspace,
///     and skipping it outside one keeps the repository search off that failed process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasCargoManifestAncestor(start: string): boolean {
///   return ancestors(start).some(dir => statSync(join(dir, 'Cargo.toml'), { throwIfNoEntry: false })?.isFile() === true);
/// }
/// ```
fn has_cargo_manifest_ancestor(start: &Path) -> bool {
    for directory in start.ancestors() {
        if directory.join("Cargo.toml").is_file() {
            return true;
        }
    }
    return false;
}

/// What:
///     `locate_in_repository` resolves one repository package or refuses two packages with that name.
/// Why:
///     The owner asked for a bare package name to work from the repository root,
///     and an ambiguous name must name every manifest rather than pick one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locateInRepository(name: string, cwd: string): CrateTarget | undefined {
///   const manifests = findPackageManifestsInRepository(cwd, name);
///   if (manifests.length === 0) return undefined;
///   if (manifests.length > 1) throw new Error(`more than one package named ${name} is in the repository: ...`);
///   return locateByPath(manifests[0]);
/// }
/// ```
fn locate_in_repository(
    name: &str,
    current_directory: &Path,
) -> Result<Option<CrateTarget>, CliError> {
    let manifests: Vec<PathBuf> = find_package_manifests_in_repository(current_directory, name)?;
    // `match` picks no repository package, one package and an ambiguous pair.
    match manifests.as_slice() {
        [] => return Ok(None),
        [manifest] => return Ok(Some(locate_by_path(manifest)?)),
        _ => {
            // Every matching manifest is named so the caller can choose one by path.
            let mut paths: Vec<String> = Vec::new();
            for manifest in manifests {
                paths.push(manifest.display().to_string());
            }
            return Err(CliError::new(format!(
                "more than one package named {name:?} is in the repository: {}",
                paths.join(", ")
            )));
        }
    }
}

/// What:
///     `crate_target_from_package` reads the library target and directories from metadata.
/// Why:
///     The library target name,
///     not the package name,
///     is the Rust path to call;
///     metadata also names the target folder and workspace lockfile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crateTarget(metadata: Metadata, pkg: Package): CrateTarget {
///   const lib = pkg.targets.find(t => t.kind.includes('lib'));
///   if (!lib) throw new Error(...);
///   return { manifestPath: pkg.manifest_path, packageName: pkg.name, libraryName: lib.name, ... };
/// }
/// ```
fn crate_target_from_package(
    metadata: &Metadata,
    package: &Package,
) -> Result<CrateTarget, CliError> {
    // `canonicalize` keeps the entry hash stable across path spellings.
    let reported_manifest: PathBuf = PathBuf::from(package.manifest_path.as_str());
    let manifest_path: PathBuf = match std::fs::canonicalize(&reported_manifest) {
        Ok(path) => path,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot read crate manifest {}: {error}",
                reported_manifest.display()
            )));
        }
    };
    let crate_directory: PathBuf = match manifest_path.parent() {
        Some(parent) => parent.to_path_buf(),
        None => {
            return Err(CliError::new(format!(
                "manifest {} has no folder",
                manifest_path.display()
            )));
        }
    };
    // Cargo expands braces in a config value, so a path holding one cannot reach the lockfile option.
    let crate_directory_text: String = crate_directory.to_string_lossy().into_owned();
    for brace in ['{', '}'] {
        if crate_directory_text.contains(brace) {
            return Err(CliError::new(format!(
                "the crate path {} contains `{brace}`, which Cargo expands in its config values and gives no way to pass to its lockfile option; move or rename the crate folder and retry",
                crate_directory.display()
            )));
        }
    }
    // A normal library target has kind `lib`; some manifests declare `rlib` directly.
    let mut found_library = None;
    for target in &package.targets {
        let mut is_library: bool = false;
        for kind in &target.kind {
            if matches!(kind, TargetKind::Lib | TargetKind::RLib) {
                is_library = true;
                break;
            }
        }
        if is_library {
            found_library = Some(target);
            break;
        }
    }
    let library = match found_library {
        Some(library) => library,
        None => {
            return Err(CliError::new(format!(
                "package {} at {} has no library target to call",
                package.name,
                manifest_path.display()
            )));
        }
    };
    // The lock governing a workspace member sits at the workspace root.
    let workspace_lock_path: PathBuf =
        PathBuf::from(metadata.workspace_root.as_str()).join("Cargo.lock");
    let target_directory: PathBuf = PathBuf::from(metadata.target_directory.as_str());
    // Older Cargo versions do not report a separate build directory.
    let build_directory: Option<PathBuf> = metadata.build_directory.clone().map(PathBuf::from);
    // `Ok(...)` wraps the collected facts as the successful answer.
    return Ok(CrateTarget {
        manifest_path,
        package_name: package.name.to_string(),
        library_name: library.name.clone(),
        crate_directory,
        workspace_lock_path,
        target_directory,
        build_directory,
    });
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "crate_target_tests.rs"]
mod tests;
