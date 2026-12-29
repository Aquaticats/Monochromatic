//! What:
//!  Whether one Cargo workspace's build directory lies inside the new worktree,
//!  decided from Cargo's configuration and environment without starting Cargo.
//! Why:
//!   The add settles every workspace whose build directory lies inside the worktree,
//!  and hands the look at every other workspace to the commit service.
//!  Only a workspace whose build directory is provably outside is handed over:
//!  a reading that cannot tell completely answers `Unknown`,
//!  and the add settles it before the answer as it did before this reading existed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const placement = buildDirectoryPlacement(worktreeRoot, manifestDirectory, environment);
//! // 'inside' | 'outside' | 'unknown'
//! ```

/// Import the configuration reading that names Cargo's chosen build directory.
use crate::repairing_installed_packages::package_repair_cargo_build_dir_config::BuildDirectorySetting;
use crate::repairing_installed_packages::package_repair_cargo_build_dir_config::build_directory_setting;
/// Import what a repair reads and is asked,
/// which carries the Cargo variables and home.
use crate::repairing_installed_packages::package_repair_request::RepairEnvironment;
/// Import borrowed and owned filesystem paths,
/// and the components a path resolves.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
///  Where one workspace's Cargo build directory lies relative to the new worktree.
/// Why:
///   Only `OutsideTheWorktree` is safe to look at after the add answers;
///  `InsideTheWorktree` and `Unknown` are both settled before the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuildDirectoryPlacement = 'inside' | 'outside' | 'unknown';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildDirectoryPlacement {
    /// The build directory lies inside the worktree,
    /// or its path is one the add must treat as the worktree's own.
    InsideTheWorktree,
    /// The build directory lies provably outside the worktree.
    OutsideTheWorktree,
    /// The configuration and environment do not tell the build directory completely,
    /// so the workspace is settled before the add answers.
    Unknown,
}

/// What:
///  The manifest directories whose Cargo look must happen before the answer,
///  and those whose look may happen after it.
/// Why:
///   One reading decides each directory once,
///  and a directory whose placement cannot be told stays with those settled before the answer.
pub fn split_manifest_directories_by_build_directory(
    worktree_root: &Path,
    manifest_directories: &[PathBuf],
    environment: &RepairEnvironment,
) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut before_answer: Vec<PathBuf> = Vec::new();
    let mut after_answer: Vec<PathBuf> = Vec::new();
    for directory in manifest_directories {
        match build_directory_placement(worktree_root, directory, environment) {
            BuildDirectoryPlacement::OutsideTheWorktree => {
                after_answer.push(directory.clone());
            }
            BuildDirectoryPlacement::InsideTheWorktree
            | BuildDirectoryPlacement::Unknown => {
                before_answer.push(directory.clone());
            }
        }
    }
    return (before_answer, after_answer);
}

/// What:
///  Whether a path has a `..` component,
///  which this reader does not resolve because its answer would depend on links along the way.
/// Why:
///   `..` resolves after symbolic links in the kernel,
///   so a lexical answer could name the wrong side of the worktree;
///  such a path is left `Unknown` and settled before the answer.
fn is_parent_component(component: Component<'_>) -> bool {
    return matches!(component, Component::ParentDir);
}

/// What:
///  Whether one path carries a `..` component.
/// Why:
///   The kernel resolves `..` after symbolic links,
///  so the path cannot be classified lexically.
fn has_parent_component(path: &Path) -> bool {
    return path.components().any(is_parent_component);
}

