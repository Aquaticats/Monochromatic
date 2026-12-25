//! What:
//! The backup of a uv tool's old environment before the real install step runs:
//! a fresh operation name no other run can reuse,
//! the backup folder beside the tool or under the state directory,
//! and the manifest naming the real environment path and the entrypoints to put back.
//! Why:
//! uv removes the old environment and its entrypoints before it builds the new tool,
//! so the old directory is renamed to a unique backup folder within the same file system where possible,
//! copied only when that rename fails,
//! and the manifest lets the next run restore both after a kill.
//! The backup folder has a random name so no later run can reuse it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function makeTheUvBackup(ctx, name, realEnv, entrypoints): string
//! ```

/// Imports `fs` from `std`,
/// which reads `/dev/urandom`,
/// creates and writes the backup folders,
/// and renames the old environment.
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

/// Imports `Context` from `super::super::super::context`.
use super::super::super::context::Context;
/// Imports `ToolchainError` from `super::super::super::error`.
use super::super::super::error::ToolchainError;
/// Imports the path text helper from `super::super::super::the_folder_that_refuses_compilers`.
use super::super::super::the_folder_that_refuses_compilers::env_text;
/// Imports the directory copy and the quiet removal from the sibling file.
use super::copying_a_directory_and_removing_a_path::{
    copy_a_directory,
    remove_quietly,
};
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
