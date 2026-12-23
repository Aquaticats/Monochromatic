//! What:
//!     Asking Windows itself for the special folders wfwc uses for shared data,
//!     programs and one person's local state.
//! Why:
//!     A person can set ProgramData,
//!     ProgramFiles or LocalAppData in their own environment,
//!     so a program running with an administrator's rights must not read those paths from the environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function programDataFolder(): string
//! export function programFilesFolder(): string
//! export function localAppDataFolder(): string
//! ```

/// What:
///     `PathBuf` owns the folder path Windows returns.
///     Its siblings are `&Path`,
///     which would borrow a temporary buffer,
///     and `String`,
///     which would lose the path separators Windows uses.
/// Why:
///     Callers join file names onto the folder and pass it to filesystem calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///     `AccessError` is this crate's one error value,
///     carrying the operation and Windows' message.
/// Why:
///     A failed known-folder lookup is reported like every other Windows failure in this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error';
/// ```
use crate::error::AccessError;
/// What:
///     `CoTaskMemFree` releases the UTF-16 path that `SHGetKnownFolderPath` allocates.
/// Why:
///     Windows gives the caller ownership of that allocation and it must be freed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 allocator free.
/// ```
use windows::Win32::System::Com::CoTaskMemFree;
/// What:
///     `FOLDERID_LocalAppData, FOLDERID_ProgramData, FOLDERID_ProgramFiles, KF_FLAG_DEFAULT, SHGetKnownFolderPath`
///     name the three known folders and the call that resolves them.
/// Why:
///     Windows owns where these folders are and gives the answer without reading user environment variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 known-folder lookup.
/// ```
use windows::Win32::UI::Shell::{
    FOLDERID_LocalAppData,
    FOLDERID_ProgramData,
    FOLDERID_ProgramFiles,
    KF_FLAG_DEFAULT,
    SHGetKnownFolderPath,
};
/// What:
///     `GUID` is the identifier type `SHGetKnownFolderPath` takes.
/// Why:
///     Each known folder is named by one stable GUID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A 128-bit identifier value.
/// ```
use windows::core::GUID;

/// What:
///     `OPERATION_NAME` names the lookup in errors from this module.
/// Why:
///     Every error says which Windows call failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPERATION_NAME = 'SHGetKnownFolderPath';
/// ```
const OPERATION_NAME: &str = "SHGetKnownFolderPath";

/// What:
///     `known_folder_path` resolves one known-folder GUID through Windows.
/// Why:
///     One helper keeps the allocation,
///     the freeing and the error text in a single place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function knownFolderPath(folderId: GUID, label: string): string
/// ```
fn known_folder_path(
    folder_id: &GUID,
    label: &str,
) -> Result<PathBuf, AccessError> {
    // SAFETY: the GUID outlives the call and Windows returns one allocated string.
    let wide =
        unsafe { SHGetKnownFolderPath(folder_id, KF_FLAG_DEFAULT, None) }.map_err(|error| {
            return AccessError::with_code(
                OPERATION_NAME,
                error.code().0,
                format!("cannot find the {label} folder: {}", error.message()),
            );
        })?;
    // `to_string()` copies the NUL-terminated UTF-16 path into Rust text before the allocation is freed.
    let text_result = unsafe { wide.to_string() };
    // SAFETY: `wide` is the allocation SHGetKnownFolderPath returned and is freed once.
    unsafe {
        CoTaskMemFree(Some(wide.0.cast()));
    }
    let text: String = text_result.map_err(|error| {
        return AccessError::new(
            OPERATION_NAME,
            format!("cannot read the {label} folder path: {error}"),
        );
    })?;
    return Ok(PathBuf::from(text));
}

/// What:
///     `program_data_folder` returns the machine-wide folder Windows calls ProgramData.
/// Why:
///     Kept decisions,
///     removal markers and service data live under it and must not follow a user-set variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programDataFolder(): string { return knownFolderPath(FOLDERID_ProgramData, 'ProgramData'); }
/// ```
pub fn program_data_folder() -> Result<PathBuf, AccessError> {
    return known_folder_path(&FOLDERID_ProgramData, "ProgramData");
}

/// What:
///     `program_files_folder` returns the machine-wide folder Windows calls Program Files.
/// Why:
///     The installed programs and service live under it and must not follow a user-set variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programFilesFolder(): string { return knownFolderPath(FOLDERID_ProgramFiles, 'Program Files'); }
/// ```
pub fn program_files_folder() -> Result<PathBuf, AccessError> {
    return known_folder_path(&FOLDERID_ProgramFiles, "Program Files");
}

/// What:
///     `local_app_data_folder` returns the signed-in person's own local application data folder.
/// Why:
///     Each person's saved list lives under it and deleting it must not follow a user-set variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function localAppDataFolder(): string { return knownFolderPath(FOLDERID_LocalAppData, 'LocalAppData'); }
/// ```
pub fn local_app_data_folder() -> Result<PathBuf, AccessError> {
    return known_folder_path(&FOLDERID_LocalAppData, "LocalAppData");
}
