//! What:
//! Putting a uv tool's old environment and entrypoints back:
//! the recovery of a leftover backup at the start of the next run,
//! the check whether the real tool already stands whole,
//! the restore of one backup from its manifest,
//! the restore of an environment directory and one entrypoint link,
//! the restore after a failed real step in process,
//! and the entrypoints that point into an environment.
//! Why:
//! A run killed between uv removing the real tool and the restore leaves a backup;
//! the next run puts it back before anything else uses that tool,
//! and a failure of the real step needs the same restore from the entrypoints already in hand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function recoverLeftoverUvBackups(ctx, tool): void
//! export function restoreAUvBackup(realEnv, backupRoot, hadEnv, entrypoints): void
//! ```

/// Imports `fs` from `std`,
/// which reads the backup folders and the manifest.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Context` from `super::super::super::context`.
use super::super::super::context::Context;
/// Imports `ToolchainError` from `super::super::super::error`.
use super::super::super::error::ToolchainError;
/// Imports the shared link write from `super::super::super::install_support`.
use super::super::super::install_support::atomic_symlink;
/// Imports the two uv directories from `super::super::super::layout`.
use super::super::super::layout::{
    uv_tool_bin_dir,
    uv_tool_dir,
};
/// Imports uv's own tool name rule from `super::super::super::manager_installs`.
use super::super::super::manager_installs::the_uv_name;
/// Imports `LockedTool` from `super::super::super::model`.
use super::super::super::model::LockedTool;
/// Imports `package_name` from `super::super::super::observe`.
use super::super::super::observe::package_name;
/// Imports the directory copy and the removals from the sibling file.
use super::copying_a_directory_and_removing_a_path::{
    copy_a_directory,
    remove_a_path,
    remove_quietly,
};
/// Imports the rule a path in a printed refusal obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Finds leftover backups for `tool` and restores the old program unless the real tool stands there whole.
/// Why:
/// A run killed between uv removing the real tool and the restore leaves a backup;
/// the next run puts it back before anything else uses that tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function recoverLeftoverUvBackups(ctx, tool): void
/// ```
pub(crate) fn recover_leftover_uv_backups(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    let name: String = the_uv_name(&package_name(tool));
    let prefix: String = format!(".chromapm-uv-backup-{name}-");
    let real_tool_root: PathBuf = uv_tool_dir(ctx.env, &ctx.scope.home);
    let mut backup_dirs: Vec<PathBuf> = Vec::new();
    if let Some(parent) = real_tool_root.parent()
        && let Ok(entries) = fs::read_dir(parent)
    {
        for entry in entries.flatten() {
            let path: PathBuf = entry.path();
            if path.is_dir()
                && let Some(file_name) = path.file_name().and_then(|value| return value.to_str())
                && file_name.starts_with(&prefix)
            {
                backup_dirs.push(path);
            }
        }
    }
    let backups: PathBuf = ctx.scope.state_dir.join("uv-install-backup").join(&name);
    match fs::read_dir(&backups) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path: PathBuf = entry.path();
                if path.is_dir() {
                    backup_dirs.push(path);
                }
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read the uv backup folder at {}: {error}",
                shown_in_a_sentence(&backups)
            )));
        }
    }
    backup_dirs.sort();
    backup_dirs.dedup();
    let real_environment: PathBuf = real_tool_root.join(&name);
    let real_bin: PathBuf = uv_tool_bin_dir(ctx.env, &ctx.scope.home);
    for backup_dir in backup_dirs {
        let backup_environment: PathBuf = backup_dir.join("environment");
        if fs::symlink_metadata(&backup_environment).is_err() {
            remove_quietly(&backup_dir);
            continue;
        }
        let manifest_path: PathBuf = backup_dir.join("manifest.json");
        let manifest_text: String = match fs::read_to_string(&manifest_path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                remove_quietly(&backup_dir);
                continue;
            }
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot read the uv backup record at {}: {error}",
                    shown_in_a_sentence(&manifest_path)
                )));
            }
        };
        let manifest: serde_json::Value = match serde_json::from_str(&manifest_text) {
            Ok(value) => value,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot parse the uv backup record at {}: {error}",
                    shown_in_a_sentence(&manifest_path)
                )));
            }
        };
        if tool_stands_whole(&real_environment, &real_bin) {
            remove_quietly(&backup_dir);
            continue;
        }
        let recorded_environment: PathBuf = manifest
            .get("real_environment")
            .and_then(serde_json::Value::as_str)
            .map(PathBuf::from)
            .unwrap_or_else(|| return real_environment.clone());
        restore_from_manifest(&recorded_environment, &backup_environment, &manifest)?;
        remove_quietly(&backup_dir);
    }
    return Ok(());
}

