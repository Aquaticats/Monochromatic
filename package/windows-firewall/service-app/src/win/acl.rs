//! What:
//!     The service's data folder and state file permissions,
//!     the check that the program runs from a folder ordinary users cannot write to,
//!     and the check that the current process has raised administrator rights.
//! Why:
//!     The service runs as the system account and changes firewall rules,
//!     so a writable state file or program folder would be a privilege-escalation path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function dataFolder(): string
//! export function ensureAndCheckDataFolder(): void
//! export function checkDataPath(path: string, isFolder: boolean): void
//! export function checkProgramFolderSafe(exe: string): void
//! export function isElevated(): boolean
//! ```

/// What:
///     `std::path::{ Path, PathBuf }` are borrowed and owned filesystem paths.
/// Why:
///     The data folder,
///     state file and running program path are all filesystem paths.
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
///     `crate::win::acl_data_folder::{ check_data_folder, check_state_file, ensure_data_folder, is_reparse_point, repair_data_folder }`
///     are the data folder creation,
///     repair and check functions.
/// Why:
///     Callers and the program folder check use the data folder checks through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { checkDataFolder, checkStateFile, ensureDataFolder, isReparsePoint, repairDataFolder } from './acl_data_folder';
/// ```
pub(crate) use crate::win::acl_data_folder::{
    check_data_folder,
    check_state_file,
    ensure_data_folder,
    is_reparse_point,
    repair_data_folder,
};
/// What:
///     `folder_permission_text` holds every folder refusal sentence a person reads.
/// Why:
///     The words live in rule core with accepted testdata rather than in this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as text from 'wfwc-rule-core/folder_permission_text';
/// ```
use wfwc_rule_core::folder_permission_text as text;
/// What:
///     `wfwc_windows_access::{ FolderRights, inspect_dacl }` are the shared folder rights reader and result.
/// Why:
///     The service and the commands judge one folder through this one reader and report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderRights, inspectDacl } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    FolderRights,
    ancestor_folder_is_safe,
    inspect_dacl as inspect_folder_rights,
    top_folder_foreign_writer,
};

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, ERROR_SUCCESS, HANDLE, HLOCAL, LocalFree }` are Win32 handle,
///     error and allocation cleanup values.
/// Why:
///     The ACL functions close token handles and free allocated security descriptors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and memory helpers.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    ERROR_SUCCESS,
    HANDLE,
    HLOCAL,
    LocalFree,
};
/// What:
///     `windows::Win32::Security::Authorization::{ ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW, SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW }`
///     convert SDDL text and read or set named object permissions.
/// Why:
///     The data folder gets one explicit protected DACL and every start checks the DACL it has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 security-descriptor calls.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    SDDL_REVISION_1,
    SE_FILE_OBJECT,
    SetNamedSecurityInfoW,
};
/// What:
///     `windows::Win32::Security::SECURITY_DESCRIPTOR_CONTROL` holds the descriptor's protected bit.
/// Why:
///     The data folder must have inheritance blocked so parent folders cannot add write access.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 descriptor control bits.
/// ```
/// What:
///     `windows::Win32::Security::{ ACCESS_ALLOWED_ACE, ACL, ACL_SIZE_INFORMATION, AclSizeInformation, DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetAclInformation, GetSecurityDescriptorControl, GetSecurityDescriptorDacl, GetTokenInformation, PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID, SE_DACL_PROTECTED, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation }`
///     and the rest of the security types read a DACL's entries and compare SIDs.
/// Why:
///     Checking that only the system account and administrators have access needs each ACE's SID and mask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 ACL and SID calls.
/// ```
use windows::Win32::Security::{
    ACL,
    DACL_SECURITY_INFORMATION,
    GetSecurityDescriptorDacl,
    GetTokenInformation,
    PROTECTED_DACL_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR,
    TOKEN_ELEVATION,
    TOKEN_QUERY,
    TokenElevation,
};
/// What:
///     `windows::Win32::System::Threading::{ GetCurrentProcess, OpenProcessToken }` open this process's token.
/// Why:
///     Reading whether the process is elevated needs its token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 process token calls.
/// ```
use windows::Win32::System::Threading::{
    GetCurrentProcess,
    OpenProcessToken,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings for Win32 calls.
/// Why:
///     Every ACL call takes wide path text.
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
///     `DATA_FOLDER_SDDL` grants only the system account and Builtin Administrators full control,
///     inherited by files and folders with inheritance from the parent blocked.
/// Why:
///     One explicit protected DACL keeps the answers and undo readable and writable only by those two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DATA_FOLDER_SDDL = "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)";
/// ```
pub(crate) const DATA_FOLDER_SDDL: &str = "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)";
/// What:
///     `data_folder` returns `%ProgramData%\wfwc`.
/// Why:
///     The service runs as the system account with no user profile and owns one folder there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dataFolder(): string { return path.join(knownFolder('ProgramData'), "wfwc"); }
/// ```
pub(crate) type DaclReport = FolderRights;

/// What:
///     `inspect_dacl` reads one path's owner and access entries through the shared Windows reader.
/// Why:
///     The service keeps its existing string error type while the reading and decision live once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inspectDacl(path: Path): Result<FolderRights, string>
/// ```
pub(crate) fn inspect_dacl(path: &Path) -> Result<DaclReport, String> {
    return match inspect_folder_rights(path) {
        Ok(rights) => Ok(rights),
        Err(error) => Err(error.message().to_string()),
    };
}

/// What:
///     `data_folder` returns `%ProgramData%\wfwc`.
/// Why:
///     The service runs as the system account with no user profile and owns one folder there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dataFolder(): string { return path.join(knownFolder('ProgramData'), "wfwc"); }
/// ```
pub fn data_folder() -> PathBuf {
    return wfwc_windows_access::program_data_folder()
        .unwrap_or_else(|_| return PathBuf::from(r"C:\ProgramData"))
        .join("wfwc");
}

/// What:
///     `program_files_folder` returns the machine-wide Program Files folder from Windows itself.
/// Why:
///     The service and takeover choose the install folder from it and must not take a user-set variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programFilesFolder(): string { return knownFolder('Program Files'); }
/// ```
pub(crate) fn program_files_folder() -> PathBuf {
    return wfwc_windows_access::program_files_folder()
        .unwrap_or_else(|_| return PathBuf::from(r"C:\Program Files"));
}

/// What:
///     `state_file_path` returns the one state file path inside the data folder.
/// Why:
///     The service owns its stored answers,
///     undo,
///     stopped list and wanted rules in one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateFilePath(): string { return path.join(dataFolder(), "service-state.json"); }
/// ```
pub fn state_file_path() -> PathBuf {
    return data_folder().join("service-state.json");
}

/// What:
///     `apply_system_admin_dacl` writes the protected system-and-admin DACL onto one path.
/// Why:
///     The data folder and the state file both must be readable and writable only by those two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applySystemAdminDacl(path: string): void
/// ```
pub fn apply_system_admin_dacl(path: &Path) -> Result<(), String> {
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let sddl: HSTRING = HSTRING::from(DATA_FOLDER_SDDL);
    // SAFETY: the SDDL string outlives the call and the returned descriptor is freed below.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    };
    if let Err(error) = converted {
        // What: Build the error detail text once.
        // Why: The rule-core sentence takes the Windows message as a borrowed string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail: string = String(error);
        // ```
        let detail: String = error.to_string();
        return Err(text::cannot_build_data_acl(detail.as_str()));
    }
    let mut present = windows::core::BOOL(0);
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut defaulted = windows::core::BOOL(0);
    // SAFETY: the descriptor is valid while the call reads its DACL.
    let got =
        unsafe { GetSecurityDescriptorDacl(descriptor, &mut present, &mut dacl, &mut defaulted) };
    let result: Result<(), String> = if got.is_ok() && present.as_bool() {
        let wide: HSTRING = HSTRING::from(path.as_os_str());
        // SAFETY: the wide path and the descriptor's DACL outlive the call.
        let status = unsafe {
            SetNamedSecurityInfoW(
                PCWSTR(wide.as_ptr()),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
                None,
                None,
                Some(dacl),
                None,
            )
        };
        if status == ERROR_SUCCESS {
            Ok(())
        } else {
            // What: Turn the path into text for the accepted failure sentence.
            // Why: The rule-core sentence names the folder and Windows' error number.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pathText: string = String(path);
            // ```
            let path_text: String = path.display().to_string();
            Err(text::cannot_set_data_acl(path_text.as_str(), status.0))
        }
    } else {
        Err(text::built_acl_has_no_dacl().to_string())
    };
    // SAFETY: the descriptor came from the conversion call and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    return result;
}

/// What:
///     `check_program_folder_safe` refuses a program,
///     folder or ancestor owned or writable by an ordinary account.
/// Why:
///     The service fixes its program's location and runs as the system account,
///     so nobody else may replace the executable or rename a parent folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkProgramFolderSafe(exe: string): void
/// ```
pub fn check_program_folder_safe(exe: &Path) -> Result<(), String> {
    let folder: &Path = match exe.parent() {
        Some(parent) => parent,
        None => return Err(text::program_has_no_folder().to_string()),
    };
    let mut ancestors: Vec<PathBuf> = Vec::new();
    let mut current: Option<&Path> = folder.parent();
    while let Some(path) = current {
        ancestors.push(path.to_path_buf());
        current = path.parent();
    }
    for path in ancestors {
        // What: Turn this ancestor into text for the accepted refusal sentence.
        // Why: The person sees which folder above the program is unsafe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathText: string = String(path);
        // ```
        let path_text: String = path.display().to_string();
        if is_reparse_point(path.as_path())? {
            return Err(text::refusing_link(path_text.as_str()));
        }
        // What: Judge this ancestor through the one shared folder rights reader.
        // Why: The service and the commands share who may replace a folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const report: FolderRights = inspectDacl(path);
        // ```
        let report: DaclReport = inspect_dacl(path.as_path())?;
        if !ancestor_folder_is_safe(&report) {
            return Err(text::refusing_ancestor_replacement(path_text.as_str()));
        }
    }
    for path in [folder.to_path_buf(), exe.to_path_buf()] {
        // What: Turn this folder or file into text for the accepted refusal sentence.
        // Why: The person sees exactly which program path failed the check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathText: string = String(path);
        // ```
        let path_text: String = path.display().to_string();
        if is_reparse_point(path.as_path())? {
            return Err(text::refusing_link(path_text.as_str()));
        }
        // What: Judge this folder or file through the one shared folder rights reader.
        // Why: The service and the commands share who may write the program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const report: FolderRights = inspectDacl(path);
        // ```
        let report: DaclReport = inspect_dacl(path.as_path())?;
        if !report.owner_trusted {
            return Err(text::refusing_program_owner(path_text.as_str()));
        }
        if top_folder_foreign_writer(&report) {
            return Err(text::refusing_program_writable(path_text.as_str()));
        }
    }
    return Ok(());
}

/// What:
///     `is_elevated` reports whether the current process token has administrator rights raised.
/// Why:
///     Installing,
///     starting,
///     stopping and removing the service needs raised administrator rights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isElevated(): boolean
/// ```
pub fn is_elevated() -> bool {
    // SAFETY: GetCurrentProcess returns a pseudo-handle that is never closed.
    let mut token: HANDLE = HANDLE::default();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.is_err() {
        return false;
    }
    let mut elevation: TOKEN_ELEVATION = TOKEN_ELEVATION::default();
    let mut returned: u32 = 0;
    // SAFETY: the buffer is exactly one TOKEN_ELEVATION value.
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        )
    }
    .is_ok();
    // SAFETY: the token handle came from OpenProcessToken and is closed once.
    let _ = unsafe { CloseHandle(token) };
    return ok && elevation.TokenIsElevated != 0;
}

/// What:
///     `mod tests` declares the sidecar Windows ACL tests.
/// Why:
///     The owner,
///     ACE kind and writer rules are checked on a real Windows.
///
/// In TS you’d write (pseudocode):
/// ```ts
/// // `acl_tests.rs` beside `acl.rs`.
/// ```
#[cfg(all(test, windows))]
#[path = "acl_tests.rs"]
mod tests;
