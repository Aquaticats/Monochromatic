//! What:
//!  Where Cargo's configuration files and environment say its build directory is:
//!  the files read in precedence order,
//!  the two `[build]` values they set,
//!  and the variables that override them.
//! Why:
//!  The add decides cheaply which Cargo workspaces' build directories lie outside the new worktree
//!  before it answers,
//!  and it must read the same configuration Cargo reads without starting Cargo per workspace.
//!  Anything it cannot read or understand is answered as `Unknown`,
//!  so that workspace is settled
//!  before the answer exactly as it was before this reading existed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const setting = buildDirectorySetting(manifestDirectory, environment);
//! // { kind: 'build-dir' | 'target-dir', text, root } | { kind: 'default-target' } | { kind: 'unknown' }
//! ```

/// Import what a repair reads and is asked:
/// the environment carries the Cargo variables and the Cargo home the configuration lives under.
use crate::repairing_installed_packages::package_repair_cargo_build_dir_config_reading::ParsedPaths;
use crate::repairing_installed_packages::package_repair_cargo_build_dir_config_reading::read_build_paths;
use crate::repairing_installed_packages::package_repair_request::RepairEnvironment;
/// Import owned operating-system strings,
/// which the Cargo environment variables are held as.
use std::ffi::OsString;
/// Import borrowed and owned filesystem paths,
/// and the components a path resolves.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
///  The build-directory setting Cargo's environment and configuration files give one manifest directory.
/// Why:
///   The placement rule needs the chosen value and where a relative value is resolved from;
///   a setting it cannot read completely is `Unknown` so the caller settles the workspace in the add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuildDirectorySetting = { kind: 'build-dir'; text: string; root: string } | { kind: 'target-dir'; text: string; root: string } | { kind: 'default-target' } | { kind: 'unknown' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum BuildDirectorySetting {
    /// `build.build-dir` is set,
    /// either in a configuration file or by `CARGO_BUILD_BUILD_DIR`.
    BuildDir {
        /// The raw value before templating.
        text: String,
        /// The directory a relative value resolves against.
        root: PathBuf,
    },
    /// `build.target-dir` is set,
    /// either in a configuration file or by `CARGO_TARGET_DIR` or `CARGO_BUILD_TARGET_DIR`.
    TargetDir {
        /// The raw value.
        text: String,
        /// The directory a relative value resolves against.
        root: PathBuf,
    },
    /// Neither key was set,
    /// so Cargo uses the workspace's `target` directory.
    DefaultTarget,
    /// The configuration could not be read or understood,
    /// so the build directory cannot be told cheaply.
    Unknown,
}

/// What:
///  Whether a path component climbs out of its parent.
/// Why:
///   `..` resolves after symbolic links in the kernel,
///  so a lexical reading would be unsafe and the path is left `Unknown`.
fn is_parent_component(component: Component<'_>) -> bool {
    return matches!(component, Component::ParentDir);
}

/// What:
///  Whether one path carries a `..` component.
/// Why:
///   The caller refuses such a path as `Unknown` rather than guess which side of the worktree it lands.
fn has_parent_component(path: &Path) -> bool {
    return path.components().any(is_parent_component);
}

/// What:
///  Whether one path from the environment has text.
/// Why:
///   Cargo reads these variables as text configuration values;
///   a value that is not UTF-8 cannot be compared with the worktree's path.
fn environment_text(value: &Option<OsString>) -> Result<Option<String>, ()> {
    let Some(found) = value else {
        return Ok(None);
    };
    let Some(text) = found.to_str() else {
        return Err(());
    };
    return Ok(Some(text.to_owned()));
}