/// What:
/// Whether the real uv tool is complete enough to keep instead of restoring a leftover backup.
/// Why:
/// A run killed after uv succeeded but before removing the backup left a whole new tool;
/// restoring the old one then would undo the successful install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toolStandsWhole(realEnvironment, realBin): boolean
/// ```
fn tool_stands_whole(
    real_environment: &Path,
    real_bin: &Path,
) -> bool {
    let Ok(metadata) = fs::symlink_metadata(real_environment) else {
        return false;
    };
    let kind = metadata.file_type();
    if !kind.is_dir() || kind.is_symlink() {
        return false;
    }
    if !real_environment.join("uv-receipt.toml").is_file() {
        return false;
    }
    if !real_environment.join("bin").join("python").exists() {
        return false;
    }
    return !entrypoints_into(real_bin, real_environment).is_empty();
}

/// What:
/// Restores one backup described by its manifest.
/// Why:
/// The next run needs the same restore the failed run would have done in process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreFromManifest(realEnv, backupEnv, manifest): void
/// ```
fn restore_from_manifest(
    real_environment: &Path,
    backup_environment: &Path,
    manifest: &serde_json::Value,
) -> Result<(), ToolchainError> {
    restore_environment_directory(backup_environment, real_environment)?;
    let entrypoints: &[serde_json::Value] = match manifest
        .get("entrypoints")
        .and_then(serde_json::Value::as_array)
    {
        Some(entries) => entries.as_slice(),
        None => return Ok(()),
    };
    for entry in entrypoints {
        let link: &str = match entry.get("link").and_then(serde_json::Value::as_str) {
            Some(link) => link,
            None => continue,
        };
        let target: &str = match entry.get("target").and_then(serde_json::Value::as_str) {
            Some(target) => target,
            None => continue,
        };
        restore_entrypoint(Path::new(link), Path::new(target))?;
    }
    return Ok(());
}

/// What:
/// Puts a backed-up environment at the real path,
/// renaming it where the file system allows and copying otherwise.
/// Why:
/// A killed run may have left a symlink or a half-made new environment at the real path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreEnvironmentDirectory(backupEnv, realEnv): void
/// ```
pub(super) fn restore_environment_directory(
    backup_environment: &Path,
    real_environment: &Path,
) -> Result<(), ToolchainError> {
    remove_a_path(real_environment)?;
    if let Some(parent) = real_environment.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot create {} while restoring the uv tool: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    if fs::rename(backup_environment, real_environment).is_err() {
        copy_a_directory(backup_environment, real_environment).map_err(|error| {
            return ToolchainError::failure(format!(
                "cannot restore {} from {}: {error}",
                shown_in_a_sentence(real_environment),
                shown_in_a_sentence(backup_environment)
            ));
        })?;
    }
    return Ok(());
}

/// What:
/// Restores one old uv entrypoint link.
/// Why:
/// uv removes the old entrypoint links after it removes the old environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreEntrypoint(link, target): void
/// ```
pub(super) fn restore_entrypoint(
    link: &Path,
    target: &Path,
) -> Result<(), ToolchainError> {
    remove_a_path(link)?;
    atomic_symlink(link, target).map_err(|error| {
        return ToolchainError::failure(format!(
            "cannot restore the uv entrypoint {}: {}",
            shown_in_a_sentence(link),
            error.text()
        ));
    })?;
    return Ok(());
}

/// What:
/// Restores the backup made by this run after a failed real step.
/// Why:
/// In-process failure needs the same restore the next-run recovery uses,
/// but the entrypoints are already in hand and the backup folder is removed afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function restoreAUvBackup(realEnv, backupRoot, hadEnv, entrypoints): void
/// ```
pub(super) fn restore_a_uv_backup(
    real_environment: &Path,
    backup_root: &Path,
    had_environment: bool,
    entrypoints: &[(PathBuf, PathBuf)],
) -> Result<(), ToolchainError> {
    if had_environment {
        restore_environment_directory(&backup_root.join("environment"), real_environment)?;
    }
    for (link, target) in entrypoints {
        restore_entrypoint(link, target)?;
    }
    return Ok(());
}

/// What:
/// The symlinks in `bin_dir` whose target lies inside `environment`.
/// Why:
/// uv records a tool's programs only as symlinks into its environment folder,
/// and a half-made environment may have lost its receipt while these links still name the old program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entrypointsInto(binDir, environment): [Path, Path][]
/// ```
pub(super) fn entrypoints_into(
    bin_dir: &Path,
    environment: &Path,
) -> Vec<(PathBuf, PathBuf)> {
    let Ok(entries) = fs::read_dir(bin_dir) else {
        return Vec::new();
    };
    let mut found: Vec<(PathBuf, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        let Ok(target) = fs::read_link(&path) else {
            continue;
        };
        if target.starts_with(environment) {
            found.push((path, target));
        }
    }
    return found;
}
