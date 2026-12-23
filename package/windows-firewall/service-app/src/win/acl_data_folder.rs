//! What:
//!     The service data folder and state file creation,
//!     repair and permission checks.
//! Why:
//!     An ordinary user may create or own %ProgramData%\\wfwc first,
//!     so the service takes it only when owner and rights are right and install repairs it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ensureDataFolder(): void
//! export function repairDataFolder(): boolean
//! export function checkDataFolder(): void
//! export function checkStateFile(path: string): void
//! ```

/// What:
///     `std::os::windows::fs::MetadataExt` reads Windows file attributes for link checks.
/// Why:
///     The data folder and state file must not be links or junctions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.lstatSync(...).isSymbolicLink().
/// ```
use std::os::windows::fs::MetadataExt;
/// What:
///     `std::path::{ Path, PathBuf }` are borrowed and owned filesystem paths.
/// Why:
///     The data folder,
///     state file and repaired paths are filesystem paths.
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
///     `crate::win::acl::{ DATA_FOLDER_SDDL, data_folder, state_file_path }` name the paths and protected ACL text.
/// Why:
///     These functions repair and check the one owned data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DATA_FOLDER_SDDL, dataFolder, stateFilePath } from './acl';
/// ```
use crate::win::acl::{
    DATA_FOLDER_SDDL,
    apply_system_admin_dacl,
    data_folder,
    state_file_path,
};
/// What:
///     `crate::win::acl_inspect::{ DaclReport, inspect_dacl }` read and judge one path's owner and DACL.
/// Why:
///     The folder and state file checks use the shared report.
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
///     `windows::Win32::Foundation::{ ERROR_SUCCESS, HLOCAL, LocalFree }` carry the error value and free allocations.
/// Why:
///     The repaired ACL and owner SID allocations are freed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 error and memory helpers.
/// ```
use windows::Win32::Foundation::{
    ERROR_SUCCESS,
    HLOCAL,
    LocalFree,
};
/// What:
///     `windows::Win32::Security::Authorization::{ ConvertStringSecurityDescriptorToSecurityDescriptorW, ConvertStringSidToSidW, SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW }`
///     build and apply the protected owner and DACL.
/// Why:
///     Install repairs the folder owner and rights in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 security-descriptor calls.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    ConvertStringSidToSidW,
    SDDL_REVISION_1,
    SE_FILE_OBJECT,
    SetNamedSecurityInfoW,
};
/// What:
///     `windows::Win32::Security::{ ACL, DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl, OWNER_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID }`
///     hold the descriptor,
///     DACL and SID for the repair call.
/// Why:
///     The repair sets owner and protected DACL together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 ACL and SID types.
/// ```
use windows::Win32::Security::{
    ACL,
    DACL_SECURITY_INFORMATION,
    GetSecurityDescriptorDacl,
    OWNER_SECURITY_INFORMATION,
    PROTECTED_DACL_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR,
    PSID,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings.
/// Why:
///     The repair calls take wide paths,
///     SDDL text and SID text.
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
///     `ensure_data_folder` creates the data folder when absent and applies the protected system-and-admin DACL.
/// Why:
///     A first start creates the folder with permissions ordinary users cannot use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureDataFolder(): void
/// ```
pub fn ensure_data_folder() -> Result<(), String> {
    let folder: PathBuf = data_folder();
    if is_reparse_point(folder.as_path())? {
        return Err(format!(
            "the data folder {} is a link or junction; remove it so the service can create its own folder",
            folder.display()
        ));
    }
    if folder.exists() {
        return check_data_folder();
    }
    if let Err(error) = std::fs::create_dir_all(&folder) {
        return Err(format!(
            "cannot create the data folder {}: {error}",
            folder.display()
        ));
    }
    apply_system_admin_dacl(folder.as_path())?;
    return check_data_folder();
}
/// What:
///     `is_reparse_point` says whether a path itself is a symlink or junction.
/// Why:
///     The service must not follow a link someone placed where its data folder or state file belongs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isReparsePoint(path: string): boolean
/// ```
pub(crate) fn is_reparse_point(path: &Path) -> Result<bool, String> {
    /// What:
    ///     `FILE_ATTRIBUTE_REPARSE_POINT` is the Windows attribute bit marking links and junctions.
    /// Why:
    ///     The service must not follow a link someone placed at its data folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const FILE_ATTRIBUTE_REPARSE_POINT = 0x400;
    /// ```
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(format!("cannot inspect {}: {error}", path.display()));
        }
    };
    return Ok((metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0);
}
/// What:
///     `repair_data_folder` lets an administrator install take over a wrong data folder and forget its state file.
/// Why:
///     An ordinary user may have created %ProgramData%\wfwc first and stayed its owner;
///     install puts owner and rights right and does not trust the old stored answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairDataFolder(): boolean
/// ```
pub fn repair_data_folder() -> Result<RepairReport, String> {
    return repair_data_folder_at(data_folder().as_path(), state_file_path().as_path());
}