/// What:
///  The config file Cargo reads in one `cargo_dir`:
///  extensionless `config` preferred over `config.toml`,
///  as Cargo's own reader prefers it.
/// Why:
///   The file Cargo would take decides the layout,
///   and a path that exists but cannot be examined is not "no file".
fn config_file_in(cargo_dir: &Path) -> Result<Option<PathBuf>, ()> {
    let legacy: PathBuf = cargo_dir.join("config");
    match std::fs::metadata(legacy.as_path()) {
        Ok(metadata) => {
            if !metadata.is_file() {
                return Err(());
            }
            return Ok(Some(legacy));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err(()),
    }
    let with_extension: PathBuf = cargo_dir.join("config.toml");
    match std::fs::metadata(with_extension.as_path()) {
        Ok(metadata) => {
            if !metadata.is_file() {
                return Err(());
            }
            return Ok(Some(with_extension));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(()),
    }
}

/// What:
///  Every configuration file Cargo reads for a manifest directory,
///  lowest precedence first:
///  the Cargo home's file,
///  then `<ancestor>/.cargo/config[.toml]` from the filesystem root down to the manifest directory.
/// Why:
///   Cargo merges these files in that order,
///   and a path the caller cannot reach or whose Cargo home is unknown cannot be told completely.
fn config_files_for(
    manifest_directory: &Path,
    environment: &RepairEnvironment,
) -> Result<Vec<PathBuf>, ()> {
    if !manifest_directory.is_absolute() || has_parent_component(manifest_directory) {
        return Err(());
    }
    let Some(cargo_home) = environment.cargo_home.as_ref() else {
        return Err(());
    };
    if !cargo_home.is_absolute() {
        return Err(());
    }
    let mut files: Vec<PathBuf> = Vec::new();
    if let Some(found) = config_file_in(cargo_home.as_path())? {
        files.push(found);
    }
    let mut ancestors: Vec<&Path> = manifest_directory.ancestors().collect();
    ancestors.reverse();
    for ancestor in ancestors {
        let cargo_dir: PathBuf = ancestor.join(".cargo");
        if let Some(found) = config_file_in(cargo_dir.as_path())? {
            files.push(found);
        }
    }
    return Ok(files);
}

/// What:
///  The directory a relative value of one configuration file resolves against:
///  the parent of that file's `.cargo` directory,
///  as Cargo's own definition does.
/// Why:
///   Cargo resolves every configuration value against that directory,
///   and a file path with no grandparent cannot name it.
fn configuration_root(file: &Path) -> Result<PathBuf, ()> {
    let parent: &Path = file.parent().ok_or(())?;
    let root: &Path = parent.parent().ok_or(())?;
    return Ok(root.to_path_buf());
}

/// What:
///  The build-directory setting Cargo's environment and configuration files give one manifest directory.
/// Why:
///   This is the one reading the placement decision uses for a workspace before it starts Cargo;
///   every file or variable it cannot read completely becomes `Unknown`.
pub(super) fn build_directory_setting(
    manifest_directory: &Path,
    environment: &RepairEnvironment,
) -> BuildDirectorySetting {
    let files: Vec<PathBuf> = match config_files_for(manifest_directory, environment) {
        Ok(found) => found,
        Err(()) => return BuildDirectorySetting::Unknown,
    };
    let mut target_value: Option<(String, PathBuf)> = None;
    let mut build_value: Option<(String, PathBuf)> = None;
    for file in files {
        let parsed: ParsedPaths = match read_build_paths(file.as_path()) {
            Ok(found) => found,
            Err(()) => return BuildDirectorySetting::Unknown,
        };
        let root: PathBuf = match configuration_root(file.as_path()) {
            Ok(found) => found,
            Err(()) => return BuildDirectorySetting::Unknown,
        };
        if let Some(text) = parsed.target_dir {
            target_value = Some((text, root.clone()));
        }
        if let Some(text) = parsed.build_dir {
            build_value = Some((text, root));
        }
    }
    let build_variable: Option<String> = match environment_text(&environment.cargo_build_build_dir)
    {
        Ok(value) => value,
        Err(()) => return BuildDirectorySetting::Unknown,
    };
    if let Some(text) = build_variable {
        if text.is_empty() {
            return BuildDirectorySetting::Unknown;
        }
        build_value = Some((text, manifest_directory.to_path_buf()));
    }
    let target_variable: Option<String> = match environment_text(&environment.cargo_target_dir) {
        Ok(value) => value,
        Err(()) => return BuildDirectorySetting::Unknown,
    };
    let mapped_target_variable: Option<String> =
        match environment_text(&environment.cargo_build_target_dir) {
            Ok(value) => value,
            Err(()) => return BuildDirectorySetting::Unknown,
        };
    let chosen_target: Option<String> = match (target_variable, mapped_target_variable) {
        (Some(text), _) => Some(text),
        (None, Some(text)) => Some(text),
        (None, None) => None,
    };
    if let Some(text) = chosen_target {
        if text.is_empty() {
            return BuildDirectorySetting::Unknown;
        }
        target_value = Some((text, manifest_directory.to_path_buf()));
    }
    if let Some((text, root)) = build_value {
        return BuildDirectorySetting::BuildDir {
            text,
            root,
        };
    }
    if let Some((text, root)) = target_value {
        return BuildDirectorySetting::TargetDir {
            text,
            root,
        };
    }
    return BuildDirectorySetting::DefaultTarget;
}
