//! What:
//! The backup of a uv tool's old environment and entrypoints,
//! restored when a real uv install fails,
//! and recovered at the start of the next run when a run was killed between uv removing the real tool and the restore.
//! Why:
//! uv 0.14.0 removes the old environment and its entrypoints before it builds the new tool,
//! so the old directory is renamed to a unique backup folder within the same file system where possible,
//! copied only when that rename fails,
//! and a manifest beside it names the entrypoints to put back.
//! The backup folder has a random name so no later run can reuse it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function makeTheUvBackup(ctx, name, realEnv, entrypoints): string
//! export function recoverLeftoverUvBackups(ctx, tool): void
//! export function restoreAUvBackup(realEnv, backupRoot, hadEnv, entrypoints): void
//! ```

/// Imports `fs` from `std`,
/// which reads,
/// writes,
/// renames and removes the backup folders.
use std::fs;
/// Imports `Read` from `std::io`,
/// so the random name can read bytes from `/dev/urandom`.
use std::io::Read;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};
/// Imports `SystemTime` and `UNIX_EPOCH` from `std::time`,
/// the fallback seed for a name when `/dev/urandom` cannot be read.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the shared link write from `super::super::install_support`.
use super::super::install_support::atomic_symlink;
/// Imports the two uv directories from `super::super::layout`.
use super::super::layout::{
    uv_tool_bin_dir,
    uv_tool_dir,
};
/// Imports uv's own tool name rule from `super::super::manager_installs`.
use super::super::manager_installs::the_uv_name;
/// Imports `LockedTool` from `super::super::model`.
use super::super::model::LockedTool;
/// Imports `package_name` from `super::super::observe`.
use super::super::observe::package_name;
/// Imports the path text helper from `super::super::the_folder_that_refuses_compilers`.
use super::super::the_folder_that_refuses_compilers::env_text;
/// Imports the rule a path in a printed refusal obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// Imports `Map` and `Value` from `serde_json`,
/// so the manifest is built field by field without the `json!` macro.
use serde_json::{
    Map,
    Value,
};

/// What:
/// A random operation name no other run can reuse.
/// Why:
/// Staging and backup folders must not collide with another run or with a leftover from a killed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFreshOperationName(): string
/// ```
pub(super) fn a_fresh_operation_name() -> String {
    let mut bytes: [u8; 16] = [0u8; 16];
    if let Ok(mut file) = fs::File::open("/dev/urandom")
        && file.read_exact(&mut bytes).is_ok()
    {
        let mut text: String = String::new();
        for byte in bytes {
            text.push_str(&format!("{byte:02x}"));
        }
        return text;
    }
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| return duration.as_nanos())
        .unwrap_or(0);
    return format!("{}-{nanos}", std::process::id());
}

