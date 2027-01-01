//! What:
//! The launcher records a placement reads,
//! compares and updates:
//! which sibling launcher already holds a program,
//! whether a record still names the source and placed file,
//! the records beside other launchers whose change time moved with a link,
//! and the write that leaves an unchanged record alone.
//! Why:
//! A launcher is skipped when its record agrees with its file,
//! and a second launcher uses one copy in the folder,
//! while adding or removing a hard link changes the change time every name of that file reports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function aSiblingLauncher(...): string | undefined
//! export function refreshRecordsOfChangedFiles(...): void
//! export function writeRecordIfChanged(...): void
//! export function recordMatches(...): boolean
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the read of one file's metadata identity from the file beside the launcher module.
use super::super::a_file_identity::identity_of;
/// Imports what this module uses from the launcher module.
use super::super::{
    FileIdentity,
    LaunchRecord,
    RECORD_SUFFIX,
    parse_record,
    record_path,
    render_record,
};
/// Imports `ToolchainError` from `crate::toolchain::error`.
use crate::toolchain::error::ToolchainError;
/// Imports `Scope` from `crate::toolchain::scope`.
use crate::toolchain::scope::Scope;
/// Imports the one atomic write the launcher and the lock share.
use crate::toolchain::util::write_atomically;

/// What:
/// A launcher in `launcher_dir` other than `target`
/// whose record says it was made from `source`
/// and whose file still matches the placed identity in that record.
/// Why:
/// A second launcher of the same folder can be a hard link to the first instead of another copy of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aSiblingLauncher(source: FileIdentity, launcherDir: string, target: string): string | undefined
/// ```
pub(super) fn a_sibling_launcher(
    source: &FileIdentity,
    launcher_dir: &Path,
    target: &Path,
) -> Option<PathBuf> {
    let entries = fs::read_dir(launcher_dir).ok()?;
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if path == target {
            continue;
        }
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name.ends_with(RECORD_SUFFIX) {
            continue;
        }
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        let Ok(text) = fs::read_to_string(record_path(&path)) else {
            continue;
        };
        let Some(record) = parse_record(&text) else {
            continue;
        };
        if record.source != Some(*source) || record.placed != identity_of(&path) {
            continue;
        }
        return Some(path);
    }
    return None;
}

/// What:
/// Updates the records beside other launchers whose files changed only because a link to their inode was added or removed.
/// Why:
/// Hard linking or unlinking a name changes that file's change time for every name of it,
/// so the rest of the launchers sharing the file keep records that still agree with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refreshRecordsOfChangedFiles(launcherDir, currentRecord, newPlaced, oldPlaced, sourceAfter): void  // throws
/// ```
pub(super) fn refresh_records_of_changed_files(
    launcher_dir: &Path,
    current_record: &Path,
    new_placed: FileIdentity,
    old_placed: Option<FileIdentity>,
    source_after: Option<FileIdentity>,
) -> Result<(), ToolchainError> {
    let Ok(entries) = fs::read_dir(launcher_dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if path == current_record {
            continue;
        }
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || !name.ends_with(RECORD_SUFFIX) {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Some(mut record) = parse_record(&text) else {
            continue;
        };
        let mut changed: bool = false;
        if let Some(source_after) = source_after
            && let Some(source) = record.source
            && source.device == source_after.device
            && source.inode == source_after.inode
            && source != source_after
        {
            record.source = Some(source_after);
            changed = true;
        }
        if let Some(placed) = record.placed
            && placed.device == new_placed.device
            && placed.inode == new_placed.inode
            && placed != new_placed
        {
            record.placed = Some(new_placed);
            changed = true;
        }
        if let Some(old) = old_placed
            && (old.device != new_placed.device || old.inode != new_placed.inode)
            && let Some(placed) = record.placed
            && placed.device == old.device
            && placed.inode == old.inode
        {
            let stem: &str = &name[..name.len() - RECORD_SUFFIX.len()];
            let launcher: PathBuf = path.with_file_name(stem);
            if let Some(now) = identity_of(&launcher)
                && record.placed != Some(now)
            {
                record.placed = Some(now);
                changed = true;
            }
        }
        if changed {
            let record_text: String = render_record(&record);
            if fs::read(&path).ok().as_deref() != Some(record_text.as_bytes()) {
                write_atomically(&path, record_text.as_bytes())?;
            }
        }
    }
    return Ok(());
}

/// What:
/// Writes the record at `record_at` when it does not already hold `record`'s text.
/// Why:
/// An install that changes nothing leaves the record file and its inode alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRecordIfChanged(recordAt: string, record: LaunchRecord): void  // throws
/// ```
pub(super) fn write_record_if_changed(
    record_at: &Path,
    record: &LaunchRecord,
) -> Result<(), ToolchainError> {
    let record_text: String = render_record(record);
    if fs::read(record_at).ok().as_deref() != Some(record_text.as_bytes()) {
        write_atomically(record_at, record_text.as_bytes())?;
    }
    return Ok(());
}

/// What:
/// Whether `record` already describes exactly this launcher and the source and file identities agree.
/// Why:
/// An install whose source and placed file still match the record copies and renames nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordMatches(record: LaunchRecord, scope: Scope, toolId: string, real: string, source?: FileIdentity, placed?: FileIdentity): boolean
/// ```
pub(super) fn record_matches(
    record: &LaunchRecord,
    scope: &Scope,
    tool_id: &str,
    real: &Path,
    source: Option<FileIdentity>,
    placed: Option<FileIdentity>,
) -> bool {
    return record.tool_id == tool_id
        && record.lock_file == scope.lock_file
        && record.real == real
        && record.scope == scope.kind
        && source.is_some()
        && record.source == source
        && placed.is_some()
        && record.placed == placed;
}
