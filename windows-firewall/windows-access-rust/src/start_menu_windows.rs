//! What:
//!     Listing the programs that Start menu shortcuts point at.
//! Why:
//!     A person knows many programs by their Start menu name rather than their file path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function startMenuPrograms(): string[]
//! ```

/// What:
///     `crate::com::{ ComApartment, create_in_process, windows_error }` set up COM and map errors.
/// Why:
///     Resolving a `.lnk` shortcut uses the Shell link COM object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComApartment, createInProcess, windowsError } from './com.ts';
/// ```
use crate::com::{
    ComApartment,
    create_in_process,
    windows_error,
};
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A failed known-folder lookup or COM call keeps Windows' message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::folder_walk::files_with_extension_in_folder` lists `.lnk` files in the Start menu folders.
/// Why:
///     Start menu shortcuts live as `.lnk` files under the Programs folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { filesWithExtensionInFolder } from './folder_walk.ts';
/// ```
use crate::folder_walk::files_with_extension_in_folder;
/// What:
///     `crate::version_value::string_from_wide_units` decodes UTF-16 paths and shortcut targets.
/// Why:
///     Windows returns known-folder paths and shortcut targets as UTF-16 code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stringFromWideUnits } from './version_value.ts';
/// ```
use crate::version_value::string_from_wide_units;
/// What:
///     `std::collections::HashSet` removes repeated shortcut targets without ordering them.
/// Why:
///     Two shortcuts can point at the same program file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set()`.
/// ```
use std::collections::HashSet;
/// What:
///     `std::path::{ Path, PathBuf }` are a borrowed filesystem path and an owned one.
/// Why:
///     The Start menu folders and shortcut paths are filesystem paths.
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
///     `windows::Win32::Foundation::{ ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND }`
///     name the codes Windows returns when a known folder has no directory.
/// Why:
///     A service account without a Start menu profile has no per-user Programs folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_FILE_NOT_FOUND = 2;
/// const ERROR_PATH_NOT_FOUND = 3;
/// ```
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND,
    ERROR_PATH_NOT_FOUND,
};
/// What:
///     `windows::Win32::System::Com::CoTaskMemFree` frees the path allocated by `SHGetKnownFolderPath`.
/// Why:
///     The known-folder path belongs to COM and must be freed after copying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to CoTaskMemFree.
/// ```
use windows::Win32::System::Com::CoTaskMemFree;
/// What:
///     `windows::Win32::System::Com::{ IPersistFile, STGM_READ }` load one shortcut file into the Shell link object.
/// Why:
///     `IPersistFile::Load` opens the `.lnk` file stored on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to COM persistent file loading.
/// ```
use windows::Win32::System::Com::{
    IPersistFile,
    STGM_READ,
};
/// What:
///     `windows::Win32::UI::Shell::{ FOLDERID_CommonPrograms, FOLDERID_Programs, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellLink }`
///     locate the Start menu folders and resolve shortcuts through the Shell link object.
/// Why:
///     Windows knows where the all-users and current-user Start menu Programs folders are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to Shell folders and shortcuts.
/// ```
use windows::Win32::UI::Shell::{
    FOLDERID_CommonPrograms,
    FOLDERID_Programs,
    IShellLinkW,
    KF_FLAG_DEFAULT,
    SHGetKnownFolderPath,
    ShellLink,
};
/// What:
///     `windows::core::{ BSTR, HSTRING, Interface, PCWSTR, PWSTR }`
///     own and lend wide strings and query the interface older COM versions return.
/// Why:
///     Shortcut loading takes a wide path and the Shell link object must be cast to IPersistFile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI string and interface helpers.
/// ```
use windows::core::{
    HSTRING,
    Interface,
    PCWSTR,
    PWSTR,
};

/// What:
///     `SHORTCUT_EXTENSION` is the file extension of a Windows Start menu shortcut,
///     without its dot.
/// Why:
///     Only `.lnk` files under the Start menu folders hold shortcut targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORTCUT_EXTENSION = "lnk";
/// ```
const SHORTCUT_EXTENSION: &str = "lnk";
/// What:
///     `SHORTCUT_PATH_UNITS` is the UTF-16 buffer length for one shortcut target path.
///     `usize` matches slice lengths;
///     its sibling `u32` would need a cast at the slice boundary.
/// Why:
///     Windows documents extended paths up to 32767 characters,
///     so the buffer holds any target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORTCUT_PATH_UNITS = 32768;
/// ```
const SHORTCUT_PATH_UNITS: usize = 32768;

/// What:
///     `KnownFolderPath` owns the path pointer `SHGetKnownFolderPath` allocates and frees it when dropped.
/// Why:
///     The allocated path must be freed on every return path after the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class KnownFolderPath { close(): void }
/// ```
struct KnownFolderPath(
    /// The COM-allocated path this value frees on drop.
    PWSTR,
);