/// What:
/// Saves the old uv environment and a manifest of its entrypoints under a fresh backup folder.
/// Why:
/// The backup is a rename on one file system so a large environment is not copied,
/// and the manifest lets the next run restore both after a kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheUvBackup(ctx, name, realEnv, entrypoints): Path
/// ```
pub(super) fn make_the_uv_backup(
    ctx: &Context,
    name: &str,
    real_tool_root: &Path,
    real_environment: &Path,
    entrypoints: &[(PathBuf, PathBuf)],
) -> Result<PathBuf, ToolchainError> {
    let operation: String = a_fresh_operation_name();
    let sibling: Option<PathBuf> = real_tool_root
        .parent()
        .map(|parent| return parent.join(format!(".chromapm-uv-backup-{name}-{operation}")));
    let backup_root: PathBuf = match sibling {
        Some(path) if fs::create_dir_all(&path).is_ok() => path,
        _ => {
            let path: PathBuf = ctx
                .scope
                .state_dir
                .join("uv-install-backup")
                .join(name)
                .join(operation);
            if let Err(error) = fs::create_dir_all(&path) {
                return Err(ToolchainError::failure(format!(
                    "cannot create the uv backup folder at {}: {error}",
                    shown_in_a_sentence(&path)
                )));
            }
            path
        }
    };
    let backup_environment: PathBuf = backup_root.join("environment");
    let mut manifest_fields: Map<String, Value> = Map::new();
    manifest_fields.insert(
        "real_environment".to_string(),
        Value::String(env_text(real_environment)),
    );
    let mut entrypoint_values: Vec<Value> = Vec::new();
    for (link, target) in entrypoints {
        let mut entrypoint_fields: Map<String, Value> = Map::new();
        entrypoint_fields.insert("link".to_string(), Value::String(env_text(link)));
        entrypoint_fields.insert("target".to_string(), Value::String(env_text(target)));
        entrypoint_values.push(Value::Object(entrypoint_fields));
    }
    manifest_fields.insert("entrypoints".to_string(), Value::Array(entrypoint_values));
    let manifest: Value = Value::Object(manifest_fields);
    let manifest_path: PathBuf = backup_root.join("manifest.json");
    if let Err(error) = fs::write(&manifest_path, manifest.to_string()) {
        remove_quietly(&backup_root);
        return Err(ToolchainError::failure(format!(
            "cannot write the uv backup record at {}: {error}",
            shown_in_a_sentence(&manifest_path)
        )));
    }
    if fs::rename(real_environment, &backup_environment).is_ok() {
        if let Err(error) = std::os::unix::fs::symlink(&backup_environment, real_environment) {
            let _ = fs::rename(&backup_environment, real_environment);
            remove_quietly(&backup_root);
            return Err(ToolchainError::failure(format!(
                "cannot link the uv backup at {} back to {}: {error}",
                shown_in_a_sentence(&backup_environment),
                shown_in_a_sentence(real_environment)
            )));
        }
    } else if let Err(error) = copy_a_directory(real_environment, &backup_environment) {
        remove_quietly(&backup_root);
        return Err(ToolchainError::failure(format!(
            "cannot copy the old uv tool environment at {} before replacing it: {error}",
            shown_in_a_sentence(real_environment)
        )));
    }
    return Ok(backup_root);
}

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

/// What:
/// Copies a directory tree,
/// keeping symlinks as symlinks.
/// Why:
/// A backup made across file systems,
/// and a restore across them,
/// still has to copy a uv virtual environment whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyADirectory(source, destination): Result<void, io::Error>
/// ```
fn copy_a_directory(
    source: &Path,
    destination: &Path,
) -> Result<(), std::io::Error> {
    let mut pending: Vec<(PathBuf, PathBuf)> =
        vec![(source.to_path_buf(), destination.to_path_buf())];
    while let Some((from, to)) = pending.pop() {
        fs::create_dir_all(&to)?;
        for directory_entry in fs::read_dir(&from)? {
            let entry = directory_entry?;
            let target: PathBuf = to.join(entry.file_name());
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                let link: PathBuf = fs::read_link(entry.path())?;
                std::os::unix::fs::symlink(&link, &target)?;
            } else if kind.is_dir() {
                pending.push((entry.path(), target));
            } else {
                fs::copy(entry.path(), &target)?;
                let permissions = fs::metadata(entry.path())?.permissions();
                fs::set_permissions(&target, permissions)?;
            }
        }
    }
    return Ok(());
}

/// What:
/// Removes one path if it exists.
/// Why:
/// A restore may replace a directory,
/// a symlink or a file uv left at the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeAPath(path): void
/// ```
fn remove_a_path(path: &Path) -> Result<(), ToolchainError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read {} while restoring the uv tool: {error}",
                shown_in_a_sentence(path)
            )));
        }
    };
    let kind = metadata.file_type();
    let removed: std::io::Result<()> = if kind.is_dir() && !kind.is_symlink() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    if let Err(error) = removed {
        return Err(ToolchainError::failure(format!(
            "cannot remove {} while restoring the uv tool: {error}",
            shown_in_a_sentence(path)
        )));
    }
    return Ok(());
}

/// What:
/// Removes a staging or backup folder,
/// ignoring a failure.
/// Why:
/// Cleanup must not hide the answer the install already has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeQuietly(path): void
/// ```
pub(super) fn remove_quietly(path: &Path) {
    let _ = fs::remove_dir_all(path);
}
