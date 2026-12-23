//! What:
//!     Deleting the install folder,
//!     moving the running wfwc program out of it,
//!     scheduling that moved program for deletion at the next start,
//!     and deleting the service data folder and this person's own folder.
//! Why:
//!     Windows refuses to delete a running program,
//!     and no script file or leftover folder may remain after removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function removeInstallFolder(): Result<RemovalFiles, string>
//! export function removeDataFolder(): Result<void, string>
//! export function removePersonFolder(): void
//! ```

/// What:
///     `MetadataExt` exposes the Windows file attributes that mark a link or junction.
/// Why:
///     A junction at the data folder path must be removed as a link,
///     never followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.lstatSync(...) exposes Windows file attributes.
/// ```
use std::os::windows::fs::MetadataExt;
/// What:
///     `std::path::{ Path, PathBuf }` are borrowed and owned filesystem paths.
/// Why:
///     Removal moves and deletes the install,
///     data and person folders through these paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `windows::Win32::Storage::FileSystem::{ FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
///     MOVEFILE_DELAY_UNTIL_REBOOT, MOVEFILE_REPLACE_EXISTING, MoveFileExW }` are the folder and
///     junction attribute bits and the move call that renames the running program now and schedules
///     it for deletion on the next start.
/// Why:
///     Windows cannot delete a running exe,
///     so it is moved out of the folder and removed by Windows at boot without any script,
///     and the attribute bits tell a junction from a real folder before deleting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 file move call.
/// ```
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_DIRECTORY,
    FILE_ATTRIBUTE_REPARSE_POINT,
    MOVEFILE_DELAY_UNTIL_REBOOT,
    MOVEFILE_REPLACE_EXISTING,
    MoveFileExW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings for the move call.
/// Why:
///     MoveFileExW takes wide paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 string helpers for the Win32 boundary.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `RemovalFiles` says where the running program waits for the next start and what folder stayed.
/// Why:
///     The done screen names the file left until then,
///     and leftovers report honestly what stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalFiles = { restartCopy: string | null; leftovers: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RemovalFiles {
    /// Where the moved program waits for the next start,
    /// when one was moved.
    pub restart_copy: Option<String>,
    /// Things that stay and why.
    pub leftovers: Vec<String>,
}

/// What:
///     `same_path` compares two paths ignoring case and trailing separators.
/// Why:
///     Windows paths of one file can be spelled with different letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function samePath(left: string, right: string): boolean
/// ```
fn same_path(
    left: &Path,
    right: &Path,
) -> bool {
    let left_text: String = left.to_string_lossy().replace('/', "\\");
    let right_text: String = right.to_string_lossy().replace('/', "\\");
    return left_text
        .trim_end_matches('\\')
        .eq_ignore_ascii_case(right_text.trim_end_matches('\\'));
}

/// What:
///     `is_reparse_point` says whether a path is a link or junction that must not be followed.
/// Why:
///     Removing a data folder someone replaced with a junction must remove only the link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isReparsePoint(path: string): boolean
/// ```
fn is_reparse_point(path: &Path) -> bool {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return false;
    };
    return (metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0) != 0;
}

/// What:
///     `entry_is_directory` says whether a metadata entry is a folder,
///     junction included.
/// Why:
///     A directory junction reports no plain directory type,
///     and calling remove_file on it fails instead of unlinking the junction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryIsDirectory(metadata: fs.Stats): boolean
/// ```
fn entry_is_directory(metadata: &std::fs::Metadata) -> bool {
    return (metadata.file_attributes() & FILE_ATTRIBUTE_DIRECTORY.0) != 0;
}

/// What:
///     `schedule_delete_at_next_start` asks Windows to delete one path when the PC next starts.
/// Why:
///     The moved running exe goes without any cleanup script or leftover file after the next start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scheduleDeleteAtNextStart(path: string): Result<void, string>
/// ```
fn schedule_delete_at_next_start(path: &Path) -> Result<(), String> {
    let wide: HSTRING = HSTRING::from(path.to_string_lossy().as_ref());
    // SAFETY: the path outlives the call; a null new name with the delay flag means delete at boot.
    unsafe {
        MoveFileExW(
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
            MOVEFILE_DELAY_UNTIL_REBOOT,
        )
    }
    .map_err(|error| {
        return format!("cannot schedule the running program for the next start: {error}");
    })?;
    return Ok(());
}

