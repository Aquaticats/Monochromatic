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
///     `crate::win::acl_inspect::{ DaclReport, inspect_dacl }` read and compare one path's DACL.
/// Why:
///     The folder and file checks inspect one descriptor through the shared reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DaclReport, inspectDacl } from './acl_inspect';
/// ```
use crate::win::acl_inspect::{
    DaclReport,
    inspect_dacl,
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
///     `WRITE_MASK` is every access right that lets an account change a file or folder.
/// Why:
///     A folder an ordinary user can write to could replace the service program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITE_MASK = 0x00000002 | 0x00000004 | 0x00000010 | 0x00000100
///   | 0x00010000 | 0x00040000 | 0x00080000 | 0x10000000 | 0x40000000;
/// ```
pub(super) const WRITE_MASK: u32 = 0x0000_0002
    | 0x0000_0004
    | 0x0000_0010
    | 0x0000_0040
    | 0x0000_0100
    | 0x0001_0000
    | 0x0004_0000
    | 0x0008_0000
    | 0x1000_0000
    | 0x4000_0000;
/// What:
///     `REPLACE_MASK` is every right that lets an account rename,
///     delete or re-permission a folder.
/// Why:
///     An ancestor folder that someone can rename or re-permission lets them replace everything below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REPLACE_MASK = 0x40 | 0x00010000 | 0x00040000 | 0x00080000 | 0x10000000 | 0x40000000;
/// ```
pub(super) const REPLACE_MASK: u32 =
    0x0000_0040 | 0x0001_0000 | 0x0004_0000 | 0x0008_0000 | 0x1000_0000 | 0x4000_0000;
/// What:
///     `ANCESTOR_REPLACE_MASK` is every right that lets an account rename,
///     delete or re-permission a folder above the program,
///     or delete what is inside it.
/// Why:
///     Reading,
///     inherited entries and generic write on an ancestor do not let an account replace the program folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANCESTOR_REPLACE_MASK = 0x40 | 0x00010000 | 0x00040000 | 0x00080000 | 0x10000000;
/// ```
pub(super) const ANCESTOR_REPLACE_MASK: u32 =
    0x0000_0040 | 0x0001_0000 | 0x0004_0000 | 0x0008_0000 | 0x1000_0000;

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
        return Err(format!("cannot build the data folder ACL: {error}"));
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
            Err(format!(
                "cannot set the data ACL on {}: Windows error {}",
                path.display(),
                status.0
            ))
        }
    } else {
        Err("the built ACL has no DACL".to_string())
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
        None => return Err("the program has no folder".to_string()),
    };
    let mut ancestors: Vec<PathBuf> = Vec::new();
    let mut current: Option<&Path> = folder.parent();
    while let Some(path) = current {
        ancestors.push(path.to_path_buf());
        current = path.parent();
    }
    for path in ancestors {
        if is_reparse_point(path.as_path())? {
            return Err(format!(
                "refusing to run from {}: it is a link or junction",
                path.display()
            ));
        }
        let report: DaclReport = inspect_dacl(path.as_path())?;
        if !report.owner_trusted || report.foreign_unknown_ace || report.ancestor_foreign_replacer {
            return Err(format!(
                "refusing to run from {}: an ordinary account can replace or re-permission a folder above it",
                path.display()
            ));
        }
    }
    for path in [folder.to_path_buf(), exe.to_path_buf()] {
        if is_reparse_point(path.as_path())? {
            return Err(format!(
                "refusing to run from {}: it is a link or junction",
                path.display()
            ));
        }
        let report: DaclReport = inspect_dacl(path.as_path())?;
        if !report.owner_trusted {
            return Err(format!(
                "refusing to run from {}: its owner can change its rights; move wfwc-svc.exe to a folder only administrators own",
                path.display()
            ));
        }
        if report.program_foreign_writer || report.foreign_unknown_ace || report.allowed_count == 0
        {
            return Err(format!(
                "refusing to run from {}: ordinary accounts can write or change it; move wfwc-svc.exe to a folder only administrators can write",
                path.display()
            ));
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