/// What:
///     `RepairReport` says whether the data folder changed and which entries were renamed untouched.
/// Why:
///     Install names what it renamed so the person knows where old files went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepairReport = { repaired: boolean; renamed: string[] };
/// ```
pub struct RepairReport {
    /// Whether the folder owner or rights were repaired.
    pub repaired: bool,
    /// The names of entries renamed untouched inside the folder.
    pub renamed: Vec<String>,
}

/// What:
///     `repair_data_folder_at` repairs one data folder and renames its old entries only when it was untrusted.
/// Why:
///     Re-running setup over a trusted folder must keep every stored answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairDataFolderAt(folder: string, state: string): RepairReport
/// ```
pub fn repair_data_folder_at(
    folder: &Path,
    state: &Path,
) -> Result<RepairReport, String> {
    if is_reparse_point(folder)? {
        return Err(format!(
            "the data folder {} is a link or junction; remove it by hand before installing",
            folder.display()
        ));
    }
    if !folder.exists() {
        std::fs::create_dir_all(folder)
            .map_err(|error| return format!("cannot create {}: {error}", folder.display()))?;
        apply_system_admin_dacl(folder)?;
        return Ok(RepairReport {
            repaired: true,
            renamed: Vec::new(),
        });
    }
    let already_good: bool = check_data_folder_at(folder).is_ok();
    if already_good {
        return Ok(RepairReport {
            repaired: false,
            renamed: Vec::new(),
        });
    }
    apply_admin_owner_and_dacl(folder)?;
    let mut renamed: Vec<String> = Vec::new();
    let entries = std::fs::read_dir(folder)
        .map_err(|error| return format!("cannot list {}: {error}", folder.display()))?;
    for item in entries {
        let Ok(entry) = item else {
            continue;
        };
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let mut target_name: String = format!("{name}.untrusted");
        let mut counter: u32 = 1;
        while folder.join(target_name.as_str()).exists() {
            target_name = format!("{name}.untrusted-{counter}");
            counter = counter.saturating_add(1);
        }
        let from: PathBuf = entry.path();
        let to: PathBuf = folder.join(target_name.as_str());
        if std::fs::rename(&from, &to).is_ok() {
            renamed.push(target_name);
        }
    }
    let _ = state;
    return Ok(RepairReport {
        repaired: true,
        renamed,
    });
}

/// What:
///     `apply_admin_owner_and_dacl` sets Administrators as owner and writes the protected system-and-admin DACL.
/// Why:
///     An administrator repair makes the data folder owned and usable only by trusted accounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyAdminOwnerAndDacl(path: string): void
/// ```
fn apply_admin_owner_and_dacl(path: &Path) -> Result<(), String> {
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let sddl: HSTRING = HSTRING::from(DATA_FOLDER_SDDL);
    // SAFETY: the SDDL string outlives the call and the descriptor is freed below.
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
    if got.is_err() || !present.as_bool() {
        // SAFETY: the descriptor came from the conversion call and is freed once.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(descriptor.0)));
        }
        return Err("the built ACL has no DACL".to_string());
    }
    let admin_text: HSTRING = HSTRING::from("S-1-5-32-544");
    let mut admin_sid: PSID = PSID::default();
    // SAFETY: the SID text outlives the call and the SID is freed below.
    if let Err(error) =
        unsafe { ConvertStringSidToSidW(PCWSTR(admin_text.as_ptr()), &mut admin_sid) }
    {
        // SAFETY: the descriptor came from the conversion call and is freed once.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(descriptor.0)));
        }
        return Err(format!("cannot parse the Administrators SID: {error}"));
    }
    let wide: HSTRING = HSTRING::from(path.as_os_str());
    // SAFETY: the wide path, SID and descriptor's DACL outlive the call.
    let status = unsafe {
        SetNamedSecurityInfoW(
            PCWSTR(wide.as_ptr()),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION
                | DACL_SECURITY_INFORMATION
                | PROTECTED_DACL_SECURITY_INFORMATION,
            Some(admin_sid),
            None,
            Some(dacl),
            None,
        )
    };
    // SAFETY: the SID and descriptor are owned allocations freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(admin_sid.0)));
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    if status != ERROR_SUCCESS {
        return Err(format!(
            "cannot repair the data folder {}: Windows error {}",
            path.display(),
            status.0
        ));
    }
    return Ok(());
}
/// What:
///     `check_data_folder` verifies the data folder is protected and allows only SYSTEM and Administrators.
/// Why:
///     The folder is checked at every start before the service trusts the stored answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkDataFolder(): void
/// ```
pub fn check_data_folder() -> Result<(), String> {
    return check_data_folder_at(data_folder().as_path());
}