/// What:
///  Whether the Cargo workspace root of one manifest directory is provably inside the worktree.
/// Why:
///   A default build directory is `<workspace-root>/target`,
///  and `{workspace-root}` in a template names the same root;
///  both answer `inside` only when no Cargo manifest above the worktree nor a
///  `package.workspace` pointer can move the root out of it.
fn workspace_root_is_provably_inside(
    manifest_directory: &Path,
    worktree_root: &Path,
    canonical_worktree: &Path,
) -> bool {
    let Ok(canonical_manifest) = std::fs::canonicalize(manifest_directory) else {
        return false;
    };
    if !canonical_manifest.starts_with(canonical_worktree) {
        return false;
    }
    if !manifest_directory.starts_with(worktree_root) {
        return false;
    }
    // A manifest above the worktree could be the workspace root, whose target directory would be outside it.
    for ancestor in canonical_worktree.ancestors().skip(1) {
        match std::fs::metadata(ancestor.join("Cargo.toml").as_path()) {
            Ok(_) => return false,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return false,
        }
    }
    for ancestor in canonical_manifest.ancestors() {
        if !ancestor.starts_with(canonical_worktree) {
            break;
        }
        let manifest: PathBuf = ancestor.join("Cargo.toml");
        match std::fs::metadata(manifest.as_path()) {
            Ok(metadata) if metadata.is_file() => {
                let Ok(text) = std::fs::read_to_string(manifest.as_path()) else {
                    return false;
                };
                for line in text.lines() {
                    let trimmed: &str = line.trim();
                    if trimmed.starts_with('#') {
                        continue;
                    }
                    let Some((key, _value)) = trimmed.split_once('=') else {
                        continue;
                    };
                    if key.contains("workspace") {
                        return false;
                    }
                }
            }
            Ok(_) => return false,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return false,
        }
    }
    return true;
}