/// The free-on-drop of `KnownFolderPath`.
impl Drop for KnownFolderPath {
    /// What:
    ///     `drop` frees the COM-allocated path exactly once.
    /// Why:
    ///     The path allocation leaks without this free.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { CoTaskMemFree(this.path); }
    /// ```
    fn drop(&mut self) {
        // SAFETY: the pointer came from SHGetKnownFolderPath and is freed once here.
        unsafe { CoTaskMemFree(Some(self.0.0.cast())) };
    }
}

/// What:
///     `start_menu_programs` lists every program path a Start menu shortcut points at,
///     from both the all-users and current-user Programs folders,
///     sorted and without duplicates.
/// Why:
///     `wfwc allow` and `wfwc block` can find a program by a name a Start menu shortcut shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startMenuPrograms(): string[]
/// ```
pub fn start_menu_programs() -> Result<Vec<String>, AccessError> {
    let _com: ComApartment = ComApartment::new()?;
    // `HashSet::new()` starts an empty set of distinct program paths.
    let mut programs: HashSet<String> = HashSet::new();
    for folder_id in [&FOLDERID_CommonPrograms, &FOLDERID_Programs] {
        let Some(root) = known_folder(folder_id)? else {
            continue;
        };
        if !root.is_dir() {
            continue;
        }
        let shortcuts: Vec<crate::found_files::FoundFile> =
            files_with_extension_in_folder(root.as_path(), SHORTCUT_EXTENSION)?;
        for shortcut in shortcuts {
            if let Some(target) = shortcut_target(shortcut.found_path.as_path())? {
                programs.insert(target);
            }
        }
    }
    // `Vec::new()` starts an empty owned list of sorted program paths.
    let mut sorted: Vec<String> = Vec::new();
    for program in programs {
        sorted.push(program);
    }
    sorted.sort();
    return Ok(sorted);
}

/// What:
///     `known_folder` returns the directory path Windows has for one known-folder identifier,
///     or `None` when that folder does not exist for this account.
/// Why:
///     The Start menu Programs folders have stable known-folder identifiers,
///     and a service account may have no per-user Start menu folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function knownFolder(id: string): string | undefined
/// ```
fn known_folder(id: &windows::core::GUID) -> Result<Option<PathBuf>, AccessError> {
    // SAFETY: the identifier is a static known-folder GUID and no user token is used.
    let pointer: PWSTR = match unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) } {
        Ok(value) => value,
        Err(error) => {
            let code = error.code();
            if code == ERROR_FILE_NOT_FOUND.to_hresult()
                || code == ERROR_PATH_NOT_FOUND.to_hresult()
            {
                return Ok(None);
            }
            return Err(windows_error("SHGetKnownFolderPath", &error));
        }
    };
    // `KnownFolderPath` frees the pointer on every return path from here.
    let owned: KnownFolderPath = KnownFolderPath(pointer);
    // SAFETY: SHGetKnownFolderPath returned a valid zero-terminated wide string.
    let text: String = string_from_wide_units(unsafe { owned.0.as_wide() });
    return Ok(Some(PathBuf::from(text)));
}

/// What:
///     `shortcut_target` resolves one `.lnk` shortcut file to the program path it points at,
///     returning `None` when the shortcut cannot be read or has no target.
/// Why:
///     A broken or unreadable shortcut must not stop the rest of the Start menu list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortcutTarget(path: string): string | undefined
/// ```
fn shortcut_target(path: &Path) -> Result<Option<String>, AccessError> {
    let link: IShellLinkW = create_in_process(&ShellLink, "CoCreateInstance(ShellLink)")?;
    let persist: IPersistFile = link
        .cast()
        .map_err(|error| return windows_error("QueryInterface(IPersistFile)", &error))?;
    let path_text: String = path.to_string_lossy().into_owned();
    let wide_path: HSTRING = HSTRING::from(path_text.as_str());
    // SAFETY: the wide path is null-terminated and lives through the call.
    let loaded = unsafe { persist.Load(PCWSTR(wide_path.as_ptr()), STGM_READ) };
    if loaded.is_err() {
        return Ok(None);
    }
    // `vec![0u16; ...]` is the wide buffer IShellLinkW::GetPath fills with the target.
    let mut buffer: Vec<u16> = vec![0u16; SHORTCUT_PATH_UNITS];
    // SAFETY: the buffer holds SHORTCUT_PATH_UNITS units; no find-data pointer or flags are needed.
    let read = unsafe { link.GetPath(buffer.as_mut_slice(), core::ptr::null_mut(), 0) };
    if read.is_err() {
        return Ok(None);
    }
    let target: String = string_from_wide_units(buffer.as_slice());
    if target.is_empty() {
        return Ok(None);
    }
    return Ok(Some(target));
}

/// What:
///     `mod tests` declares `src/start_menu_windows_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls create real `.lnk` shortcuts in a scratch folder and resolve their targets through Windows' Shell link object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `start_menu_windows_tests.rs` beside `start_menu_windows.rs`.
/// ```
#[cfg(test)]
#[path = "start_menu_windows_tests.rs"]
mod tests;