/// What:
///     `check_data_folder_at` checks one folder's owner and protected DACL.
/// Why:
///     Install and the service check the same rules,
///     and tests use a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkDataFolderAt(folder: string): void
/// ```
pub fn check_data_folder_at(folder: &Path) -> Result<(), String> {
    if is_reparse_point(folder)? {
        return Err(format!(
            "the data folder {} is a link or junction; remove it before the service can trust it",
            folder.display()
        ));
    }
    let report: DaclReport = inspect_dacl(folder)?;
    if !report.protected || !report.owner_trusted {
        return Err(format!(
            "the data folder {} has the wrong owner or inherits permissions; run install to repair it",
            folder.display()
        ));
    }
    if report.foreign_allow
        || report.foreign_writer
        || report.non_admin_allow
        || report.allowed_count == 0
    {
        return Err(format!(
            "the data folder {} must be readable and writable only by the system account and administrators; run install to repair it",
            folder.display()
        ));
    }
    return Ok(());
}
/// What:
///     `check_state_file` verifies the state file allows only SYSTEM and Administrators and is not a link.
/// Why:
///     The state file is checked at every start beside its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkStateFile(path: string): void
/// ```
pub fn check_state_file(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    if is_reparse_point(path)? {
        return Err(format!(
            "the state file {} is a link or junction; remove it before the service can trust it",
            path.display()
        ));
    }
    let report: DaclReport = inspect_dacl(path)?;
    if !report.owner_trusted
        || report.foreign_allow
        || report.foreign_writer
        || report.non_admin_allow
        || report.allowed_count == 0
    {
        return Err(format!(
            "the state file {} must be readable and writable only by the system account and administrators",
            path.display()
        ));
    }
    return Ok(());
}

/// What:
///     `start_failure_path` returns the one-line last-start-failure file inside the data folder.
/// Why:
///     Install and the start command read the reason from one known place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startFailurePath(): string
/// ```
pub fn start_failure_path() -> PathBuf {
    return data_folder().join("last-start-failure.txt");
}

/// What:
///     `record_start_failure` writes one plain line naming why the service failed to start.
/// Why:
///     The start command can show the reason itself instead of Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordStartFailure(message: string): void
/// ```
pub fn record_start_failure(message: &str) {
    let path: PathBuf = start_failure_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let line: String = message.replace(['\r', '\n'], " ");
    let _ = std::fs::write(path.as_path(), format!("{line}\n"));
    let _ = apply_system_admin_dacl(path.as_path());
}

/// What:
///     `read_start_failure` returns the recorded last failed start reason,
///     or `None`.
/// Why:
///     The start command reports that reason in its plain failure message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readStartFailure(): string | null
/// ```
pub fn read_start_failure() -> Option<String> {
    let text: String = std::fs::read_to_string(start_failure_path().as_path()).ok()?;
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    return Some(trimmed.to_string());
}

/// What:
///     `clear_start_failure` removes an old failure record once the service runs.
/// Why:
///     A stale reason must not describe a later stopped start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearStartFailure(): void
/// ```
pub fn clear_start_failure() {
    let _ = std::fs::remove_file(start_failure_path().as_path());
}