/// What:
///  Whether one resolved path lies inside the worktree,
///  following the links of the part of it that exists.
/// Why:
///   A lexical check alone never follows a link that leaves the worktree,
///  and a path that does not exist yet answers by the links above it.
fn classify_resolved_path(
    path: &Path,
    worktree_root: &Path,
    canonical_worktree: &Path,
) -> BuildDirectoryPlacement {
    if !path.is_absolute() || has_parent_component(path) {
        return BuildDirectoryPlacement::Unknown;
    }
    if path.starts_with(worktree_root) || path.starts_with(canonical_worktree) {
        return BuildDirectoryPlacement::InsideTheWorktree;
    }
    match std::fs::canonicalize(path) {
        Ok(real) => {
            return if real.starts_with(canonical_worktree) {
                BuildDirectoryPlacement::InsideTheWorktree
            } else {
                BuildDirectoryPlacement::OutsideTheWorktree
            };
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return BuildDirectoryPlacement::Unknown,
    }
    let mut existing: &Path = path;
    let mut missing: Vec<std::ffi::OsString> = Vec::new();
    loop {
        match std::fs::canonicalize(existing) {
            Ok(real) => {
                let mut full: PathBuf = real;
                for part in missing.iter().rev() {
                    full.push(part);
                }
                return if full.starts_with(canonical_worktree) {
                    BuildDirectoryPlacement::InsideTheWorktree
                } else {
                    BuildDirectoryPlacement::OutsideTheWorktree
                };
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let Some(name) = existing.file_name() else {
                    return BuildDirectoryPlacement::Unknown;
                };
                missing.push(name.to_os_string());
                let Some(parent) = existing.parent() else {
                    return BuildDirectoryPlacement::Unknown;
                };
                existing = parent;
            }
            Err(_) => return BuildDirectoryPlacement::Unknown,
        }
    }
}

/// What:
///  Whether one plain path value resolves inside the worktree.
/// Why:
///   Cargo resolves a relative configuration value against its configuration root
///  and an environment value against the manifest directory;
///  both arrive here as the value and the root to join it to.
fn classify_plain_value(
    text: &str,
    root: &Path,
    worktree_root: &Path,
    canonical_worktree: &Path,
) -> BuildDirectoryPlacement {
    if text.is_empty() || !root.is_absolute() || has_parent_component(root) {
        return BuildDirectoryPlacement::Unknown;
    }
    let value: &Path = Path::new(text);
    if has_parent_component(value) {
        return BuildDirectoryPlacement::Unknown;
    }
    let resolved: PathBuf = if value.is_absolute() {
        value.to_path_buf()
    } else {
        root.join(value)
    };
    return classify_resolved_path(resolved.as_path(), worktree_root, canonical_worktree);
}

/// What:
///  Whether a templated `build.build-dir` value resolves inside the worktree.
/// Why:
///   Cargo expands `{workspace-root}`,
///  `{cargo-cache-home}` and `{workspace-path-hash}`;
///  any other template variable or brace is refused as `Unknown`.
fn classify_templated_value(
    text: &str,
    root: &Path,
    manifest_directory: &Path,
    environment: &RepairEnvironment,
    worktree_root: &Path,
    canonical_worktree: &Path,
) -> BuildDirectoryPlacement {
    if text.is_empty() || !root.is_absolute() || has_parent_component(root) {
        return BuildDirectoryPlacement::Unknown;
    }
    let workspace_count: usize = text.matches("{workspace-root}").count();
    let mut expanded: String = String::with_capacity(text.len());
    let mut rest: &str = text;
    while let Some(open) = rest.find('{') {
        expanded.push_str(&rest[..open]);
        let Some(close_offset) = rest[open..].find('}') else {
            return BuildDirectoryPlacement::Unknown;
        };
        let close: usize = open + close_offset;
        let variable: &str = &rest[open + 1..close];
        match variable {
            "workspace-root" => {
                if workspace_count != 1
                    || open != 0
                    || !(text.len() == "{workspace-root}".len()
                        || text.as_bytes().get("{workspace-root}".len()) == Some(&b'/'))
                {
                    return BuildDirectoryPlacement::Unknown;
                }
                if !workspace_root_is_provably_inside(
                    manifest_directory,
                    worktree_root,
                    canonical_worktree,
                ) {
                    return BuildDirectoryPlacement::Unknown;
                }
                expanded.push_str("workspace-root");
            }
            "cargo-cache-home" => {
                let Some(cargo_home) = environment.cargo_home.as_ref() else {
                    return BuildDirectoryPlacement::Unknown;
                };
                let Some(home_text) = cargo_home.to_str() else {
                    return BuildDirectoryPlacement::Unknown;
                };
                expanded.push_str(home_text);
            }
            "workspace-path-hash" => expanded.push_str("00/0000000000000000"),
            _ => return BuildDirectoryPlacement::Unknown,
        }
        rest = &rest[close + 1..];
    }
    expanded.push_str(rest);
    if expanded.contains('{') || expanded.contains('}') {
        return BuildDirectoryPlacement::Unknown;
    }
    if workspace_count == 1 {
        if has_parent_component(Path::new(expanded.as_str())) {
            return BuildDirectoryPlacement::Unknown;
        }
        return BuildDirectoryPlacement::InsideTheWorktree;
    }
    return classify_plain_value(
        expanded.as_str(),
        root,
        worktree_root,
        canonical_worktree,
    );
}

/// What:
///  Whether one workspace's build directory lies inside,
///  outside or unknown to the new worktree.
/// Why:
///   This is the one decision the add makes before it answers:
///  only a path provably outside is handed to the service's later look.
pub fn build_directory_placement(
    worktree_root: &Path,
    manifest_directory: &Path,
    environment: &RepairEnvironment,
) -> BuildDirectoryPlacement {
    if !worktree_root.is_absolute()
        || !manifest_directory.is_absolute()
        || has_parent_component(worktree_root)
        || has_parent_component(manifest_directory)
    {
        return BuildDirectoryPlacement::Unknown;
    }
    let Ok(canonical_worktree) = std::fs::canonicalize(worktree_root) else {
        return BuildDirectoryPlacement::Unknown;
    };
    let setting: BuildDirectorySetting =
        build_directory_setting(manifest_directory, environment);
    return match setting {
        BuildDirectorySetting::BuildDir {
            text,
            root,
        } => classify_templated_value(
            text.as_str(),
            root.as_path(),
            manifest_directory,
            environment,
            worktree_root,
            canonical_worktree.as_path(),
        ),
        BuildDirectorySetting::TargetDir {
            text,
            root,
        } => classify_plain_value(
            text.as_str(),
            root.as_path(),
            worktree_root,
            canonical_worktree.as_path(),
        ),
        BuildDirectorySetting::DefaultTarget => {
            if workspace_root_is_provably_inside(
                manifest_directory,
                worktree_root,
                canonical_worktree.as_path(),
            ) {
                BuildDirectoryPlacement::InsideTheWorktree
            } else {
                BuildDirectoryPlacement::Unknown
            }
        }
        BuildDirectorySetting::Unknown => BuildDirectoryPlacement::Unknown,
    };
}