/// What:
///     `move_running_program_out` moves the running wfwc.exe from the install folder to a temporary path.
/// Why:
///     Moving the single running file lets the whole install folder be deleted now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveRunningProgramOut(installFolder: string, moved: string): boolean
/// ```
fn move_running_program_out(
    install_folder: &Path,
    moved_to: &Path,
) -> Result<bool, String> {
    let Ok(current) = std::env::current_exe() else {
        return Ok(false);
    };
    let installed_exe: PathBuf = install_folder.join("wfwc.exe");
    if !same_path(current.as_path(), installed_exe.as_path()) {
        return Ok(false);
    }
    if !installed_exe.exists() {
        return Ok(false);
    }
    let source: HSTRING = HSTRING::from(installed_exe.to_string_lossy().as_ref());
    let target: HSTRING = HSTRING::from(moved_to.to_string_lossy().as_ref());
    // SAFETY: both wide paths outlive the call and the move stays on the same volume.
    let moved = unsafe {
        MoveFileExW(
            PCWSTR(source.as_ptr()),
            PCWSTR(target.as_ptr()),
            MOVEFILE_REPLACE_EXISTING,
        )
    };
    if let Err(error) = moved {
        return Err(format!(
            "cannot move the running wfwc program out of its folder: {error}"
        ));
    }
    return Ok(true);
}

/// What:
///     `temporary_running_path` makes a unique path under ProgramData for the moved running program.
/// Why:
///     The path is outside the install folder and on the same drive so the rename works,
///     and Windows itself names ProgramData rather than a variable a person can set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function temporaryRunningPath(): string
/// ```
fn temporary_running_path() -> PathBuf {
    let base: PathBuf = crate::win::program_data_folder();
    let millis: u128 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| return duration.as_millis())
        .unwrap_or(0);
    return base.join(format!(
        "wfwc-uninstall-{}-{millis}.exe",
        std::process::id()
    ));
}

