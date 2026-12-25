//! What:
//! The backup of a uv tool's old environment and entrypoints,
//! restored when a real uv install fails,
//! and recovered at the start of the next run when a run was killed between uv removing the real tool and the restore:
//! the file system steps it shares (`copying_a_directory_and_removing_a_path`),
//! saving the old tool (`saving_the_old_uv_tool_to_a_backup`),
//! and restoring it (`restoring_a_uv_tool_from_its_backup`).
//! Why:
//! uv 0.14.0 removes the old environment and its entrypoints before it builds the new tool,
//! so the old directory is renamed to a unique backup folder within the same file system where possible,
//! copied only when that rename fails,
//! and a manifest beside it names the entrypoints to put back.
//! The backup folder has a random name so no later run can reuse it.
//! The work is one file per responsibility,
//! named for what it holds,
//! and a caller imports from this file and never from a part.
//! Files are listed in dependency order:
//! `copying_a_directory_and_removing_a_path`,
//! `saving_the_old_uv_tool_to_a_backup`,
//! `restoring_a_uv_tool_from_its_backup`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_uv_backup_of_the_old_tool.ts
//! export function makeTheUvBackup(ctx, name, realEnv, entrypoints): string
//! export function recoverLeftoverUvBackups(ctx, tool): void
//! export function restoreAUvBackup(realEnv, backupRoot, hadEnv, entrypoints): void
//! ```

/// Copying a directory tree,
/// removing a path of any kind,
/// and removing a folder without hiding the install's answer.
mod copying_a_directory_and_removing_a_path;
/// The fresh operation name and the backup of the old environment with its entrypoint manifest.
mod saving_the_old_uv_tool_to_a_backup;
/// The recovery of a leftover backup,
/// the restore of an environment and entrypoints,
/// and the entrypoints that point into an environment.
mod restoring_a_uv_tool_from_its_backup;

/// Re-exports the quiet folder removal the backup and the installer use.
pub(super) use self::copying_a_directory_and_removing_a_path::remove_quietly;
/// Re-exports the fresh operation name and the backup of the old uv tool.
pub(super) use self::saving_the_old_uv_tool_to_a_backup::{
    a_fresh_operation_name,
    make_the_uv_backup,
};
/// Re-exports the entrypoint lookup,
/// the recovery of a leftover backup and the restore after a failed real step.
pub(super) use self::restoring_a_uv_tool_from_its_backup::{
    entrypoints_into,
    restore_a_uv_backup,
};
/// Re-exports the recovery of a leftover uv backup for the observer that runs before an install.
pub(crate) use self::restoring_a_uv_tool_from_its_backup::recover_leftover_uv_backups;
