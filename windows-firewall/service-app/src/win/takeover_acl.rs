//! What:
//!     Applying the protected program and data folder rights takeover needs.
//! Why:
//!     The new service refuses a program folder users can change and a data folder or state file users can touch;
//!     rollback restores the old data folder rights.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function applyProgramFolderAcl(programFolder: string): void
//! export function applyNewDataAcl(dataFolder: string): void
//! export function applyOldDataAcl(dataFolder: string): void
//! ```

/// What:
///     `Path, PathBuf` name file and folder places as borrowed or owned paths.
/// Why:
///     The takeover steps pass every file and folder place as one standard path value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path, PathBuf } from 'std::path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `ERROR_SUCCESS, HLOCAL, LocalFree` provide the Win32 success and local-memory free values.
/// Why:
///     Windows error and memory calls are checked with their own constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ERROR_SUCCESS, HLOCAL, LocalFree } from 'windows::Win32::Foundation';
/// ```
use windows::Win32::Foundation::{
    ERROR_SUCCESS,
    HLOCAL,
    LocalFree,
};
/// What:
///     `ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW` convert the SDDL text and set named file security.
/// Why:
///     Program and data folder rights are applied as one protected DACL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW } from 'windows::Win32::Security::Authorization';
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    SDDL_REVISION_1,
    SE_FILE_OBJECT,
    SetNamedSecurityInfoW,
};
/// What:
///     `ACL, DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl, PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR` provide the security descriptor and DACL values for setting file rights.
/// Why:
///     The folder ACL is built from a security descriptor Windows parses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ACL, DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl, PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR } from 'windows::Win32::Security';
/// ```
use windows::Win32::Security::{
    ACL,
    DACL_SECURITY_INFORMATION,
    GetSecurityDescriptorDacl,
    PROTECTED_DACL_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR,
};
/// What:
///     `HSTRING, PCWSTR` provide the wide-string and pointer types the Win32 calls take.
/// Why:
///     SDDL and service names cross the FFI boundary as Windows string values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HSTRING, PCWSTR } from 'windows::core';
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `NEW_SERVICE_STATE_FILE, OLD_DATA_FOLDER_SDDL, TAKEOVER_JOURNAL_FILE, TAKEOVER_REPORT_FILE` name the older,
///     new and kept files takeover reads and writes.
/// Why:
///     One set of names keeps the plan,
///     rename and rollback in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NEW_SERVICE_STATE_FILE, OLD_DATA_FOLDER_SDDL, TAKEOVER_JOURNAL_FILE, TAKEOVER_REPORT_FILE } from 'crate::takeover_files';
/// ```
use crate::takeover_files::{
    NEW_SERVICE_STATE_FILE,
    OLD_DATA_FOLDER_SDDL,
    TAKEOVER_JOURNAL_FILE,
    TAKEOVER_REPORT_FILE,
};
/// What:
///     `apply_system_admin_dacl` provide the data folder,
///     elevation check and system-admin ACL helper.
/// Why:
///     Takeover runs elevated and repairs its folders through the same ACL code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { apply_system_admin_dacl } from 'crate::win::acl';
/// ```
use crate::win::acl::apply_system_admin_dacl;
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
///     `PROGRAM_FOLDER_SDDL` grants system and administrators full control and users read and execute.
/// Why:
///     The new service refuses a program folder ordinary accounts can write or re-permission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_FOLDER_SDDL = "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;GRGX;;;BU)";
/// ```
const PROGRAM_FOLDER_SDDL: &str = "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;GRGX;;;BU)";

/// What:
///     `apply_acl_text` applies one protected DACL text to one path.
/// Why:
///     Takeover applies the new admin-only ACL and rollback restores the old users-read ACL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyDataAclText(path: string, sddl: string): void
/// ```
fn apply_acl_text(
    path: &Path,
    sddl_text: &str,
) -> Result<(), String> {
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let sddl: HSTRING = HSTRING::from(sddl_text);
    // SAFETY: the SDDL text outlives the call and the descriptor is freed below.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    };
    if let Err(error) = converted {
        // What: Turn the Windows error into accepted text detail.
        // Why: The rule-core sentence says the permission text itself was refused.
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
    // SAFETY: the descriptor is valid while its DACL pointer is read.
    let got =
        unsafe { GetSecurityDescriptorDacl(descriptor, &mut present, &mut dacl, &mut defaulted) };
    if got.is_err() || !present.as_bool() {
        // SAFETY: the descriptor came from the conversion and is freed once.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(descriptor.0)));
        }
        return Err(text::built_acl_has_no_dacl().to_string());
    }
    let wide: HSTRING = HSTRING::from(path.as_os_str());
    // SAFETY: the wide path and the descriptor's DACL live through the call.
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
    // SAFETY: the descriptor came from the conversion and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    if status != ERROR_SUCCESS {
        // What: Turn the path into text for the accepted failure sentence.
        // Why: The rule-core sentence names the folder and Windows' error number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathText: string = String(path);
        // ```
        let path_text: String = path.display().to_string();
        return Err(text::cannot_set_data_acl(path_text.as_str(), status.0));
    }
    return Ok(());
}

/// What:
///     `apply_program_folder_acl` protects the install folder holding the new programs.
/// Why:
///     New service start refuses a folder ordinary users can change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyProgramFolderAcl(programFolder: string): void
/// ```
pub(crate) fn apply_program_folder_acl(program_folder: &Path) -> Result<(), String> {
    return apply_acl_text(program_folder, PROGRAM_FOLDER_SDDL);
}

/// What:
///     `apply_new_data_acl` protects the data folder,
///     state file,
///     report and journal for the new service.
/// Why:
///     New answers must be writable only by the system account and administrators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyNewDataAcl(dataFolder: string): void
/// ```
pub(crate) fn apply_new_data_acl(data_folder: &Path) -> Result<(), String> {
    apply_system_admin_dacl(data_folder)?;
    for name in [
        NEW_SERVICE_STATE_FILE,
        TAKEOVER_REPORT_FILE,
        TAKEOVER_JOURNAL_FILE,
    ] {
        let path: PathBuf = data_folder.join(name);
        if path.exists() {
            apply_system_admin_dacl(path.as_path())?;
        }
    }
    return Ok(());
}

/// What:
///     `apply_old_data_acl` restores the older protected data folder rights.
/// Why:
///     Rollback returns the old CLI's read access to its watch list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyOldDataAcl(dataFolder: string): void
/// ```
pub(crate) fn apply_old_data_acl(data_folder: &Path) -> Result<(), String> {
    return apply_acl_text(data_folder, OLD_DATA_FOLDER_SDDL);
}