/// What:
///     `schedule_tree_at_next_start` schedules every file and folder under one path for deletion at boot.
/// Why:
///     A file still held by another program then goes at the next start instead of failing removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scheduleTreeAtNextStart(path: string): void
/// ```
fn schedule_tree_at_next_start(path: &Path) {
    if path.is_file() {
        let _ = schedule_delete_at_next_start(path);
        return;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries {
        let Ok(item) = entry else {
            continue;
        };
        let child: PathBuf = item.path();
        if child.is_dir() {
            schedule_tree_at_next_start(child.as_path());
            let _ = schedule_delete_at_next_start(child.as_path());
        } else {
            let _ = schedule_delete_at_next_start(child.as_path());
        }
    }
    let _ = schedule_delete_at_next_start(path);
}

/// What:
///     `remove_install_folder` moves the running program out,
///     deletes the whole install folder and schedules the moved program for the next start.
/// Why:
///     The service programs,
///     pop-up and icon leave at once,
///     and only the running exe waits in one file until boot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeInstallFolder(): Result<RemovalFiles, string>
/// ```
pub fn remove_install_folder() -> Result<RemovalFiles, String> {
    let folder: PathBuf = PathBuf::from(crate::win::INSTALL_FOLDER);
    // `RemovalFiles::default()` starts with nothing waiting and no leftovers.
    let mut result: RemovalFiles = RemovalFiles::default();
    if !folder.exists() {
        return Ok(result);
    }
    let moved_to: PathBuf = temporary_running_path();
    let moved: bool = move_running_program_out(folder.as_path(), moved_to.as_path())?;
    if moved {
        schedule_delete_at_next_start(moved_to.as_path())?;
        result.restart_copy = Some(moved_to.to_string_lossy().into_owned());
    }
    if folder.exists() {
        // `remove_dir_all` deletes every file and subfolder; a failure falls back to scheduling at boot.
        if std::fs::remove_dir_all(folder.as_path()).is_err() {
            schedule_tree_at_next_start(folder.as_path());
            result.leftovers.push(format!(
                "The folder {} stays until the PC next starts, because a program in it was still in use.",
                folder.display()
            ));
        }
    }
    return Ok(result);
}

/// What:
///     `remove_data_folder` deletes `%ProgramData%\wfwc` without following a link someone placed there.
/// Why:
///     The service state,
///     undo and stopped list must leave with the service,
///     and Windows itself names ProgramData rather than a variable a person can set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeDataFolder(): Result<void, string>
/// ```
pub fn remove_data_folder() -> Result<(), String> {
    let base: PathBuf = crate::win::program_data_folder();
    return remove_data_folder_in(base.as_path());
}

/// What:
///     `remove_data_folder_in` deletes one data folder under the given base folder without following links.
/// Why:
///     Production passes Windows' ProgramData,
///     and tests pass a disposable base of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeDataFolderIn(base: string): Result<void, string>
/// ```
fn remove_data_folder_in(base: &Path) -> Result<(), String> {
    let folder: PathBuf = base.join("wfwc");
    if let Ok(metadata) = std::fs::symlink_metadata(folder.as_path()) {
        if entry_is_directory(&metadata) {
            if is_reparse_point(folder.as_path()) {
                std::fs::remove_dir(folder.as_path())
                    .map_err(|error| return format!("cannot remove the data link: {error}"))?;
            } else {
                std::fs::remove_dir_all(folder.as_path())
                    .map_err(|error| return format!("cannot remove the data folder: {error}"))?;
            }
        } else {
            std::fs::remove_file(folder.as_path())
                .map_err(|error| return format!("cannot remove the data file: {error}"))?;
        }
    }
    remove_untrusted_siblings(base)?;
    remove_old_running_copies(base);
    return Ok(());
}

/// What:
///     `remove_old_running_copies` deletes running-program copies left in ProgramData by earlier uninstalls.
/// Why:
///     Each uninstall moves its running exe there until a restart,
///     so a later uninstall on the same start must not leave the older copies behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeOldRunningCopies(base: string): void
/// ```
fn remove_old_running_copies(base: &Path) {
    let Ok(entries) = std::fs::read_dir(base) else {
        return;
    };
    for entry in entries {
        let Ok(item) = entry else {
            continue;
        };
        let name: String = item.file_name().to_string_lossy().into_owned();
        if !crate::uninstall_plan::is_old_running_copy_name(name.as_str()) {
            continue;
        }
        // The current running copy stays locked, so a failed delete is expected for it.
        let _ = std::fs::remove_file(item.path());
    }
}

/// What:
///     `is_untrusted_wfwc_name` recognizes data folders the service moved aside with `.untrusted` added.
/// Why:
///     Takeover or repair can leave `wfwc.untrusted` and `wfwc.untrusted-N` beside the data folder,
///     and removal must take them too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isUntrustedWfwcName(name: string): boolean
/// ```
fn is_untrusted_wfwc_name(name: &str) -> bool {
    if name == "wfwc.untrusted" {
        return true;
    }
    if let Some(rest) = name.strip_prefix("wfwc.untrusted-")
        && !rest.is_empty()
        && rest
            .chars()
            .all(|character| return character.is_ascii_digit())
    {
        return true;
    }
    return false;
}

/// What:
///     `remove_untrusted_siblings` deletes data folders the service put aside under `.untrusted` names.
/// Why:
///     Removing wfwc leaves no moved-aside data folder in ProgramData either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeUntrustedSiblings(base: string): Result<void, string>
/// ```
fn remove_untrusted_siblings(base: &Path) -> Result<(), String> {
    let Ok(entries) = std::fs::read_dir(base) else {
        return Ok(());
    };
    for entry in entries {
        let Ok(item) = entry else {
            continue;
        };
        let name: String = item.file_name().to_string_lossy().into_owned();
        if !is_untrusted_wfwc_name(name.as_str()) {
            continue;
        }
        let path: PathBuf = item.path();
        let is_directory: bool = std::fs::symlink_metadata(path.as_path())
            .map(|metadata| return entry_is_directory(&metadata))
            .unwrap_or(false);
        let removed: std::io::Result<()> = if is_directory {
            if is_reparse_point(path.as_path()) {
                std::fs::remove_dir(path.as_path())
            } else {
                std::fs::remove_dir_all(path.as_path())
            }
        } else {
            std::fs::remove_file(path.as_path())
        };
        if let Err(error) = removed {
            return Err(format!(
                "cannot remove the moved-aside data folder {}: {error}",
                path.display()
            ));
        }
    }
    return Ok(());
}

/// What:
///     `remove_person_folder` deletes this person's saved lists under their own local folder.
/// Why:
///     What wfwc kept for the person who removes it leaves with wfwc,
///     deleted by the part without raised rights so no path is accepted from anyone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removePersonFolder(): void
/// ```
pub fn remove_person_folder() {
    let Some(base) = crate::win::local_app_data_folder() else {
        return;
    };
    let folder: PathBuf = base.join("wfwc");
    if folder.exists() {
        let _ = std::fs::remove_dir_all(folder.as_path());
    }
}

/// What:
///     `mod tests` declares the Windows controls for deleting planted data paths and links.
/// Why:
///     An ordinary user can plant a file or junction under ProgramData and removal must clear it safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `uninstall_files_tests.rs` beside `uninstall_files.rs`.
/// ```
#[cfg(all(test, windows))]
#[path = "uninstall_files_tests.rs"]
mod tests;
